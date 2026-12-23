import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/features/calendar/calendar_feed_section.dart';
import 'package:tradocraft_app/features/calendar/calendar_repository.dart';
import 'package:tradocraft_app/features/calendar/calendar_settings_dialog.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _settings({
  bool invites = false,
  bool microsoft = false,
  bool available = false,
  bool google = false,
  bool googleAvailable = false,
}) => {
  'time_zone': null,
  'company_time_zone': 'Europe/Brussels',
  'effective_time_zone': 'Europe/Brussels',
  'reminder_minutes': 15,
  'email_notifications': true,
  'activity_reminders': true,
  'invite_mails': invites,
  'microsoft_sync': microsoft,
  'microsoft_available': available,
  'google_sync': google,
  'google_available': googleAvailable,
};

const _path = '/api/v1/calendar/feed/tcf_0123.ics';

Widget _app(FakeHttp http) => ProviderScope(
  overrides: [
    dioProvider.overrideWithValue(fakeDio(http)),
    initialSessionProvider.overrideWithValue(
      const Session(serverUrl: 'https://erp.example.com/', devUser: 'a@x'),
    ),
  ],
  child: MaterialApp(
    locale: const Locale('en'),
    localizationsDelegates: [
      AppLocalizations.delegate,
      ...GlobalMaterialLocalizations.delegates,
    ],
    supportedLocales: AppLocalizations.supportedLocales,
    home: const Scaffold(body: CalendarSettingsDialog()),
  ),
);

void main() {
  test('a feed link puts the server address in front of the path', () {
    expect(
      feedUrl('https://erp.example.com/', _path),
      'https://erp.example.com$_path',
    );
    expect(
      feedUrl('http://localhost:8080', _path),
      'http://localhost:8080$_path',
    );
  });

  testWidgets('the invitation switch is saved with the other settings', (
    t,
  ) async {
    t.view.physicalSize = const Size(1000, 1400);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read']),
      'GET /api/v1/calendar/settings': (_) => _settings(),
      'PUT /api/v1/calendar/settings': (_) => _settings(invites: true),
      'GET /api/v1/calendar/feed-token': (_) => {'active': false},
    });
    await t.pumpWidget(_app(http));
    await t.pumpAndSettle();

    expect(find.text('Invitations as calendar files'), findsOneWidget);
    await t.tap(find.byKey(const ValueKey('settings-invites')));
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('settings-save')));
    await t.pumpAndSettle();
    final sent = http.bodies['PUT /api/v1/calendar/settings']! as Map;
    expect(sent['invite_mails'], true);
    expect(sent['email_notifications'], true);
    // Not connected: no Microsoft 365 switch, and the saved choice is kept.
    expect(find.byKey(const ValueKey('settings-microsoft')), findsNothing);
    expect(sent.containsKey('microsoft_sync'), isFalse);
    // Not an administrator: no connection section.
    expect(
      find.byKey(const ValueKey('settings-microsoft-section')),
      findsNothing,
    );
  });

  testWidgets(
    'the Microsoft 365 switch is offered once the company is connected',
    (t) async {
      t.view.physicalSize = const Size(1000, 1400);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read']),
        'GET /api/v1/calendar/settings': (_) => _settings(available: true),
        'PUT /api/v1/calendar/settings': (_) =>
            _settings(available: true, microsoft: true),
        'GET /api/v1/calendar/feed-token': (_) => {'active': false},
      });
      await t.pumpWidget(_app(http));
      await t.pumpAndSettle();

      expect(
        find.text('Put my meetings in my Microsoft 365 calendar'),
        findsOneWidget,
      );
      await t.tap(find.byKey(const ValueKey('settings-microsoft')));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('settings-save')));
      await t.pumpAndSettle();
      final sent = http.bodies['PUT /api/v1/calendar/settings']! as Map;
      expect(sent['microsoft_sync'], true);
    },
  );

  testWidgets('an administrator connects Microsoft 365 and sees its status', (
    t,
  ) async {
    t.view.physicalSize = const Size(1000, 2000);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final connection = {
      'tenant_id': 'contoso.onmicrosoft.com',
      'client_id': '11111111-2222-3333-4444-555555555555',
      'secret_ref': 'CALENDAR',
      'active': true,
      'last_ok_at': null,
      'last_error':
          'signing in to Microsoft 365: HTTP 401: Invalid client secret.',
      'updated_at': '2027-03-01T08:00:00Z',
    };
    var connected = false;
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'users.admin']),
      'GET /api/v1/calendar/settings': (_) => _settings(available: connected),
      'GET /api/v1/calendar/feed-token': (_) => {'active': false},
      'GET /api/v1/calendar/microsoft-connection': (_) => {'connection': null},
      'PUT /api/v1/calendar/microsoft-connection': (_) {
        connected = true;
        return {'connection': connection};
      },
      'DELETE /api/v1/calendar/microsoft-connection': (_) {
        connected = false;
        return null;
      },
    });
    await t.pumpWidget(_app(http));
    await t.pumpAndSettle();
    expect(find.byKey(const ValueKey('settings-microsoft')), findsNothing);

    expect(find.text('Microsoft 365 calendars'), findsOneWidget);
    expect(
      find.byKey(const ValueKey('settings-microsoft-remove')),
      findsNothing,
    );
    await t.enterText(
      find.byKey(const ValueKey('settings-microsoft-tenant')),
      ' contoso.onmicrosoft.com ',
    );
    await t.enterText(
      find.byKey(const ValueKey('settings-microsoft-client')),
      '11111111-2222-3333-4444-555555555555',
    );
    await t.enterText(
      find.byKey(const ValueKey('settings-microsoft-secret')),
      'CALENDAR',
    );
    await t.tap(find.byKey(const ValueKey('settings-microsoft-save')));
    await t.pumpAndSettle();
    final sent =
        http.bodies['PUT /api/v1/calendar/microsoft-connection']! as Map;
    expect(sent, {
      'tenant_id': 'contoso.onmicrosoft.com',
      'client_id': '11111111-2222-3333-4444-555555555555',
      'secret_ref': 'CALENDAR',
      'active': true,
    });
    expect(find.text('Connection saved.'), findsOneWidget);
    // Connected now: the personal switch is offered without reopening the dialog.
    expect(find.byKey(const ValueKey('settings-microsoft')), findsOneWidget);
    expect(
      find.text(
        'Last attempt failed: signing in to Microsoft 365: HTTP 401: Invalid client secret.',
      ),
      findsOneWidget,
    );

    await t.ensureVisible(
      find.byKey(const ValueKey('settings-microsoft-remove')),
    );
    await t.tap(find.byKey(const ValueKey('settings-microsoft-remove')));
    await t.pumpAndSettle();
    expect(
      http.requests,
      contains('DELETE /api/v1/calendar/microsoft-connection'),
    );
    expect(
      find.byKey(const ValueKey('settings-microsoft-remove')),
      findsNothing,
    );
    expect(
      find.byKey(const ValueKey('settings-microsoft-status')),
      findsNothing,
    );
    expect(find.byKey(const ValueKey('settings-microsoft')), findsNothing);
  });

  testWidgets(
    'after a connection change, saving waits for the answer and keeps the switch as set',
    (t) async {
      t.view.physicalSize = const Size(1000, 2000);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final later = Completer<Object?>();
      var reads = 0;
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read', 'users.admin']),
        'GET /api/v1/calendar/settings': (_) =>
            reads++ == 0 ? _settings(available: true) : later.future,
        'GET /api/v1/calendar/feed-token': (_) => {'active': false},
        'GET /api/v1/calendar/microsoft-connection': (_) => {
          'connection': null,
        },
        'PUT /api/v1/calendar/microsoft-connection': (_) => {
          'connection': {
            'tenant_id': 'contoso.onmicrosoft.com',
            'client_id': '11111111-2222-3333-4444-555555555555',
            'secret_ref': 'CALENDAR',
            'active': true,
            'last_ok_at': null,
            'last_error': null,
            'updated_at': '2027-03-01T08:00:00Z',
          },
        },
        'PUT /api/v1/calendar/settings': (_) => _settings(available: true),
      });
      await t.pumpWidget(_app(http));
      await t.pumpAndSettle();
      // Switched on in the dialog, not saved yet.
      await t.tap(find.byKey(const ValueKey('settings-microsoft')));
      await t.pump();
      await t.tap(find.byKey(const ValueKey('settings-microsoft-save')));
      for (var i = 0; i < 20 && reads < 2; i++) {
        await t.pump(const Duration(milliseconds: 10));
      }
      expect(reads, 2);
      await t.pump();
      // The availability is being asked again: saving waits.
      final save = find.byKey(const ValueKey('settings-save'));
      expect(t.widget<ButtonStyleButton>(save).onPressed, isNull);
      later.complete(_settings(available: true));
      await t.pumpAndSettle();
      expect(t.widget<ButtonStyleButton>(save).onPressed, isNotNull);
      await t.tap(save);
      await t.pumpAndSettle();
      final sent = http.bodies['PUT /api/v1/calendar/settings']! as Map;
      expect(sent['microsoft_sync'], true);
    },
  );

  testWidgets(
    'one calendar at a time: switching Google on switches Microsoft 365 off',
    (t) async {
      t.view.physicalSize = const Size(1000, 2000);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read']),
        'GET /api/v1/calendar/settings': (_) =>
            _settings(available: true, microsoft: true, googleAvailable: true),
        'GET /api/v1/calendar/feed-token': (_) => {'active': false},
        'PUT /api/v1/calendar/settings': (_) =>
            _settings(available: true, googleAvailable: true, google: true),
      });
      await t.pumpWidget(_app(http));
      await t.pumpAndSettle();
      expect(
        find.text('Put my meetings in my Google calendar'),
        findsOneWidget,
      );
      await t.tap(find.byKey(const ValueKey('settings-google')));
      await t.pump();
      expect(
        t
            .widget<SwitchListTile>(
              find.byKey(const ValueKey('settings-microsoft')),
            )
            .value,
        isFalse,
      );
      await t.tap(find.byKey(const ValueKey('settings-save')));
      await t.pumpAndSettle();
      final sent = http.bodies['PUT /api/v1/calendar/settings']! as Map;
      expect(sent['google_sync'], true);
      expect(sent['microsoft_sync'], false);
    },
  );

  testWidgets(
    'switching Google on also sends Microsoft 365 off when it already looked off',
    (t) async {
      t.view.physicalSize = const Size(1000, 2000);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read']),
        'GET /api/v1/calendar/settings': (_) =>
            _settings(available: true, googleAvailable: true),
        'GET /api/v1/calendar/feed-token': (_) => {'active': false},
        'PUT /api/v1/calendar/settings': (_) =>
            _settings(available: true, googleAvailable: true, google: true),
      });
      await t.pumpWidget(_app(http));
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('settings-google')));
      await t.pump();
      await t.tap(find.byKey(const ValueKey('settings-save')));
      await t.pumpAndSettle();
      final sent = http.bodies['PUT /api/v1/calendar/settings']! as Map;
      expect(sent['google_sync'], true);
      expect(sent['microsoft_sync'], false);
    },
  );

  testWidgets('an administrator connects Google and the switch is offered', (
    t,
  ) async {
    t.view.physicalSize = const Size(1000, 2400);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    var connected = false;
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'users.admin']),
      'GET /api/v1/calendar/settings': (_) =>
          _settings(googleAvailable: connected),
      'GET /api/v1/calendar/feed-token': (_) => {'active': false},
      'GET /api/v1/calendar/microsoft-connection': (_) => {'connection': null},
      'GET /api/v1/calendar/google-connection': (_) => {'connection': null},
      'PUT /api/v1/calendar/google-connection': (_) {
        connected = true;
        return {
          'connection': {
            'client_email': 'sync@acme.iam.gserviceaccount.com',
            'secret_ref': 'GOOGLE_CALENDAR',
            'active': true,
            'last_ok_at': null,
            'last_error': null,
            'updated_at': '2027-03-01T08:00:00Z',
          },
        };
      },
    });
    await t.pumpWidget(_app(http));
    await t.pumpAndSettle();
    expect(find.text('Google calendars'), findsOneWidget);
    expect(find.byKey(const ValueKey('settings-google')), findsNothing);
    await t.enterText(
      find.byKey(const ValueKey('settings-google-account')),
      ' sync@acme.iam.gserviceaccount.com ',
    );
    await t.enterText(
      find.byKey(const ValueKey('settings-google-secret')),
      'GOOGLE_CALENDAR',
    );
    await t.ensureVisible(find.byKey(const ValueKey('settings-google-save')));
    await t.tap(find.byKey(const ValueKey('settings-google-save')));
    await t.pumpAndSettle();
    expect(http.bodies['PUT /api/v1/calendar/google-connection'], {
      'client_email': 'sync@acme.iam.gserviceaccount.com',
      'secret_ref': 'GOOGLE_CALENDAR',
      'active': true,
    });
    expect(find.text('Not synced yet.'), findsOneWidget);
    expect(find.byKey(const ValueKey('settings-google')), findsOneWidget);
  });

  testWidgets(
    'an earlier look at the connection that fails late does not hide the switch',
    (t) async {
      t.view.physicalSize = const Size(1000, 2000);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final first = Completer<Object?>();
      var reads = 0;
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read', 'users.admin']),
        'GET /api/v1/calendar/settings': (_) => switch (reads++) {
          0 => _settings(),
          1 => first.future,
          _ => _settings(available: true),
        },
        'GET /api/v1/calendar/feed-token': (_) => {'active': false},
        'GET /api/v1/calendar/microsoft-connection': (_) => {
          'connection': null,
        },
        'PUT /api/v1/calendar/microsoft-connection': (_) => {
          'connection': {
            'tenant_id': 'contoso.onmicrosoft.com',
            'client_id': '11111111-2222-3333-4444-555555555555',
            'secret_ref': 'CALENDAR',
            'active': true,
            'last_ok_at': null,
            'last_error': null,
            'updated_at': '2027-03-01T08:00:00Z',
          },
        },
      });
      await t.pumpWidget(_app(http));
      await t.pumpAndSettle();
      final connect = find.byKey(const ValueKey('settings-microsoft-save'));
      await t.tap(connect);
      for (var i = 0; i < 20 && reads < 2; i++) {
        await t.pump(const Duration(milliseconds: 10));
      }
      // Saved again while the first look is still under way; the second answers at once.
      await t.tap(connect);
      for (var i = 0; i < 20 && reads < 3; i++) {
        await t.pump(const Duration(milliseconds: 10));
      }
      await t.pumpAndSettle();
      expect(find.byKey(const ValueKey('settings-microsoft')), findsOneWidget);
      first.complete(
        const FakeStatus(500, {'error': 'internal', 'message': 'down'}),
      );
      await t.pumpAndSettle();
      expect(find.byKey(const ValueKey('settings-microsoft')), findsOneWidget);
      final save = find.byKey(const ValueKey('settings-save'));
      expect(t.widget<ButtonStyleButton>(save).onPressed, isNotNull);
    },
  );

  testWidgets('a feed link is made once, shown in full, and revoked', (
    t,
  ) async {
    t.view.physicalSize = const Size(1000, 1400);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read']),
      'GET /api/v1/calendar/settings': (_) => _settings(),
      'GET /api/v1/calendar/feed-token': (_) => {'active': false},
      'POST /api/v1/calendar/feed-token': (_) => {
        'token': 'tcf_0123',
        'path': _path,
        'created_at': '2027-03-01T08:00:00Z',
      },
      'DELETE /api/v1/calendar/feed-token': (_) => null,
    });
    await t.pumpWidget(_app(http));
    await t.pumpAndSettle();

    expect(find.text('You have no link yet.'), findsOneWidget);
    expect(find.byKey(const ValueKey('settings-feed-revoke')), findsNothing);

    await t.tap(find.byKey(const ValueKey('settings-feed-create')));
    await t.pumpAndSettle();
    expect(http.requests, contains('POST /api/v1/calendar/feed-token'));
    expect(find.text('https://erp.example.com$_path'), findsOneWidget);
    expect(find.byKey(const ValueKey('settings-feed-copy')), findsOneWidget);
    expect(find.text('New link'), findsOneWidget);

    await t.tap(find.byKey(const ValueKey('settings-feed-revoke')));
    await t.pumpAndSettle();
    expect(http.requests, contains('DELETE /api/v1/calendar/feed-token'));
    expect(find.text('https://erp.example.com$_path'), findsNothing);
    expect(find.text('The link no longer works.'), findsOneWidget);
    expect(find.text('Create link'), findsOneWidget);
  });
  testWidgets(
    'a link that arrives after the section closed is shown when it opens again',
    (t) async {
      t.view.physicalSize = const Size(1000, 1400);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      final answer = Completer<Object?>();
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read']),
        'GET /api/v1/calendar/feed-token': (_) => {'active': true},
        'POST /api/v1/calendar/feed-token': (_) => answer.future,
      });
      final shown = ValueNotifier(true);
      await t.pumpWidget(
        ProviderScope(
          overrides: [
            dioProvider.overrideWithValue(fakeDio(http)),
            initialSessionProvider.overrideWithValue(
              const Session(
                serverUrl: 'https://erp.example.com/',
                devUser: 'a@x',
              ),
            ),
          ],
          child: MaterialApp(
            locale: const Locale('en'),
            localizationsDelegates: [
              AppLocalizations.delegate,
              ...GlobalMaterialLocalizations.delegates,
            ],
            supportedLocales: AppLocalizations.supportedLocales,
            home: Scaffold(
              body: ValueListenableBuilder<bool>(
                valueListenable: shown,
                builder: (_, on, _) =>
                    on ? const CalendarFeedSection() : const SizedBox(),
              ),
            ),
          ),
        ),
      );
      await t.pumpAndSettle();
      await t.tap(find.byKey(const ValueKey('settings-feed-create')));
      await t.pump();
      // Closed while the new link is on its way.
      shown.value = false;
      await t.pump();
      answer.complete({
        'token': 'tcf_0123',
        'path': _path,
        'created_at': '2027-03-01T08:00:00Z',
      });
      await t.pumpAndSettle();
      shown.value = true;
      await t.pumpAndSettle();
      expect(find.text('https://erp.example.com$_path'), findsOneWidget);
      // Shown once: not again the time after.
      shown.value = false;
      await t.pumpAndSettle();
      shown.value = true;
      await t.pumpAndSettle();
      expect(find.text('https://erp.example.com$_path'), findsNothing);
    },
  );
  testWidgets('an administrator adds a room and takes one out of use', (
    t,
  ) async {
    t.view.physicalSize = const Size(1000, 2400);
    t.view.devicePixelRatio = 1;
    addTearDown(t.view.reset);
    var listFails = false;
    var list = <Map<String, Object?>>[
      {
        'id': 'r1',
        'name': 'Board room',
        'kind': 'room',
        'capacity': 12,
        'description': '',
        'active': true,
      },
    ];
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['calendar.read', 'users.admin']),
      'GET /api/v1/calendar/settings': (_) => _settings(),
      'GET /api/v1/calendar/feed-token': (_) => {'active': false},
      'GET /api/v1/calendar/microsoft-connection': (_) => {'connection': null},
      'GET /api/v1/calendar/google-connection': (_) => {'connection': null},
      // After the switch, the list cannot be read again: the switch still shows what was saved.
      'GET /api/v1/calendar/resources': (_) => listFails
          ? const FakeStatus(503, {
              'error': 'unavailable',
              'message': 'Try again later.',
            })
          : list,
      'POST /api/v1/calendar/resources': (b) {
        final m = b! as Map;
        final r = <String, Object?>{
          'id': 'r2',
          'name': m['name'],
          'kind': m['kind'],
          'capacity': m['capacity'],
          'description': '',
          'active': true,
        };
        list = [...list, r];
        return r;
      },
      'PATCH /api/v1/calendar/resources/r1': (b) {
        listFails = true;
        list = [
          {...list.first, 'active': (b! as Map)['active']},
          ...list.skip(1),
        ];
        return list.first;
      },
    });
    await t.pumpWidget(_app(http));
    await t.pumpAndSettle();
    expect(find.text('Board room'), findsOneWidget);
    expect(find.textContaining('12 seats'), findsOneWidget);
    final i = http.requests.indexOf('GET /api/v1/calendar/resources');
    expect(http.queries[i]['include_inactive'], true);

    await t.ensureVisible(find.byKey(const ValueKey('settings-resource-name')));
    await t.enterText(
      find.byKey(const ValueKey('settings-resource-name')),
      'Van',
    );
    await t.tap(find.byKey(const ValueKey('settings-resource-kind')));
    await t.pumpAndSettle();
    await t.tap(find.text('Vehicle').last);
    await t.pumpAndSettle();
    await t.tap(find.byKey(const ValueKey('settings-resource-add')));
    await t.pumpAndSettle();
    expect(http.bodies['POST /api/v1/calendar/resources'], {
      'name': 'Van',
      'kind': 'vehicle',
    });
    expect(find.text('Van'), findsOneWidget);

    await t.ensureVisible(find.byKey(const ValueKey('settings-resource-r1')));
    await t.tap(find.byKey(const ValueKey('settings-resource-r1')));
    await t.pumpAndSettle();
    expect(http.bodies['PATCH /api/v1/calendar/resources/r1'], {
      'active': false,
    });
    final tile = t.widget<SwitchListTile>(
      find.byKey(const ValueKey('settings-resource-r1')),
    );
    expect(tile.value, isFalse);
    expect(find.text('Try again later.'), findsOneWidget);
  });
}
