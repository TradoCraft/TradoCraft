import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/calendar/calendar_page.dart';
import 'package:tradocraft_app/features/calendar/calendar_settings_dialog.dart';
import 'package:tradocraft_app/features/calendar/calendar_zone.dart';
import 'package:tradocraft_app/features/calendar/meeting_detail.dart';
import 'package:tradocraft_app/features/calendar/meeting_dialog.dart';
import 'package:tradocraft_app/features/calendar/recurrence_spec.dart';
import 'package:tradocraft_app/features/calendar/zone_picker.dart';
import 'package:tradocraft_app/framework/views/calendar/calendar_views.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _settings({
  String? own,
  String company = 'Europe/Brussels',
}) => {
  'time_zone': own,
  'company_time_zone': company,
  'effective_time_zone': own ?? company,
  'reminder_minutes': 15,
  'email_notifications': true,
  'activity_reminders': true,
  'invite_mails': false,
  'microsoft_sync': false,
  'microsoft_available': false,
  'google_sync': false,
  'google_available': false,
};

Map<String, Object?> _item({
  String key = 'k1',
  String start = '2027-03-02T14:00:00Z',
  String end = '2027-03-02T15:00:00Z',
  bool canEdit = true,
  String? recurrenceId,
}) => {
  'key': key,
  'kind': 'meeting',
  'user_id': 'u1',
  'title': 'Kick-off',
  'starts_at': start,
  'ends_at': end,
  'all_day': false,
  'event_id': 'e1',
  'recurrence_id': ?recurrenceId,
  'response': 'accepted',
  'can_edit': canEdit,
};

Map<String, Object?> _agenda(List<Map<String, Object?>> items) => {
  'from': '2027-03-01T05:00:00Z',
  'to': '2027-03-08T05:00:00Z',
  'truncated': false,
  'users': [
    {
      'user_id': 'u1',
      'display_name': 'Support Agent',
      'time_zone': 'America/New_York',
    },
  ],
  'items': items,
};

Map<String, Object?> _event() => {
  'id': 'e1',
  'uid': 'u@x',
  'sequence': 1,
  'title': 'Kick-off',
  'description': '',
  'location': '',
  'online_url': '',
  'starts_at': '2027-03-03T15:00:00Z',
  'ends_at': '2027-03-03T16:00:00Z',
  'all_day': false,
  'time_zone': 'Europe/Brussels',
  'organizer_id': 'u1',
  'organizer_name': 'Support Agent',
  'visibility': 'public',
  'status': 'confirmed',
  'attendees': <Object>[],
  'my_response': 'accepted',
  'can_edit': true,
  'created_at': '2027-02-01T08:00:00Z',
  'updated_at': '2027-02-01T08:00:00Z',
};

Widget _app(FakeHttp http, Widget home) => ProviderScope(
  overrides: [dioProvider.overrideWithValue(fakeDio(http))],
  child: MaterialApp(
    locale: const Locale('en'),
    localizationsDelegates: [
      AppLocalizations.delegate,
      ...GlobalMaterialLocalizations.delegates,
    ],
    supportedLocales: AppLocalizations.supportedLocales,
    home: home,
  ),
);

Future<void> _big(WidgetTester t) async {
  t.view.physicalSize = const Size(1200, 900);
  t.view.devicePixelRatio = 1;
  addTearDown(t.view.reset);
}

/// Picks up [finder] with a long press, moves it by [by] and lets go.
Future<void> _drag(WidgetTester t, Finder finder, Offset by) async {
  final g = await t.startGesture(t.getCenter(finder));
  await t.pump(const Duration(milliseconds: 700));
  await g.moveBy(by);
  await t.pump();
  await g.up();
  await t.pumpAndSettle();
}

void main() {
  group('CalendarZone', () {
    final brussels = CalendarZone.named('Europe/Brussels');

    test('turns instants into the clock of the zone and back', () {
      final at = DateTime.utc(2027, 7, 1, 7, 30);
      expect(brussels.wall(at), DateTime.utc(2027, 7, 1, 9, 30));
      expect(brussels.instant(DateTime.utc(2027, 7, 1, 9, 30)), at);
      // Winter: one hour ahead.
      expect(
        brussels.wall(DateTime.utc(2027, 1, 5, 8)),
        DateTime.utc(2027, 1, 5, 9),
      );
    });

    test('a time that comes twice is the first one; a skipped one exists', () {
      // 31 October 2027: 02:30 in Brussels happens at 00:30Z and at 01:30Z.
      expect(
        brussels.instant(DateTime.utc(2027, 10, 31, 2, 30)),
        DateTime.utc(2027, 10, 31, 0, 30),
      );
      expect(
        brussels.wall(DateTime.utc(2027, 10, 31, 1, 30)),
        DateTime.utc(2027, 10, 31, 2, 30),
      );
      // 28 March 2027: 02:30 does not exist; it is taken as 03:30.
      expect(
        brussels.wall(brussels.instant(DateTime.utc(2027, 3, 28, 2, 30))),
        DateTime.utc(2027, 3, 28, 3, 30),
      );
    });

    test('an unknown or empty name is the device zone', () {
      expect(CalendarZone.named('Mars/Olympus').name, isNull);
      expect(CalendarZone.named('').name, isNull);
      expect(CalendarZone.named(null), CalendarZone.device);
      final now = DateTime.utc(2027, 5, 1, 12);
      final local = now.toLocal();
      expect(
        CalendarZone.device.wall(now),
        DateTime.utc(
          local.year,
          local.month,
          local.day,
          local.hour,
          local.minute,
          local.second,
        ),
      );
      expect(CalendarZone.device.instant(CalendarZone.device.wall(now)), now);
    });

    test('the zones offered and how they are found', () {
      final names = zoneNames();
      expect(names, contains('Europe/Brussels'));
      expect(names, contains('UTC'));
      expect(names, isNot(contains('US/Pacific')));
      expect(names, isNot(contains('Etc/GMT+5')));
      expect(zoneMatches('America/Los_Angeles', 'los ang'), isTrue);
      expect(zoneMatches('America/Los_Angeles', 'angeles america'), isTrue);
      expect(zoneMatches('America/Los_Angeles', 'brussels'), isFalse);
      expect(
        zoneOffsetLabel('Asia/Kolkata', at: DateTime.utc(2027)),
        'UTC+05:30',
      );
      expect(
        zoneOffsetLabel('America/New_York', at: DateTime.utc(2027)),
        'UTC-05:00',
      );
      expect(zoneOffsetLabel('Mars/Olympus'), '');
    });

    test('the end day of a series is a day of the zone shown', () {
      final la = CalendarZone.named('America/Los_Angeles');
      final spec = RecurrenceSpec(
        freq: RepeatFreq.daily,
        end: RepeatEnd.onDate,
        until: DateTime(2027, 3, 10),
      );
      final rule = spec.toRrule(zone: la)!;
      // The end of 10 March in Los Angeles (UTC-8) is 07:59:59 on the 11th in UTC.
      expect(rule, 'FREQ=DAILY;UNTIL=20270311T075959Z');
      final back = RecurrenceSpec.parse(rule, zone: la);
      expect(back.custom, isNull);
      expect(back.until, DateTime(2027, 3, 10));
    });

    test('the date helpers keep wall times as wall times', () {
      final d = DateTime.utc(2027, 3, 27, 22);
      expect(dayOnly(d), DateTime.utc(2027, 3, 27));
      expect(addDays(d, 2), DateTime.utc(2027, 3, 29));
      expect(
        atMinute(DateTime.utc(2027, 3, 28), 150),
        DateTime.utc(2027, 3, 28, 2, 30),
      );
      expect(daysOf(CalendarMode.week, d).first, DateTime.utc(2027, 3, 22));
      expect(
        keepDaySpan(
          DateTime.utc(2027, 3, 1),
          DateTime.utc(2027, 3, 3),
          DateTime.utc(2027, 3, 27),
        ),
        DateTime.utc(2027, 3, 29),
      );
      // Local dates stay local.
      expect(dayOnly(DateTime(2027, 3, 27, 22)).isUtc, isFalse);
    });
  });

  testWidgets(
    'the calendar shows times in the zone of the settings and loads its days',
    (t) async {
      await _big(t);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
        'GET /api/v1/calendar/settings': (_) =>
            _settings(own: 'America/New_York'),
        'GET /api/v1/calendar/agenda': (_) => _agenda([_item()]),
      });
      await t.pumpWidget(
        _app(http, MeetingCalendarPage(initialDay: DateTime(2027, 3, 3))),
      );
      await t.pumpAndSettle();
      expect(find.text('Times in America/New_York'), findsOneWidget);
      // The week from Monday midnight in New York.
      final q =
          http.queries[http.requests.indexOf('GET /api/v1/calendar/agenda')];
      expect(q['from'], '2027-03-01T05:00:00.000Z');
      expect(q['to'], '2027-03-08T05:00:00.000Z');
      // 14:00Z is 09:00 in New York: the block starts at nine on the grid.
      final grid = t.getTopLeft(
        find.byKey(const ValueKey('cal-col-2027-03-02')),
      );
      final block = t.getTopLeft(find.byKey(const ValueKey('cal-entry-k1')));
      expect(block.dy - grid.dy, 9 * kHourHeight);
      expect(
        find.text('Press and hold one of your meetings to move it.'),
        findsOneWidget,
      );
    },
  );

  testWidgets('dragging a meeting moves it a day and an hour later', (t) async {
    await _big(t);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
      'GET /api/v1/calendar/settings': (_) =>
          _settings(own: 'America/New_York'),
      'GET /api/v1/calendar/agenda': (_) => _agenda([_item()]),
      'PATCH /api/v1/calendar/events/e1': (_) => _event(),
    });
    await t.pumpWidget(
      _app(http, MeetingCalendarPage(initialDay: DateTime(2027, 3, 3))),
    );
    await t.pumpAndSettle();
    final entry = find.byKey(const ValueKey('cal-entry-k1'));
    await t.ensureVisible(entry);
    await t.pumpAndSettle();
    final column = t.getSize(find.byKey(const ValueKey('cal-col-2027-03-02')));
    // A little less than a day and an hour: it snaps to them.
    await _drag(t, entry, Offset(column.width * 0.9, kHourHeight * 0.95));
    final body =
        http.bodies['PATCH /api/v1/calendar/events/e1']!
            as Map<String, Object?>;
    // 10:00 on Wednesday in New York.
    expect(body['starts_at'], '2027-03-03T15:00:00.000Z');
    expect(body['ends_at'], '2027-03-03T16:00:00.000Z');
    expect(http.queries.length, greaterThan(1));
    expect(find.textContaining('Meeting moved to'), findsOneWidget);
  });

  testWidgets('a drop lands on a quarter hour and stays on its day', (t) async {
    await _big(t);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
      'GET /api/v1/calendar/settings': (_) =>
          _settings(own: 'America/New_York'),
      // 09:05 to 10:05 in New York.
      'GET /api/v1/calendar/agenda': (_) => _agenda([
        _item(start: '2027-03-02T14:05:00Z', end: '2027-03-02T15:05:00Z'),
      ]),
      'PATCH /api/v1/calendar/events/e1': (_) => _event(),
    });
    await t.pumpWidget(
      _app(http, MeetingCalendarPage(initialDay: DateTime(2027, 3, 3))),
    );
    await t.pumpAndSettle();
    final entry = find.byKey(const ValueKey('cal-entry-k1'));
    await t.ensureVisible(entry);
    await t.pumpAndSettle();
    // About an hour down: 10:00, not 10:05.
    await _drag(t, entry, const Offset(0, kHourHeight * 0.97));
    var body = http.bodies['PATCH /api/v1/calendar/events/e1'] as Map;
    expect(body['starts_at'], '2027-03-02T15:00:00.000Z');
    expect(body['ends_at'], '2027-03-02T16:00:00.000Z');
    // Far above midnight: midnight of the same day, not the evening before.
    await t.ensureVisible(entry);
    await t.pumpAndSettle();
    await _drag(t, entry, const Offset(0, -kHourHeight * 12));
    body = http.bodies['PATCH /api/v1/calendar/events/e1'] as Map;
    expect(body['starts_at'], '2027-03-02T05:00:00.000Z');
  });

  testWidgets(
    'the part after midnight moves the meeting; holding still moves nothing',
    (t) async {
      await _big(t);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
        'GET /api/v1/calendar/settings': (_) =>
            _settings(own: 'America/New_York'),
        // Monday 23:05 to Tuesday 01:05 in New York.
        'GET /api/v1/calendar/agenda': (_) => _agenda([
          _item(start: '2027-03-02T04:05:00Z', end: '2027-03-02T06:05:00Z'),
        ]),
        'PATCH /api/v1/calendar/events/e1': (_) => _event(),
      });
      await t.pumpWidget(
        _app(http, MeetingCalendarPage(initialDay: DateTime(2027, 3, 3))),
      );
      await t.pumpAndSettle();
      // Held without moving: nothing is sent, not even a snap to 23:00.
      final tuesday = find.byKey(const ValueKey('cal-entry-k1')).last;
      await t.ensureVisible(tuesday);
      await t.pumpAndSettle();
      await _drag(t, tuesday, Offset.zero);
      expect(http.bodies['PATCH /api/v1/calendar/events/e1'], isNull);
      // The Tuesday part, an hour down: the meeting starts at 00:00 on Tuesday.
      await _drag(t, tuesday, const Offset(0, kHourHeight));
      final body = http.bodies['PATCH /api/v1/calendar/events/e1'] as Map;
      expect(body['starts_at'], '2027-03-02T05:00:00.000Z');
      expect(body['ends_at'], '2027-03-02T07:00:00.000Z');
    },
  );

  testWidgets('the preview shows the times a drop into a clock change saves', (
    t,
  ) async {
    await _big(t);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
      'GET /api/v1/calendar/settings': (_) => _settings(own: 'Europe/Brussels'),
      // 01:00 to 02:00 in Brussels, the night the clocks go forward.
      'GET /api/v1/calendar/agenda': (_) => _agenda([
        _item(start: '2027-03-28T00:00:00Z', end: '2027-03-28T01:00:00Z'),
      ]),
    });
    await t.pumpWidget(
      _app(http, MeetingCalendarPage(initialDay: DateTime(2027, 3, 28))),
    );
    await t.pumpAndSettle();
    final entry = find.byKey(const ValueKey('cal-entry-k1'));
    await t.ensureVisible(entry);
    await t.pumpAndSettle();
    final g = await t.startGesture(t.getCenter(entry));
    await t.pump(const Duration(milliseconds: 700));
    // Held at 02:30, a time that does not exist that night: it saves as 03:30.
    await g.moveBy(const Offset(0, kHourHeight * 1.5));
    await t.pump();
    expect(find.text('03:30 – 04:30'), findsOneWidget);
    await g.cancel();
    await t.pumpAndSettle();
  });

  testWidgets(
    'an occurrence asks which meetings move; a meeting of someone else stays',
    (t) async {
      await _big(t);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
        'GET /api/v1/calendar/settings': (_) =>
            _settings(own: 'America/New_York'),
        'GET /api/v1/calendar/agenda': (_) => _agenda([
          _item(recurrenceId: '2027-03-02T14:00:00Z'),
          _item(
            key: 'k2',
            start: '2027-03-04T14:00:00Z',
            end: '2027-03-04T15:00:00Z',
            canEdit: false,
          ),
        ]),
        'PATCH /api/v1/calendar/events/e1': (_) => _event(),
      });
      await t.pumpWidget(
        _app(http, MeetingCalendarPage(initialDay: DateTime(2027, 3, 3))),
      );
      await t.pumpAndSettle();
      final entry = find.byKey(const ValueKey('cal-entry-k1'));
      await t.ensureVisible(entry);
      await t.pumpAndSettle();
      await _drag(t, entry, const Offset(0, kHourHeight / 2));
      await t.tap(find.byKey(const ValueKey('scope-this')));
      await t.pumpAndSettle();
      final i = http.requests.indexOf('PATCH /api/v1/calendar/events/e1');
      expect(http.queries[i]['scope'], 'this');
      expect(http.queries[i]['occurrence'], '2027-03-02T14:00:00.000Z');
      final body = http.bodies['PATCH /api/v1/calendar/events/e1'] as Map;
      expect(body['starts_at'], '2027-03-02T14:30:00.000Z');

      // Someone else's meeting cannot be picked up.
      expect(find.byKey(const ValueKey('cal-move-k2')), findsNothing);
      expect(find.byKey(const ValueKey('cal-move-k1')), findsOneWidget);
    },
  );

  testWidgets('a new meeting is typed in the zone of the settings', (t) async {
    await _big(t);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
      'GET /api/v1/calendar/settings': (_) =>
          _settings(own: 'America/Los_Angeles'),
      'GET /api/v1/calendar/directory': (_) => {
        'users': <Object>[],
        'teams': <Object>[],
      },
      'GET /api/v1/calendar/free-busy': (_) => {'users': <Object>[]},
      'POST /api/v1/calendar/events': (_) => _event(),
    });
    await t.pumpWidget(
      _app(
        http,
        Scaffold(
          body: Builder(
            builder: (context) => TextButton(
              key: const ValueKey('open'),
              onPressed: () => showMeetingDialog(
                context,
                start: DateTime.utc(2027, 3, 2, 9),
              ),
              child: const Text('open'),
            ),
          ),
        ),
      ),
    );
    await t.tap(find.byKey(const ValueKey('open')));
    await t.pumpAndSettle();
    expect(find.text('America/Los_Angeles'), findsOneWidget);
    await t.enterText(find.byKey(const ValueKey('meeting-title')), 'Plan');
    await t.tap(find.byKey(const ValueKey('meeting-save')));
    await t.pumpAndSettle();
    final body = http.bodies['POST /api/v1/calendar/events']! as Map;
    // 09:00 in Los Angeles (UTC-8 on 2 March).
    expect(body['starts_at'], '2027-03-02T17:00:00.000Z');
    expect(body['ends_at'], '2027-03-02T18:00:00.000Z');
    expect(body['time_zone'], 'America/Los_Angeles');
  });

  testWidgets('the own zone is picked from the list, or left to the company', (
    t,
  ) async {
    t.view.physicalSize = const Size(1000, 2000);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    var saved = _settings(own: 'Europe/Brussels');
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read']),
      'GET /api/v1/calendar/settings': (_) => saved,
      'GET /api/v1/calendar/feed-token': (_) => {'active': false},
      'PUT /api/v1/calendar/settings': (b) {
        saved = _settings(own: (b as Map)['time_zone'] as String?);
        return saved;
      },
    });
    await t.pumpWidget(
      _app(http, const Scaffold(body: CalendarSettingsDialog())),
    );
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('settings-zone')));
    await t.pumpAndSettle();
    await t.enterText(find.byKey(const ValueKey('zone-search')), 'tokyo');
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('zone-Europe/Brussels')), findsNothing);
    await t.tap(find.byKey(const ValueKey('zone-Asia/Tokyo')));
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('settings-save')));
    await t.pumpAndSettle();
    expect(
      (http.bodies['PUT /api/v1/calendar/settings']! as Map)['time_zone'],
      'Asia/Tokyo',
    );

    // Back to the company's zone.
    await t.pumpWidget(const SizedBox());
    await t.pumpWidget(
      _app(http, const Scaffold(body: CalendarSettingsDialog())),
    );
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('settings-zone')));
    await t.pumpAndSettle();
    expect(
      find.descendant(
        of: find.byKey(const ValueKey('zone-none')),
        matching: find.text('The company zone (Europe/Brussels)'),
      ),
      findsOneWidget,
    );
    await t.tap(find.byKey(const ValueKey('zone-none')));
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('settings-save')));
    await t.pumpAndSettle();
    expect(
      (http.bodies['PUT /api/v1/calendar/settings']! as Map)['time_zone'],
      isNull,
    );
  });

  testWidgets('a meeting planned in another zone also shows its own times', (
    t,
  ) async {
    await _big(t);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read']),
      'GET /api/v1/calendar/settings': (_) =>
          _settings(own: 'America/New_York'),
      'GET /api/v1/calendar/events/e1': (_) => _event(),
    });
    await t.pumpWidget(
      _app(
        http,
        Scaffold(
          body: Builder(
            builder: (context) => TextButton(
              key: const ValueKey('open'),
              onPressed: () => showMeetingDetail(context, eventId: 'e1'),
              child: const Text('open'),
            ),
          ),
        ),
      ),
    );
    await t.tap(find.byKey(const ValueKey('open')));
    await t.pumpAndSettle();
    // 15:00Z: 10:00 in New York, 16:00 in Brussels, where it was planned.
    expect(find.textContaining('10:00 – 11:00'), findsOneWidget);
    expect(
      find.textContaining('Europe/Brussels: 16:00 – 17:00'),
      findsOneWidget,
    );
  });
}
