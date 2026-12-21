import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../app/profile.dart';
import 'oidc_sign_in_session.dart';
import 'sign_in_session.dart';
import 'token_store.dart';

/// The redirect URI of the interactive sign-in on this platform (ADR 0053): the loopback listener
/// on any free port on Linux and Windows, the custom scheme on Android (`oidcRedirectScheme` in
/// `android/app/build.gradle.kts`). Null where the sign-in is not available yet (web, iOS, macOS).
Uri? signInRedirectUri() {
  if (kIsWeb) return null;
  return switch (defaultTargetPlatform) {
    TargetPlatform.linux ||
    TargetPlatform.windows => Uri.parse('http://127.0.0.1:0/callback'),
    TargetPlatform.android => Uri.parse('be.tradocraft.app:/oauth2redirect'),
    _ => null,
  };
}

typedef SignInSessionFactory = SignInSession Function(
  SignInProvider provider,
  String key,
);

/// One [SignInSession] per server and provider, for the whole app: the HTTP layer, the sign-in
/// screen and sign-out share it. Sessions are created on first use and restored from the secure
/// store once.
class SignInSessions {
  SignInSessions(this._create);

  /// Sessions on the platform's secure store; [namespace] (the profile) keeps profiles apart.
  factory SignInSessions.platform({
    String namespace = '',
    void Function()? onMemoryFallback,
  }) {
    final platform = SecureTokenPlatform();
    return SignInSessions((provider, key) {
      final redirect = signInRedirectUri();
      if (redirect == null) {
        throw UnsupportedError('interactive sign-in is not available here');
      }
      return OidcSignInSession(
        provider: provider,
        tokens: TokenStore(
          platform,
          '$namespace/$key',
          onMemoryFallback: (_) => onMemoryFallback?.call(),
        ),
        redirectUri: redirect,
        managerId: key,
      );
    });
  }

  final SignInSessionFactory _create;
  final Map<String, SignInSession> _sessions = {};
  final Map<String, SignInProvider> _providers = {};
  final Map<String, Future<SignInSession>> _restored = {};

  /// The session key: one per server and provider (two environments on different servers that use
  /// the same provider sign in separately).
  static String keyOf(String serverUrl, SignInProvider provider) => base64Url
      .encode(utf8.encode('$serverUrl ${provider.issuer} ${provider.clientId}'))
      .replaceAll('=', '');

  /// The session, created if needed but not restored (for a new sign-in). When the server now
  /// describes the provider differently (other scopes or `token_use`), the session is made again
  /// for the new settings: on the same stored tokens, which it restores once more.
  SignInSession sessionFor(String serverUrl, SignInProvider provider) {
    final key = keyOf(serverUrl, provider);
    final existing = _sessions[key];
    if (existing != null && _providers[key] == provider) return existing;
    if (existing != null) {
      _restored.remove(key);
      unawaited(existing.dispose());
    }
    _providers[key] = provider;
    return _sessions[key] = _create(provider, key);
  }

  /// The session with its stored tokens read (once per run).
  Future<SignInSession> restored(String serverUrl, SignInProvider provider) {
    final s = sessionFor(serverUrl, provider);
    final key = keyOf(serverUrl, provider);
    return _restored[key] ??= () async {
      await s.restore();
      return s;
    }();
  }

  /// After an interactive sign-in the session is current: no restore is needed any more.
  void markRestored(String serverUrl, SignInProvider provider) {
    final key = keyOf(serverUrl, provider);
    _restored[key] = Future.value(sessionFor(serverUrl, provider));
  }
}

/// Why the last interactive sign-in ended without the user signing out (shown on the sign-in
/// screen); null once someone signs in again.
class SignedOutCauseNotifier extends Notifier<SignedOutCause?> {
  @override
  SignedOutCause? build() => null;

  void set(SignedOutCause? cause) => state = cause;
}

final signedOutCauseProvider =
    NotifierProvider<SignedOutCauseNotifier, SignedOutCause?>(
      SignedOutCauseNotifier.new,
    );

/// Called when the token store falls back to memory; the app shows a one-time notice.
final memoryFallbackNoticeProvider = Provider<ValueNotifier<bool>>(
  (ref) => ValueNotifier(false),
);

/// Set when a sign-in ended without the user signing out (the provider ended it) and this device
/// could not confirm that its tokens are gone; the sign-in screen says so. Cleared by the next
/// sign-in, which replaces whatever is stored.
final notForgottenNoticeProvider = Provider<ValueNotifier<bool>>(
  (ref) => ValueNotifier(false),
);

final signInSessionsProvider = Provider<SignInSessions>((ref) {
  final notice = ref.read(memoryFallbackNoticeProvider);
  return SignInSessions.platform(
    namespace: ref.read(profileProvider) ?? '',
    onMemoryFallback: () => notice.value = true,
  );
});
