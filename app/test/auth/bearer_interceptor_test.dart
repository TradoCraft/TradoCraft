import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/auth/bearer_interceptor.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/auth/sign_in_sessions.dart';

import 'fake_sign_in_session.dart';

/// Answers 401 to tokens in [rejected], 200 otherwise, and records the Authorization headers.
class _Api implements HttpClientAdapter {
  final rejected = <String>{};
  final seen = <String?>[];

  @override
  Future<ResponseBody> fetch(
    RequestOptions o,
    Stream<Uint8List>? body,
    Future<void>? cancel,
  ) async {
    final auth = o.headers['Authorization'] as String?;
    seen.add(auth);
    final token = auth?.replaceFirst('Bearer ', '');
    return ResponseBody.fromString(
      '{}',
      rejected.contains(token) ? 401 : 200,
      headers: {
        Headers.contentTypeHeader: [Headers.jsonContentType],
      },
    );
  }

  @override
  void close({bool force = false}) {}
}

void main() {
  final provider = SignInProvider(
    issuer: Uri.parse('https://idp.example.com'),
    clientId: 'app',
    scopes: const ['openid'],
  );
  final built = Session(
    serverUrl: 'https://erp.example.com',
    oidc: provider,
    oidcSubject: 'sub-1',
  );

  late FakeSignInSession signIn;
  late _Api api;
  late Dio dio;
  late List<SignedOutCause> signedOut;

  setUp(() {
    signIn = FakeSignInSession();
    api = _Api();
    signedOut = [];
    dio = Dio(BaseOptions(baseUrl: 'https://erp.example.com'))
      ..httpClientAdapter = api;
    dio.interceptors.add(
      BearerInterceptor(
        built,
        SignInSessions((_, _) => signIn),
        dio,
        onSignedOut: (_, cause) => signedOut.add(cause),
      ),
    );
  });

  test('every request carries the bearer token', () async {
    signIn.tokens.add('t1');
    await dio.get<Object?>('/api/v1/me');
    expect(api.seen, ['Bearer t1']);
    expect(signIn.bearerCalls, [false]);
  });

  test('a 401 is retried once with a forced renewal', () async {
    signIn.tokens.addAll(['old', 'new']);
    api.rejected.add('old');
    final res = await dio.get<Object?>('/api/v1/me');
    expect(res.statusCode, 200);
    expect(api.seen, ['Bearer old', 'Bearer new']);
    expect(signIn.bearerCalls.first, isFalse);
    expect(signIn.bearerCalls, contains(true));
  });

  test('a second 401 is not retried again', () async {
    signIn.tokens.add('bad');
    api.rejected.add('bad');
    await expectLater(
      dio.get<Object?>('/api/v1/me'),
      throwsA(
        isA<DioException>().having(
          (e) => e.response?.statusCode,
          'status',
          401,
        ),
      ),
    );
    expect(api.seen, ['Bearer bad', 'Bearer bad']);
  });

  test('a session the provider ended signs this environment out', () async {
    signIn.bearerError = const SignedOutException(SignedOutCause.expired);
    await expectLater(
      dio.get<Object?>('/api/v1/me'),
      throwsA(
        isA<DioException>().having(
          (e) => e.error,
          'error',
          isA<SignedOutException>(),
        ),
      ),
    );
    expect(api.seen, isEmpty);
    expect(signedOut, [SignedOutCause.expired]);
  });

  test('an unreachable provider keeps the session', () async {
    signIn.bearerError = IdentityProviderUnreachable(DateTime(2026));
    await expectLater(
      dio.get<Object?>('/api/v1/me'),
      throwsA(
        isA<DioException>().having(
          (e) => e.error,
          'error',
          isA<IdentityProviderUnreachable>(),
        ),
      ),
    );
    expect(signedOut, isEmpty);
  });

  test('a request made after another user signed in is not sent', () async {
    signIn.tokens.add('t1');
    signIn.finish('sub-2');
    await expectLater(
      dio.get<Object?>('/api/v1/me'),
      throwsA(
        isA<DioException>().having(
          (e) => e.error,
          'error',
          isA<StaleSignInException>(),
        ),
      ),
    );
    expect(api.seen, isEmpty);
    expect(signIn.bearerCalls, isEmpty, reason: 'no token is fetched for it');
    expect(signedOut, isEmpty);
  });

  test('a token fetched while another user signs in is not sent', () async {
    signIn.tokens.add('t1');
    signIn.onBearer = (_) => signIn.finish('sub-2');
    await expectLater(
      dio.get<Object?>('/api/v1/me'),
      throwsA(
        isA<DioException>().having(
          (e) => e.error,
          'error',
          isA<StaleSignInException>(),
        ),
      ),
    );
    expect(api.seen, isEmpty);
    expect(signedOut, isEmpty);
  });

  test('the signed-in user may be the one this client was built for', () async {
    signIn.tokens.add('t1');
    signIn.finish('sub-1');
    await dio.get<Object?>('/api/v1/me');
    expect(api.seen, ['Bearer t1']);
  });

  test(
    'a 401 is not replayed when another user signs in during the renewal',
    () async {
      signIn.tokens.addAll(['old', 'new']);
      api.rejected.add('old');
      signIn.onBearer = (forced) {
        if (forced) signIn.finish('sub-2');
      };
      await expectLater(
        dio.get<Object?>('/api/v1/me'),
        throwsA(isA<DioException>()),
      );
      expect(api.seen, ['Bearer old']);
      expect(signedOut, isEmpty);
    },
  );
}
