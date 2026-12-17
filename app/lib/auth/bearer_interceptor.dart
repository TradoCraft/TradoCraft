import 'package:dio/dio.dart';

import '../app/session.dart';
import 'sign_in_session.dart';
import 'sign_in_sessions.dart';

/// Sends the token of an interactive sign-in (ADR 0053, the Dio interceptor of phase 4):
/// * every request asks the session for the bearer token named by the provider's `token_use`,
///   renewed first when it expires within 120 s (parallel requests share one renewal);
/// * a 401 is retried once with a forced renewal;
/// * a session the provider ended ([SignedOutException]) signs out this environment only
///   ([onSignedOut]); other environments keep their sign-ins;
/// * a provider that cannot be reached keeps the session: the request fails with
///   [IdentityProviderUnreachable] as its error.
class BearerInterceptor extends Interceptor {
  BearerInterceptor(this.built, this.sessions, this.dio, {this.onSignedOut});

  /// The session the client was made for.
  final Session built;
  final SignInSessions sessions;

  /// The client this interceptor belongs to, for the one retry after a 401.
  final Dio dio;
  final void Function(Session built, SignedOutCause cause)? onSignedOut;

  static const _retried = 'tradocraft.bearerRetried';

  Future<SignInSession> _session() =>
      sessions.restored(built.serverUrl, built.oidc!);

  @override
  Future<void> onRequest(
    RequestOptions options,
    RequestInterceptorHandler handler,
  ) async {
    if (built.oidc == null) return handler.next(options);
    try {
      final token = await (await _session()).bearerToken();
      options.headers['Authorization'] = 'Bearer $token';
      handler.next(options);
    } catch (e) {
      handler.reject(_failure(options, e));
    }
  }

  @override
  Future<void> onError(
    DioException err,
    ErrorInterceptorHandler handler,
  ) async {
    final options = err.requestOptions;
    if (built.oidc == null ||
        err.response?.statusCode != 401 ||
        options.extra[_retried] == true) {
      return handler.next(err);
    }
    try {
      final token = await (await _session()).bearerToken(forceRefresh: true);
      options.extra[_retried] = true;
      options.headers['Authorization'] = 'Bearer $token';
      handler.resolve(await dio.fetch<dynamic>(options));
    } on DioException catch (e) {
      handler.next(e);
    } catch (e) {
      handler.next(_failure(options, e));
    }
  }

  DioException _failure(RequestOptions options, Object e) {
    if (e is SignedOutException) onSignedOut?.call(built, e.cause);
    return DioException(
      requestOptions: options,
      type: DioExceptionType.unknown,
      error: e,
    );
  }
}
