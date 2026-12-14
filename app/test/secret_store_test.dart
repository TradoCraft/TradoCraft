import 'dart:convert';

import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/secret_store.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';

void main() {
  late MemoryKvStore plain;
  late MemorySecretStore secrets;
  late SecureKvStore store;

  setUp(() {
    plain = MemoryKvStore();
    secrets = MemorySecretStore();
    store = SecureKvStore(plain, secrets);
  });

  test(
    'the session token goes to the secret store, not the plain one',
    () async {
      await SessionStore.save(
        const Session(
          serverUrl: 'https://x.test',
          accessToken: 'tok-1',
          companyId: 'c1',
        ),
        store,
      );
      expect(plain.data.containsKey('access_token'), isFalse);
      expect(secrets.data.values, contains('tok-1'));
      expect(plain.data['company_id'], 'c1');
      final loaded = await SessionStore.load(store);
      expect(loaded.accessToken, 'tok-1');
      expect(loaded.serverUrl, 'https://x.test');
    },
  );

  test('signing out deletes the token everywhere', () async {
    await SessionStore.save(
      const Session(serverUrl: 'u', accessToken: 'tok'),
      store,
    );
    await SessionStore.save(const Session(serverUrl: 'u'), store);
    expect(secrets.data, isEmpty);
    expect((await SessionStore.load(store)).accessToken, isNull);
  });

  test('migrates an old plain token once', () async {
    plain.data['access_token'] = 'old';
    expect(await store.get('access_token'), 'old');
    expect(plain.data.containsKey('access_token'), isFalse);
    expect(secrets.data.values, ['old']);
    expect(await store.get('access_token'), 'old');
  });

  test('migration keeps a newer secure token', () async {
    await store.set('access_token', 'new');
    plain.data['access_token'] = 'old';
    expect(await store.get('access_token'), 'new');
    expect(plain.data.containsKey('access_token'), isFalse);
  });

  test('environment tokens are stripped from the stored list', () async {
    final list = jsonEncode({
      'active': 'env-1',
      'items': [
        {'id': 'env-1', 'url': 'u', 'token': 'secret-env', 'dev': null},
        {'id': 'env-2', 'url': 'v', 'token': null},
      ],
    });
    await store.set('environments', list);
    expect(plain.data['environments'], isNot(contains('secret-env')));
    expect(secrets.data.values, ['secret-env']);
    final back = jsonDecode((await store.get('environments'))!) as Map;
    final items = back['items'] as List;
    expect((items[0] as Map)['token'], 'secret-env');
    expect((items[1] as Map)['token'], isNull);
  });

  test('a removed environment takes its token with it', () async {
    await store.set(
      'environments',
      jsonEncode({
        'active': 'env-1',
        'items': [
          {'id': 'env-1', 'url': 'u', 'token': 'keep'},
          {'id': 'env-2', 'url': 'v', 'token': 'gone'},
        ],
      }),
    );
    expect(secrets.data.values, containsAll(['keep', 'gone']));
    await store.set(
      'environments',
      jsonEncode({
        'active': 'env-1',
        'items': [
          {'id': 'env-1', 'url': 'u', 'token': 'keep'},
        ],
      }),
    );
    expect(secrets.data.values, ['keep']);
  });

  test('migrates tokens inside an old environments list', () async {
    plain.data['environments'] = jsonEncode({
      'active': 'env-1',
      'items': [
        {'id': 'env-1', 'url': 'u', 'token': 'legacy'},
      ],
    });
    final back = jsonDecode((await store.get('environments'))!) as Map;
    expect(((back['items'] as List)[0] as Map)['token'], 'legacy');
    expect(plain.data['environments'], isNot(contains('legacy')));
    expect(secrets.data.values, ['legacy']);
  });

  test('other keys stay in the plain store', () async {
    await store.set('locale', 'nl');
    expect(plain.data['locale'], 'nl');
    expect(secrets.data, isEmpty);
    await store.remove('locale');
    expect(await store.get('locale'), isNull);
  });

  test('profiles do not share secrets', () async {
    final a = SecureKvStore(MemoryKvStore(), secrets, namespace: 'a');
    final b = SecureKvStore(MemoryKvStore(), secrets, namespace: 'b');
    await a.set('access_token', 'ta');
    expect(await b.get('access_token'), isNull);
  });

  test('a save that removes an environment cannot delete the token of a later save', () async {
    String list(Map<String, String> tokens) => jsonEncode({
      'active': 'env-1',
      'items': [
        for (final e in tokens.entries)
          {'id': e.key, 'url': 'u', 'token': e.value},
      ],
    });
    await store.set('environments', list({'env-1': 'a', 'env-2': 'old'}));
    // Hold the first save just before its clean-up; the second reuses the removed id.
    final gated = _GatedKvStore(plain);
    final s2 = SecureKvStore(gated, secrets);
    final gate = gated.gate = Completer<void>();
    final removal = s2.set('environments', list({'env-1': 'a'}));
    await Future<void>.delayed(Duration.zero);
    final readd = s2.set('environments', list({'env-1': 'a', 'env-2': 'new'}));
    await Future<void>.delayed(Duration.zero);
    gate.complete();
    await Future.wait([removal, readd]);
    final back = jsonDecode((await s2.get('environments'))!) as Map;
    final env2 = (back['items'] as List).cast<Map>().firstWhere(
      (e) => e['id'] == 'env-2',
    );
    expect(env2['token'], 'new');
  });

  test(
    'a token that could not be deleted is deleted on a later save',
    () async {
      final sticky = _StickySecretStore();
      final s2 = SecureKvStore(plain, sticky);
      String list(List<String> ids) => jsonEncode({
        'active': 'env-1',
        'items': [
          for (final id in ids) {'id': id, 'url': 'u', 'token': 't-$id'},
        ],
      });
      await s2.set('environments', list(['env-1', 'env-2']));
      sticky.stuck = true;
      await s2.set('environments', list(['env-1']));
      expect(sticky.data.values, contains('t-env-2'));
      sticky.stuck = false;
      await s2.set('environments', list(['env-1']));
      expect(sticky.data.values, ['t-env-1']);
    },
  );

  group('signing out', () {
    const signedIn = Session(serverUrl: 'u', accessToken: 'tok');

    Future<ProviderContainer> signedInWith(SecureKvStore kv) async {
      await SessionStore.save(signedIn, kv);
      final c = ProviderContainer(
        overrides: [
          initialSessionProvider.overrideWithValue(signedIn),
          kvStoreProvider.overrideWithValue(kv),
        ],
      );
      addTearDown(c.dispose);
      return c;
    }

    test('forgets the token on this device', () async {
      final platform = _FlakyStorage();
      final c = await signedInWith(
        SecureKvStore(plain, PlatformSecretStore(platform)),
      );
      await c.read(sessionProvider.notifier).signOut();
      expect(c.read(sessionProvider).isSignedIn, isFalse);
      expect(platform.data, isEmpty);
    });

    test('says so when the secure store cannot delete the token, so the app can warn', () async {
      final platform = _FlakyStorage();
      final c = await signedInWith(
        SecureKvStore(plain, PlatformSecretStore(platform)),
      );
      platform.failing = true;
      await expectLater(
        c.read(sessionProvider.notifier).signOut(),
        throwsStateError,
      );
      // Signed out for now; the token the next start would find is still there.
      expect(c.read(sessionProvider).isSignedIn, isFalse);
      expect(platform.data.values, contains('tok'));
    });
  });

  test("says so when the active environment's copy of the sign-in cannot be deleted", () async {
    final platform = _FlakyStorage();
    final kv = SecureKvStore(plain, PlatformSecretStore(platform));
    await SessionStore.save(
      const Session(serverUrl: 'u', accessToken: 'tok'),
      kv,
    );
    await kv.set(
      'environments',
      jsonEncode({
        'active': 'env-1',
        'items': [
          {'id': 'env-1', 'url': 'u', 'token': 'tok'},
          {'id': 'env-2', 'url': 'v', 'token': 'other'},
        ],
      }),
    );
    platform.undeletable.add('tradocraft::env_token:env-1');
    expect(await kv.forgetSessionToken(), isFalse);
    platform.undeletable.clear();
    expect(await kv.forgetSessionToken(), isTrue);
    // Only the active environment's sign-in goes; the other one stays.
    expect(platform.data.values, ['other']);
  });

  group('PlatformSecretStore.deleteConfirmed', () {
    test(
      'a failed delete and a failed read are not taken for a deleted token',
      () async {
        final platform = _FlakyStorage();
        final store = PlatformSecretStore(platform);
        await store.write('k', 'v');
        platform.failing = true;
        expect(await store.deleteConfirmed('k'), isFalse);
        platform.failing = false;
        expect(await store.deleteConfirmed('k'), isTrue);
      },
    );

    test(
      'a token an earlier run stored stays pending until it can be deleted',
      () async {
        final platform = _FlakyStorage();
        String list(List<String> ids) => jsonEncode({
          'active': 'env-1',
          'items': [
            for (final id in ids) {'id': id, 'url': 'u', 'token': 't-$id'},
          ],
        });
        await SecureKvStore(
          plain,
          PlatformSecretStore(platform),
        ).set('environments', list(['env-1', 'env-2']));
        expect(platform.data.values, containsAll(['t-env-1', 't-env-2']));

        // A restart: the store has not answered once in this run, then fails altogether.
        platform.failing = true;
        final restarted = SecureKvStore(plain, PlatformSecretStore(platform));
        await restarted.set('environments', list(['env-1']));
        platform.failing = false;
        expect(platform.data.values, contains('t-env-2'));

        // The next save, with the store back, removes what was left.
        await restarted.set('environments', list(['env-1']));
        expect(platform.data.values, ['t-env-1']);
      },
    );
  });
}

class _GatedKvStore implements KvStore {
  _GatedKvStore(this._inner);
  final KvStore _inner;
  Completer<void>? gate;

  @override
  Future<String?> get(String key) => _inner.get(key);

  @override
  Future<void> set(String key, String value) async {
    final g = gate;
    if (key == 'environments' && g != null) {
      gate = null;
      await g.future;
    }
    await _inner.set(key, value);
  }

  @override
  Future<void> remove(String key) => _inner.remove(key);
}

class _StickySecretStore extends MemorySecretStore {
  bool stuck = false;

  @override
  Future<void> delete(String key) async {
    if (!stuck) await super.delete(key);
  }
}

class _FlakyStorage implements FlutterSecureStorage {
  final data = <String, String>{};
  bool failing = false;

  /// Keys whose delete fails while the rest of the store works.
  final undeletable = <String>{};

  void _check() {
    if (failing) throw StateError('no secure store');
  }

  @override
  Future<String?> read({
    required String key,
    AppleOptions? iOptions,
    AndroidOptions? aOptions,
    LinuxOptions? lOptions,
    WebOptions? webOptions,
    AppleOptions? mOptions,
    WindowsOptions? wOptions,
  }) async {
    _check();
    return data[key];
  }

  @override
  Future<void> write({
    required String key,
    required String? value,
    AppleOptions? iOptions,
    AndroidOptions? aOptions,
    LinuxOptions? lOptions,
    WebOptions? webOptions,
    AppleOptions? mOptions,
    WindowsOptions? wOptions,
  }) async {
    _check();
    if (value == null) {
      data.remove(key);
    } else {
      data[key] = value;
    }
  }

  @override
  Future<void> delete({
    required String key,
    AppleOptions? iOptions,
    AndroidOptions? aOptions,
    LinuxOptions? lOptions,
    WebOptions? webOptions,
    AppleOptions? mOptions,
    WindowsOptions? wOptions,
  }) async {
    _check();
    if (undeletable.contains(key)) throw StateError('cannot delete $key');
    data.remove(key);
  }

  @override
  dynamic noSuchMethod(Invocation invocation) => super.noSuchMethod(invocation);
}
