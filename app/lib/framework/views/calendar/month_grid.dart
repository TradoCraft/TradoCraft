import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import 'calendar_model.dart';
import 'time_grid.dart' show onColor;

const int _maxChips = 3;

/// Heights in a day cell: the day number, one entry chip, the "+n" line.
const double _headerHeight = 20;
const double _chipHeight = 16;
const double _moreHeight = 14;

/// How many chips fit in a cell [height] high with [count] entries, keeping room for the "+n"
/// line when not all of them fit (at most [_maxChips]).
int monthChipsThatFit(double height, int count) {
  final room = height - _headerHeight;
  final all = (room / _chipHeight).floor();
  if (count <= all && count <= _maxChips) return count;
  final some = ((room - _moreHeight) / _chipHeight).floor();
  return some.clamp(0, _maxChips).clamp(0, count);
}

/// Month view: six rows of seven days with the entries of each day as small chips.
class CalendarMonthGrid extends StatelessWidget {
  const CalendarMonthGrid({
    super.key,
    required this.month,
    required this.entries,
    required this.onEntryTap,
    required this.onDayTap,
    this.today,
  });

  /// Any day of the month to show.
  final DateTime month;
  final List<CalendarEntry> entries;
  final void Function(CalendarEntry entry) onEntryTap;

  /// Tapping a day (or its "+n more"): the caller usually switches to the day.
  final void Function(DateTime day) onDayTap;

  /// Today; tests pass a fixed day.
  final DateTime? today;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final locale = Localizations.localeOf(context).toString();
    final days = daysOf(CalendarMode.month, month);
    final now = dayOnly(today ?? DateTime.now());
    final weekdays = DateFormat('EEE', locale);
    return Column(
      children: [
        Row(
          children: [
            for (var i = 0; i < 7; i++)
              Expanded(
                child: Padding(
                  padding: const EdgeInsets.symmetric(vertical: 6),
                  child: Center(
                    child: Text(
                      weekdays.format(days[i]),
                      style: theme.textTheme.labelMedium,
                    ),
                  ),
                ),
              ),
          ],
        ),
        for (var w = 0; w < 6; w++)
          Expanded(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                for (var i = 0; i < 7; i++)
                  Expanded(
                    child: _Cell(
                      day: days[w * 7 + i],
                      inMonth: days[w * 7 + i].month == month.month,
                      isToday: days[w * 7 + i] == now,
                      entries: entriesOn(days[w * 7 + i], entries),
                      onEntryTap: onEntryTap,
                      onDayTap: onDayTap,
                    ),
                  ),
              ],
            ),
          ),
      ],
    );
  }
}

class _Cell extends StatelessWidget {
  const _Cell({
    required this.day,
    required this.inMonth,
    required this.isToday,
    required this.entries,
    required this.onEntryTap,
    required this.onDayTap,
  });
  final DateTime day;
  final bool inMonth;
  final bool isToday;
  final List<CalendarEntry> entries;
  final void Function(CalendarEntry) onEntryTap;
  final void Function(DateTime) onDayTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final key =
        '${day.year}-${day.month.toString().padLeft(2, '0')}-${day.day.toString().padLeft(2, '0')}';
    return LayoutBuilder(
      builder: (context, box) => _build(
        context,
        theme,
        key,
        box.hasBoundedHeight
            ? monthChipsThatFit(box.maxHeight, entries.length)
            : _maxChips.clamp(0, entries.length),
      ),
    );
  }

  Widget _build(BuildContext context, ThemeData theme, String key, int fit) {
    final shown = entries.take(fit).toList();
    final more = entries.length - shown.length;
    return Container(
      clipBehavior: Clip.hardEdge,
      decoration: BoxDecoration(
        border: Border.all(color: theme.dividerColor, width: 0.5),
        color: inMonth
            ? null
            : theme.colorScheme.surfaceContainerHighest.withValues(alpha: 0.4),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          InkWell(
            key: ValueKey('cal-day-$key'),
            onTap: () => onDayTap(day),
            child: Container(
              height: _headerHeight,
              padding: const EdgeInsets.symmetric(horizontal: 2),
              child: Align(
                alignment: Alignment.centerRight,
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 5,
                    vertical: 1,
                  ),
                  decoration: isToday
                      ? BoxDecoration(
                          color: theme.colorScheme.primary,
                          borderRadius: BorderRadius.circular(10),
                        )
                      : null,
                  child: Text(
                    '${day.day}',
                    style: theme.textTheme.labelSmall?.copyWith(
                      color: isToday ? theme.colorScheme.onPrimary : null,
                    ),
                  ),
                ),
              ),
            ),
          ),
          for (final e in shown)
            Container(
              height: _chipHeight,
              padding: const EdgeInsets.fromLTRB(1, 0, 1, 1),
              child: InkWell(
                key: ValueKey('cal-month-${e.id}-$key'),
                onTap: () => onEntryTap(e),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 3),
                  decoration: BoxDecoration(
                    color: e.color.withValues(alpha: e.faded ? 0.35 : 0.9),
                    borderRadius: BorderRadius.circular(3),
                  ),
                  child: Text(
                    e.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: theme.textTheme.labelSmall?.copyWith(
                      color: onColor(e.color),
                      fontSize: 10,
                    ),
                  ),
                ),
              ),
            ),
          if (more > 0)
            InkWell(
              key: ValueKey('cal-more-$key'),
              onTap: () => onDayTap(day),
              child: Container(
                height: _moreHeight,
                padding: const EdgeInsets.symmetric(horizontal: 3),
                child: Text(
                  '+$more',
                  style: theme.textTheme.labelSmall?.copyWith(fontSize: 10),
                ),
              ),
            ),
        ],
      ),
    );
  }
}
