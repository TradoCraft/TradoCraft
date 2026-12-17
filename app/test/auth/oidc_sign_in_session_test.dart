import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:oidc/oidc.dart';
import 'package:oidc_linux/oidc_linux.dart';
import 'package:tradocraft_app/auth/oidc_sign_in_session.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/auth/token_store.dart';

import 'fake_oidc_provider.dart';
import 'fake_token_platform.dart';

void main() {
  setUpAll(() {
    // The desktop loopback flow, as on Linux and Windows.
    OidcPlatform.instance = OidcLinux();
  });

  late FakeOidcProvider op;
  late FakeTokenPlatform platform;
  final sessions = <OidcSignInSession>[];

  setUp(() async {
    op = await FakeOidcProvider.start();
    platform = FakeTokenPlatform();
  });

  tearDown(() async {
    for (final s in sessions) {
      await s.dispose();
    }
    sessions.clear();
    await op.close();
  });

  OidcSignInSession session({
    TokenUse use = TokenUse.idToken,
    Duration flowTimeout = const Duration(seconds: 20),
    Duration revocationTimeout = const Duration(seconds: 10),
    TokenStore? tokens,
  }) {
    final s = OidcSignInSession(
      provider: SignInProvider(
        issuer: op.issuer,
        clientId: FakeOidcProvider.clientId,
        scopes: const ['openid', 'email', 'offline_access'],
        tokenUse: use,
      ),
      tokens: tokens ?? TokenStore(platform, 'env-1/op'),
      redirectUri: Uri.parse('http://127.0.0.1:0/callback'),
      managerId: 'env-1/op',
      flowTimeout: flowTimeout,
      revocationTimeout: revocationTimeout,
    );
    sessions.add(s);
    return s;
  }

  Future<bool> browser(Uri url) async {
    unawaited(FakeOidcProvider.browse(url));
    return true;
  }

  Map<String, Object?> claims(String jwt) => JoseClaimsReader.of(jwt);

  test(
    'signs in with code and PKCE and sends the ID token by default',
    () async {
      final s = session();
      await s.restore();
      expect(s.state, isA<SignedOut>());
      await s.signIn(present: browser);
      final state = s.state as SignedIn;
      expect(state.subject, 'user-1');
      expect(state.email, 'alice@example.test');
      final token = await s.bearerToken();
      expect(claims(token)['aud'], FakeOidcProvider.clientId);
      expect(op.refreshRequests, 0);
    },
  );

  test('sends the access token when the provider says so', () async {
    final s = session(use: TokenUse.accessToken);
    await s.restore();
    await s.signIn(present: browser);
    expect(claims(await s.bearerToken())['aud'], contains('account'));
  });

  test('a restart restores the session without a new sign-in', () async {
    final first = session();
    await first.restore();
    await first.signIn(present: browser);
    final before = await first.bearerToken();
    await first.dispose();
    sessions.remove(first);

    final next = session();
    await next.restore();
    expect(next.state, isA<SignedIn>());
    expect(await next.bearerToken(), before);
  });

  test('renews when the token expires within the margin; parallel calls share one renewal', () async {
    op.tokenLifetime = const Duration(seconds: 60); // within the 120 s margin
    final s = session();
    await s.restore();
    await s.signIn(present: browser);
    final first = await s.bearerToken(minValidity: Duration.zero);
    final renewed = await Future.wait(List.generate(8, (_) => s.bearerToken()));
    expect(op.refreshRequests, 1);
    expect(renewed.toSet(), hasLength(1));
    expect(renewed.first, isNot(first));
    // The rotated refresh token was stored before it was used.
    expect(platform.data.values.any((v) => v.contains('"rt-')), isTrue);
  });

  test(
    'a revoked session signs out with the cause and clears the stored tokens',
    () async {
      op.tokenLifetime = const Duration(seconds: 60);
      final s = session();
      await s.restore();
      await s.signIn(present: browser);
      op.revokeAll();
      await expectLater(
        s.bearerToken(),
        throwsA(
          isA<SignedOutException>().having(
            (e) => e.cause,
            'cause',
            SignedOutCause.expired,
          ),
        ),
      );
      expect((s.state as SignedOut).cause, SignedOutCause.expired);
      expect(platform.data.containsKey('tradocraft.oidc:env-1/op'), isFalse);
      await expectLater(s.bearerToken(), throwsA(isA<SignedOutException>()));
    },
  );

  test('an unreachable provider keeps the session and backs off', () async {
    op.tokenLifetime = const Duration(seconds: 60);
    final s = session();
    await s.restore();
    await s.signIn(present: browser);
    op.tokenStatus = 503;
    await expectLater(
      s.bearerToken(),
      throwsA(isA<IdentityProviderUnreachable>()),
    );
    final requests = op.tokenRequests;
    // Within the back-off: no new request.
    await expectLater(
      s.bearerToken(),
      throwsA(isA<IdentityProviderUnreachable>()),
    );
    expect(op.tokenRequests, requests);
    expect(s.state, isA<SignedIn>());
    op.tokenStatus = null;
    await Future<void>.delayed(const Duration(milliseconds: 1100));
    expect(await s.bearerToken(), isNotEmpty);
  });

  test(
    'ID token use: a renewal without a new ID token ends the session',
    () async {
      op.tokenLifetime = const Duration(seconds: 60);
      op.omitIdTokenOnRefresh = true;
      final s = session();
      await s.restore();
      await s.signIn(present: browser);
      await expectLater(s.bearerToken(), throwsA(isA<SignedOutException>()));
      expect((s.state as SignedOut).cause, SignedOutCause.expired);
    },
  );

  test(
    'sign-out: local first, then revocation, and the end-session URL',
    () async {
      final s = session();
      await s.restore();
      await s.signIn(present: browser);
      final idToken = await s.bearerToken();
      final result = await s.signOut();
      expect(s.state, isA<SignedOut>());
      expect(result.removedFromDevice, isTrue);
      expect(platform.data.containsKey('tradocraft.oidc:env-1/op'), isFalse);
      expect(op.revoked.single, startsWith('rt-'));
      expect(result.endSessionUrl!.path, endsWith('/logout'));
      expect(result.endSessionUrl!.queryParameters['id_token_hint'], idToken);

      final next = session();
      await next.restore();
      expect(next.state, isA<SignedOut>());
    },
  );

  test('cancel ends a pending sign-in', () async {
    final s = session();
    await s.restore();
    final seen = Completer<Uri>();
    final pending = s.signIn(
      present: (url) async {
        seen.complete(url);
        return true; // the user never finishes in the browser
      },
    );
    await seen.future;
    s.cancelSignIn();
    await expectLater(
      pending,
      throwsA(
        isA<SignInException>().having(
          (e) => e.failure,
          'failure',
          SignInFailure.cancelled,
        ),
      ),
    );
    expect(s.state, isA<SignedOut>());
  });

  test('no browser: the URL is shown and the flow keeps waiting', () async {
    final s = session();
    await s.restore();
    final shown = Completer<Uri>();
    final sub = s.states.listen((st) {
      if (st is SigningIn && st.url != null && !shown.isCompleted) {
        shown.complete(st.url);
      }
    });
    final pending = s.signIn(present: (_) async => false);
    // The user copies the URL into a browser on this machine.
    await FakeOidcProvider.browse(await shown.future);
    await pending;
    expect(s.state, isA<SignedIn>());
    await sub.cancel();
  });

  test('no answer from the browser ends with a clear failure', () async {
    final s = session(flowTimeout: const Duration(seconds: 1));
    await s.restore();
    await expectLater(
      s.signIn(present: (_) async => true),
      throwsA(
        isA<SignInException>().having(
          (e) => e.failure,
          'failure',
          SignInFailure.noBrowserAnswer,
        ),
      ),
    );
    expect(s.state, isA<SignedOut>());
  });

  const record = 'tradocraft.oidc:env-1/op';
  final cancelled = throwsA(
    isA<SignInException>().having(
      (e) => e.failure,
      'failure',
      SignInFailure.cancelled,
    ),
  );

  /// Signs in, ends the run, and waits until the stored ID token has expired.
  Future<void> signInThenExpire() async {
    op.tokenLifetime = const Duration(seconds: 2);
    final first = session();
    await first.restore();
    await first.signIn(present: browser);
    await first.dispose();
    sessions.remove(first);
    await Future<void>.delayed(const Duration(seconds: 3));
  }

  test(
    'a provider that is down at start keeps the stored session and retries',
    () async {
      await signInThenExpire();
      op.tokenStatus = 503;
      final s = session();
      await s.restore();
      expect(s.state, isA<SignedIn>());
      // Only what the stored record tells without the provider.
      expect((s.state as SignedIn).email, isNull);
      expect(platform.data.containsKey(record), isTrue);
      await expectLater(
        s.bearerToken(),
        throwsA(isA<IdentityProviderUnreachable>()),
      );
      op.tokenStatus = null;
      await Future<void>.delayed(const Duration(milliseconds: 1100));
      expect(await s.bearerToken(), isNotEmpty);
      // The recovered user replaces it.
      expect((s.state as SignedIn).email, 'alice@example.test');
    },
  );

  test(
    'an ID token kept by the renewal at start is not used as the bearer token',
    () async {
      op.idTokenLifetime = const Duration(minutes: 10);
      await signInThenExpire();
      // The start-up renewal answers without an ID token: the package keeps the old one, which is
      // still valid for minutes.
      op.omitIdTokenOnRefresh = true;
      final s = session();
      await s.restore();
      // Ends the session even when another renewal would only fail transiently.
      op.tokenStatus = 503;
      await expectLater(
        s.bearerToken(),
        throwsA(
          isA<SignedOutException>().having(
            (e) => e.cause,
            'cause',
            SignedOutCause.expired,
          ),
        ),
      );
      expect((s.state as SignedOut).cause, SignedOutCause.expired);
    },
  );

  test(
    'a session the provider ended while the app was closed is removed at start',
    () async {
      await signInThenExpire();
      op.revokeAll();
      final s = session();
      await s.restore();
      expect((s.state as SignedOut).cause, SignedOutCause.expired);
      expect(platform.data.containsKey(record), isFalse);
    },
  );

  test('cancel works while the provider is slow to answer', () async {
    final s = session();
    await s.restore();
    op.holdDiscovery = Completer<void>();
    final pending = s.signIn(present: browser);
    await op.discoveryHeld.future;
    s.cancelSignIn();
    await expectLater(pending.timeout(const Duration(seconds: 5)), cancelled);
    expect(s.state, isA<SignedOut>());
    op.holdDiscovery!.complete();
  });

  test(
    'a login finished in the browser after a cancel stores nothing',
    () async {
      final s = session();
      await s.restore();
      final seen = Completer<Uri>();
      final pending = s.signIn(
        present: (url) async {
          seen.complete(url);
          return true;
        },
      );
      final url = await seen.future;
      s.cancelSignIn();
      await expectLater(pending, cancelled);
      // The user completes the login in the browser anyway.
      await FakeOidcProvider.browse(url);
      for (var i = 0; i < 50 && op.tokenRequests == 0; i++) {
        await Future<void>.delayed(const Duration(milliseconds: 20));
      }
      expect(op.tokenRequests, 1);
      await Future<void>.delayed(const Duration(milliseconds: 200));
      expect(s.state, isA<SignedOut>());
      expect(platform.data.containsKey(record), isFalse);
      final next = session();
      await next.restore();
      expect(next.state, isA<SignedOut>());
    },
  );

  test('a sign-out during start-up is not undone by it', () async {
    final first = session();
    await first.restore();
    await first.signIn(present: browser);
    await first.dispose();
    sessions.remove(first);

    final s = session();
    op.holdDiscovery = Completer<void>();
    final restoring = s.restore();
    await op.discoveryHeld.future;
    await s.signOut();
    // The provider turns out to be down: that must not bring the stored session back.
    op.discoveryStatus = 503;
    op.holdDiscovery!.complete();
    await restoring;
    expect((s.state as SignedOut).cause, SignedOutCause.none);
    expect(platform.data.containsKey(record), isFalse);
  });

  test('sign-out does not wait for a revocation that never answers', () async {
    final s = session(revocationTimeout: const Duration(milliseconds: 300));
    await s.restore();
    await s.signIn(present: browser);
    op.holdRevocation = Completer<void>();
    final result = await s.signOut().timeout(const Duration(seconds: 5));
    expect(result.removedFromDevice, isTrue);
    expect(result.endSessionUrl, isNotNull);
    op.holdRevocation!.complete();
  });

  for (final discoveryFails in [true, false]) {
    test('a start-up that ends late leaves a newer sign-in alone '
        '(discovery ${discoveryFails ? 'fails' : 'answers'})', () async {
      final first = session();
      await first.restore();
      await first.signIn(present: browser);
      await first.dispose();
      sessions.remove(first);

      final s = session();
      // The restore's discovery waits; the sign-in's own discovery answers at once.
      final hold = op.holdNextDiscovery = Completer<void>();
      if (discoveryFails) op.failDiscoveries = 1;
      final restoring = s.restore();
      // The restore's request took the hold, so the sign-in's discovery answers.
      await op.discoveryHeld.future;
      op.subject = 'user-2';
      await s.signIn(present: browser);
      hold.complete();
      await restoring;
      expect((s.state as SignedIn).subject, 'user-2');
      expect(claims(await s.bearerToken())['sub'], 'user-2');
    });
  }

  test('a cancel while the tokens are being saved removes them', () async {
    final s = session();
    await s.restore();
    platform.holdRecordWrites = Completer<void>();
    final pending = s.signIn(present: browser);
    await platform.recordWriteHeld.future;
    s.cancelSignIn();
    platform.holdRecordWrites!.complete();
    await expectLater(pending, cancelled);
    expect(platform.data.containsKey(record), isFalse);
    final next = session();
    await next.restore();
    expect(next.state, isA<SignedOut>());
  });

  test('a sign-in whose save fails still removes the tokens of one cancelled while saving', () async {
    final store = _WatchedTokenStore(platform, 'env-1/op');
    final s = session(tokens: store);
    await s.restore();
    final firstWrite = platform.holdRecordWrites = Completer<void>();
    final first = s.signIn(present: browser);
    await platform.recordWriteHeld.future;
    s.cancelSignIn();
    platform.holdRecordWrites = null;
    // The next sign-in commits while the cancelled one's write is still pending...
    op.subject = 'user-2';
    final committing = store.nextInvalidate();
    final second = s.signIn(present: browser);
    await committing;
    // ...and its own record write fails once the cancelled write has landed.
    platform.failNextRecordWrite = Exception('keyring gone');
    firstWrite.complete();
    await expectLater(first, cancelled);
    await second;
    expect(s.state, isA<SignedIn>());
    expect(platform.data.containsKey(record), isFalse);
    final next = session();
    await next.restore();
    expect(next.state, isA<SignedOut>());
  });

  test(
    'a sign-in started while the replaced manager is being disposed is adopted',
    () async {
      final s = session();
      await s.restore();
      await s.signIn(present: browser);
      op.subject = 'user-2';
      // Returns once its manager is adopted; the replaced one is still being disposed.
      await s.signIn(present: browser);
      op.subject = 'user-3';
      await s.signIn(present: browser);
      expect((s.state as SignedIn).subject, 'user-3');
      expect(claims(await s.bearerToken())['sub'], 'user-3');
      // And a restart restores the last one.
      final next = session();
      await next.restore();
      expect((next.state as SignedIn).subject, 'user-3');
    },
  );

  test('a cancel after the sign-in finished changes nothing', () async {
    op.tokenLifetime = const Duration(seconds: 60); // renewed on the next call
    final s = session();
    await s.restore();
    await s.signIn(present: browser);
    final saved = platform.data[record];
    // A page that closes after the sign-in cancels "its" sign-in.
    s.cancelSignIn();
    expect(s.state, isA<SignedIn>());
    expect(await s.bearerToken(), isNotEmpty);
    // The renewal's rotated refresh token was stored.
    expect(platform.data[record], isNot(saved));
  });
}

/// Tells a test when the session ends a generation.
class _WatchedTokenStore extends TokenStore {
  _WatchedTokenStore(super.platform, super.key);

  Completer<void>? _next;

  /// Completes when [invalidate] is next called.
  Future<void> nextInvalidate() => (_next = Completer<void>()).future;

  @override
  Future<bool> invalidate() {
    _next?.complete();
    _next = null;
    return super.invalidate();
  }
}
