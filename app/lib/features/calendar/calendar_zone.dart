import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:timezone/data/latest_all.dart' as tzdata;
import 'package:timezone/timezone.dart' as tz;

import 'calendar_repository.dart';

bool _loaded = false;

void _loadZones() {
  if (_loaded) return;
  tzdata.initializeTimeZones();
  _loaded = true;
}

/// The names of the zones a person can choose, sorted. Leaves out the old aliases
/// (`US/Pacific`, `Etc/GMT+5`) that the server still accepts but nobody needs to pick.
List<String> zoneNames() {
  _loadZones();
  final names = [
    for (final n in tz.timeZoneDatabase.locations.keys)
      if (n == 'UTC' || _picked.hasMatch(n)) n,
  ]..sort();
  return names;
}

final _picked = RegExp(
  r'^(Africa|America|Antarctica|Arctic|Asia|Atlantic|Australia|Europe|Indian|Pacific)/',
);

/// Whether [name] is a zone this device knows.
bool knownZone(String name) {
  _loadZones();
  return tz.timeZoneDatabase.locations.containsKey(name);
}

/// The zone the calendar screens show times in: the person's own, else the company's
/// (`effective_time_zone` of the calendar settings), and the device's only when neither is
/// known here.
///
/// The screens work with *wall times*: `DateTime.utc` values that hold the clock of this zone
/// in their fields, not an instant. They never move when the device changes its clocks, so a
/// 02:30 that the device skips in spring still exists. [wall] and [instant] convert.
class CalendarZone {
  const CalendarZone._(this.name, this._location);

  /// The device's zone.
  static const device = CalendarZone._(null, null);

  /// The IANA zone [name]; the device's when it is empty or unknown here.
  factory CalendarZone.named(String? name) {
    final n = name?.trim() ?? '';
    if (n.isEmpty || !knownZone(n)) return device;
    return CalendarZone._(n, tz.getLocation(n));
  }

  /// The IANA name; null for the device's zone.
  final String? name;
  final tz.Location? _location;

  /// The clock in this zone at [instant].
  DateTime wall(DateTime instant) {
    final loc = _location;
    final DateTime t = loc == null
        ? instant.toLocal()
        : tz.TZDateTime.from(instant, loc);
    return DateTime.utc(t.year, t.month, t.day, t.hour, t.minute, t.second);
  }

  /// The instant whose clock in this zone reads the fields of [wall], as the server reads it:
  /// a time that comes twice (clocks go back) is the first of the two; one that does not
  /// exist (clocks go forward) is read with the offset from before the change, which comes
  /// out as the same clock time after the gap.
  DateTime instant(DateTime wall) {
    final naive = DateTime.utc(
      wall.year,
      wall.month,
      wall.day,
      wall.hour,
      wall.minute,
      wall.second,
    );
    final loc = _location;
    if (loc == null) {
      return DateTime(
        wall.year,
        wall.month,
        wall.day,
        wall.hour,
        wall.minute,
        wall.second,
      ).toUtc();
    }
    // A day either side lies outside any change: no zone changes its offset twice in a day.
    int offset(DateTime utc) =>
        loc.timeZone(utc.millisecondsSinceEpoch).offset.inMilliseconds;
    final before = offset(naive.subtract(const Duration(days: 1)));
    final after = offset(naive.add(const Duration(days: 1)));
    final fits = [
      for (final o in {before, after})
        naive.subtract(Duration(milliseconds: o)),
    ].where((u) => this.wall(u) == naive).toList()..sort();
    return fits.isNotEmpty
        ? fits.first
        : naive.subtract(Duration(milliseconds: before));
  }

  /// The clock in this zone now.
  DateTime now() => wall(DateTime.now());

  @override
  bool operator ==(Object other) => other is CalendarZone && other.name == name;

  @override
  int get hashCode => name.hashCode;
}

/// A wall time with the date of [d] at midnight.
DateTime wallDay(DateTime d) => DateTime.utc(d.year, d.month, d.day);

/// The zone of the calendar screens, from the calendar settings; the device's when they cannot
/// be read. Refreshed after the settings are saved.
final calendarZoneProvider = FutureProvider<CalendarZone>((ref) async {
  try {
    final s = await ref.watch(calendarRepositoryProvider).settings();
    return CalendarZone.named(s.effectiveTimeZone);
  } catch (_) {
    return CalendarZone.device;
  }
});

/// How far [name] is from UTC now, e.g. `UTC+01:00`; empty for a zone this device does not
/// know.
String zoneOffsetLabel(String name, {DateTime? at}) {
  if (!knownZone(name)) return '';
  final t = tz.TZDateTime.from(at ?? DateTime.now(), tz.getLocation(name));
  final m = t.timeZoneOffset.inMinutes;
  final sign = m < 0 ? '-' : '+';
  final a = m.abs();
  String two(int n) => n.toString().padLeft(2, '0');
  return 'UTC$sign${two(a ~/ 60)}:${two(a % 60)}';
}
