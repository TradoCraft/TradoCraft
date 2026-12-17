import 'dart:async';
import 'dart:convert';
import 'dart:developer' as developer;

import 'package:http/http.dart' as http;
import 'package:oidc/oidc.dart';

import 'sign_in_session.dart';
import 'token_store.dart';

/// [SignInSession] on the `oidc` package (ADR 0053): authorization code with PKCE as a public
/// client, the loopback redirect on desktop. What the ADR's spike found about the package shapes
/// this wrapper:
/// * its error messages can hide the real cause, so failures are logged here and mapped to
///   [SignInFailure], never shown as they are;
/// * a flow has no timeout and no cancel by default: [flowTimeout] is always set, and every
///   sign-in runs on a manager of its own whose tokens stay in memory until the attempt turns out
///   to be current; a cancelled flow is abandoned with its manager, so a login finished in the
///   browser after a cancel stores nothing. The browser hook is ours;
/// * on start-up the package renews an expired token itself and forgets the user on any failure:
///   a transient one keeps the stored tokens here and is retried, a terminal one removes them;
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
    this.revocationTimeout = const Duration(seconds: 10),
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

  /// How long sign-out waits for the provider to revoke the refresh token.
  final Duration revocationTimeout;
  final DateTime Function() _clock;

  /// The store of [_manager]: written through to [tokens].
  late _BridgeStore _store = _BridgeStore(tokens);
  OidcUserManager? _manager;
  Future<OidcUserManager>? _initialising;

  /// Managers of sign-in flows that have not finished (disposed when they do, or with the session).
  final Set<OidcUserManager> _flows = {};

  /// The sign-in attempt that last began to save its tokens.
  int? _committing;

  /// Stored tokens the package has not taken up yet: its start-up renewal failed transiently.
  /// The next [bearerToken] starts the manager on them again.
  Map<String, String>? _unrestored;

  /// The start-up renewal failure each manager reported, if any.
  final _startupFailures = Expando<OidcTokenRefreshFailedEvent>();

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

  OidcUserManager _newManager(
    _BridgeStore store,
    Future<bool> Function(Uri url) launch,
  ) => OidcUserManager.lazy(
    discoveryDocumentUri: OidcUtils.getOpenIdConfigWellKnownUri(
      provider.issuer,
    ),
    clientCredentials: OidcClientAuthentication.none(
      clientId: provider.clientId,
    ),
    store: store,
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
          launchUrl: launch,
          flowTimeoutSeconds: flowTimeout.inSeconds,
          successfulPageResponse: _donePage,
        ),
        windows: OidcPlatformSpecificOptions_Native(
          launchUrl: launch,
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

  /// The browser hook of the sign-in [attempt]: only the current attempt shows its URL.
  Future<bool> Function(Uri url) _launchFor(
    int attempt,
    Future<bool> Function(Uri url) present,
  ) => (url) async {
    if (attempt != _attempt) return false;
    if (_state is SigningIn) _set(SigningIn(url));
    try {
      return await present(url);
    } catch (e) {
      _log('could not open the browser', e);
      return false;
    }
  };

  /// The session's own manager (restore, renewal) never opens a browser.
  static Future<bool> _noBrowser(Uri _) async => false;

  /// A started manager on [store]. Throws [SignInException] (`unreachable`) when discovery fails.
  Future<OidcUserManager> _start(
    _BridgeStore store,
    Future<bool> Function(Uri url) launch,
  ) async {
    final manager = _newManager(store, launch);
    OidcTokenRefreshFailedEvent? failure;
    final events = manager.events().listen((e) {
      if (e is OidcTokenRefreshFailedEvent &&
          e.source == OidcTokenRefreshSource.startupLoad) {
        failure = e;
      }
    });
    try {
      await manager.init();
      // Events are delivered asynchronously.
      await Future<void>.delayed(Duration.zero);
    } catch (e) {
      await manager.dispose();
      _log('identity provider not reachable at start', e);
      throw const SignInException(SignInFailure.unreachable);
    } finally {
      await events.cancel();
    }
    _startupFailures[manager] = failure;
    return manager;
  }

  Future<OidcUserManager> _ready() {
    final m = _manager;
    if (m != null) return Future.value(m);
    return _initialising ??= () async {
      try {
        final manager = await _start(_store, _noBrowser);
        _manager = manager;
        return manager;
      } finally {
        _initialising = null;
      }
    }();
  }

  /// Starts a manager on stored tokens for [attempt]. Its store writes (a renewal at start-up
  /// rotates the refresh token) only while [attempt] is current, and the manager becomes the
  /// session's only then: a sign-in or sign-out meanwhile makes it [_Resumed.stale], and it is
  /// dropped without touching the session's own manager.
  Future<_Resumed> _resume(Map<String, String> stored, int attempt) async {
    final store = _BridgeStore(tokens, () => attempt == _attempt)..seed(stored);
    final OidcUserManager manager;
    try {
      manager = await _start(store, _noBrowser);
    } on SignInException {
      return attempt == _attempt ? _Resumed.unreachable : _Resumed.stale;
    }
    if (attempt != _attempt) {
      await manager.dispose();
      return _Resumed.stale;
    }
    // Nothing waits from the check above to the caller's use of the result.
    final old = _manager;
    _manager = manager;
    _store = store;
    if (old != null) unawaited(old.dispose());
    if (manager.currentUser != null) return _Resumed.signedIn;
    // The package dropped the stored user: it could not renew it (`terminal`: the provider ended
    // the session; anything else is retried), or the stored tokens are not valid any more.
    final failure = _startupFailures[manager];
    if (failure != null &&
        failure.kind != OidcTokenRefreshFailureKind.terminal) {
      _log('could not renew the stored session at start', failure.error);
      return _Resumed.unreachable;
    }
    _log('the stored session is no longer valid', failure?.error);
    return _Resumed.ended;
  }

  SignInState _fromUser(OidcUser? user) {
    if (user == null) return const SignedOut();
    final sub = user.claims.subject ?? user.uid ?? '';
    final email = user.claims['email'];
    return SignedIn(subject: sub, email: email is String ? email : null);
  }

  @override
  Future<void> restore() async {
    // A sign-in or sign-out while this runs wins: this restore then publishes nothing.
    final attempt = _attempt;
    final stored = await tokens.open();
    if (attempt != _attempt) return;
    if (stored == null || stored.isEmpty) {
      _set(const SignedOut());
      return;
    }
    final resumed = await _resume(stored, attempt);
    if (attempt != _attempt) return;
    switch (resumed) {
      case _Resumed.stale:
        return;
      case _Resumed.signedIn:
        _unrestored = null;
        _set(_fromUser(_manager?.currentUser));
      case _Resumed.unreachable:
        // Keep the stored tokens; the next request tries again.
        _unrestored = stored;
        _set(SignedIn(subject: _subjectOf(stored) ?? ''));
      case _Resumed.ended:
        await _expire();
    }
  }

  Future<void> _forgetUser() async {
    try {
      await _manager?.forgetUser();
    } catch (e) {
      _log('could not clear the package state', e);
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
    // The flow's own manager and store: nothing reaches [tokens] unless this attempt is still the
    // current one when it ends.
    final store = _BridgeStore(null);
    final starting = _start(store, _launchFor(attempt, present));
    Future<T> orCancel<T>(Future<T> f) => Future.any<T>([
      f,
      cancel.future.then(
        (_) => throw const SignInException(SignInFailure.cancelled),
      ),
    ]);
    OidcUserManager? manager;
    var adopted = false;
    Future<OidcUser?>? flow;
    try {
      final started = await orCancel(starting);
      manager = started;
      _flows.add(started);
      if (attempt != _attempt) {
        throw const SignInException(SignInFailure.cancelled);
      }
      flow = started.loginAuthorizationCodeFlow();
      final user = await orCancel(flow);
      if (attempt != _attempt) {
        throw const SignInException(SignInFailure.cancelled);
      }
      if (user == null) throw const SignInException(SignInFailure.rejected);
      // Persisted before the session uses it. A sign-in replaces whatever is stored, so the
      // record of a sign-in cancelled while saving (queued before this) goes even if this write
      // fails. A sign-out meanwhile ends the generation, which drops or removes the write; a
      // cancel does not, so this attempt removes it itself, unless a newer sign-in has begun to
      // save its own tokens since (and so removes it).
      _committing = attempt;
      await tokens.invalidate();
      await store.attach(tokens, isCurrent: () => attempt == _attempt);
      if (attempt != _attempt) {
        if (_committing == attempt) await tokens.invalidate();
        throw const SignInException(SignInFailure.cancelled);
      }
      // From the last check to the published state nothing waits, so no cancel or sign-out can
      // fall in between; the replaced manager is disposed afterwards.
      if (identical(_cancel, cancel)) _cancel = null;
      final old = _manager;
      _manager = started;
      _store = store;
      _flows.remove(started);
      adopted = true;
      _unrestored = null;
      _retryAt = null;
      _transientFailures = 0;
      _set(_fromUser(user));
      if (old != null) unawaited(old.dispose());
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
      if (!adopted) _abandon(starting, manager, flow);
    }
  }

  /// A flow that is not the session's any more: its manager goes once the flow has ended (a login
  /// finished in the browser after a cancel only reaches the abandoned manager's memory).
  void _abandon(
    Future<OidcUserManager> starting,
    OidcUserManager? manager,
    Future<OidcUser?>? flow,
  ) {
    Future<void> drop(OidcUserManager m) async {
      if (!_flows.remove(m) && manager != null) return;
      await m.dispose();
    }

    if (manager == null) {
      // Cancelled while the manager was starting.
      unawaited(starting.then(drop, onError: (Object _) {}));
    } else if (flow == null) {
      unawaited(drop(manager));
    } else {
      unawaited(
        flow
            .then<void>((_) {}, onError: (Object _) {})
            .whenComplete(() => drop(manager)),
      );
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
    // Only a sign-in that is still pending: a late cancel (a page closing after the sign-in
    // finished) must not end the attempt the session's tokens belong to.
    final c = _cancel;
    if (c == null || c.isCompleted) return;
    _attempt++;
    c.complete();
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
    // An ID token the package kept from an earlier response is not used (see [_renew]).
    if (id == null || token.idTokenRetainedFromPriorResponse == true) {
      return null;
    }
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
    final unrestored = _unrestored;
    if (unrestored != null) {
      // The start-up renewal failed transiently: start the manager on the stored tokens again
      // (which renews them).
      final resumed = await _resume(unrestored, attempt);
      if (attempt != _attempt) throw SignedOutException(_cause);
      switch (resumed) {
        case _Resumed.stale:
          throw SignedOutException(_cause);
        case _Resumed.unreachable:
          throw _transient();
        case _Resumed.ended:
          await _expire();
          throw const SignedOutException(SignedOutCause.expired);
        case _Resumed.signedIn:
          _unrestored = null;
          _retryAt = null;
          _transientFailures = 0;
          // Replaces the subject-only state published while the provider was down.
          _set(_fromUser(_manager?.currentUser));
          final token = _usableToken(minValidity);
          if (token != null) return token;
      }
    }
    if (_keptOldIdToken(_manager)) {
      // The package renewed at start-up but kept the old ID token: the session ends now, not
      // only once another renewal answers.
      _log('the provider renewed the session without an ID token');
      await _expire();
      throw const SignedOutException(SignedOutCause.expired);
    }
    final OidcUserManager manager;
    try {
      manager = await _ready();
    } on SignInException {
      throw _transient();
    }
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
    if (token == null || _keptOldIdToken(manager)) {
      // With id_token use: the provider renewed the session but returned no new ID token (the
      // package keeps the old one, which is about to expire).
      _log('no usable ${provider.tokenUse.name} after renewal');
      await _expire();
      throw const SignedOutException(SignedOutCause.expired);
    }
    return token;
  }

  /// With `id_token` use: the package renewed the session but kept the previous ID token.
  bool _keptOldIdToken(OidcUserManager? manager) =>
      provider.tokenUse == TokenUse.idToken &&
      manager?.currentUser?.token.idTokenRetainedFromPriorResponse == true;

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
    _unrestored = null;
    await tokens.invalidate();
    _store.clearTokens();
    await _forgetUser();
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
    _unrestored = null;
    final removed = await tokens.invalidate();
    _store.clearTokens();
    await _forgetUser();
    _retryAt = null;
    _transientFailures = 0;
    _set(const SignedOut());
    // 2. Revoke the refresh token where the provider can (Entra cannot).
    final refresh = user?.token.refreshToken;
    final revocation = doc?.revocationEndpoint;
    if (refresh != null && revocation != null) {
      // Bounded: a provider that never answers must not hold up the sign-out (closing the client
      // ends the request).
      final client = http.Client();
      try {
        await OidcEndpoints.revokeToken(
          revocationEndpoint: revocation,
          client: client,
          request: OidcRevocationRequest(
            token: refresh,
            tokenTypeHint: 'refresh_token',
            clientId: provider.clientId,
          ),
        ).timeout(revocationTimeout);
      } catch (e) {
        _log('could not revoke the refresh token', e);
      } finally {
        client.close();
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
    final c = _cancel;
    if (c != null && !c.isCompleted) c.complete();
    for (final m in _flows.toList()) {
      _flows.remove(m);
      await m.dispose();
    }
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
  _BridgeStore(this._tokens, [this._isCurrent]);

  /// Null for the store of a sign-in flow until the session adopts it ([attach]).
  TokenStore? _tokens;

  /// Whether the attempt this store belongs to is still the session's: a store of an earlier
  /// attempt (restore, sign-in) writes nothing any more.
  bool Function()? _isCurrent;

  /// Writes the tokens kept so far to [tokens], and every later change too.
  Future<void> attach(
    TokenStore tokens, {
    required bool Function() isCurrent,
  }) async {
    _tokens = tokens;
    _isCurrent = isCurrent;
    await _write();
  }

  Future<void> _write() async {
    final tokens = _tokens;
    if (tokens == null || !_saved.containsKey(currentToken)) return;
    if (!(_isCurrent?.call() ?? true)) return;
    await tokens.write(Map.of(_saved));
  }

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
    if (changed) await _write();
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
    // Removing the token itself is a sign-out, an expired session, or the package dropping a
    // stored user at start-up: the session ends the generation itself for the first two
    // (TokenStore.invalidate), and decides for the last whether the stored tokens are kept for a
    // retry or removed (`_resume`). Only a partial removal is written here.
    if (changed) await _write();
  }
}

enum _Resumed { signedIn, unreachable, ended, stale }
