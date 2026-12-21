import 'dart:convert';

import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../auth/sign_in_session.dart' show SignInProvider;
import '../features/field/offline/kv_store.dart';
import '../features/products/product_thumb.dart' show clearProductThumbCache;
import 'secret_store.dart' show SecureKvStore;
import 'shortcuts/actions.dart' show ShortcutBindings;

/// Connection and identity of the signed-in user.
///
/// Three modes:
/// * development: the API runs with AUTH_MODE=dev and trusts the `X-Dev-User` e-mail;
/// * pasted token: an OpenID Connect token is sent as `Authorization: Bearer`;
/// * interactive sign-in (ADR 0053): [oidc] names the provider; the token lives in the sign-in
///   session (`app/lib/auth/`), which the HTTP layer asks for it on every request.
class Session {
  const Session({
    required this.serverUrl,
    this.devUser,
    this.accessToken,
    this.companyId,
    this.oidc,
    this.oidcSubject,
  });

  final String serverUrl;
  final String? devUser;
  final String? accessToken;
  final String? companyId;

  /// The provider of an interactive sign-in.
  final SignInProvider? oidc;

  /// The `sub` of the person signed in through [oidc].
  final String? oidcSubject;

  bool get isSignedIn =>
      (devUser?.isNotEmpty ?? false) ||
      (accessToken?.isNotEmpty ?? false) ||
      oidc != null;

  /// Signed in with a bearer token (pasted or from the interactive sign-in), which the server can
  /// revoke (ADR 0111, ADR 0117).
  bool get hasToken => (accessToken?.isNotEmpty ?? false) || oidc != null;

  /// Who is signed in with a token: the token's `sub` (null for a pasted token that is not a JWT).
  String? get subject =>
      oidc != null ? oidcSubject : tokenSubject(accessToken ?? '');

  /// Who is signed in, for what is kept per person on this device (offline data, the tutorial):
  /// the issuer qualifies an interactive sign-in's subject, since two providers can hand out the
  /// same `sub` to different people (the server tells them apart the same way). A pasted token
  /// keeps its bare subject, so storage kept under it before stays reachable.
  String? get storageSubject {
    if (oidc == null) return subject;
    final sub = oidcSubject;
    return sub == null ? null : 'oidc:${oidc!.issuer}#$sub';
  }

  /// Tells two token sign-ins apart (the pasted token itself, or provider and subject).
  String? get credentialKey => oidc != null
      ? 'oidc:${oidc!.issuer}|${oidc!.clientId}|${oidcSubject ?? ''}'
      : accessToken;

  /// A copy pinned to [companyId].
  Session withCompany(String? companyId) => Session(
    serverUrl: serverUrl,
    devUser: devUser,
    accessToken: accessToken,
    companyId: companyId,
    oidc: oidc,
    oidcSubject: oidcSubject,
  );

  Map<String, String> get headers => {
    if (devUser?.isNotEmpty ?? false) 'X-Dev-User': devUser!,
    if (accessToken?.isNotEmpty ?? false)
      'Authorization': 'Bearer $accessToken',
    'X-Company-Id': ?companyId,
  };

  static final signedOut = Session(
    serverUrl: kIsWeb && const bool.fromEnvironment('TRADOCRAFT_SAME_ORIGIN')
        ? Uri.base.origin
        : 'http://localhost:8080',
  );
}

/// The `sub` claim of a JWT access token (the stable user id), or null when [token] is not one.
/// Sessions carry no user id of their own: the token's subject is what tells two people of one
/// company apart (the tutorial progress and the offline storage are kept per subject).
String? tokenSubject(String token) {
  try {
    final parts = token.split('.');
    if (parts.length != 3) return null;
    final json = jsonDecode(
      utf8.decode(base64Url.decode(base64Url.normalize(parts[1]))),
    );
    final sub = json is Map ? json['sub'] : null;
    return sub is String && sub.isNotEmpty ? sub : null;
  } catch (_) {
    return null;
  }
}

class SessionStore {
  static const _server = 'server_url',
      _dev = 'dev_user',
      _token = 'access_token',
      _company = 'company_id',
      _oidc = 'oidc_provider',
      _oidcSubject = 'oidc_subject';

  /// The e-mail last used to sign in; kept on sign-out so a profile's login page remembers it.
  static const lastDevUserKey = 'last_dev_user';

  /// Reads the session from [store]: the default storage (SharedPreferences) without a profile,
  /// the profile's own file with one.
  static Future<Session> load(KvStore store) async {
    final oidc = await store.get(_oidc);
    SignInProvider? provider;
    try {
      provider = oidc == null
          ? null
          : SignInProvider.fromJson(jsonDecode(oidc));
    } catch (_) {}
    return Session(
      serverUrl: await store.get(_server) ?? Session.signedOut.serverUrl,
      devUser: await store.get(_dev),
      accessToken: await store.get(_token),
      companyId: await store.get(_company),
      oidc: provider,
      oidcSubject: provider == null ? null : await store.get(_oidcSubject),
    );
  }

  static Future<void> save(Session s, KvStore store) async {
    await store.set(_server, s.serverUrl);
    Future<void> put(String k, String? v) =>
        v == null ? store.remove(k) : store.set(k, v);
    await put(_dev, s.devUser);
    await put(_token, s.accessToken);
    await put(_company, s.companyId);
    // Which provider, not the tokens: those are in the sign-in session's secure store.
    await put(_oidc, s.oidc == null ? null : jsonEncode(s.oidc!.toJson()));
    await put(_oidcSubject, s.oidc == null ? null : s.oidcSubject);
    if (s.devUser?.isNotEmpty ?? false) {
      await store.set(lastDevUserKey, s.devUser!);
    }
  }
}

/// Session read from storage at start-up (overridden in main / tests).
final initialSessionProvider = Provider<Session>((ref) => Session.signedOut);

class SessionNotifier extends Notifier<Session> {
  @override
  Session build() {
    _signIn = Object();
    return ref.read(initialSessionProvider);
  }

  /// Stands for the current sign-in: a new one on every sign-in and sign-out, kept when the
  /// company is pinned. A sign-out that waits for the server passes it as `only`.
  Object get signInMark => _signIn;
  Object _signIn = Object();

  Future<void> signIn(Session s) async {
    clearProductThumbCache();
    _signIn = Object();
    state = s;
    await SessionStore.save(s, ref.read(kvStoreProvider));
  }

  /// Pins the session to [companyId] (the company `/me` reported) unless one is already chosen, so
  /// later requests send `X-Company-Id` and a deactivated membership is rejected rather than
  /// falling back to another company.
  Future<void> pinCompany(String companyId) async {
    final s = state;
    if (!s.isSignedIn || s.companyId != null) return;
    state = s.withCompany(companyId);
    await SessionStore.save(state, ref.read(kvStoreProvider));
  }

  /// Signs out on this device. Throws [StateError] when the token could not be removed from the
  /// platform's secure store: the user is signed out for now, but the next start would sign them
  /// in again, so the caller should say so.
  ///
  /// With [only] (a [signInMark]), nothing happens unless that is still the sign-in: a sign-out
  /// that waited for the server must not end a sign-in made meanwhile, to another environment or
  /// again to this one. Pinning the company meanwhile keeps the sign-in.
  Future<void> signOut({Object? only}) async {
    if (only != null && !identical(only, _signIn)) return;
    _signIn = Object();
    clearProductThumbCache();
    ShortcutBindings.setOverrides(const {});
    state = Session(serverUrl: state.serverUrl);
    final store = ref.read(kvStoreProvider);
    await SessionStore.save(state, store);
    if (store is SecureKvStore && !await store.forgetSessionToken()) {
      throw StateError('the sign-in could not be removed from this device');
    }
  }
}

final sessionProvider = NotifierProvider<SessionNotifier, Session>(
  SessionNotifier.new,
);

/// The app's language; null follows the device language.
class LocaleNotifier extends Notifier<Locale?> {
  static const _key = 'locale';

  /// Set once the user (or the app) has chosen a language, so a slower read of the stored one
  /// cannot overwrite that choice.
  bool _changed = false;

  @override
  Locale? build() {
    _changed = false;
    ref.read(kvStoreProvider).get(_key).then((code) {
      if (!_changed && ref.mounted && code != null && code.isNotEmpty) {
        state = Locale(code);
      }
    }, onError: (Object _) {});
    return null;
  }

  /// Chooses the language (null = follow the device) and stores it.
  Future<void> set(Locale? locale) async {
    _changed = true;
    state = locale;
    final store = ref.read(kvStoreProvider);
    if (locale == null) {
      await store.remove(_key);
    } else {
      await store.set(_key, locale.languageCode);
    }
  }
}

final localeProvider = NotifierProvider<LocaleNotifier, Locale?>(
  LocaleNotifier.new,
);
