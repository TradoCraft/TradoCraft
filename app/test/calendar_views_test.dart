import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/framework/views/calendar/calendar_views.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

CalendarEntry _e(
  String id,
  DateTime start,
  DateTime end, {
  bool allDay = false,
}) => CalendarEntry(
  id: id,
  title: 'T $id',
  start: start,
  end: end,
  allDay: allDay,
  color: Colors.blue,
);

final _mon = DateTime(2027, 3, 1); // a Monday

Widget _app(Widget child) => MaterialApp(
  locale: const Locale('en'),
  localizationsDelegates: [
    AppLocalizations.delegate,
    ...GlobalMaterialLocalizations.delegates,
  ],
  supportedLocales: AppLocalizations.supportedLocales,
  home: Scaffold(body: child),
);

void main() {
  group('layoutDay', () {
    test('overlapping entries share the width, others keep the full width', () {
      final placed = layoutDay(_mon, [
        _e('a', DateTime(2027, 3, 1, 9), DateTime(2027, 3, 1, 11)),
        _e('b', DateTime(2027, 3, 1, 10), DateTime(2027, 3, 1, 12)),
        _e('c', DateTime(2027, 3, 1, 10, 30), DateTime(2027, 3, 1, 11)),
        _e('d', DateTime(2027, 3, 1, 13), DateTime(2027, 3, 1, 14)),
      ]);
      PlacedEntry p(String id) => placed.firstWhere((x) => x.entry.id == id);
      expect(p('a').columns, 3);
      expect({p('a').column, p('b').column, p('c').column}, {0, 1, 2});
      expect(p('d').columns, 1);
      expect(p('d').column, 0);
    });

    test('entries that only touch do not overlap', () {
      final placed = layoutDay(_mon, [
        _e('a', DateTime(2027, 3, 1, 9), DateTime(2027, 3, 1, 10)),
        _e('b', DateTime(2027, 3, 1, 10), DateTime(2027, 3, 1, 11)),
      ]);
      expect(placed.every((p) => p.columns == 1), isTrue);
    });

    test('a meeting past midnight is cut to each day; all-day entries are left out', () {
      final entries = [
        _e('n', DateTime(2027, 3, 1, 22), DateTime(2027, 3, 2, 2)),
        _e('x', _mon, DateTime(2027, 3, 2), allDay: true),
      ];
      final first = layoutDay(_mon, entries);
      expect(first.single.startMinute, 22 * 60);
      expect(first.single.endMinute, 1440);
      final second = layoutDay(DateTime(2027, 3, 2), entries);
      expect(second.single.startMinute, 0);
      expect(second.single.endMinute, 120);
      expect(allDayOn(_mon, entries).single.id, 'x');
    });
  });

  test('daysOf: a week starts on Monday, a month is six whole weeks', () {
    final week = daysOf(CalendarMode.week, DateTime(2027, 3, 4));
    expect(week.first, _mon);
    expect(week.last, DateTime(2027, 3, 7));
    final month = daysOf(CalendarMode.month, DateTime(2027, 3, 15));
    expect(month.length, 42);
    expect(month.first.weekday, DateTime.monday);
    expect(month.contains(DateTime(2027, 3, 31)), isTrue);
    expect(
      stepAnchor(CalendarMode.month, DateTime(2027, 1, 31), 1),
      DateTime(2027, 2, 1),
    );
  });

  testWidgets('the time grid puts overlapping entries side by side', (t) async {
    t.view.physicalSize = const Size(900, 900);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final tapped = <String>[];
    await t.pumpWidget(
      _app(
        CalendarTimeGrid(
          days: [_mon, DateTime(2027, 3, 2)],
          now: () => DateTime(2027, 3, 1, 10, 30),
          firstHour: 8,
          entries: [
            _e('a', DateTime(2027, 3, 1, 9), DateTime(2027, 3, 1, 11)),
            _e('b', DateTime(2027, 3, 1, 10), DateTime(2027, 3, 1, 12)),
            _e('c', DateTime(2027, 3, 2, 9), DateTime(2027, 3, 2, 10)),
            _e('hol', _mon, DateTime(2027, 3, 2), allDay: true),
          ],
          onEntryTap: (e) => tapped.add(e.id),
        ),
      ),
    );
    final a = t.getRect(find.byKey(const ValueKey('cal-entry-a')));
    final b = t.getRect(find.byKey(const ValueKey('cal-entry-b')));
    final c = t.getRect(find.byKey(const ValueKey('cal-entry-c')));
    // Side by side: same width, a left of b, no overlap in x.
    expect(a.width, closeTo(b.width, 0.5));
    expect(a.right, lessThanOrEqualTo(b.left + 2));
    // The lone entry on the second day takes the whole column, so it is wider.
    expect(c.width, greaterThan(a.width * 1.8));
    // b starts an hour after a.
    expect(b.top - a.top, closeTo(kHourHeight, 1));
    // The all-day row, and the line for the current time.
    expect(find.byKey(const ValueKey('cal-allday')), findsOneWidget);
    expect(
      find.byKey(const ValueKey('cal-allday-hol-2027-03-01')),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('cal-now')), findsOneWidget);
    await t.tap(find.byKey(const ValueKey('cal-entry-b')));
    expect(tapped, ['b']);
  });

  testWidgets('without all-day entries there is no all-day row', (t) async {
    t.view.physicalSize = const Size(900, 900);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    await t.pumpWidget(
      _app(
        CalendarTimeGrid(days: [_mon], entries: const [], onEntryTap: (_) {}),
      ),
    );
    expect(find.byKey(const ValueKey('cal-allday')), findsNothing);
  });

  testWidgets('the month view shows entries per day and a count for the rest', (
    t,
  ) async {
    t.view.physicalSize = const Size(1000, 800);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    DateTime? day;
    final tapped = <String>[];
    await t.pumpWidget(
      _app(
        CalendarMonthGrid(
          month: DateTime(2027, 3, 10),
          today: DateTime(2027, 3, 10),
          entries: [
            for (var i = 0; i < 5; i++)
              _e(
                'm$i',
                DateTime(2027, 3, 3, 8 + i),
                DateTime(2027, 3, 3, 9 + i),
              ),
            _e(
              'trip',
              DateTime(2027, 3, 8),
              DateTime(2027, 3, 11),
              allDay: true,
            ),
          ],
          onEntryTap: (e) => tapped.add(e.id),
          onDayTap: (d) => day = d,
        ),
      ),
    );
    // Three chips and "+2" on the busy day.
    expect(
      find.byKey(const ValueKey('cal-month-m0-2027-03-03')),
      findsOneWidget,
    );
    expect(
      find.byKey(const ValueKey('cal-month-m2-2027-03-03')),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('cal-month-m3-2027-03-03')), findsNothing);
    expect(
      find.descendant(
        of: find.byKey(const ValueKey('cal-more-2027-03-03')),
        matching: find.text('+2'),
      ),
      findsOneWidget,
    );
    // A multi-day all-day entry is on each of its days.
    for (final d in ['08', '09', '10']) {
      expect(find.byKey(ValueKey('cal-month-trip-2027-03-$d')), findsOneWidget);
    }
    expect(
      find.byKey(const ValueKey('cal-month-trip-2027-03-11')),
      findsNothing,
    );
    await t.tap(find.byKey(const ValueKey('cal-more-2027-03-03')));
    expect(day, DateTime(2027, 3, 3));
    await t.tap(find.byKey(const ValueKey('cal-month-trip-2027-03-09')));
    expect(tapped, ['trip']);
  });
}
