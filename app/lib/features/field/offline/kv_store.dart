import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../../app/session.dart';

/// The small slice of key/value storage the offline queue and the job cache need.
abstract class KvStore {
  Future<String?> get(String key);
  Future<void> set(String key, String value);
  Future<void> remove(String key);
}

/// Keeps everything in memory (tests, and the fallback when the platform store is not available).
class MemoryKvStore implements KvStore {
  final Map<String, String> data = {};

  @override
  Future<String?> get(String key) async => data[key];

  @override
  Future<void> set(String key, String value) async => data[key] = value;

  @override
  Future<void> remove(String key) async => data.remove(key);
}

/// [SharedPreferences], opened on first use. When it cannot be opened (a platform without the
/// plugin, a widget test) the data lives in memory for the rest of the session instead.
class PrefsKvStore implements KvStore {
  Future<KvStore>? _inner;

  Future<KvStore> _open() => _inner ??= SharedPreferences.getInstance()
      .then<KvStore>(_Prefs.new)
      .catchError((Object _) => MemoryKvStore());

  @override
  Future<String?> get(String key) async => (await _open()).get(key);

  @override
  Future<void> set(String key, String value) async =>
      (await _open()).set(key, value);

  @override
  Future<void> remove(String key) async => (await _open()).remove(key);
}

class _Prefs implements KvStore {
  _Prefs(this._p);
  final SharedPreferences _p;

  @override
  Future<String?> get(String key) async => _p.getString(key);

  @override
  Future<void> set(String key, String value) async {
    if (!await _p.setString(key, value)) {
      throw StateError('Could not save $key on this device');
    }
  }

  @override
  Future<void> remove(String key) async {
    await _p.remove(key);
  }
}

/// The device storage under [store]'s prefixes: two scoped stores of one device share it.
KvStore rootStore(KvStore store) =>
    store is ScopedKvStore ? rootStore(store._inner) : store;

/// Prefixes every key, so that two people using the same device do not see (or send) each
/// other's waiting changes and cached jobs.
class ScopedKvStore implements KvStore {
  ScopedKvStore(this._inner, this._scope);
  final KvStore _inner;
  final String _scope;

  String _k(String key) => '$_scope:$key';

  @override
  Future<String?> get(String key) => _inner.get(_k(key));

  @override
  Future<void> set(String key, String value) => _inner.set(_k(key), value);

  @override
  Future<void> remove(String key) => _inner.remove(_k(key));
}

/// The device storage; tests override it with a [MemoryKvStore].
final kvStoreProvider = Provider<KvStore>((ref) => PrefsKvStore());

/// The storage of the signed-in user: the dev user's e-mail, or for a token sign-in the company
/// and the token's subject (the token itself changes and is never used as a key). Two people of
/// one company on one device therefore never see or send each other's waiting changes and cached
/// jobs (and their tabs and list settings, which use this storage too). A token whose subject
/// cannot be read gets storage in memory only, so nothing is kept on the device under a name
/// another person could share.
final userKvStoreProvider = Provider<KvStore>((ref) {
  final s = ref.watch(sessionProvider);
  final device = ref.watch(kvStoreProvider);
  if (s.devUser?.isNotEmpty ?? false) {
    return ScopedKvStore(device, '${s.serverUrl}|dev:${s.devUser}');
  }
  final token = s.accessToken ?? '';
  if (token.isEmpty) {
    // Signed out: nobody to tell apart (the screens behind the login keep their old name).
    return ScopedKvStore(device, '${s.serverUrl}|token:${s.companyId ?? ''}');
  }
  final sub = tokenSubject(token);
  if (sub == null) return MemoryKvStore();
  return ScopedKvStore(
    device,
    '${s.serverUrl}|token:${s.companyId ?? ''}:$sub',
  );
});

/// For a token sign-in pinned to a company, the storage the same person (the same token subject)
/// used before the company was pinned; null otherwise. A session restored without a company
/// keeps its offline writes there until `/me` pins one, so the queue moves them over.
final unpinnedKvStoreProvider = Provider<KvStore?>((ref) {
  final s = ref.watch(sessionProvider);
  if ((s.devUser?.isNotEmpty ?? false) || s.companyId == null) return null;
  final sub = tokenSubject(s.accessToken ?? '');
  if (sub == null) return null;
  return ScopedKvStore(
    ref.watch(kvStoreProvider),
    '${s.serverUrl}|token::$sub',
  );
});
