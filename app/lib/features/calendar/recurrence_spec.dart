import 'calendar_zone.dart';

/// How a meeting repeats, as the meeting form edits it, and its RRULE (RFC 5545) text.
enum RepeatFreq { none, daily, weekly, monthly }

enum RepeatEnd { never, onDate, afterCount }

class RecurrenceSpec {
  const RecurrenceSpec({
    this.freq = RepeatFreq.none,
    this.interval = 1,
    this.weekdays = const {},
    this.end = RepeatEnd.never,
    this.until,
    this.count = 10,
    this.custom,
  });

  final RepeatFreq freq;

  /// Every n days, weeks or months.
  final int interval;

  /// For weekly: `DateTime.monday..sunday` (1..7).
  final Set<int> weekdays;
  final RepeatEnd end;

  /// Last day, for [RepeatEnd.onDate]; the series runs through that whole day.
  final DateTime? until;
  final int count;

  /// A rule this form cannot edit (set elsewhere); kept as it is when the form is not touched.
  final String? custom;

  bool get repeats => freq != RepeatFreq.none || custom != null;

  RecurrenceSpec copyWith({
    RepeatFreq? freq,
    int? interval,
    Set<int>? weekdays,
    RepeatEnd? end,
    DateTime? until,
    int? count,
  }) => RecurrenceSpec(
    freq: freq ?? this.freq,
    interval: interval ?? this.interval,
    weekdays: weekdays ?? this.weekdays,
    end: end ?? this.end,
    until: until ?? this.until,
    count: count ?? this.count,
    // Touching the form replaces a custom rule.
    custom: null,
  );

  /// Whether [other] stands for the same choices in the form (so the stored rule can be kept).
  bool sameAs(RecurrenceSpec other) {
    if (custom != null || other.custom != null) return custom == other.custom;
    if (freq != other.freq) return false;
    if (freq == RepeatFreq.none) return true;
    if (interval != other.interval || end != other.end) return false;
    if (freq == RepeatFreq.weekly &&
        (weekdays.length != other.weekdays.length ||
            !weekdays.containsAll(other.weekdays))) {
      return false;
    }
    return switch (end) {
      RepeatEnd.never => true,
      RepeatEnd.afterCount => count == other.count,
      RepeatEnd.onDate => until == other.until,
    };
  }

  static const _days = ['MO', 'TU', 'WE', 'TH', 'FR', 'SA', 'SU'];

  /// The RRULE value, or null for a meeting that does not repeat.
  /// The rule; an end day is the end of that day in [zone], the zone the form shows.
  String? toRrule({CalendarZone zone = CalendarZone.device}) {
    if (custom != null) return custom;
    if (freq == RepeatFreq.none) return null;
    final parts = <String>[
      'FREQ=${switch (freq) {
        RepeatFreq.daily => 'DAILY',
        RepeatFreq.weekly => 'WEEKLY',
        _ => 'MONTHLY',
      }}',
    ];
    if (interval > 1) parts.add('INTERVAL=$interval');
    if (freq == RepeatFreq.weekly && weekdays.isNotEmpty) {
      final sorted = weekdays.toList()..sort();
      parts.add('BYDAY=${sorted.map((d) => _days[d - 1]).join(',')}');
    }
    switch (end) {
      case RepeatEnd.never:
        break;
      case RepeatEnd.afterCount:
        parts.add('COUNT=$count');
      case RepeatEnd.onDate:
        final u = until;
        if (u != null) {
          // Through the end of the chosen day, as a UTC instant.
          final e = zone.instant(
            DateTime.utc(u.year, u.month, u.day, 23, 59, 59),
          );
          parts.add('UNTIL=${_stamp(e)}');
        }
    }
    return parts.join(';');
  }

  /// Reads a rule written by [toRrule]; anything else becomes [custom].
  /// An end instant shows as its day in [zone].
  static RecurrenceSpec parse(
    String? rrule, {
    CalendarZone zone = CalendarZone.device,
  }) {
    if (rrule == null || rrule.trim().isEmpty) return const RecurrenceSpec();
    final map = <String, String>{};
    for (final p in rrule.split(';')) {
      final i = p.indexOf('=');
      if (i < 0) return RecurrenceSpec(custom: rrule);
      map[p.substring(0, i).toUpperCase()] = p.substring(i + 1);
    }
    const known = {'FREQ', 'INTERVAL', 'BYDAY', 'COUNT', 'UNTIL'};
    if (!map.keys.every(known.contains)) return RecurrenceSpec(custom: rrule);
    final freq = switch (map['FREQ']) {
      'DAILY' => RepeatFreq.daily,
      'WEEKLY' => RepeatFreq.weekly,
      'MONTHLY' => RepeatFreq.monthly,
      _ => null,
    };
    if (freq == null) return RecurrenceSpec(custom: rrule);
    final interval = int.tryParse(map['INTERVAL'] ?? '1');
    if (interval == null || interval < 1) {
      return RecurrenceSpec(custom: rrule);
    }
    final days = <int>{};
    final by = map['BYDAY'];
    if (by != null) {
      if (freq != RepeatFreq.weekly) return RecurrenceSpec(custom: rrule);
      for (final d in by.split(',')) {
        final i = _days.indexOf(d.toUpperCase());
        if (i < 0) return RecurrenceSpec(custom: rrule);
        days.add(i + 1);
      }
    } else if (freq == RepeatFreq.weekly) {
      // The days then come from the start in the meeting's zone; the form cannot show that.
      return RecurrenceSpec(custom: rrule);
    }
    var end = RepeatEnd.never;
    DateTime? until;
    var count = 10;
    if (map.containsKey('COUNT')) {
      final c = int.tryParse(map['COUNT']!);
      if (c == null || c < 1 || map.containsKey('UNTIL')) {
        return RecurrenceSpec(custom: rrule);
      }
      end = RepeatEnd.afterCount;
      count = c;
    } else if (map.containsKey('UNTIL')) {
      final u = _parseStamp(map['UNTIL']!, zone);
      if (u == null) return RecurrenceSpec(custom: rrule);
      // The form writes the end of a local day. Another cut-off (one second before an
      // occurrence, when a series was split) cannot be shown as a last day without moving it.
      final timed = map['UNTIL']!.contains('T');
      if (timed && !(u.hour == 23 && u.minute == 59 && u.second == 59)) {
        return RecurrenceSpec(custom: rrule);
      }
      end = RepeatEnd.onDate;
      until = DateTime(u.year, u.month, u.day);
    }
    return RecurrenceSpec(
      freq: freq,
      interval: interval,
      weekdays: days,
      end: end,
      until: until,
      count: count,
    );
  }

  static String _stamp(DateTime utc) {
    String two(int n) => n.toString().padLeft(2, '0');
    return '${utc.year.toString().padLeft(4, '0')}${two(utc.month)}${two(utc.day)}'
        'T${two(utc.hour)}${two(utc.minute)}${two(utc.second)}Z';
  }

  static DateTime? _parseStamp(String s, CalendarZone zone) {
    final m = RegExp(r'^(\d{4})(\d{2})(\d{2})(?:T(\d{2})(\d{2})(\d{2})Z?)?$')
        .firstMatch(s);
    if (m == null) return null;
    final utc = DateTime.utc(
      int.parse(m[1]!),
      int.parse(m[2]!),
      int.parse(m[3]!),
      int.tryParse(m[4] ?? '') ?? 0,
      int.tryParse(m[5] ?? '') ?? 0,
      int.tryParse(m[6] ?? '') ?? 0,
    );
    // A stamp that ends a day (written by this form, in the zone shown) shows that day.
    return s.endsWith('Z') ? zone.wall(utc) : utc;
  }
}
