import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:crypto/crypto.dart';
import 'package:jose_plus/jose.dart';

/// A minimal OpenID provider on 127.0.0.1 for the sign-in tests: discovery, JWKS (RS256), the
/// authorization endpoint (answers at once with a redirect, as if the user had signed in), the
/// token endpoint (code with PKCE S256, refresh with rotation and family revocation on reuse),
/// revocation and an end-session URL. Knobs let a test make it fail.
class FakeOidcProvider {
  FakeOidcProvider._(this._server, this._key);

  static const clientId = 'tradocraft-app';

  static Future<FakeOidcProvider> start() async {
    final server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    final key = JsonWebKey.generate('RS256', keyBitLength: 2048);
    final p = FakeOidcProvider._(server, key);
    server.listen(p._handle);
    return p;
  }

  final HttpServer _server;
  final JsonWebKey _key;

  Uri get issuer => Uri.parse('http://127.0.0.1:${_server.port}/realms/test');

  // Knobs.
  Duration tokenLifetime = const Duration(minutes: 5);

  /// The ID token's lifetime, when it differs from [tokenLifetime].
  Duration? idTokenLifetime;
  bool omitIdTokenOnRefresh = false;

  /// Answers the next token requests with this status (503: transient; set back to null to heal).
  int? tokenStatus;

  /// Discovery answers only once this completes (a provider that is slow to answer).
  Completer<void>? holdDiscovery;

  /// Discovery answers with this status instead (503: the provider is down).
  int? discoveryStatus;

  /// Only the next discovery request waits for this.
  Completer<void>? holdNextDiscovery;

  /// Completes when a discovery request starts waiting for [holdNextDiscovery] or [holdDiscovery].
  final Completer<void> discoveryHeld = Completer<void>();

  /// The next this many discovery requests answer 503.
  int failDiscoveries = 0;

  /// The revocation endpoint answers only once this completes (or never).
  Completer<void>? holdRevocation;

  // What happened.
  int tokenRequests = 0;
  int refreshRequests = 0;
  final List<String> revoked = [];
  String subject = 'user-1';

  final Map<String, _Code> _codes = {};

  /// Live refresh tokens, each with its family; a reused (rotated) one kills the family.
  final Map<String, String> _refresh = {};
  final Set<String> _deadFamilies = {};
  int _seq = 0;

  Future<void> close() {
    // Holds a test left pending must not keep a request open.
    for (final hold in [holdDiscovery, holdNextDiscovery, holdRevocation]) {
      if (hold != null && !hold.isCompleted) hold.complete();
    }
    return _server.close(force: true);
  }

  /// Kills every refresh token, as an administrator revoking the user's sessions would.
  void revokeAll() {
    _deadFamilies.addAll(_refresh.values);
    _refresh.clear();
  }

  /// Opens [url] like a browser on which the user is already signed in: follows the provider's
  /// redirect to the app's loopback listener.
  static Future<void> browse(Uri url) async {
    final client = HttpClient();
    try {
      final req = await client.getUrl(url)
        ..followRedirects = false;
      final res = await req.close();
      await res.drain<void>();
      final location = res.headers.value(HttpHeaders.locationHeader);
      if (location == null) return;
      final back = await client.getUrl(Uri.parse(location));
      await (await back.close()).drain<void>();
    } finally {
      client.close();
    }
  }

  Future<void> _handle(HttpRequest req) async {
    final path = req.uri.path.replaceFirst('/realms/test', '');
    try {
      switch (path) {
        case '/.well-known/openid-configuration':
          final hold = holdNextDiscovery;
          holdNextDiscovery = null;
          final fail = failDiscoveries > 0;
          if (fail) failDiscoveries--;
          final always = holdDiscovery;
          if ((hold != null || always != null) && !discoveryHeld.isCompleted) {
            discoveryHeld.complete();
          }
          await hold?.future;
          await always?.future;
          final down = fail ? 503 : discoveryStatus;
          if (down != null) return _json(req, down, {'error': 'unavailable'});
          return _json(req, 200, _discovery());
        case '/jwks':
          return _json(req, 200, {
            'keys': [_publicJwk()],
          });
        case '/authorize':
          return _authorize(req);
        case '/token':
          return await _token(req);
        case '/revoke':
          await holdRevocation?.future;
          final form = Uri.splitQueryString(await utf8.decodeStream(req));
          final t = form['token'];
          if (t != null) {
            revoked.add(t);
            final family = _refresh.remove(t);
            if (family != null) _deadFamilies.add(family);
          }
          return _json(req, 200, {});
        default:
          return _json(req, 404, {'error': 'not_found'});
      }
    } catch (e) {
      return _json(req, 500, {
        'error': 'server_error',
        'error_description': '$e',
      });
    }
  }

  Map<String, Object?> _discovery() {
    final base = issuer.toString();
    return {
      'issuer': base,
      'authorization_endpoint': '$base/authorize',
      'token_endpoint': '$base/token',
      'jwks_uri': '$base/jwks',
      'revocation_endpoint': '$base/revoke',
      'end_session_endpoint': '$base/logout',
      'response_types_supported': ['code'],
      'grant_types_supported': ['authorization_code', 'refresh_token'],
      'subject_types_supported': ['public'],
      'id_token_signing_alg_values_supported': ['RS256'],
      'code_challenge_methods_supported': ['S256'],
      'token_endpoint_auth_methods_supported': ['none'],
      'scopes_supported': ['openid', 'email', 'profile', 'offline_access'],
    };
  }

  Map<String, Object?> _publicJwk() {
    final jwk = Map<String, Object?>.from(_key.toJson());
    for (final private in ['d', 'p', 'q', 'dp', 'dq', 'qi']) {
      jwk.remove(private);
    }
    return {...jwk, 'kid': 'k1', 'use': 'sig', 'alg': 'RS256'};
  }

  void _authorize(HttpRequest req) {
    final q = req.uri.queryParameters;
    if (q['client_id'] != clientId || q['code_challenge_method'] != 'S256') {
      _json(req, 400, {'error': 'invalid_request'});
      return;
    }
    final code = 'code-${++_seq}';
    _codes[code] = _Code(
      challenge: q['code_challenge']!,
      nonce: q['nonce'],
      redirect: q['redirect_uri']!,
    );
    final back = Uri.parse(q['redirect_uri']!)
        .replace(queryParameters: {'code': code, 'state': ?q['state']});
    req.response
      ..statusCode = HttpStatus.found
      ..headers.set(HttpHeaders.locationHeader, back.toString());
    unawaited(req.response.close());
  }

  Future<void> _token(HttpRequest req) async {
    tokenRequests++;
    final form = Uri.splitQueryString(await utf8.decodeStream(req));
    final status = tokenStatus;
    if (status != null) {
      return _json(req, status, {'error': 'temporarily_unavailable'});
    }
    if (form['client_id'] != clientId) {
      return _json(req, 401, {'error': 'invalid_client'});
    }
    switch (form['grant_type']) {
      case 'authorization_code':
        final code = _codes.remove(form['code']);
        final verifier = form['code_verifier'];
        if (code == null ||
            verifier == null ||
            code.redirect != form['redirect_uri'] ||
            _s256(verifier) != code.challenge) {
          return _json(req, 400, {'error': 'invalid_grant'});
        }
        return _json(req, 200, _issue(family: 'f${++_seq}', nonce: code.nonce));
      case 'refresh_token':
        refreshRequests++;
        final old = form['refresh_token'];
        final family = _refresh.remove(old);
        if (family == null || _deadFamilies.contains(family)) {
          // Reuse of a rotated token (or a revoked one): the whole family dies.
          return _json(req, 400, {
            'error': 'invalid_grant',
            'error_description': 'refresh token not active',
          });
        }
        return _json(req, 200, _issue(family: family, refresh: true));
      default:
        return _json(req, 400, {'error': 'unsupported_grant_type'});
    }
  }

  static String _s256(String verifier) => base64Url
      .encode(sha256.convert(ascii.encode(verifier)).bytes)
      .replaceAll('=', '');

  Map<String, Object?> _issue({
    required String family,
    String? nonce,
    bool refresh = false,
  }) {
    final now = DateTime.now().toUtc();
    final exp = now.add(tokenLifetime);
    final rt = 'rt-${++_seq}';
    _refresh[rt] = family;
    final common = {
      'iss': issuer.toString(),
      'sub': subject,
      'iat': now.millisecondsSinceEpoch ~/ 1000,
      'exp': exp.millisecondsSinceEpoch ~/ 1000,
    };
    return {
      'token_type': 'Bearer',
      'expires_in': tokenLifetime.inSeconds,
      'access_token': _sign({
        ...common,
        'aud': [clientId, 'account'],
        'azp': clientId,
        'n': _seq,
      }),
      'refresh_token': rt,
      if (!(refresh && omitIdTokenOnRefresh))
        'id_token': _sign({
          ...common,
          'exp':
              now
                  .add(idTokenLifetime ?? tokenLifetime)
                  .millisecondsSinceEpoch ~/
              1000,
          'aud': clientId,
          'azp': clientId,
          'email': 'alice@example.test',
          'email_verified': true,
          'nonce': ?(refresh ? null : nonce),
          'n': _seq,
        }),
      'scope': 'openid email offline_access',
    };
  }

  String _sign(Map<String, Object?> claims) {
    final builder = JsonWebSignatureBuilder()
      ..jsonContent = claims
      ..setProtectedHeader('kid', 'k1')
      ..setProtectedHeader('typ', 'JWT')
      ..addRecipient(_key, algorithm: 'RS256');
    return builder.build().toCompactSerialization();
  }

  void _json(HttpRequest req, int status, Object body) {
    req.response
      ..statusCode = status
      ..headers.contentType = ContentType.json
      ..write(jsonEncode(body));
    unawaited(req.response.close());
  }
}

class _Code {
  _Code({required this.challenge, required this.nonce, required this.redirect});
  final String challenge;
  final String? nonce;
  final String redirect;
}
