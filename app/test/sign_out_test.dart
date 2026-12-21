import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/app/sign_out.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/auth/sign_in_sessions.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'auth/fake_sign_in_session.dart';
import 'fake_http.dart';

const _withToken = Session(
  serverUrl: 'http://test',
  accessToken: 'staff-token',
);
const _devUser = Session(serverUrl: 'http://test', devUser: 'me@example.com');

final _withSignIn = Session(
  serverUrl: 'http://test',
  oidc: SignInProvider(
    issuer: Uri.parse('https://idp.example.com'),
    clientId: 'app',
    scopes: const ['openid'],
  ),
  oidcSubject: 'sub-1',
);

Future<ProviderContainer> _pump(
  WidgetTester tester,
  FakeHttp http,
  Session session, {
  FakeSignInSession? signIn,
}) async {
  final container = ProviderContainer(
    overrides: [
      dioProvider.overrideWithValue(fakeDio(http)),
      kvStoreProvider.overrideWithValue(MemoryKvStore()),
      initialSessionProvider.overrideWithValue(session),
      if (signIn != null)
        signInSessionsProvider.overrideWithValue(
          SignInSessions((_, _) => signIn),
        ),
    ],
  );
  addTearDown(container.dispose);
  await tester.pumpWidget(
    UncontrolledProviderScope(
      container: container,
      child: MaterialApp(
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(
          body: Consumer(
            builder: (context, ref, _) => Column(
              children: [
                TextButton(
                  onPressed: () => signOutAndWarn(context, ref),
                  child: const Text('out'),
                ),
                TextButton(
                  onPressed: () => signOutEverywhereAndWarn(context, ref),
                  child: const Text('everywhere'),
                ),
              ],
            ),
          ),
        ),
      ),
    ),
  );
  return container;
}

void main() {
  testWidgets('signing out revokes the token on the server first', (
    tester,
  ) async {
    final answer = Completer<Object?>();
    final http = FakeHttp({'DELETE /api/v1/me/session': (_) => answer.future});
    final c = await _pump(tester, http, _withToken);
    await tester.tap(find.text('out'));
    await tester.pumpAndSettle();
    expect(http.requests, ['DELETE /api/v1/me/session']);
    expect(
      c.read(sessionProvider).isSignedIn,
      isTrue,
      reason: 'the token is still there while the server revokes it',
    );
    answer.complete(null);
    await tester.pumpAndSettle();
    expect(c.read(sessionProvider).isSignedIn, isFalse);
  });

  testWidgets('closing the page while the server answers still signs out', (
    tester,
  ) async {
    final answer = Completer<Object?>();
    final http = FakeHttp({'DELETE /api/v1/me/session': (_) => answer.future});
    final c = await _pump(tester, http, _withToken);
    await tester.tap(find.text('out'));
    await tester.pumpAndSettle();
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: c,
        child: const MaterialApp(home: SizedBox()),
      ),
    );
    answer.complete(null);
    await tester.pumpAndSettle();
    expect(c.read(sessionProvider).isSignedIn, isFalse);
  });

  testWidgets(
    'switching environment while the server answers keeps the new one',
    (tester) async {
      final answer = Completer<Object?>();
      final http = FakeHttp({
        'DELETE /api/v1/me/session': (_) => answer.future,
      });
      final c = await _pump(tester, http, _withToken);
      await tester.tap(find.text('out'));
      await tester.pump();
      const other = Session(
        serverUrl: 'http://other',
        accessToken: 'other-token',
      );
      await c.read(sessionProvider.notifier).signIn(other);
      answer.complete(null);
      await tester.pumpAndSettle();
      expect(c.read(sessionProvider).accessToken, 'other-token');
    },
  );

  testWidgets(
    'signing in again with the same token while the server answers keeps that sign-in',
    (tester) async {
      final answer = Completer<Object?>();
      final http = FakeHttp({
        'DELETE /api/v1/me/session': (_) => answer.future,
      });
      final c = await _pump(tester, http, _withToken);
      await tester.tap(find.text('out'));
      await tester.pump();
      // A new session object with the very same server and token.
      await c
          .read(sessionProvider.notifier)
          .signIn(
            Session(serverUrl: 'http://test', accessToken: 'staff-token'),
          );
      answer.complete(null);
      await tester.pumpAndSettle();
      expect(c.read(sessionProvider).isSignedIn, isTrue);
    },
  );

  testWidgets(
    'pinning the company while the server answers still signs this sign-in out',
    (tester) async {
      final answer = Completer<Object?>();
      final http = FakeHttp({
        'DELETE /api/v1/me/sessions': (_) => answer.future,
      });
      final c = await _pump(tester, http, _withToken);
      await tester.tap(find.text('everywhere'));
      await tester.pumpAndSettle();
      await tester.tap(
        find.byKey(const ValueKey('sign-out-everywhere-confirm')),
      );
      await tester.pump();
      await c.read(sessionProvider.notifier).pinCompany('company-1');
      expect(c.read(sessionProvider).companyId, 'company-1');
      answer.complete(null);
      await tester.pumpAndSettle();
      expect(c.read(sessionProvider).isSignedIn, isFalse);
    },
  );

  testWidgets('signing out works when the server cannot revoke the token', (
    tester,
  ) async {
    final http = FakeHttp({
      'DELETE /api/v1/me/session': (_) =>
          const FakeStatus(503, {'error': 'unavailable', 'message': 'x'}),
    });
    final c = await _pump(tester, http, _withToken);
    await tester.tap(find.text('out'));
    await tester.pumpAndSettle();
    expect(http.requests, ['DELETE /api/v1/me/session']);
    expect(c.read(sessionProvider).isSignedIn, isFalse);
  });

  testWidgets('development sign-in has no token to revoke', (tester) async {
    final http = FakeHttp({});
    final c = await _pump(tester, http, _devUser);
    await tester.tap(find.text('out'));
    await tester.pumpAndSettle();
    expect(http.requests, isEmpty);
    expect(c.read(sessionProvider).isSignedIn, isFalse);
  });

  testWidgets('signing out everywhere asks first and then ends every token', (
    tester,
  ) async {
    final answer = Completer<Object?>();
    final http = FakeHttp({'DELETE /api/v1/me/sessions': (_) => answer.future});
    final c = await _pump(tester, http, _withToken);
    await tester.tap(find.text('everywhere'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cancel'));
    await tester.pumpAndSettle();
    expect(http.requests, isEmpty, reason: 'cancelled: nothing is sent');

    await tester.tap(find.text('everywhere'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('sign-out-everywhere-confirm')));
    await tester.pumpAndSettle();
    expect(http.requests, ['DELETE /api/v1/me/sessions']);
    expect(c.read(sessionProvider).isSignedIn, isTrue);
    answer.complete(null);
    await tester.pumpAndSettle();
    expect(c.read(sessionProvider).isSignedIn, isFalse);
  });

  testWidgets('when the server cannot sign out everywhere, this device stays '
      'signed in and is told', (tester) async {
    final http = FakeHttp({
      'DELETE /api/v1/me/sessions': (_) => const FakeStatus(503, {
        'error': 'unavailable',
        'message': 'Try again later.',
      }),
    });
    final c = await _pump(tester, http, _withToken);
    await tester.tap(find.text('everywhere'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('sign-out-everywhere-confirm')));
    await tester.pumpAndSettle();
    expect(c.read(sessionProvider).isSignedIn, isTrue);
    expect(find.textContaining('Could not confirm'), findsOneWidget);
  });

  for (final everywhere in [false, true]) {
    final how = everywhere ? 'everywhere' : 'out';
    Future<void> signOut(WidgetTester tester) async {
      await tester.tap(find.text(how));
      await tester.pumpAndSettle();
      if (everywhere) {
        await tester.tap(
          find.byKey(const ValueKey('sign-out-everywhere-confirm')),
        );
        await tester.pumpAndSettle();
      }
    }

    testWidgets('signing $how ends an interactive sign-in at the provider '
        'before the login page shows', (tester) async {
      final signIn = FakeSignInSession();
      final http = FakeHttp({
        'DELETE /api/v1/me/session': (_) => null,
        'DELETE /api/v1/me/sessions': (_) => null,
      });
      final c = await _pump(tester, http, _withSignIn, signIn: signIn);
      bool? stillSignedIn;
      signIn.onSignOut = () =>
          stillSignedIn = c.read(sessionProvider).isSignedIn;
      await signOut(tester);
      expect(signIn.signOuts, 1);
      expect(stillSignedIn, isTrue);
      expect(c.read(sessionProvider).isSignedIn, isFalse);
      expect(find.textContaining('could not forget the sign-in'), findsNothing);
    });

    testWidgets('signing $how warns when the device did not confirm the '
        'tokens are gone', (tester) async {
      final signIn = FakeSignInSession()
        ..signOutResult = const SignOutResult(removedFromDevice: false);
      final http = FakeHttp({
        'DELETE /api/v1/me/session': (_) => null,
        'DELETE /api/v1/me/sessions': (_) => null,
      });
      final c = await _pump(tester, http, _withSignIn, signIn: signIn);
      await signOut(tester);
      expect(c.read(sessionProvider).isSignedIn, isFalse);
      expect(
        find.textContaining('could not forget the sign-in'),
        findsOneWidget,
      );
    });
  }
}
