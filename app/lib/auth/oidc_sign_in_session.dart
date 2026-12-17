import 'dart:async';
import 'dart:convert';
import 'dart:developer' as developer;

import 'package:oidc/oidc.dart';

import 'sign_in_session.dart';
import 'token_store.dart';

/// [SignInSession] on the `oidc` package (ADR 0053): authorization code with PKCE as a public
/// client, the loopback redirect on desktop. What the ADR's spike found about the package shapes
/// this wrapper:
/// * its error messages can hide the real cause, so failures are logged here and mapped to
///   [SignInFailure], never shown as they are;
/// * a flow has no timeout and no cancel by default: [flowTimeout] is always set, a cancelled flow
///   is abandoned (its result, if it ever comes, is discarded) and the browser hook is ours;
/// * `currentUser` stays set after a terminal refresh failure: this session signs out itself;
/// * no `userinfo` request (only the tokens are needed) and no background refresh timer: tokens
///   are renewed on demand by [bearerToken];
/// * tokens are persisted through [TokenStore] (timeouts, memory fallback, generations), not the
///   package's default store, whose secure-storage call can hang on a locked keyring.
class OidcSignInSession implements SignInSession {
  OidcSignInSession({
    required this.provider,
    required this.tokens,
    required this.redirectUri,
    this.managerId,
    this.flowTimeout = const Duration(minutes: 5),
    DateTime Function()? clock,
  }) : _clock = clock ?? DateTime.now;

  final SignInProvider provider;
  final TokenStore tokens;

  /// `http://127.0.0.1:0/callback` on Linux and Windows (any free port); the custom scheme on
  /// Android.
  final Uri redirectUri;

  /// Distinguishes managers that share one process (the session key).
  final String? managerId;
  final Duration flowTimeout;
  final DateTime Function() _clock;

  late final _BridgeStore _store = _BridgeStore(tokens);
  OidcUserManager? _manager;
  Future<OidcUserManager>? _initialising;

  final _states = StreamController<SignInState>.broadcast();
  SignInState _state = const SignedOut();

  /// Bumped by every sign-in attempt, cancel and sign-out: a flow that finishes under an older
  /// value is ignored.
  int _attempt = 0;
  Completer<void>? _cancel;

  /// Transient refresh failures: no new attempt before this time (1 s, 2 s, 4 s, ... 60 s).
  DateTime? _retryAt;
  int _transientFailures = 0;

  @override
  SignInState get state => _state;

  @override
  Stream<SignInState> get states => _states.stream;

  void _set(SignInState s) {
    _state = s;
    if (!_states.isClosed) _states.add(s);
  }

  void _log(String message, [Object? error]) => developer.log(
    message,
    name: 'tradocraft.signin',
    error: error is OidcException ? _describe(error) : error,
  );

  /// The real cause of a package error: the token endpoint's own answer when there is one.
  static String _describe(OidcException e) {
    final r = e.errorResponse;
    final inner = e.internalException;
    return [
      e.message,
      if (r != null) 'error=${r.error} description=${r.errorDescription}',
      if (inner != null && inner != e) 'cause=$inner',
    ].join('; ');
  }

  OidcUserManager _newManager() => OidcUserManager.lazy(
    discoveryDocumentUri: OidcUtils.getOpenIdConfigWellKnownUri(
      provider.issuer,
    ),
    clientCredentials: OidcClientAuthentication.none(
      clientId: provider.clientId,
    ),
    store: _store,
    id: managerId,
    settings: OidcUserManagerSettings(
      redirectUri: redirectUri,
      scope: provider.scopes,
      // Renewed on demand only (bearerToken); no timers in the background.
      refreshBefore: (_) => null,
      userInfoSettings: const OidcUserInfoSettings(sendUserInfoRequest: false),
      // Local deletion first, revocation and end-session by signOut below.
      revokeTokensOnLogout: false,
      options: OidcPlatformSpecificOptions(
        linux: OidcPlatformSpecificOptions_Native(
          launchUrl: _launch,
          flowTimeoutSeconds: flowTimeout.inSeconds,
          successfulPageResponse: _donePage,
        ),
        windows: OidcPlatformSpecificOptions_Native(
          launchUrl: _launch,
          flowTimeoutSeconds: flowTimeout.inSeconds,
          successfulPageResponse: _donePage,
        ),
        android: OidcNativeOptionsAndroid(
          flowTimeoutSeconds: flowTimeout.inSeconds,
        ),
      ),
    ),
  );

  static const _donePage =
      '<!DOCTYPE html><meta charset="utf-8"><title>TradoCraft</title>'
      '<p>Signed in. You can close this tab and return to TradoCraft.</p>';

  Future<bool> Function(Uri url)? _present;

  Future<bool> _launch(Uri url) async {
    final present = _present;
    if (_state is SigningIn) _set(SigningIn(url));
    if (present == null) return false;
    try {
      return await present(url);
    } catch (e) {
      _log('could not open the browser', e);
      return false;
    }
  }

  Future<OidcUserManager> _ready() {
    final m = _manager;
    if (m != null) return Future.value(m);
    return _initialising ??= () async {
      final manager = _newManager();
      try {
        await manager.init();
      } catch (e) {
        _initialising = null;
        await manager.dispose();
        _log('identity provider not reachable at start', e);
        throw const SignInException(SignInFailure.unreachable);
      }
      _manager = manager;
      return manager;
    }();
  }

  SignInState _fromUser(OidcUser? user) {
    if (user == null) return const SignedOut();
    final sub = user.claims.subject ?? user.uid ?? '';
    final email = user.claims['email'];
    return SignedIn(subject: sub, email: email is String ? email : null);
  }

  @override
  Future<void> restore() async {
    final stored = await tokens.open();
    if (stored == null || stored.isEmpty) {
      _set(const SignedOut());
      return;
    }
    _store.seed(stored);
    try {
      final manager = await _ready();
      _set(_fromUser(manager.currentUser));
    } on SignInException {
      // Unreachable right now: keep the stored tokens; the next request tries again.
      _set(SignedIn(subject: _subjectOf(stored) ?? ''));
    }
  }

  /// The subject in the stored token record, without the package (offline start).
  static String? _subjectOf(Map<String, String> stored) {
    try {
      final token = jsonDecode(stored[_BridgeStore.currentToken] ?? '');
      final idToken = token is Map ? token['id_token'] : null;
      if (idToken is! String) return null;
      final claims = JoseClaimsReader.of(idToken);
      return claims['sub'] as String?;
    } catch (_) {
      return null;
    }
  }

  @override
  Future<void> signIn({required Future<bool> Function(Uri url) present}) async {
    final attempt = ++_attempt;
    final cancel = _cancel = Completer<void>();
    _set(const SigningIn(null));
    _present = present;
    try {
      final manager = await _ready();
      if (attempt != _attempt) {
        throw const SignInException(SignInFailure.cancelled);
      }
      final flow = manager.loginAuthorizationCodeFlow();
      final user = await Future.any<OidcUser?>([
        flow,
        cancel.future.then(
          (_) => throw const SignInException(SignInFailure.cancelled),
        ),
      ]);
      if (attempt != _attempt) {
        throw const SignInException(SignInFailure.cancelled);
      }
      if (user == null) throw const SignInException(SignInFailure.rejected);
      _retryAt = null;
      _transientFailures = 0;
      _set(_fromUser(user));
    } on SignInException catch (e) {
      if (attempt == _attempt) _set(const SignedOut());
      if (e.failure != SignInFailure.cancelled) _log('sign-in failed: $e');
      rethrow;
    } on TimeoutException catch (e) {
      if (attempt == _attempt) _set(const SignedOut());
      _log('no answer from the browser', e);
      throw const SignInException(SignInFailure.noBrowserAnswer);
    } on OidcException catch (e) {
      if (attempt == _attempt) _set(const SignedOut());
      _log('sign-in failed', e);
      throw SignInException(_failureOf(e), _describe(e));
    } catch (e) {
      if (attempt == _attempt) _set(const SignedOut());
      _log('sign-in failed', e);
      throw SignInException(SignInFailure.unreachable, '$e');
    } finally {
      if (identical(_cancel, cancel)) _cancel = null;
      _present = null;
    }
  }

  static SignInFailure _failureOf(OidcException e) {
    if (e.errorResponse != null) return SignInFailure.rejected;
    final text = '${e.message} ${e.internalException}'.toLowerCase();
    if (text.contains('timeout') || text.contains('timed out')) {
      return SignInFailure.noBrowserAnswer;
    }
    return SignInFailure.unreachable;
  }

  @override
  void cancelSignIn() {
    _attempt++;
    final c = _cancel;
    if (c != null && !c.isCompleted) c.complete();
    if (_state is SigningIn) _set(const SignedOut());
  }

  Future<String>? _renewing;

  @override
  Future<String> bearerToken({
    Duration minValidity = const Duration(seconds: 120),
    bool forceRefresh = false,
  }) {
    if (_state is! SignedIn) {
      return Future.error(SignedOutException(_cause));
    }
    final current = _usableToken(minValidity);
    if (current != null && !forceRefresh) return Future.value(current);
    // One renewal at a time; a forced one also joins a renewal that is already running.
    return _renewing ??= _renew(minValidity)
        .whenComplete(() => _renewing = null);
  }

  SignedOutCause get _cause =>
      _state is SignedOut ? (_state as SignedOut).cause : SignedOutCause.none;

  /// The bearer token if it stays valid for [minValidity], else null.
  String? _usableToken(Duration minValidity) {
    final token = _manager?.currentUser?.token;
    if (token == null) return null;
    final now = _clock();
    if (provider.tokenUse == TokenUse.accessToken) {
      final at = token.accessToken;
      if (at == null) return null;
      final expires = token.calculateExpiresAt();
      if (expires != null && !expires.isAfter(now.add(minValidity))) {
        return null;
      }
      return at;
    }
    final id = token.idToken;
    if (id == null) return null;
    final exp = _expiry(id);
    if (exp == null || !exp.isAfter(now.add(minValidity))) return null;
    return id;
  }

  static DateTime? _expiry(String jwt) {
    try {
      final exp = JoseClaimsReader.of(jwt)['exp'];
      return exp is int
          ? DateTime.fromMillisecondsSinceEpoch(exp * 1000, isUtc: true)
          : null;
    } catch (_) {
      return null;
    }
  }

  Future<String> _renew(Duration minValidity) async {
    final retryAt = _retryAt;
    if (retryAt != null && _clock().isBefore(retryAt)) {
      throw IdentityProviderUnreachable(retryAt);
    }
    final attempt = _attempt;
    final OidcUserManager manager;
    try {
      manager = await _ready();
    } on SignInException {
      throw _transient();
    }
    final idTokenBefore = manager.currentUser?.token.idToken;
    try {
      await manager.getAccessToken(
        minValidity: minValidity,
        forceRefresh: true,
      );
    } on OidcInteractionRequiredException catch (e) {
      _log('the provider ended the session', e);
      if (attempt == _attempt) await _expire();
      throw const SignedOutException(SignedOutCause.expired);
    } on OidcException catch (e) {
      if (e.kind == OidcTokenRefreshFailureKind.terminal) {
        _log('the provider ended the session', e);
        if (attempt == _attempt) await _expire();
        throw const SignedOutException(SignedOutCause.expired);
      }
      _log('could not renew the token', e);
      throw _transient();
    } catch (e) {
      _log('could not renew the token', e);
      throw _transient();
    }
    if (attempt != _attempt || _state is! SignedIn) {
      throw SignedOutException(_cause);
    }
    _retryAt = null;
    _transientFailures = 0;
    final token = _usableToken(Duration.zero);
    final keptOldIdToken =
        provider.tokenUse == TokenUse.idToken && token == idTokenBefore;
    if (token == null || keptOldIdToken) {
      // With id_token use: the provider renewed the session but returned no new ID token (the
      // package keeps the old one, which is about to expire).
      _log('no usable ${provider.tokenUse.name} after renewal');
      await _expire();
      throw const SignedOutException(SignedOutCause.expired);
    }
    return token;
  }

  IdentityProviderUnreachable _transient() {
    _transientFailures++;
    final seconds = 1 << (_transientFailures - 1).clamp(0, 6);
    final retryAt = _clock().add(
      Duration(seconds: seconds > 60 ? 60 : seconds),
    );
    _retryAt = retryAt;
    return IdentityProviderUnreachable(retryAt);
  }

  Future<void> _expire() async {
    _attempt++;
    await tokens.invalidate();
    _store.clearTokens();
    await _manager?.forgetUser();
    _set(const SignedOut(SignedOutCause.expired));
  }

  @override
  Future<SignOutResult> signOut() async {
    _attempt++;
    final c = _cancel;
    if (c != null && !c.isCompleted) c.complete();
    final manager = _manager;
    final user = manager?.currentUser;
    final OidcProviderMetadata? doc;
    try {
      doc = manager?.discoveryDocument;
    } catch (_) {
      return _signOutLocally(manager, null, null);
    }
    return _signOutLocally(manager, user, doc);
  }

  Future<SignOutResult> _signOutLocally(
    OidcUserManager? manager,
    OidcUser? user,
    OidcProviderMetadata? doc,
  ) async {
    // 1. Local: the user is signed out even when the network is down.
    final removed = await tokens.invalidate();
    _store.clearTokens();
    try {
      await manager?.forgetUser();
    } catch (e) {
      _log('could not clear the package state', e);
    }
    _retryAt = null;
    _transientFailures = 0;
    _set(const SignedOut());
    // 2. Revoke the refresh token where the provider can (Entra cannot).
    final refresh = user?.token.refreshToken;
    final revocation = doc?.revocationEndpoint;
    if (refresh != null && revocation != null) {
      try {
        await OidcEndpoints.revokeToken(
          revocationEndpoint: revocation,
          request: OidcRevocationRequest(
            token: refresh,
            tokenTypeHint: 'refresh_token',
            clientId: provider.clientId,
          ),
        );
      } catch (e) {
        _log('could not revoke the refresh token', e);
      }
    }
    // 3. The end-session page, for the caller to open.
    final endSession = doc?.endSessionEndpoint;
    final idToken = user?.token.idToken;
    final url = endSession?.replace(
      queryParameters: {
        ...endSession.queryParameters,
        'id_token_hint': ?idToken,
        'client_id': provider.clientId,
      },
    );
    return SignOutResult(endSessionUrl: url, removedFromDevice: removed);
  }

  @override
  Future<void> dispose() async {
    _attempt++;
    await _manager?.dispose();
    _manager = null;
    await _states.close();
  }
}

/// Reads the claims of a JWT without checking its signature (the package checked it).
class JoseClaimsReader {
  static Map<String, Object?> of(String jwt) {
    final parts = jwt.split('.');
    if (parts.length != 3) return const {};
    final json = jsonDecode(
      utf8.decode(base64Url.decode(base64Url.normalize(parts[1]))),
    );
    return json is Map<String, Object?> ? json : const {};
  }
}

/// The [OidcStore] the manager uses: the session's tokens (and the user attributes stored with
/// them) go to [TokenStore]; everything else the flow keeps (state, nonce, PKCE verifier,
/// discovery document) stays in memory for this run, since a native flow completes in-process.
class _BridgeStore implements OidcStore {
  _BridgeStore(this._tokens);

  final TokenStore _tokens;

  static const currentToken = OidcConstants_Store.currentToken;
  static const _persisted = {
    OidcConstants_Store.currentToken,
    OidcConstants_Store.currentUserAttributes,
    OidcConstants_Store.currentUserInfo,
  };

  final Map<String, String> _saved = {};
  final Map<String, Map<String, String>> _memory = {};

  void seed(Map<String, String> values) {
    _saved
      ..clear()
      ..addAll(values);
  }

  void clearTokens() => _saved.clear();

  bool _isPersisted(OidcStoreNamespace ns, String key) =>
      ns == OidcStoreNamespace.secureTokens && _persisted.contains(key);

  Map<String, String> _ns(OidcStoreNamespace ns, String? managerId) =>
      _memory.putIfAbsent('${ns.value}/${managerId ?? ''}', () => {});

  @override
  Future<void> init() async {}

  @override
  Future<Set<String>> getAllKeys(
    OidcStoreNamespace namespace, {
    String? managerId,
  }) async => {
    ..._ns(namespace, managerId).keys,
    if (namespace == OidcStoreNamespace.secureTokens) ..._saved.keys,
  };

  @override
  Future<Map<String, String>> getMany(
    OidcStoreNamespace namespace, {
    required Set<String> keys,
    String? managerId,
  }) async {
    final memory = _ns(namespace, managerId);
    return {
      for (final k in keys)
        if (_isPersisted(namespace, k) && _saved[k] != null)
          k: _saved[k]!
        else if (!_isPersisted(namespace, k) && memory[k] != null)
          k: memory[k]!,
    };
  }

  @override
  Future<void> setMany(
    OidcStoreNamespace namespace, {
    required Map<String, String> values,
    String? managerId,
  }) async {
    var changed = false;
    final memory = _ns(namespace, managerId);
    for (final e in values.entries) {
      if (_isPersisted(namespace, e.key)) {
        _saved[e.key] = e.value;
        changed = true;
      } else {
        memory[e.key] = e.value;
      }
    }
    // Persisted before the manager hands out the new token (rotation: a lost write means the old
    // refresh token is reused and the provider revokes the whole family).
    if (changed) await _tokens.write(Map.of(_saved));
  }

  @override
  Future<void> removeMany(
    OidcStoreNamespace namespace, {
    required Set<String> keys,
    String? managerId,
  }) async {
    var changed = false;
    final memory = _ns(namespace, managerId);
    for (final k in keys) {
      if (_isPersisted(namespace, k)) {
        changed |= _saved.remove(k) != null;
      } else {
        memory.remove(k);
      }
    }
    // Removing the token itself is a sign-out or an expired session, which end the generation
    // (TokenStore.invalidate); only a partial removal is written here.
    if (changed && _saved.containsKey(currentToken)) {
      await _tokens.write(Map.of(_saved));
    }
  }
}
