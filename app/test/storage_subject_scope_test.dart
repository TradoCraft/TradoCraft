import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/auth/sign_in_session.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/tutorial/api_events.dart';
import 'package:tradocraft_app/features/tutorial/controller.dart';

/// Two providers may hand out the same `sub` to different people: what is kept per person on the
/// device is told apart by issuer too.
void main() {
  final store = MemoryKvStore();

  ProviderContainer signedIn(String issuer) {
    final c = ProviderContainer(
      overrides: [
        initialSessionProvider.overrideWithValue(
          Session(
            serverUrl: 'http://test',
            oidc: SignInProvider(
              issuer: Uri.parse(issuer),
              clientId: 'app',
              scopes: const ['openid'],
            ),
            oidcSubject: 'same',
            companyId: 'co',
          ),
        ),
        kvStoreProvider.overrideWithValue(store),
      ],
    );
    addTearDown(c.dispose);
    return c;
  }

  test('offline storage is kept per issuer', () async {
    final a = signedIn('https://a.example.com');
    final b = signedIn('https://b.example.com');
    await a.read(userKvStoreProvider).set('k', 'a');
    await a.read(unpinnedKvStoreProvider)!.set('u', 'a');
    expect(await b.read(userKvStoreProvider).get('k'), isNull);
    expect(await b.read(unpinnedKvStoreProvider)!.get('u'), isNull);
    expect(
      await signedIn('https://a.example.com')
          .read(userKvStoreProvider)
          .get('k'),
      'a',
    );
  });

  test('the tutorial is kept per issuer', () {
    expect(
      signedIn('https://a.example.com').read(tutorialScopeProvider),
      isNot(signedIn('https://b.example.com').read(tutorialScopeProvider)),
    );
  });

  test('tutorial events are told apart per issuer', () {
    String id(String issuer) =>
        tutorialSessionId(signedIn(issuer).read(sessionProvider));
    expect(id('https://a.example.com'), isNot(id('https://b.example.com')));
  });
}
