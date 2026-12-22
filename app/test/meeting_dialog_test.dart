import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/calendar/calendar_page.dart';
import 'package:tradocraft_app/features/calendar/calendar_zone.dart';
import 'package:tradocraft_app/features/calendar/meeting_dialog.dart';
import 'package:tradocraft_app/features/calendar/recurrence_spec.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _event({bool repeating = false}) => {
  'id': 'e1',
  'uid': 'u@x',
  'sequence': 0,
  'title': 'Kick-off',
  'description': '',
  'location': '',
  'online_url': '',
  'starts_at': '2027-03-01T08:00:00Z',
  'ends_at': '2027-03-01T09:00:00Z',
  'all_day': false,
  'time_zone': 'Europe/Brussels',
  'rrule': repeating ? 'FREQ=WEEKLY;BYDAY=MO' : null,
  'organizer_id': 'u1',
  'organizer_name': 'Support Agent',
  'visibility': 'public',
  'status': 'confirmed',
  'attendees': <Object?>[],
  'can_edit': true,
  'created_at': '2027-02-01T08:00:00Z',
  'updated_at': '2027-02-01T08:00:00Z',
};

Future<FakeHttp> _open(
  WidgetTester t, {
  CalendarEvent? existing,
  Map<String, Object? Function(Object?)> extra = const {},
}) async {
  t.view.physicalSize = const Size(900, 1600);
  t.view.devicePixelRatio = 1;
  addTearDown(t.view.reset);
  final http = FakeHttp({
    'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
    'GET /api/v1/calendar/directory': (_) => {
      'users': [
        {
          'id': 'u1',
          'display_name': 'Support Agent',
          'time_zone': 'Europe/Brussels',
        },
        {'id': 'u2', 'display_name': 'Anna', 'time_zone': 'Europe/Brussels'},
      ],
      'teams': <Object?>[],
    },
    'GET /api/v1/calendar/settings': (_) => {
      'activity_reminders': true,
      'invite_mails': false,
      'microsoft_sync': false,
      'microsoft_available': false,
      'google_sync': false,
      'google_available': false,
      'company_time_zone': 'Europe/Brussels',
      'effective_time_zone': 'Europe/Brussels',
      'email_notifications': true,
      'reminder_minutes': 15,
      'time_zone': null,
    },
    'GET /api/v1/calendar/free-busy': (_) => {
      'from': '2027-03-01T00:00:00Z',
      'to': '2027-03-02T00:00:00Z',
      'users': [
        {
          'user_id': 'u2',
          'display_name': 'Anna',
          'busy': [
            {
              'starts_at': '2000-01-01T00:00:00Z',
              'ends_at': '2100-01-01T00:00:00Z',
            },
          ],
        },
      ],
    },
    'POST /api/v1/calendar/events': (_) => _event(),
    ...extra,
  });
  await t.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Builder(
          builder: (context) => Scaffold(
            body: Center(
              child: TextButton(
                key: const ValueKey('open'),
                onPressed: () => showMeetingDialog(
                  context,
                  existing: existing,
                  start: DateTime(2027, 3, 1, 9),
                ),
                child: const Text('open'),
              ),
            ),
          ),
        ),
      ),
    ),
  );
  await t.tap(find.byKey(const ValueKey('open')));
  await t.pumpAndSettle();
  return http;
}

void main() {
  group('RecurrenceSpec', () {
    test('builds the rule for each preset', () {
      expect(const RecurrenceSpec().toRrule(), isNull);
      expect(
        const RecurrenceSpec(freq: RepeatFreq.daily).toRrule(),
        'FREQ=DAILY',
      );
      expect(
        const RecurrenceSpec(
          freq: RepeatFreq.weekly,
          weekdays: {5, 1, 3},
          end: RepeatEnd.afterCount,
          count: 8,
        ).toRrule(),
        'FREQ=WEEKLY;BYDAY=MO,WE,FR;COUNT=8',
      );
      expect(
        const RecurrenceSpec(freq: RepeatFreq.monthly, interval: 2).toRrule(),
        'FREQ=MONTHLY;INTERVAL=2',
      );
    });

    test('until runs through the chosen day, as a UTC stamp', () {
      final rule = RecurrenceSpec(
        freq: RepeatFreq.daily,
        end: RepeatEnd.onDate,
        until: DateTime(2027, 6, 30),
      ).toRrule()!;
      final m = RegExp(r'UNTIL=(\d{8}T\d{6}Z)$').firstMatch(rule);
      expect(m, isNotNull);
      final back = RecurrenceSpec.parse(rule);
      expect(back.end, RepeatEnd.onDate);
      expect(back.until, DateTime(2027, 6, 30));
    });

    test('reads its own rules back and keeps foreign ones', () {
      final s = RecurrenceSpec.parse(
        'FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,TH;COUNT=4',
      );
      expect(s.freq, RepeatFreq.weekly);
      expect(s.interval, 2);
      expect(s.weekdays, {2, 4});
      expect(s.count, 4);
      expect(s.toRrule(), 'FREQ=WEEKLY;INTERVAL=2;BYDAY=TU,TH;COUNT=4');
      const foreign = 'FREQ=MONTHLY;BYDAY=2TU';
      final c = RecurrenceSpec.parse(foreign);
      expect(c.custom, foreign);
      expect(c.toRrule(), foreign);
      expect(RecurrenceSpec.parse('FREQ=YEARLY').custom, 'FREQ=YEARLY');
    });

    test('keeps rules the form cannot write back as they are', () {
      // A weekly rule without days takes its day from the start in the meeting's zone.
      expect(
        RecurrenceSpec.parse('FREQ=WEEKLY;COUNT=3').custom,
        'FREQ=WEEKLY;COUNT=3',
      );
      // The end of a split series: one second before an occurrence, not the end of a day.
      // Built from a local 10:00 so that it is no end of a day in the machine's zone either.
      final cut = DateTime(
        2027,
        4,
        5,
        10,
      ).subtract(const Duration(seconds: 1)).toUtc();
      String two(int n) => n.toString().padLeft(2, '0');
      final split =
          'FREQ=DAILY;UNTIL=${cut.year}${two(cut.month)}${two(cut.day)}'
          'T${two(cut.hour)}${two(cut.minute)}${two(cut.second)}Z';
      expect(RecurrenceSpec.parse(split).custom, split);
      expect(RecurrenceSpec.parse(split).toRrule(), split);
      // The form's own last day reads back as that day.
      final own = RecurrenceSpec(
        freq: RepeatFreq.daily,
        end: RepeatEnd.onDate,
        until: DateTime(2027, 4, 5),
      );
      final back = RecurrenceSpec.parse(own.toRrule());
      expect(back.custom, isNull);
      expect(back.until, DateTime(2027, 4, 5));
      expect(back.sameAs(own), isTrue);
    });

    test('sameAs compares what the form shows', () {
      const a = RecurrenceSpec(freq: RepeatFreq.weekly, weekdays: {1, 3});
      expect(
        a.sameAs(
          const RecurrenceSpec(freq: RepeatFreq.weekly, weekdays: {3, 1}),
        ),
        isTrue,
      );
      expect(a.sameAs(a.copyWith(interval: 2)), isFalse);
      expect(a.sameAs(a.copyWith(weekdays: {1})), isFalse);
      expect(
        const RecurrenceSpec(custom: 'FREQ=YEARLY')
            .sameAs(const RecurrenceSpec(custom: 'FREQ=YEARLY')),
        isTrue,
      );
      expect(a.sameAs(const RecurrenceSpec(custom: 'FREQ=YEARLY')), isFalse);
    });
  });

  testWidgets('validation: title, end after start, link scheme, weekdays', (
    t,
  ) async {
    await _open(t);
    final l = AppLocalizations.of(
      t.element(find.byKey(const ValueKey('meeting-save'))),
    );
    // No title.
    await t.tap(find.byKey(const ValueKey('meeting-save')));
    await t.pumpAndSettle();
    expect(find.text(l.calErrTitle), findsOneWidget);
    // A bad link.
    await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Sync');
    await t.enterText(find.byKey(const ValueKey('meeting-url')), 'ftp://x');
    await t.tap(find.byKey(const ValueKey('meeting-save')));
    await t.pumpAndSettle();
    expect(find.text(l.calErrUrl), findsOneWidget);
  });

  test('meetingFormError checks the end and the rule', () {
    // Uses English strings through a tiny lookup: only null / non-null matters here.
    final l = lookupAppLocalizations(const Locale('en'));
    String? err({
      String title = 'x',
      DateTime? start,
      DateTime? end,
      bool allDay = false,
      String url = '',
      RecurrenceSpec rec = const RecurrenceSpec(),
    }) => meetingFormError(
      l,
      title: title,
      start: start ?? DateTime(2027, 3, 1, 9),
      end: end ?? DateTime(2027, 3, 1, 10),
      allDay: allDay,
      url: url,
      recurrence: rec,
    );
    expect(err(), isNull);
    expect(err(end: DateTime(2027, 3, 1, 9)), l.calErrEnd);
    // The night the clocks go back the clock can read 02:45 to 02:15 for an ordered half
    // hour: the instants decide.
    expect(
      meetingFormError(
        l,
        title: 'x',
        start: DateTime.utc(2027, 10, 31, 2, 45),
        end: DateTime.utc(2027, 10, 31, 2, 15),
        allDay: false,
        url: '',
        recurrence: const RecurrenceSpec(),
        startsAt: DateTime.utc(2027, 10, 31, 0, 45),
        endsAt: DateTime.utc(2027, 10, 31, 1, 15),
      ),
      isNull,
    );
    // A repeat interval below one is refused, not saved as one.
    expect(
      err(rec: const RecurrenceSpec(freq: RepeatFreq.daily, interval: 0)),
      l.calErrInterval,
    );
    // All-day: the same day is fine, an earlier last day is not.
    expect(
      err(allDay: true, start: DateTime(2027, 3, 1), end: DateTime(2027, 3, 1)),
      isNull,
    );
    expect(
      err(allDay: true, start: DateTime(2027, 3, 2), end: DateTime(2027, 3, 1)),
      l.calErrEnd,
    );
    expect(err(url: 'https://meet.example/x'), isNull);
    expect(
      err(rec: const RecurrenceSpec(freq: RepeatFreq.weekly)),
      l.calErrWeekdays,
    );
    expect(
      err(
        rec: const RecurrenceSpec(
          freq: RepeatFreq.daily,
          end: RepeatEnd.afterCount,
          count: 0,
        ),
      ),
      l.calErrCount,
    );
    expect(
      err(
        rec: RecurrenceSpec(
          freq: RepeatFreq.daily,
          end: RepeatEnd.onDate,
          until: DateTime(2027, 2, 1),
        ),
      ),
      l.calErrUntil,
    );
  });

  testWidgets(
    'saving a weekly meeting posts the rule, the zone and the guests',
    (t) async {
      final http = await _open(t);
      await t.enterText(
        find.byKey(const ValueKey('meeting-title')),
        '  Weekly sync ',
      );
      // Weekly on Monday (the start day is selected by default) and five times.
      await t.tap(find.byKey(const ValueKey('meeting-repeat')));
      await t.pumpAndSettle();
      await t.tap(find.text('Weekly').last);
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('meeting-ends')));
      await t.pumpAndSettle();
      await t.tap(find.text('After a number of times').last);
      await t.pumpAndSettle();
      await t.enterText(find.byKey(const ValueKey('meeting-count')), '5');
      // A colleague, who is busy: the hint says so.
      await t.ensureVisible(
        find.byKey(const ValueKey('meeting-add-colleague')),
      );
      await t.tap(find.byKey(const ValueKey('meeting-add-colleague')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('pick-u2')));
      await t.tap(find.byKey(const ValueKey('pick-done')));
      await t.pumpAndSettle(const Duration(seconds: 1));
      expect(find.byKey(const ValueKey('meeting-conflict')), findsOneWidget);
      expect(find.textContaining('Anna'), findsWidgets);
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      final body = http.bodies['POST /api/v1/calendar/events']! as Map;
      expect(body['title'], 'Weekly sync');
      // 2027-03-01 is a Monday.
      expect(body['rrule'], 'FREQ=WEEKLY;BYDAY=MO;COUNT=5');
      expect(body['time_zone'], 'Europe/Brussels');
      expect(body['all_day'], false);
      expect(body['starts_at'], isNotNull);
      expect((body['attendees'] as List).single, {
        'user_id': 'u2',
        'role': 'required',
      });
    },
  );

  testWidgets('an all-day meeting sends days, not times', (t) async {
    final http = await _open(t);
    await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Fair');
    await t.tap(find.byKey(const ValueKey('meeting-allday')));
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('meeting-start-time')), findsNothing);
    await t.tap(find.byKey(const ValueKey('meeting-save')));
    await t.pumpAndSettle();
    final body = http.bodies['POST /api/v1/calendar/events']! as Map;
    expect(body['all_day'], true);
    expect(body['start_date'], startsWith('2027-03-01'));
    expect(body['end_date'], startsWith('2027-03-01'));
    expect(body['starts_at'], isNull);
  });

  testWidgets(
    'changing one occurrence asks which meetings and sends the occurrence',
    (t) async {
      final event = CalendarEvent.fromJson(
        _event(repeating: true)
          ..['recurrence_id'] = '2027-03-08T08:00:00Z'
          ..['starts_at'] = '2027-03-08T08:00:00Z'
          ..['ends_at'] = '2027-03-08T09:00:00Z',
      );
      final http = await _open(
        t,
        existing: event,
        extra: {
          'PATCH /api/v1/calendar/events/e1': (_) => _event(repeating: true),
        },
      );
      await t.enterText(
        find.byKey(const ValueKey('meeting-title')),
        'Kick-off (moved)',
      );
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      expect(find.byKey(const ValueKey('scope-this')), findsOneWidget);
      await t.tap(find.byKey(const ValueKey('scope-this')));
      await t.pumpAndSettle();
      final i = http.requests.indexOf('PATCH /api/v1/calendar/events/e1');
      expect(i, greaterThanOrEqualTo(0));
      expect(http.queries[i]['scope'], 'this');
      expect(http.queries[i]['occurrence'], contains('2027-03-08T08:00:00'));
      final body = http.bodies['PATCH /api/v1/calendar/events/e1']! as Map;
      expect(body['title'], 'Kick-off (moved)');
      // One occurrence cannot change series-wide fields.
      for (final k in [
        'rrule',
        'clear_rrule',
        'visibility',
        'attendees',
        'time_zone',
        'all_day',
      ]) {
        expect(body.containsKey(k), isFalse, reason: k);
      }
    },
  );

  testWidgets(
    'a text change of a moved occurrence for all meetings keeps the times and the rule',
    (t) async {
      final event = CalendarEvent.fromJson(
        _event(repeating: true)
          ..['rrule'] = 'FREQ=WEEKLY;COUNT=5'
          ..['recurrence_id'] = '2027-03-08T08:00:00Z'
          ..['starts_at'] = '2027-03-09T10:00:00Z'
          ..['ends_at'] = '2027-03-09T11:00:00Z',
      );
      final http = await _open(
        t,
        existing: event,
        extra: {
          'PATCH /api/v1/calendar/events/e1': (_) => _event(repeating: true),
        },
      );
      await t.enterText(
        find.byKey(const ValueKey('meeting-title')),
        'Weekly sync',
      );
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('scope-all')));
      await t.pumpAndSettle();
      final body = http.bodies['PATCH /api/v1/calendar/events/e1']! as Map;
      expect(body['title'], 'Weekly sync');
      for (final k in [
        'starts_at',
        'ends_at',
        'start_date',
        'end_date',
        'rrule',
        'clear_rrule',
      ]) {
        expect(body.containsKey(k), isFalse, reason: k);
      }
    },
  );

  testWidgets(
    'one occurrence refuses changes only a series can make, and says so',
    (t) async {
      final event = CalendarEvent.fromJson(
        _event(repeating: true)
          ..['recurrence_id'] = '2027-03-08T08:00:00Z'
          ..['starts_at'] = '2027-03-08T08:00:00Z'
          ..['ends_at'] = '2027-03-08T09:00:00Z',
      );
      final l = lookupAppLocalizations(const Locale('en'));
      final http = await _open(
        t,
        existing: event,
        extra: {
          'PATCH /api/v1/calendar/events/e1': (_) => _event(repeating: true),
        },
      );
      await t.tap(find.byKey(const ValueKey('meeting-allday')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('scope-this')));
      await t.pumpAndSettle();
      expect(find.text(l.calErrOccurrenceOnly), findsOneWidget);
      expect(
        http.requests.contains('PATCH /api/v1/calendar/events/e1'),
        isFalse,
      );
    },
  );

  testWidgets(
    'a new zone alone for an all-day meeting leaves its days to the server',
    (t) async {
      final event = CalendarEvent.fromJson(
        _event()
          ..['all_day'] = true
          ..['start_date'] = '2027-03-01'
          ..['end_date'] = '2027-03-01'
          ..['starts_at'] = '2027-02-28T23:00:00Z'
          ..['ends_at'] = '2027-03-01T23:00:00Z',
      );
      final http = await _open(
        t,
        existing: event,
        extra: {'PATCH /api/v1/calendar/events/e1': (_) => _event()},
      );
      await t.tap(find.byKey(const ValueKey('meeting-zone')));
      await t.pumpAndSettle();
      await t.enterText(find.byKey(const ValueKey('zone-search')), 'los ang');
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('zone-America/Los_Angeles')));
      await t.pumpAndSettle();
      expect(find.text('America/Los_Angeles'), findsOneWidget);
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      final body = http.bodies['PATCH /api/v1/calendar/events/e1']! as Map;
      expect(body['time_zone'], 'America/Los_Angeles');
      // The days shown can be those of a moved occurrence: the server keeps the series' own.
      expect(body.containsKey('start_date'), isFalse);
      expect(body.containsKey('end_date'), isFalse);
      expect(body['starts_at'], isNull);
    },
  );

  testWidgets('a text change of an all-day meeting leaves its days out', (
    t,
  ) async {
    final event = CalendarEvent.fromJson(
      _event()
        ..['all_day'] = true
        ..['start_date'] = '2027-03-01'
        ..['end_date'] = '2027-03-01'
        ..['starts_at'] = '2027-02-28T23:00:00Z'
        ..['ends_at'] = '2027-03-01T23:00:00Z',
    );
    final http = await _open(
      t,
      existing: event,
      extra: {'PATCH /api/v1/calendar/events/e1': (_) => _event()},
    );
    await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Fair');
    await t.tap(find.byKey(const ValueKey('meeting-save')));
    await t.pumpAndSettle();
    final body = http.bodies['PATCH /api/v1/calendar/events/e1']! as Map;
    expect(body.containsKey('start_date'), isFalse);
    expect(body.containsKey('time_zone'), isFalse);
  });

  testWidgets('the weekdays name the zone they count in', (t) async {
    final l = lookupAppLocalizations(const Locale('en'));
    await _open(t);
    await t.tap(find.byKey(const ValueKey('meeting-repeat')));
    await t.pumpAndSettle();
    await t.tap(find.text('Weekly').last);
    await t.pumpAndSettle();
    expect(find.text(l.calRepeatOnZone('Europe/Brussels')), findsOneWidget);
  });

  test(
    'moving the start keeps the number of days, across a clock change too',
    () {
      // 28 to 29 March spans the spring change in Europe: 23 hours of elapsed time.
      expect(
        keepDaySpan(
          DateTime(2027, 3, 28),
          DateTime(2027, 3, 29),
          DateTime(2027, 4, 1),
        ),
        DateTime(2027, 4, 2),
      );
      expect(
        keepDaySpan(
          DateTime(2027, 3, 1),
          DateTime(2027, 3, 1),
          DateTime(2027, 3, 31),
        ),
        DateTime(2027, 3, 31),
      );
      expect(
        keepDaySpan(
          DateTime(2027, 1, 30),
          DateTime(2027, 2, 2),
          DateTime(2027, 2, 27),
        ),
        DateTime(2027, 3, 2),
      );
    },
  );

  testWidgets(
    'a changed proposal drops the previous availability answer at once',
    (t) async {
      final l = lookupAppLocalizations(const Locale('en'));
      await _open(
        t,
        extra: {
          'GET /api/v1/calendar/free-busy': (_) => {
            'from': '2027-03-01T00:00:00Z',
            'to': '2027-03-02T00:00:00Z',
            'users': <Object?>[],
          },
        },
      );
      await t.ensureVisible(
        find.byKey(const ValueKey('meeting-add-colleague')),
      );
      await t.tap(find.byKey(const ValueKey('meeting-add-colleague')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('pick-u2')));
      await t.tap(find.byKey(const ValueKey('pick-done')));
      await t.pumpAndSettle(const Duration(seconds: 1));
      expect(find.text(l.calNoConflict), findsOneWidget);
      // Another time: that answer was for the old one, so it goes at once.
      await t.ensureVisible(find.byKey(const ValueKey('meeting-allday')));
      await t.tap(find.byKey(const ValueKey('meeting-allday')));
      await t.pump();
      expect(find.text(l.calNoConflict), findsNothing);
      await t.pumpAndSettle(const Duration(seconds: 1));
      expect(find.text(l.calNoConflict), findsOneWidget);
    },
  );

  group('entriesFromAgenda', () {
    test(
      'shows a meeting once, all-day by dates, and a private one as busy',
      () {
        final agenda = Agenda.fromJson({
          'from': '2027-03-01T00:00:00Z',
          'to': '2027-03-08T00:00:00Z',
          'truncated': false,
          'users': [
            {
              'user_id': 'u1',
              'display_name': 'Me',
              'time_zone': 'Europe/Brussels',
            },
            {
              'user_id': 'u2',
              'display_name': 'Anna',
              'time_zone': 'Europe/Brussels',
            },
          ],
          'items': [
            for (final u in ['u1', 'u2'])
              {
                'key': 'm1-$u',
                'kind': 'meeting',
                'user_id': u,
                'title': 'Kick-off',
                'starts_at': '2027-03-01T08:00:00Z',
                'ends_at': '2027-03-01T09:00:00Z',
                'all_day': false,
                'event_id': 'e1',
              },
            {
              'key': 'abs',
              'kind': 'absence',
              'user_id': 'u2',
              'title': 'Vacation',
              'starts_at': '2027-03-02T00:00:00Z',
              'ends_at': '2027-03-04T00:00:00Z',
              'all_day': true,
              'start_date': '2027-03-02',
              'end_date': '2027-03-03',
            },
          ],
        });
        final entries = entriesFromAgenda(
          ThemeData(),
          agenda,
          zone: CalendarZone.named('Europe/Brussels'),
        );
        final kick = entries.where((e) => e.title == 'Kick-off');
        expect(kick, hasLength(1));
        // Times in the zone of the screens, whatever the device's.
        expect(kick.single.start, DateTime.utc(2027, 3, 1, 9));
        expect(kick.single.end, DateTime.utc(2027, 3, 1, 10));
        final abs = entries.firstWhere((e) => e.id == 'abs');
        expect(abs.start, DateTime.utc(2027, 3, 2));
        expect(abs.end, DateTime.utc(2027, 3, 4));
        expect(abs.subtitle, 'Anna');
      },
    );
  });

  testWidgets(
    'a found free time fills the times, and working hours are named',
    (t) async {
      final http = await _open(
        t,
        extra: {
          'GET /api/v1/calendar/free-busy': (_) => {
            'from': '2027-03-01T00:00:00Z',
            'to': '2027-03-02T00:00:00Z',
            'users': [
              {
                'user_id': 'u2',
                'display_name': 'Anna',
                'busy': <Object?>[],
                'outside_hours': [
                  {
                    'starts_at': '2000-01-01T00:00:00Z',
                    'ends_at': '2100-01-01T00:00:00Z',
                  },
                ],
              },
            ],
          },
          'GET /api/v1/calendar/suggestions': (_) => {
            'slots': [
              {
                'starts_at': '2027-03-02T13:00:00Z',
                'ends_at': '2027-03-02T14:00:00Z',
              },
            ],
          },
        },
      );
      await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Plan');
      await t.ensureVisible(
        find.byKey(const ValueKey('meeting-add-colleague')),
      );
      await t.tap(find.byKey(const ValueKey('meeting-add-colleague')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('pick-u2')));
      await t.tap(find.byKey(const ValueKey('pick-done')));
      await t.pumpAndSettle(const Duration(seconds: 1));
      expect(find.byKey(const ValueKey('meeting-outside')), findsOneWidget);
      expect(find.byKey(const ValueKey('meeting-free')), findsNothing);
      await t.ensureVisible(find.byKey(const ValueKey('meeting-find')));
      await t.tap(find.byKey(const ValueKey('meeting-find')));
      await t.pumpAndSettle();
      final q = http.queries.lastWhere(
        (q) => q.containsKey('duration_minutes'),
      );
      expect(q['duration_minutes'], 60);
      expect(q['users'], contains('u2'));
      await t.ensureVisible(find.byKey(const ValueKey('meeting-found')));
      await t.tap(
        find.descendant(
          of: find.byKey(const ValueKey('meeting-found')),
          matching: find.byType(ActionChip),
        ),
      );
      await t.pumpAndSettle(const Duration(seconds: 1));
      expect(find.byKey(const ValueKey('meeting-found')), findsNothing);
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      final body = http.bodies['POST /api/v1/calendar/events']! as Map;
      expect(
        DateTime.parse(body['starts_at'] as String),
        DateTime.utc(2027, 3, 2, 13),
      );
      expect(
        DateTime.parse(body['ends_at'] as String),
        DateTime.utc(2027, 3, 2, 14),
      );
    },
  );

  testWidgets(
    'a free time in the hour that comes twice keeps its own instants',
    (t) async {
      // 31 October 2027 in Brussels: 02:15-02:45 comes twice; the second is 01:15-01:45 UTC.
      final http = await _open(
        t,
        extra: {
          'GET /api/v1/calendar/suggestions': (_) => {
            'slots': [
              {
                'starts_at': '2027-10-31T01:15:00Z',
                'ends_at': '2027-10-31T01:45:00Z',
              },
            ],
          },
        },
      );
      await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Night');
      await t.ensureVisible(find.byKey(const ValueKey('meeting-find')));
      await t.tap(find.byKey(const ValueKey('meeting-find')));
      await t.pumpAndSettle();
      await t.ensureVisible(find.byKey(const ValueKey('meeting-found')));
      await t.tap(
        find.descendant(
          of: find.byKey(const ValueKey('meeting-found')),
          matching: find.byType(ActionChip),
        ),
      );
      await t.pumpAndSettle(const Duration(seconds: 1));
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      final body = http.bodies['POST /api/v1/calendar/events']! as Map;
      expect(
        DateTime.parse(body['starts_at'] as String),
        DateTime.utc(2027, 10, 31, 1, 15),
      );
      expect(
        DateTime.parse(body['ends_at'] as String),
        DateTime.utc(2027, 10, 31, 1, 45),
      );
    },
  );
  testWidgets(
    'a free time taken in the hour that comes twice moves a meeting shown at the same clock time',
    (t) async {
      // The meeting is 02:15-02:45 the first time (00:15Z); the free time is the second.
      final event = CalendarEvent.fromJson(
        _event()
          ..['starts_at'] = '2027-10-31T00:15:00Z'
          ..['ends_at'] = '2027-10-31T00:45:00Z',
      );
      final http = await _open(
        t,
        existing: event,
        extra: {
          'GET /api/v1/calendar/suggestions': (_) => {
            'slots': [
              {
                'starts_at': '2027-10-31T01:15:00Z',
                'ends_at': '2027-10-31T01:45:00Z',
              },
            ],
          },
          'PATCH /api/v1/calendar/events/e1': (_) => _event(),
        },
      );
      await t.ensureVisible(find.byKey(const ValueKey('meeting-find')));
      await t.tap(find.byKey(const ValueKey('meeting-find')));
      await t.pumpAndSettle();
      await t.ensureVisible(find.byKey(const ValueKey('meeting-found')));
      await t.tap(
        find.descendant(
          of: find.byKey(const ValueKey('meeting-found')),
          matching: find.byType(ActionChip),
        ),
      );
      await t.pumpAndSettle(const Duration(seconds: 1));
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      final body = http.bodies['PATCH /api/v1/calendar/events/e1']! as Map;
      expect(
        DateTime.parse(body['starts_at'] as String),
        DateTime.utc(2027, 10, 31, 1, 15),
      );
    },
  );

  testWidgets('a free time taken stops counting once the times are changed', (
    t,
  ) async {
    final http = await _open(
      t,
      extra: {
        'GET /api/v1/calendar/suggestions': (_) => {
          'slots': [
            {
              'starts_at': '2027-10-31T01:15:00Z',
              'ends_at': '2027-10-31T01:45:00Z',
            },
          ],
        },
      },
    );
    await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Night');
    await t.ensureVisible(find.byKey(const ValueKey('meeting-find')));
    await t.tap(find.byKey(const ValueKey('meeting-find')));
    await t.pumpAndSettle();
    await t.ensureVisible(find.byKey(const ValueKey('meeting-found')));
    await t.tap(
      find.descendant(
        of: find.byKey(const ValueKey('meeting-found')),
        matching: find.byType(ActionChip),
      ),
    );
    await t.pumpAndSettle(const Duration(seconds: 1));
    // All day and back: the same clock times, but now read as usual (the first 02:15).
    await t.ensureVisible(find.byKey(const ValueKey('meeting-allday')));
    await t.tap(find.byKey(const ValueKey('meeting-allday')));
    await t.pumpAndSettle(const Duration(seconds: 1));
    await t.tap(find.byKey(const ValueKey('meeting-allday')));
    await t.pumpAndSettle(const Duration(seconds: 1));
    await t.tap(find.byKey(const ValueKey('meeting-save')));
    await t.pumpAndSettle();
    final body = http.bodies['POST /api/v1/calendar/events']! as Map;
    expect(
      DateTime.parse(body['starts_at'] as String),
      DateTime.utc(2027, 10, 31, 0, 15),
    );
  });
  group('rooms and resources', () {
    Map<String, Object?> room(String id, String name) => {
      'id': id,
      'name': name,
      'kind': 'room',
      'capacity': 8,
      'description': '',
      'active': true,
    };

    testWidgets(
      'a room is booked with the meeting, its bookings count as busy and free times keep clear',
      (t) async {
        final http = await _open(
          t,
          extra: {
            'GET /api/v1/calendar/resources': (_) => [
              room('r1', 'Board room'),
              room('r2', 'Small room'),
            ],
            'GET /api/v1/calendar/free-busy': (_) => {
              'from': '2027-03-01T00:00:00Z',
              'to': '2027-03-02T00:00:00Z',
              'users': <Object?>[],
              'resources': [
                {
                  'resource_id': 'r1',
                  'name': 'Board room',
                  'busy': [
                    {
                      'starts_at': '2000-01-01T00:00:00Z',
                      'ends_at': '2100-01-01T00:00:00Z',
                    },
                  ],
                },
              ],
            },
            'GET /api/v1/calendar/suggestions': (_) => {'slots': <Object?>[]},
          },
        );
        await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Plan');
        expect(find.byKey(const ValueKey('meeting-resources')), findsOneWidget);
        await t.ensureVisible(
          find.byKey(const ValueKey('meeting-resource-r1')),
        );
        await t.tap(find.byKey(const ValueKey('meeting-resource-r1')));
        await t.pumpAndSettle(const Duration(seconds: 1));
        final fb = http.queries.lastWhere((q) => q.containsKey('resources'));
        expect(fb['resources'], 'r1');
        expect(find.byKey(const ValueKey('meeting-conflict')), findsOneWidget);
        expect(find.textContaining('Board room'), findsWidgets);
        await t.ensureVisible(find.byKey(const ValueKey('meeting-find')));
        await t.tap(find.byKey(const ValueKey('meeting-find')));
        await t.pumpAndSettle();
        final q = http.queries.lastWhere(
          (q) => q.containsKey('duration_minutes'),
        );
        expect(q['resources'], 'r1');
        await t.ensureVisible(find.byKey(const ValueKey('meeting-save')));
        await t.tap(find.byKey(const ValueKey('meeting-save')));
        await t.pumpAndSettle();
        final body = http.bodies['POST /api/v1/calendar/events']! as Map;
        expect(body['resource_ids'], ['r1']);
      },
    );

    testWidgets('an edit sends the rooms only when they change', (t) async {
      final event = CalendarEvent.fromJson(
        _event()
          ..['resources'] = [
            {'id': 'r9', 'name': 'Old hall', 'kind': 'room'},
          ],
      );
      final http = await _open(
        t,
        existing: event,
        extra: {
          'GET /api/v1/calendar/resources': (_) => [room('r1', 'Board room')],
          'PATCH /api/v1/calendar/events/e1': (_) => _event(),
        },
      );
      // A room no longer offered stays shown while the meeting books it.
      expect(find.byKey(const ValueKey('meeting-resource-r9')), findsOneWidget);
      await t.enterText(
        find.byKey(const ValueKey('meeting-title')),
        'Kick-off (new)',
      );
      await t.ensureVisible(find.byKey(const ValueKey('meeting-save')));
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      var body = http.bodies['PATCH /api/v1/calendar/events/e1']! as Map;
      expect(body['title'], 'Kick-off (new)');
      expect(body.containsKey('resource_ids'), isFalse);

      await t.tap(find.byKey(const ValueKey('open')));
      await t.pumpAndSettle();
      await t.ensureVisible(find.byKey(const ValueKey('meeting-resource-r9')));
      await t.tap(find.byKey(const ValueKey('meeting-resource-r9')));
      await t.pump();
      // Untaken, the room no longer offered is still there to take back.
      expect(find.byKey(const ValueKey('meeting-resource-r9')), findsOneWidget);
      await t.tap(find.byKey(const ValueKey('meeting-resource-r1')));
      await t.pumpAndSettle(const Duration(seconds: 1));
      await t.ensureVisible(find.byKey(const ValueKey('meeting-save')));
      await t.tap(find.byKey(const ValueKey('meeting-save')));
      await t.pumpAndSettle();
      body = http.bodies['PATCH /api/v1/calendar/events/e1']! as Map;
      expect(body['resource_ids'], ['r1']);
    });
  });
}
