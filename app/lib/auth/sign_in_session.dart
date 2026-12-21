/// The app's sign-in layer (ADR 0053, phase 2): one [SignInSession] per environment and provider.
/// The UI and the HTTP layer only see this interface, so the `oidc` package behind
/// `OidcSignInSession` can be replaced by an in-house flow without touching them.
library;

/// Which token the API gets as the bearer token (the provider's `token_use`, ADR 0053).
enum TokenUse {
  idToken,
  accessToken;

  static TokenUse parse(String? value) =>
      value == 'access_token' ? accessToken : idToken;
}

/// An identity provider as `GET /api/v1/auth/providers` describes it, for one environment.
class SignInProvider {
  const SignInProvider({
    required this.issuer,
    required this.clientId,
    required this.scopes,
    this.tokenUse = TokenUse.idToken,
  });

  final Uri issuer;
  final String clientId;
  final List<String> scopes;
  final TokenUse tokenUse;

  Map<String, Object?> toJson() => {
    'issuer': '$issuer',
    'client_id': clientId,
    'scopes': scopes,
    'token_use': tokenUse == TokenUse.accessToken ? 'access_token' : 'id_token',
  };

  /// Null when [json] is not a stored provider.
  static SignInProvider? fromJson(Object? json) {
    if (json is! Map) return null;
    final issuer = Uri.tryParse('${json['issuer'] ?? ''}');
    final clientId = json['client_id'];
    final scopes = json['scopes'];
    if (issuer == null || !issuer.hasScheme || clientId is! String) return null;
    return SignInProvider(
      issuer: issuer,
      clientId: clientId,
      scopes: scopes is List
          ? [for (final s in scopes) '$s']
          : const ['openid'],
      tokenUse: TokenUse.parse(json['token_use'] as String?),
    );
  }

  @override
  bool operator ==(Object other) =>
      other is SignInProvider &&
      other.issuer == issuer &&
      other.clientId == clientId &&
      other.tokenUse == tokenUse &&
      other.scopes.join(' ') == scopes.join(' ');

  @override
  int get hashCode => Object.hash(issuer, clientId, tokenUse, scopes.join(' '));

  /// From the space-separated `scopes` the server returns; `openid` is always asked for.
  static List<String> parseScopes(String scopes) => {
    'openid',
    ...scopes.split(RegExp(r'\s+')).where((s) => s.isNotEmpty),
  }.toList();
}

/// Why a session is signed out, for the sign-in screen.
enum SignedOutCause {
  /// The user signed out (or never signed in).
  none,

  /// The provider no longer accepts the session (`invalid_grant`, `interaction_required`), or the
  /// ID token cannot be renewed.
  expired,
}

sealed class SignInState {
  const SignInState();
}

class SignedOut extends SignInState {
  const SignedOut([this.cause = SignedOutCause.none]);
  final SignedOutCause cause;
}

class SigningIn extends SignInState {
  const SigningIn(this.url);

  /// The authorization URL, once known: shown as copyable text when no browser opens.
  final Uri? url;
}

class SignedIn extends SignInState {
  const SignedIn({required this.subject, this.email});
  final String subject;
  final String? email;
}

/// What went wrong with an interactive sign-in. The package's own messages are logged, never shown.
enum SignInFailure {
  /// The user cancelled.
  cancelled,

  /// No answer from the browser in time: usually a redirect URI the provider rejected, which only
  /// shows on the provider's own error page.
  noBrowserAnswer,

  /// The provider answered with an error (access denied, a client or scope it does not allow).
  rejected,

  /// The provider could not be reached (discovery, token endpoint, network).
  unreachable,
}

class SignInException implements Exception {
  const SignInException(this.failure, [this.detail]);
  final SignInFailure failure;

  /// For the log only.
  final String? detail;

  @override
  String toString() =>
      'SignInException($failure${detail == null ? '' : ': $detail'})';
}

/// The session ended: the user has to sign in again ([SignedOut] with [cause]).
class SignedOutException implements Exception {
  const SignedOutException([this.cause = SignedOutCause.none]);
  final SignedOutCause cause;
  @override
  String toString() => 'SignedOutException($cause)';
}

/// The identity provider could not be reached to renew the token; the session is kept and the
/// renewal is tried again later ([retryAt]).
class IdentityProviderUnreachable implements Exception {
  const IdentityProviderUnreachable(this.retryAt);
  final DateTime retryAt;
  @override
  String toString() => 'IdentityProviderUnreachable(retry at $retryAt)';
}

abstract class SignInSession {
  SignInState get state;
  Stream<SignInState> get states;

  /// Reads the stored tokens; signed in if there are usable ones.
  Future<void> restore();

  /// Interactive sign-in. [present] opens the authorization URL in the browser and returns false
  /// when it could not (the UI then shows the URL to copy; the flow keeps waiting). Throws
  /// [SignInException].
  Future<void> signIn({required Future<bool> Function(Uri url) present});

  /// Cancels a pending [signIn], which then throws [SignInFailure.cancelled].
  void cancelSignIn();

  /// The token to send to the API, renewed first when it expires within [minValidity] (or always
  /// with [forceRefresh]). Concurrent calls share one renewal. Throws [SignedOutException] or
  /// [IdentityProviderUnreachable].
  Future<String> bearerToken({
    Duration minValidity = const Duration(seconds: 120),
    bool forceRefresh = false,
  });

  /// Signs out: the local tokens go first (signed out even without a network), then the refresh
  /// token is revoked where the provider can, and the provider's end-session URL is returned for the
  /// caller to open (null when it has none). [SignOutResult.removedFromDevice] is false when the
  /// secure store did not confirm that the tokens are gone.
  Future<SignOutResult> signOut();

  Future<void> dispose();
}

class SignOutResult {
  const SignOutResult({this.endSessionUrl, this.removedFromDevice = true});

  /// The provider's end-session page with `id_token_hint`, to open in the browser.
  final Uri? endSessionUrl;

  /// False when the secure store did not confirm that the tokens are gone.
  final bool removedFromDevice;
}
