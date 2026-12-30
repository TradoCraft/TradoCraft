import 'package:material_ui/material_ui.dart';

/// The time axis of one day cell: which minutes of the day are visible and how wide a minute is.
/// Generic on purpose: a work-centre board can use the same axis for machines instead of people.
class BoardAxis {
  const BoardAxis({
    required this.startMinute,
    required this.endMinute,
    required this.pxPerMinute,
    this.snapMinutes = 15,
  });

  final int startMinute;
  final int endMinute;
  final double pxPerMinute;
  final int snapMinutes;

  int get minutes => endMinute - startMinute;
  double get width => minutes * pxPerMinute;

  /// Horizontal position of a minute of the day, clamped to the axis.
  double xOf(int minuteOfDay) =>
      (minuteOfDay.clamp(startMinute, endMinute) - startMinute) * pxPerMinute;

  /// The minute of the day at a horizontal position, snapped to [snapMinutes].
  int minuteAt(double dx) {
    final raw = startMinute + dx / pxPerMinute;
    final snapped = (raw / snapMinutes).round() * snapMinutes;
    return snapped.clamp(0, 24 * 60);
  }

  BoardAxis withPxPerMinute(double px) => BoardAxis(
    startMinute: startMinute,
    endMinute: endMinute,
    pxPerMinute: px,
    snapMinutes: snapMinutes,
  );
}

/// What a shade means: outside working hours, an absence, a closed day of a work centre or a day
/// on which its load is more than it can work.
enum ShadeKind { offHours, absence, closure, overload }

/// A shaded part of one day of one row: outside working hours, or an absence.
class BoardShade {
  const BoardShade({
    required this.day,
    required this.startMinute,
    required this.endMinute,
    required this.kind,
    this.label,
  });

  final DateTime day;
  final int startMinute;
  final int endMinute;
  final ShadeKind kind;
  final String? label;
}

/// A line of the board (a technician; later a work centre).
class BoardRow {
  const BoardRow({
    required this.id,
    required this.title,
    this.subtitle,
    this.shades = const [],
  });

  final String id;
  final String title;
  final String? subtitle;
  final List<BoardShade> shades;
}

/// A block on the board: something that takes time on a row.
class BoardItem {
  const BoardItem({
    required this.id,
    required this.rowId,
    required this.start,
    required this.end,
    required this.title,
    this.subtitle,
    this.color = Colors.blue,
    this.locked = false,
    this.data,
  });

  final String id;
  final String rowId;
  final DateTime start;
  final DateTime end;
  final String title;
  final String? subtitle;
  final Color color;

  /// A locked block can be opened but not dragged (e.g. a completed job).
  final bool locked;

  /// What the owner of the board attached (e.g. the job).
  final Object? data;
}

/// What is being dragged: from the backlog or from another block.
class BoardDragData {
  const BoardDragData({
    required this.payload,
    required this.duration,
    required this.label,
    required this.color,
    this.fromRowId,
  });

  final Object payload;
  final Duration duration;
  final String label;
  final Color color;

  /// The row the block comes from; empty for a backlog item.
  final String? fromRowId;
}

/// Where a drag would land: a row and a snapped start.
class BoardDrop {
  const BoardDrop({
    required this.data,
    required this.rowId,
    required this.start,
  });

  final BoardDragData data;
  final String rowId;
  final DateTime start;
  DateTime get end => start.add(data.duration);
}

/// The ghost shown while dragging, tinted by the result of the conflict check.
class BoardPreview {
  const BoardPreview({
    required this.rowId,
    required this.start,
    required this.end,
    this.color,
  });

  final String rowId;
  final DateTime start;
  final DateTime end;
  final Color? color;
}

/// Gives overlapping blocks of one row and day their own lane (greedy, by start time).
/// Returns the lane of each interval, in the order given, and the number of lanes.
({List<int> lanes, int count}) assignLanes(List<(DateTime, DateTime)> spans) {
  final order = List<int>.generate(spans.length, (i) => i)
    // At the same start the order given counts: the order of work within a day (ADR 0163).
    ..sort((a, b) {
      final byStart = spans[a].$1.compareTo(spans[b].$1);
      return byStart != 0 ? byStart : a.compareTo(b);
    });
  final laneEnds = <DateTime>[];
  final lanes = List<int>.filled(spans.length, 0);
  for (final i in order) {
    var lane = laneEnds.indexWhere((e) => !e.isAfter(spans[i].$1));
    if (lane < 0) {
      lane = laneEnds.length;
      laneEnds.add(spans[i].$2);
    } else {
      laneEnds[lane] = spans[i].$2;
    }
    lanes[i] = lane;
  }
  return (lanes: lanes, count: laneEnds.isEmpty ? 1 : laneEnds.length);
}

DateTime dateOnly(DateTime d) => DateTime(d.year, d.month, d.day);

/// The local midnight after [day]. Adding 24 hours would miss it on the days the clock changes
/// (23 or 25 hours long).
DateTime nextDay(DateTime day) => DateTime(day.year, day.month, day.day + 1);

/// The clock time of [t] in minutes after the midnight of [day] (1440 for the next midnight),
/// so that positions on the board match the clock also on the days it changes.
int clockMinutes(DateTime day, DateTime t) {
  final days = DateTime.utc(
    t.year,
    t.month,
    t.day,
  ).difference(DateTime.utc(day.year, day.month, day.day)).inDays;
  return days * 24 * 60 + t.hour * 60 + t.minute;
}

String dayKey(DateTime d) =>
    '${d.year.toString().padLeft(4, '0')}-${d.month.toString().padLeft(2, '0')}-${d.day.toString().padLeft(2, '0')}';
