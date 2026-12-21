import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/auth/sign_in_sessions.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';

import 'auth/fake_sign_in_session.dart';

/// When the provider ends an interactive sign-in, the app signs out on its own (ADR 0053).
void main() {
  final signedIn = Session(
    serverUrl: 'http://test',
    oidc: SignInProvider(
      issuer: Uri.parse('https://idp.example.com'),
      clientId: 'app',
      scopes: const ['openid'],
    ),
    oidcSubject: 'sub-1',
  );

  Future<(ProviderContainer, FakeSignInSession)> expire({
    bool removed = true,
  }) async {
    final signIn = FakeSignInSession()
      ..bearerError = const SignedOutException(SignedOutCause.expired)
      ..signOutResult = SignOutResult(removedFromDevice: removed);
    final c = ProviderContainer(
      overrides: [
        initialSessionProvider.overrideWithValue(signedIn),
        kvStoreProvider.overrideWithValue(MemoryKvStore()),
        signInSessionsProvider.overrideWithValue(
          SignInSessions((_, _) => signIn),
        ),
      ],
    );
    addTearDown(c.dispose);
    await expectLater(
      c.read(dioProvider).get<Object?>('/api/v1/me'),
      throwsA(isA<DioException>()),
    );
    await pumpEventQueue();
    return (c, signIn);
  }

  test(
    'the session at the provider is ended before the login page shows',
    () async {
      final signIn = FakeSignInSession()
        ..bearerError = const SignedOutException(SignedOutCause.expired);
      final c = ProviderContainer(
        overrides: [
          initialSessionProvider.overrideWithValue(signedIn),
          kvStoreProvider.overrideWithValue(MemoryKvStore()),
          signInSessionsProvider.overrideWithValue(
            SignInSessions((_, _) => signIn),
          ),
        ],
      );
      addTearDown(c.dispose);
      bool? stillSignedIn;
      signIn.onSignOut = () =>
          stillSignedIn = c.read(sessionProvider).isSignedIn;
      await expectLater(
        c.read(dioProvider).get<Object?>('/api/v1/me'),
        throwsA(isA<DioException>()),
      );
      await pumpEventQueue();
      expect(signIn.signOuts, 1);
      expect(stillSignedIn, isTrue);
      expect(c.read(sessionProvider).isSignedIn, isFalse);
      expect(c.read(signedOutCauseProvider), SignedOutCause.expired);
    },
  );

  test('a removal the device confirmed shows no warning', () async {
    final (c, _) = await expire();
    expect(c.read(notForgottenNoticeProvider).value, isFalse);
  });

  test('a removal the device did not confirm is reported', () async {
    final (c, _) = await expire(removed: false);
    expect(c.read(sessionProvider).isSignedIn, isFalse);
    expect(c.read(notForgottenNoticeProvider).value, isTrue);
  });
}
