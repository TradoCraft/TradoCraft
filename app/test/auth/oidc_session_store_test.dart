import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/environments.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';

/// The app remembers which provider and person an interactive sign-in is for (never its tokens:
/// those are in the sign-in session's secure store), in the session and in a saved environment.
void main() {
  final provider = SignInProvider(
    issuer: Uri.parse('https://idp.example.com/tenant'),
    clientId: 'app',
    scopes: const ['openid', 'email'],
    tokenUse: TokenUse.accessToken,
  );
  final session = Session(
    serverUrl: 'https://erp.example.com',
    companyId: 'co-1',
    oidc: provider,
    oidcSubject: 'sub-1',
  );

  test('the session store keeps the provider and subject', () async {
    final store = MemoryKvStore();
    await SessionStore.save(session, store);
    expect(store.data.containsKey('access_token'), isFalse);
    final back = await SessionStore.load(store);
    expect(back.oidc, provider);
    expect(back.oidcSubject, 'sub-1');
    expect(back.companyId, 'co-1');
    expect(back.isSignedIn, isTrue);
    expect(back.hasToken, isTrue);
    expect(back.subject, 'sub-1');
    expect(back.credentialKey, session.credentialKey);
  });

  test('signing out forgets the provider and subject', () async {
    final store = MemoryKvStore();
    await SessionStore.save(session, store);
    await SessionStore.save(Session(serverUrl: session.serverUrl), store);
    final back = await SessionStore.load(store);
    expect(back.oidc, isNull);
    expect(back.oidcSubject, isNull);
    expect(back.isSignedIn, isFalse);
  });

  test('a damaged stored provider reads as signed out', () async {
    final store = MemoryKvStore();
    await SessionStore.save(session, store);
    await store.set('oidc_provider', '{not json');
    final back = await SessionStore.load(store);
    expect(back.oidc, isNull);
    expect(back.isSignedIn, isFalse);
  });

  test('a saved environment keeps the interactive sign-in', () {
    final env = AppEnvironment(
      id: 'e1',
      name: 'Live',
      kind: EnvironmentKind.live,
      serverUrl: 'https://old.example.com',
    ).withSession(session);
    final back = AppEnvironment.fromJson(env.toJson())!;
    expect(back.oidc, provider);
    expect(back.oidcSubject, 'sub-1');
    expect(back.serverUrl, 'https://erp.example.com');
    expect(back.copyWith(name: 'Other').oidc, provider);
  });

  test('another person or provider is another sign-in', () {
    Session other({String sub = 'sub-1', String client = 'app'}) => Session(
      serverUrl: session.serverUrl,
      oidc: SignInProvider(
        issuer: provider.issuer,
        clientId: client,
        scopes: provider.scopes,
      ),
      oidcSubject: sub,
    );
    expect(other(sub: 'sub-2').credentialKey, isNot(other().credentialKey));
    expect(other(client: 'b').credentialKey, isNot(other().credentialKey));
  });
}
