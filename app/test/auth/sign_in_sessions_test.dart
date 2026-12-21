import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/auth/sign_in_sessions.dart';

import 'fake_sign_in_session.dart';

void main() {
  const server = 'https://erp.example.com';
  SignInProvider provider({
    String issuer = 'https://idp.example.com',
    List<String> scopes = const ['openid'],
    TokenUse tokenUse = TokenUse.idToken,
  }) => SignInProvider(
    issuer: Uri.parse(issuer),
    clientId: 'app',
    scopes: scopes,
    tokenUse: tokenUse,
  );

  group('SignInSessions', () {
    late List<FakeSignInSession> made;
    late SignInSessions sessions;

    setUp(() {
      made = [];
      sessions = SignInSessions((_, _) {
        final s = FakeSignInSession();
        made.add(s);
        return s;
      });
    });

    test('the same provider gets the same session', () {
      final a = sessions.sessionFor(server, provider());
      final b = sessions.sessionFor(server, provider());
      expect(identical(a, b), isTrue);
      expect(made, hasLength(1));
    });

    for (final (what, changed) in [
      ('scopes', provider(scopes: const ['openid', 'email'])),
      ('token use', provider(tokenUse: TokenUse.accessToken)),
    ]) {
      test(
        'a provider described with other $what replaces the session',
        () async {
          final first = await sessions.restored(server, provider());
          final next = sessions.sessionFor(server, changed);
          expect(identical(first, next), isFalse);
          expect(made, hasLength(2));
          expect((first as FakeSignInSession).disposed, isTrue);
          expect(
            identical(await sessions.restored(server, changed), next),
            isTrue,
            reason: 'the new session is restored, not the old one',
          );
        },
      );
    }
  });

  group('Session.storageSubject', () {
    Session oidc(String issuer, String sub) => Session(
      serverUrl: server,
      oidc: provider(issuer: issuer),
      oidcSubject: sub,
    );

    test('qualifies an interactive sign-in by its issuer', () {
      final a = oidc('https://a.example.com', 'same');
      final b = oidc('https://b.example.com', 'same');
      expect(a.storageSubject, 'oidc:https://a.example.com#same');
      expect(a.storageSubject, isNot(b.storageSubject));
    });

    test('is null before anyone signed in with the provider', () {
      expect(
        Session(serverUrl: server, oidc: provider()).storageSubject,
        isNull,
      );
    });

    test('keeps the bare subject of a pasted token', () {
      String part(Object o) =>
          base64Url.encode(utf8.encode(jsonEncode(o))).replaceAll('=', '');
      final jwt = '${part({'alg': 'none'})}.${part({'sub': 'tech-1'})}.sig';
      expect(
        Session(serverUrl: server, accessToken: jwt).storageSubject,
        'tech-1',
      );
    });
  });
}
