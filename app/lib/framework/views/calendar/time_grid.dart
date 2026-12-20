import 'dart:async';

import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import 'calendar_model.dart';

/// Pixels per hour of the time grid.
const double kHourHeight = 52;
const double _gutter = 48;

/// The all-day row grows to about four chips; more entries scroll inside it, so the hours below
/// keep their room on a short screen.
const double kAllDayMaxHeight = 96;
const double _allDayChip = 22;

/// Day and week view: one column per day on a time axis, an all-day row on top, the current
/// time as a line, and overlapping entries side by side.
class CalendarTimeGrid extends StatefulWidget {
  const CalendarTimeGrid({
    super.key,
    required this.days,
    required this.entries,
    required this.onEntryTap,
    this.onSlotTap,
    this.onDayTap,
    this.now,
    this.firstHour = 7,
  });

  final List<DateTime> days;
  final List<CalendarEntry> entries;
  final void Function(CalendarEntry entry) onEntryTap;

  /// Tapping an empty spot: the start (rounded to the half hour) of the slot.
  final void Function(DateTime start)? onSlotTap;

  /// Tapping the header of a day.
  final void Function(DateTime day)? onDayTap;

  /// The clock; tests pass a fixed time.
  final DateTime Function()? now;

  /// The hour the grid is scrolled to at first.
  final int firstHour;

  @override
  State<CalendarTimeGrid> createState() => _CalendarTimeGridState();
}

class _CalendarTimeGridState extends State<CalendarTimeGrid> {
  late final ScrollController _scroll = ScrollController(
    initialScrollOffset: widget.firstHour * kHourHeight,
  );
  Timer? _tick;

  DateTime get _now => (widget.now ?? DateTime.now)();

  @override
  void initState() {
    super.initState();
    _tick = Timer.periodic(const Duration(minutes: 1), (_) {
      if (mounted) setState(() {});
    });
  }

  @override
  void dispose() {
    _tick?.cancel();
    _scroll.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final head = DateFormat('EEE d', locale);
    final today = dayOnly(_now);
    final days = widget.days;
    final allDay = [for (final d in days) allDayOn(d, widget.entries)];
    final lanes = allDay.fold<int>(0, (m, l) => l.length > m ? l.length : m);

    return Column(
      children: [
        // Day headers.
        Row(
          children: [
            const SizedBox(width: _gutter),
            for (final d in days)
              Expanded(
                child: InkWell(
                  key: ValueKey('cal-head-${_key(d)}'),
                  onTap: widget.onDayTap == null
                      ? null
                      : () => widget.onDayTap!(d),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(vertical: 6),
                    child: Center(
                      child: Text(
                        head.format(d),
                        style: theme.textTheme.labelLarge?.copyWith(
                          color: d == today ? theme.colorScheme.primary : null,
                          fontWeight: d == today ? FontWeight.bold : null,
                        ),
                      ),
                    ),
                  ),
                ),
              ),
          ],
        ),
        // All-day row.
        if (lanes > 0)
          Container(
            key: const ValueKey('cal-allday'),
            decoration: BoxDecoration(
              border: Border(
                bottom: BorderSide(color: theme.dividerColor),
                top: BorderSide(color: theme.dividerColor),
              ),
            ),
            constraints: const BoxConstraints(maxHeight: kAllDayMaxHeight),
            child: SingleChildScrollView(
              key: const ValueKey('cal-allday-scroll'),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const SizedBox(width: _gutter),
                  for (var i = 0; i < days.length; i++)
                    Expanded(
                      child: Column(
                        children: [
                          for (final e in allDay[i])
                            _AllDayChip(
                              entry: e,
                              day: days[i],
                              onTap: () => widget.onEntryTap(e),
                            ),
                        ],
                      ),
                    ),
                ],
              ),
            ),
          ),
        Expanded(
          child: SingleChildScrollView(
            controller: _scroll,
            child: SizedBox(
              height: 24 * kHourHeight,
              child: Row(
                children: [
                  SizedBox(
                    width: _gutter,
                    child: _HourLabels(theme: theme),
                  ),
                  for (final d in days)
                    Expanded(
                      child: _DayColumn(
                        day: d,
                        placed: layoutDay(d, widget.entries),
                        now: d == today ? _now : null,
                        onEntryTap: widget.onEntryTap,
                        onSlotTap: widget.onSlotTap,
                      ),
                    ),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }
}

String _key(DateTime d) =>
    '${d.year}-${d.month.toString().padLeft(2, '0')}-${d.day.toString().padLeft(2, '0')}';

class _HourLabels extends StatelessWidget {
  const _HourLabels({required this.theme});
  final ThemeData theme;

  @override
  Widget build(BuildContext context) {
    return Stack(
      children: [
        for (var h = 1; h < 24; h++)
          Positioned(
            top: h * kHourHeight - 8,
            left: 0,
            right: 4,
            child: Text(
              '${h.toString().padLeft(2, '0')}:00',
              textAlign: TextAlign.right,
              style: theme.textTheme.labelSmall?.copyWith(
                color: theme.colorScheme.onSurfaceVariant,
              ),
            ),
          ),
      ],
    );
  }
}

class _AllDayChip extends StatelessWidget {
  const _AllDayChip({
    required this.entry,
    required this.day,
    required this.onTap,
  });
  final CalendarEntry entry;
  final DateTime day;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.fromLTRB(1, 1, 1, 0),
      child: Semantics(
        button: true,
        label: entry.title,
        child: InkWell(
          key: ValueKey('cal-allday-${entry.id}-${_key(day)}'),
          onTap: onTap,
          child: Container(
            height: _allDayChip,
            padding: const EdgeInsets.symmetric(horizontal: 4),
            alignment: Alignment.centerLeft,
            decoration: BoxDecoration(
              color: entry.color.withValues(alpha: entry.faded ? 0.35 : 0.9),
              borderRadius: BorderRadius.circular(4),
            ),
            child: Text(
              entry.title,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.labelSmall?.copyWith(
                color: onColor(entry.color),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Text colour that reads on [background].
Color onColor(Color background) =>
    ThemeData.estimateBrightnessForColor(background) == Brightness.dark
    ? Colors.white
    : Colors.black87;

class _DayColumn extends StatelessWidget {
  const _DayColumn({
    required this.day,
    required this.placed,
    required this.now,
    required this.onEntryTap,
    required this.onSlotTap,
  });
  final DateTime day;
  final List<PlacedEntry> placed;
  final DateTime? now;
  final void Function(CalendarEntry) onEntryTap;
  final void Function(DateTime)? onSlotTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return LayoutBuilder(
      builder: (context, box) {
        final width = box.maxWidth;
        return DecoratedBox(
          decoration: BoxDecoration(
            border: Border(left: BorderSide(color: theme.dividerColor)),
          ),
          child: Stack(
            clipBehavior: Clip.hardEdge,
            children: [
              // Hour lines, and the empty spots to tap.
              Positioned.fill(
                child: GestureDetector(
                  key: ValueKey('cal-col-${_key(day)}'),
                  behavior: HitTestBehavior.opaque,
                  onTapUp: onSlotTap == null
                      ? null
                      : (d) {
                          final minutes =
                              (d.localPosition.dy / kHourHeight * 60 / 30)
                                  .floor() *
                              30;
                          onSlotTap!(
                            DateTime(
                              day.year,
                              day.month,
                              day.day,
                              0,
                              minutes.clamp(0, 1410),
                            ),
                          );
                        },
                  child: CustomPaint(
                    painter: _Lines(theme.dividerColor.withValues(alpha: 0.6)),
                  ),
                ),
              ),
              for (final p in placed)
                Positioned(
                  top: p.startMinute * kHourHeight / 60,
                  height: ((p.endMinute - p.startMinute) * kHourHeight / 60)
                      .clamp(18, 24 * kHourHeight),
                  left: width * p.column / p.columns,
                  width: width / p.columns,
                  child: _Block(placed: p, onTap: () => onEntryTap(p.entry)),
                ),
              if (now != null)
                Positioned(
                  key: const ValueKey('cal-now'),
                  top: (now!.hour * 60 + now!.minute) * kHourHeight / 60,
                  left: 0,
                  right: 0,
                  child: IgnorePointer(
                    child: Container(height: 2, color: theme.colorScheme.error),
                  ),
                ),
            ],
          ),
        );
      },
    );
  }
}

class _Lines extends CustomPainter {
  _Lines(this.color);
  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..strokeWidth = 1;
    for (var h = 1; h < 24; h++) {
      final y = h * kHourHeight;
      canvas.drawLine(Offset(0, y), Offset(size.width, y), paint);
    }
  }

  @override
  bool shouldRepaint(_Lines old) => old.color != color;
}

class _Block extends StatelessWidget {
  const _Block({required this.placed, required this.onTap});
  final PlacedEntry placed;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final e = placed.entry;
    final theme = Theme.of(context);
    final fg = onColor(e.color);
    return Padding(
      padding: const EdgeInsets.fromLTRB(1, 0, 1, 1),
      child: Semantics(
        button: true,
        label: e.title,
        child: Material(
          color: e.color.withValues(alpha: e.faded ? 0.35 : 0.92),
          borderRadius: BorderRadius.circular(4),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            key: ValueKey('cal-entry-${e.id}'),
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 2),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    e.title,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: theme.textTheme.labelSmall?.copyWith(
                      color: fg,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                  if (e.subtitle != null)
                    Flexible(
                      child: Text(
                        e.subtitle!,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: theme.textTheme.labelSmall?.copyWith(
                          color: fg.withValues(alpha: 0.85),
                          fontSize: 10,
                        ),
                      ),
                    ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
