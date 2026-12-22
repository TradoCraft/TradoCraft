import 'package:material_ui/material_ui.dart';

/// How much of the calendar is on screen.
enum CalendarMode { day, week, month }

/// One block on the calendar, independent of what it stands for. Times are clock times as the
/// calendar shows them (the caller converts): local `DateTime`s, or `DateTime.utc` values
/// that carry the clock of another zone. The helpers below keep whichever kind they are given.
class CalendarEntry {
  const CalendarEntry({
    required this.id,
    required this.title,
    required this.start,
    required this.end,
    required this.color,
    this.allDay = false,
    this.subtitle,
    this.payload,
    this.faded = false,
  });

  /// Unique on the calendar; used for widget keys.
  final String id;
  final String title;
  final String? subtitle;

  /// For an all-day entry: the first day (midnight).
  final DateTime start;

  /// Exclusive. For an all-day entry: midnight after the last day.
  final DateTime end;
  final bool allDay;
  final Color color;

  /// Shown dimmed (a declined meeting, a busy block).
  final bool faded;

  /// What the caller wants back when the entry is tapped.
  final Object? payload;
}

/// A timed entry cut to one day and placed next to the entries it overlaps.
class PlacedEntry {
  const PlacedEntry({
    required this.entry,
    required this.startMinute,
    required this.endMinute,
    required this.column,
    required this.columns,
  });

  final CalendarEntry entry;

  /// Minutes after midnight of the day, `0..1440`.
  final int startMinute;
  final int endMinute;

  /// Which of [columns] side-by-side lanes the entry sits in.
  final int column;

  /// How many lanes the group of overlapping entries needs.
  final int columns;
}

/// A date like [d] (local or UTC, as [d] is).
DateTime _date(DateTime d, int year, int month, int day) =>
    d.isUtc ? DateTime.utc(year, month, day) : DateTime(year, month, day);

DateTime dayOnly(DateTime d) => _date(d, d.year, d.month, d.day);

DateTime addDays(DateTime d, int n) => _date(d, d.year, d.month, d.day + n);

/// [minute] minutes after midnight on [day], by the clock.
DateTime atMinute(DateTime day, int minute) => day.isUtc
    ? DateTime.utc(day.year, day.month, day.day, 0, minute)
    : DateTime(day.year, day.month, day.day, 0, minute);

/// Monday of the week of [d].
DateTime weekStartOf(DateTime d) => addDays(dayOnly(d), 1 - d.weekday);

/// The days a [mode] shows around [anchor]. A month shows whole weeks (6 rows of 7 days).
List<DateTime> daysOf(CalendarMode mode, DateTime anchor) {
  switch (mode) {
    case CalendarMode.day:
      return [dayOnly(anchor)];
    case CalendarMode.week:
      final monday = weekStartOf(anchor);
      return [for (var i = 0; i < 7; i++) addDays(monday, i)];
    case CalendarMode.month:
      final first = _date(anchor, anchor.year, anchor.month, 1);
      final monday = weekStartOf(first);
      return [for (var i = 0; i < 42; i++) addDays(monday, i)];
  }
}

/// Moves [anchor] one [mode] step; [direction] is -1 or 1.
DateTime stepAnchor(CalendarMode mode, DateTime anchor, int direction) {
  switch (mode) {
    case CalendarMode.day:
      return addDays(anchor, direction);
    case CalendarMode.week:
      return addDays(anchor, 7 * direction);
    case CalendarMode.month:
      return _date(anchor, anchor.year, anchor.month + direction, 1);
  }
}

/// The part of the timed entries that falls on [day], laid out so overlapping entries stand
/// side by side. Entries that only touch (one ends when the next starts) do not overlap.
List<PlacedEntry> layoutDay(DateTime day, Iterable<CalendarEntry> entries) {
  final from = dayOnly(day);
  final to = addDays(from, 1);
  final cuts = <(CalendarEntry, int, int)>[];
  for (final e in entries) {
    if (e.allDay) continue;
    if (!_touches(e, from, to)) continue;
    // Wall-clock minutes, as the hour labels are: on the day the clocks go forward a 09:00
    // meeting is only eight hours after midnight but belongs at 09:00.
    final s = e.start.isBefore(from) ? 0 : _clockMinutes(e.start);
    var t = e.end.isBefore(to) ? _clockMinutes(e.end) : 1440;
    // A zero-length entry still needs a sliver to tap.
    if (t <= s) t = s + 1;
    cuts.add((e, s, t));
  }
  cuts.sort((a, b) {
    final c = a.$2.compareTo(b.$2);
    return c != 0 ? c : b.$3.compareTo(a.$3);
  });

  final placed = <PlacedEntry>[];
  var group = <(CalendarEntry, int, int, int)>[];
  var groupEnd = -1;
  final laneEnds = <int>[];

  void flush() {
    for (final g in group) {
      placed.add(
        PlacedEntry(
          entry: g.$1,
          startMinute: g.$2,
          endMinute: g.$3,
          column: g.$4,
          columns: laneEnds.length,
        ),
      );
    }
    group = [];
    laneEnds.clear();
    groupEnd = -1;
  }

  for (final c in cuts) {
    if (group.isNotEmpty && c.$2 >= groupEnd) flush();
    var lane = laneEnds.indexWhere((end) => end <= c.$2);
    if (lane < 0) {
      lane = laneEnds.length;
      laneEnds.add(c.$3);
    } else {
      laneEnds[lane] = c.$3;
    }
    group.add((c.$1, c.$2, c.$3, lane));
    if (c.$3 > groupEnd) groupEnd = c.$3;
  }
  flush();
  return placed;
}

/// Whether [e] falls on the day `from..to`: it overlaps that day, or, for a timed entry without
/// length, it starts on it.
bool _touches(CalendarEntry e, DateTime from, DateTime to) {
  if (!e.allDay && !e.end.isAfter(e.start)) {
    return !e.start.isBefore(from) && e.start.isBefore(to);
  }
  return e.start.isBefore(to) && e.end.isAfter(from);
}

int _clockMinutes(DateTime t) => t.hour * 60 + t.minute;

/// The all-day entries that cover [day].
List<CalendarEntry> allDayOn(DateTime day, Iterable<CalendarEntry> entries) {
  final from = dayOnly(day);
  final to = addDays(from, 1);
  return [
    for (final e in entries)
      if (e.allDay && e.start.isBefore(to) && e.end.isAfter(from)) e,
  ];
}

/// Every entry (timed or all-day) that touches [day], in start order.
List<CalendarEntry> entriesOn(DateTime day, Iterable<CalendarEntry> entries) {
  final from = dayOnly(day);
  final to = addDays(from, 1);
  final list = [
    for (final e in entries)
      if (_touches(e, from, to)) e,
  ];
  list.sort((a, b) {
    if (a.allDay != b.allDay) return a.allDay ? -1 : 1;
    return a.start.compareTo(b.start);
  });
  return list;
}
