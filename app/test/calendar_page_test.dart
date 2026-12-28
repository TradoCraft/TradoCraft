import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/workspace.dart';
import 'package:tradocraft_app/features/calendar/calendar_page.dart';
import 'package:tradocraft_app/framework/views/calendar/calendar_views.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

/// 2 March 2027 at [hour] o'clock on this machine, as the server sends it (UTC).
String _local(int hour) => DateTime(2027, 3, 2, hour).toUtc().toIso8601String();

Map<String, Object?> _event(String response) => {
  'id': 'e1',
  'uid': 'u@x',
  'sequence': 0,
  'title': 'Kick-off',
  'description': '',
  'location': 'Room 1',
  'online_url': '',
  'starts_at': _local(9),
  'ends_at': _local(10),
  'all_day': false,
  'time_zone': 'Europe/Brussels',
  'organizer_id': 'u2',
  'organizer_name': 'Anna',
  'visibility': 'public',
  'status': 'confirmed',
  'attendees': [
    {
      'id': 'a1',
      'user_id': 'u1',
      'display_name': 'Support Agent',
      'role': 'required',
      'response': response,
      'is_organizer': false,
    },
    {
      'id': 'a2',
      'user_id': 'u2',
      'display_name': 'Anna',
      'role': 'required',
      'response': 'accepted',
      'is_organizer': true,
    },
  ],
  'my_response': response,
  'can_edit': false,
  'created_at': '2027-02-01T08:00:00Z',
  'updated_at': '2027-02-01T08:00:00Z',
};

void main() {
  testWidgets(
    'the week shows items; tapping a meeting opens it and the invitee answers',
    (t) async {
      t.view.physicalSize = const Size(1200, 900);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
        'GET /api/v1/calendar/agenda': (_) => {
          'from': '2027-03-01T00:00:00Z',
          'to': '2027-03-08T00:00:00Z',
          'truncated': false,
          'users': [
            {
              'user_id': 'u1',
              'display_name': 'Support Agent',
              'time_zone': 'Europe/Brussels',
            },
          ],
          'items': [
            {
              'key': 'k1',
              'kind': 'meeting',
              'user_id': 'u1',
              'title': 'Kick-off',
              'starts_at': _local(9),
              'ends_at': _local(10),
              'all_day': false,
              'event_id': 'e1',
              'response': 'needs_action',
            },
            {
              'key': 'k2',
              'kind': 'activity',
              'user_id': 'u1',
              'title': 'Call back',
              'starts_at': '2027-03-03T00:00:00Z',
              'ends_at': '2027-03-04T00:00:00Z',
              'all_day': true,
              'start_date': '2027-03-03',
              'end_date': '2027-03-03',
              'link_location': '/customers/c1',
            },
          ],
        },
        'GET /api/v1/calendar/events/e1': (_) => _event('needs_action'),
        'POST /api/v1/calendar/events/e1/respond': (_) => _event('accepted'),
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
            home: MeetingCalendarPage(initialDay: DateTime(2027, 3, 3)),
          ),
        ),
      );
      await t.pumpAndSettle();
      // The window is the whole week, as UTC instants.
      final q =
          http.queries[http.requests.indexOf('GET /api/v1/calendar/agenda')];
      expect(q['from'], contains('Z'));
      expect(find.byKey(const ValueKey('cal-entry-k1')), findsOneWidget);
      expect(
        find.byKey(const ValueKey('cal-allday-k2-2027-03-03')),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('cal-new')), findsOneWidget);

      await t.ensureVisible(find.byKey(const ValueKey('cal-entry-k1')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('cal-entry-k1')));
      await t.pumpAndSettle();
      expect(find.text('Organizer: Anna'), findsOneWidget);
      await t.tap(find.byKey(const ValueKey('respond-accepted')));
      await t.pumpAndSettle();
      expect(
        http.requests,
        contains('POST /api/v1/calendar/events/e1/respond'),
      );
      expect(http.bodies['POST /api/v1/calendar/events/e1/respond'], {
        'response': 'accepted',
      });
      // Not the organizer: no change or cancel buttons.
      expect(find.byKey(const ValueKey('detail-edit')), findsNothing);
      expect(find.byKey(const ValueKey('detail-cancel')), findsNothing);
    },
  );

  testWidgets('a viewer without calendar.write cannot create meetings', (
    t,
  ) async {
    t.view.physicalSize = const Size(1200, 900);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read']),
      'GET /api/v1/calendar/agenda': (_) => {
        'from': '2027-03-01T00:00:00Z',
        'to': '2027-03-08T00:00:00Z',
        'truncated': false,
        'users': <Object?>[],
        'items': <Object?>[],
      },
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
          home: const MeetingCalendarPage(),
        ),
      ),
    );
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('cal-new')), findsNothing);
    expect(find.byKey(const ValueKey('cal-modes')), findsOneWidget);
    // Month view loads too.
    await t.tap(find.text('Month'));
    await t.pumpAndSettle();
    expect(
      http.requests.where((r) => r == 'GET /api/v1/calendar/agenda').length,
      2,
    );
  });

  testWidgets('back from a tab, the calendar shows what was planned there', (
    t,
  ) async {
    t.view.physicalSize = const Size(1200, 900);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    var planned = false;
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
      'GET /api/v1/calendar/agenda': (_) => {
        'from': '2027-03-01T00:00:00Z',
        'to': '2027-03-08T00:00:00Z',
        'truncated': false,
        'users': <Object?>[],
        'items': [
          if (planned)
            {
              'key': 'k1',
              'kind': 'meeting',
              'user_id': 'u1',
              'title': 'Kick-off',
              'starts_at': _local(9),
              'ends_at': _local(10),
              'all_day': false,
              'event_id': 'e1',
              'response': 'accepted',
            },
        ],
      },
    });
    final container = ProviderContainer(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
    );
    addTearDown(container.dispose);
    await t.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: MaterialApp(
          locale: const Locale('en'),
          localizationsDelegates: [
            AppLocalizations.delegate,
            ...GlobalMaterialLocalizations.delegates,
          ],
          supportedLocales: AppLocalizations.supportedLocales,
          home: MeetingCalendarPage(initialDay: DateTime(2027, 3, 3)),
        ),
      ),
    );
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('cal-entry-k1')), findsNothing);
    final grid = t.state(find.byType(CalendarTimeGrid));

    final tabs = container.read(workspaceProvider.notifier);
    tabs.open('/helpdesk/t1');
    await t.pumpAndSettle();
    planned = true;
    tabs.focusHome();
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('cal-entry-k1')), findsOneWidget);
    // The same grid, so it is still scrolled to where it was.
    expect(t.state(find.byType(CalendarTimeGrid)), same(grid));
  });

  testWidgets(
    'adding a colleague keeps me in the selection until I uncheck myself',
    (t) async {
      t.view.physicalSize = const Size(1200, 900);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read']),
        'GET /api/v1/calendar/agenda': (_) => {
          'from': '2027-03-01T00:00:00Z',
          'to': '2027-03-08T00:00:00Z',
          'truncated': false,
          'users': <Object?>[],
          'items': <Object?>[],
        },
        'GET /api/v1/calendar/directory': (_) => {
          'users': [
            {'id': 'u1', 'display_name': 'Me', 'time_zone': 'Europe/Brussels'},
            {
              'id': 'u2',
              'display_name': 'Anna',
              'time_zone': 'Europe/Brussels',
            },
          ],
          'teams': <Object?>[],
        },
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
            home: MeetingCalendarPage(initialDay: DateTime(2027, 3, 3)),
          ),
        ),
      );
      await t.pumpAndSettle();
      Future<String?> pick(List<String> keys) async {
        await t.tap(find.byKey(const ValueKey('cal-people')));
        await t.pumpAndSettle();
        for (final k in keys) {
          await t.tap(find.byKey(ValueKey(k)));
          await t.pump();
        }
        await t.tap(find.byKey(const ValueKey('people-apply')));
        await t.pumpAndSettle();
        return http.queries[http.requests.lastIndexOf(
              'GET /api/v1/calendar/agenda',
            )]['users']
            as String?;
      }

      // Me is checked from the start; adding Anna shows both.
      final both = await pick(['people-user-u2']);
      expect(both?.split(',').toSet(), {'u1', 'u2'});
      // Unchecking myself leaves Anna alone.
      expect(await pick(['people-me']), 'u2');
    },
  );
}
