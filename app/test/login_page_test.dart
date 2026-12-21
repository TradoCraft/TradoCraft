import 'dart:async';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/profile.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/auth/sign_in_sessions.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/login/login_page.dart';
import 'package:tradocraft_app/features/login/sign_in_providers.dart';
import 'package:tradocraft_app/features/setup/setup_api.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'auth/fake_sign_in_session.dart';

/// A store that answers reads only after [release], so the remembered user arrives late.
class _LateStore extends MemoryKvStore {
  final _gate = Completer<void>();
  void release() => _gate.complete();

  @override
  Future<String?> get(String key) async {
    final v = await super.get(key);
    await _gate.future;
    return v;
  }
}

void main() {
  group('interactive sign-in', interactiveSignInTests);
  Future<_LateStore> pump(WidgetTester tester) async {
    final store = _LateStore()..data[SessionStore.lastDevUserKey] = 'admin@x.y';
    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          profileProvider.overrideWithValue('admin'),
          kvStoreProvider.overrideWithValue(store),
          setupStatusProvider.overrideWithValue(
            (_) async => throw Exception('offline'),
          ),
        ],
        child: const MaterialApp(
          locale: Locale('en'),
          localizationsDelegates: [
            AppLocalizations.delegate,
            ...GlobalMaterialLocalizations.delegates,
          ],
          supportedLocales: AppLocalizations.supportedLocales,
          home: LoginPage(),
        ),
      ),
    );
    await tester.pump();
    return store;
  }

  testWidgets('the remembered user fills the field when it was not touched', (
    tester,
  ) async {
    final store = await pump(tester);
    store.release();
    await tester.pumpAndSettle();
    expect(find.text('admin@x.y'), findsOneWidget);
  });

  testWidgets('typing the default user back still counts as an edit', (
    tester,
  ) async {
    final store = await pump(tester);
    final field = find.widgetWithText(TextField, 'sales@example.com');
    await tester.enterText(field, 'other@x.y');
    await tester.enterText(
      find.widgetWithText(TextField, 'other@x.y'),
      'sales@example.com',
    );
    store.release();
    await tester.pumpAndSettle();
    expect(find.text('sales@example.com'), findsOneWidget);
    expect(find.text('admin@x.y'), findsNothing);
  });

  testWidgets('a token is never sent in clear text to another computer', (
    tester,
  ) async {
    final store = await pump(tester);
    store.release();
    await tester.pumpAndSettle();
    await tester.enterText(
      find.widgetWithText(TextField, 'Server'),
      'http://erp.example.com',
    );
    await tester.tap(find.text('Access token'));
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField).last, 'secret-token');
    await tester.tap(find.widgetWithText(FilledButton, 'Sign in'));
    await tester.pumpAndSettle();
    expect(find.textContaining('not sent over an unencrypted'), findsOneWidget);
  });
}

/// The interactive sign-in on the login page (ADR 0053, phase 3).
void interactiveSignInTests() {
  /// Lets the flow run; the waiting spinner never settles, so pump a fixed number of frames.
  Future<void> settle(WidgetTester tester) async {
    for (var i = 0; i < 5; i++) {
      await tester.pump(const Duration(milliseconds: 50));
    }
  }

  final provider = SignInProvider(
    issuer: Uri.parse('https://idp.example.com'),
    clientId: 'app',
    scopes: const ['openid'],
  );

  Future<(ProviderContainer, FakeSignInSession)> pump(
    WidgetTester tester, {
    String server = 'https://erp.example.com',
    Future<String> Function(Session, SignInSessions)? probe,
    SignedOutCause? cause,
  }) async {
    final fake = FakeSignInSession(
      url: Uri.parse('https://idp.example.com/authorize?x=1'),
    );
    final container = ProviderContainer(
      overrides: [
        initialSessionProvider.overrideWithValue(Session(serverUrl: server)),
        kvStoreProvider.overrideWithValue(MemoryKvStore()),
        setupStatusProvider.overrideWithValue(
          (_) async => throw Exception('offline'),
        ),
        interactiveSignInAvailableProvider.overrideWithValue(true),
        signInOptionsProvider.overrideWithValue(
          (_) async => [SignInOption(name: 'Entra', provider: provider)],
        ),
        signInSessionsProvider.overrideWithValue(
          SignInSessions((_, _) => fake),
        ),
        signInProbeProvider.overrideWithValue(probe ?? (_, _) async => 'co-1'),
      ],
    );
    addTearDown(container.dispose);
    if (cause != null) {
      container.read(signedOutCauseProvider.notifier).set(cause);
    }
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const MaterialApp(
          locale: Locale('en'),
          localizationsDelegates: [
            AppLocalizations.delegate,
            ...GlobalMaterialLocalizations.delegates,
          ],
          supportedLocales: AppLocalizations.supportedLocales,
          home: LoginPage(),
        ),
      ),
    );
    await tester.pumpAndSettle();
    return (container, fake);
  }

  final button = find.widgetWithText(FilledButton, 'Sign in with Entra');

  testWidgets('a provider of the server gets a button; signing in stores who', (
    tester,
  ) async {
    final (container, fake) = await pump(tester, cause: SignedOutCause.expired);
    expect(find.byKey(const ValueKey('login-expired')), findsOneWidget);
    await tester.tap(button);
    await settle(tester);
    expect(find.textContaining('Continue in your browser'), findsOneWidget);
    final copy = find.byKey(const ValueKey('login-copy-link'));
    expect(tester.widget<TextButton>(copy).onPressed, isNotNull);

    fake.finish('sub-1');
    await settle(tester);
    final s = container.read(sessionProvider);
    expect(s.oidc, provider);
    expect(s.oidcSubject, 'sub-1');
    expect(s.companyId, 'co-1');
    expect(s.serverUrl, 'https://erp.example.com');
    expect(container.read(signedOutCauseProvider), isNull);
  });

  testWidgets('cancel ends the wait without an error', (tester) async {
    final (container, _) = await pump(tester);
    await tester.tap(button);
    await settle(tester);
    final cancel = find.byKey(const ValueKey('login-cancel-sign-in'));
    await tester.ensureVisible(cancel);
    await tester.tap(cancel);
    await settle(tester);
    expect(find.textContaining('Continue in your browser'), findsNothing);
    expect(button, findsOneWidget);
    expect(find.textContaining('refused'), findsNothing);
    expect(container.read(sessionProvider).isSignedIn, isFalse);
  });

  testWidgets('no answer from the browser is explained', (tester) async {
    final (_, fake) = await pump(tester);
    await tester.tap(button);
    await settle(tester);
    fake.fail(SignInFailure.noBrowserAnswer);
    await settle(tester);
    expect(find.textContaining('No answer came back'), findsOneWidget);
  });

  testWidgets('a person the server refuses keeps no tokens on the device', (
    tester,
  ) async {
    final (container, fake) = await pump(
      tester,
      probe: (_, _) async => throw Exception('forbidden'),
    );
    await tester.tap(button);
    await settle(tester);
    fake.finish('sub-1');
    await settle(tester);
    expect(fake.signOuts, 1);
    expect(container.read(sessionProvider).isSignedIn, isFalse);
    expect(find.textContaining('forbidden'), findsOneWidget);
  });

  testWidgets('cancel while the server is asked signs nobody in', (
    tester,
  ) async {
    final answer = Completer<String>();
    final (container, fake) = await pump(
      tester,
      probe: (_, _) => answer.future,
    );
    await tester.tap(button);
    await settle(tester);
    fake.finish('sub-1');
    await settle(tester);
    final cancel = find.byKey(const ValueKey('login-cancel-sign-in'));
    await tester.ensureVisible(cancel);
    await tester.tap(cancel);
    answer.complete('co-1');
    await settle(tester);
    expect(container.read(sessionProvider).isSignedIn, isFalse);
    expect(fake.signOuts, 1, reason: 'the tokens of the attempt are dropped');
    expect(find.textContaining('Continue in your browser'), findsNothing);
    expect(button, findsOneWidget);
  });

  testWidgets('a refused person is warned when the device kept the tokens', (
    tester,
  ) async {
    final (_, fake) = await pump(
      tester,
      probe: (_, _) async => throw Exception('forbidden'),
    );
    fake.signOutResult = const SignOutResult(removedFromDevice: false);
    await tester.tap(button);
    await settle(tester);
    fake.finish('sub-1');
    await settle(tester);
    expect(find.byKey(const ValueKey('login-not-forgotten')), findsOneWidget);
  });

  testWidgets('a sign-out the device did not confirm is shown until the '
      'next sign-in', (tester) async {
    final (container, fake) = await pump(tester);
    container.read(notForgottenNoticeProvider).value = true;
    await tester.pump();
    final notice = find.byKey(const ValueKey('login-not-forgotten'));
    expect(notice, findsOneWidget);
    await tester.tap(button);
    await settle(tester);
    fake.finish('sub-1');
    await settle(tester);
    expect(container.read(sessionProvider).isSignedIn, isTrue);
    expect(container.read(notForgottenNoticeProvider).value, isFalse);
  });

  testWidgets('tokens are never sent in clear text to another computer', (
    tester,
  ) async {
    final (_, fake) = await pump(tester, server: 'http://erp.example.com');
    await tester.tap(button);
    await settle(tester);
    expect(find.textContaining('not sent over an unencrypted'), findsOneWidget);
    expect(fake.signIns, 0);
  });
}
