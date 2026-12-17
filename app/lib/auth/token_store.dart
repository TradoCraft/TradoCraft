import 'dart:async';
import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';

/// The platform's secure storage as the token store sees it: unlike `PlatformSecretStore`, a
/// failure is thrown, not hidden, so the store can tell a hang or an error from a missing value.
abstract class TokenPlatform {
  Future<String?> read(String key);
  Future<void> write(String key, String value);
  Future<void> delete(String key);
}

/// `flutter_secure_storage`: Keychain, Keystore-backed preferences, libsecret, Credential Manager.
class SecureTokenPlatform implements TokenPlatform {
  SecureTokenPlatform([FlutterSecureStorage? storage])
    : _storage = storage ?? const FlutterSecureStorage();

  final FlutterSecureStorage _storage;

  @override
  Future<String?> read(String key) => _storage.read(key: key);

  @override
  Future<void> write(String key, String value) =>
      _storage.write(key: key, value: value);

  @override
  Future<void> delete(String key) => _storage.delete(key: key);
}

/// The platform store did not answer in time or failed; the session continues in memory.
class TokenStoreUnavailable implements Exception {
  const TokenStoreUnavailable(this.cause);
  final Object cause;
  @override
  String toString() => 'secure storage unavailable: $cause';
}

/// What a session keeps between runs: its token record, under the generation it was written in.
typedef TokenRecord = ({int generation, Map<String, String> values});

/// The tokens of one sign-in session (one environment and provider), ADR 0053 "Storage".
///
/// * Every platform call has a [timeout] (3 s): a locked keyring without a prompter never answers.
///   The first failure or timeout switches the session to memory for the rest of the run
///   ([memoryOnly], [onMemoryFallback]); nothing is written to a plain file.
/// * Generations: [generation] goes up on sign-out ([invalidate]), on a terminal refresh failure and
///   on the switch to memory. A write captures the generation it started in and is dropped if the
///   generation changed before it reaches the platform or before it reports success, so a late
///   write cannot bring tokens back after a sign-out.
/// * The platform keeps the highest generation it has accepted (`<key>#gen`). A write in a lower
///   one is refused there, and a delete is conditional ([invalidate] removes the record only if it
///   was written in a generation at most the one being ended), so a late write of an older attempt
///   can neither overwrite nor delete the tokens of a newer sign-in.
/// * Every check-and-write runs under one lock per key for the whole process, so two stores of the
///   same key (there is normally one: `SignInSessions`) cannot interleave. Two processes on the same
///   profile are not coordinated: the platform stores have no compare-and-swap, and a profile is
///   meant for one window (see `profile.dart`).
/// * A record write that times out may still land later. The key's lock stays taken until it has
///   (so no newer record can be written and then overwritten by it); when it lands, the accepted
///   generation is raised above it (a later [open] ignores it even if the delete fails) and it is
///   deleted. Until that has succeeded, no store of the key reports the tokens as gone, and
///   [invalidate] does not wait for a platform that does not answer.
class TokenStore {
  TokenStore(
    this._platform,
    this.key, {
    this.timeout = const Duration(seconds: 3),
    this.onMemoryFallback,
  });

  final TokenPlatform _platform;

  /// The session id: `<environment id>/<provider id>`.
  final String key;
  final Duration timeout;

  /// Called once when the session switches to memory, so the UI can say so.
  final void Function(Object cause)? onMemoryFallback;

  String get _recordKey => 'tradocraft.oidc:$key';
  String get _genKey => 'tradocraft.oidc:$key#gen';

  bool _memoryOnly = false;
  int _generation = 0;
  Map<String, String>? _memory;

  /// False only while this run knows the platform holds no record of this session (read none, wrote
  /// none since): then a sign-out in memory-only mode has nothing left to remove.
  bool _platformMayHoldRecord = true;

  /// Record writes per key that timed out and have not been cleaned up yet (all stores of the
  /// process).
  static final Map<String, int> _late = {};

  int get _lateWrites => _late[_recordKey] ?? 0;

  /// One lock chain per record key in this process.
  static final Map<String, Future<void>> _locks = {};

  /// True once the platform store failed or timed out in this run.
  bool get memoryOnly => _memoryOnly;

  /// The current generation.
  int get generation => _generation;

  /// Runs [body] after every earlier operation on this key has finished.
  Future<T> _locked<T>(Future<T> Function() body) {
    final key = _recordKey;
    final run = (_locks[key] ?? Future<void>.value()).then((_) => body());
    final done = run.then<void>((_) {}, onError: (Object _) {});
    _locks[key] = done;
    // Forget the chain once it is idle, so the map does not grow.
    done.then((_) {
      if (identical(_locks[key], done)) _locks.remove(key);
    });
    return run;
  }

  Future<T> _call<T>(Future<T> Function() op) async {
    try {
      return await op().timeout(timeout);
    } catch (e) {
      _fallBack(e);
      throw TokenStoreUnavailable(e);
    }
  }

  void _fallBack(Object cause) {
    if (_memoryOnly) return;
    _memoryOnly = true;
    // Writes started before the switch belong to the platform era: they must not land.
    _generation++;
    onMemoryFallback?.call(cause);
  }

  Future<int> _storedGeneration() async =>
      int.tryParse(await _call(() => _platform.read(_genKey)) ?? '') ?? 0;

  TokenRecord? _decode(String? raw) {
    if (raw == null) return null;
    try {
      final json = jsonDecode(raw);
      if (json is! Map) return null;
      final gen = json['generation'];
      final values = json['values'];
      if (gen is! int || values is! Map) return null;
      return (
        generation: gen,
        values: {
          for (final e in values.entries)
            if (e.value is String) '${e.key}': e.value as String,
        },
      );
    } catch (_) {
      return null;
    }
  }

  /// Reads the stored tokens on start-up and takes over the stored generation. Null when there are
  /// none, when they are from an older generation than the store has accepted since, or when the
  /// platform store is unavailable (the session is then memory-only and empty).
  Future<Map<String, String>?> open() {
    // Memory only: nothing to ask the platform (whose late writes may still hold the lock).
    if (_memoryOnly) return Future.value(_memory);
    return _locked(_open);
  }

  Future<Map<String, String>?> _open() async {
    if (_memoryOnly) return _memory;
    try {
      final accepted = await _storedGeneration();
      final record = _decode(await _call(() => _platform.read(_recordKey)));
      _generation = [
        accepted,
        record?.generation ?? 0,
        _generation,
      ].reduce((a, b) => a > b ? a : b);
      _platformMayHoldRecord = record != null;
      if (record == null || record.generation < accepted) return null;
      return record.values;
    } on TokenStoreUnavailable {
      return _memory;
    }
  }

  /// Stores [values] for the current generation. Returns false when the write was dropped (the
  /// generation moved on, or the platform has accepted a newer one) or went to memory only.
  Future<bool> write(Map<String, String> values) {
    final started = _generation;
    if (_memoryOnly) {
      _memory = Map.of(values);
      return Future.value(false);
    }
    return _locked(() async {
      if (started != _generation) return false;
      if (_memoryOnly) {
        _memory = Map.of(values);
        return false;
      }
      try {
        final accepted = await _storedGeneration();
        if (started < accepted || started != _generation) return false;
        final record = jsonEncode({'generation': started, 'values': values});
        await _call(() => _platform.write(_genKey, '$started'));
        _platformMayHoldRecord = true;
        final writing = _platform.write(_recordKey, record);
        try {
          await _call(() => writing);
        } on TokenStoreUnavailable {
          _removeWhenLanded(writing, started);
          rethrow;
        }
        // Ended while the write ran: the invalidate that ended it is queued behind this write and
        // removes the record (written in an older generation) when it runs.
        return started == _generation;
      } on TokenStoreUnavailable {
        if (started == _generation - 1) _memory = Map.of(values);
        return false;
      }
    });
  }

  /// A record write of [generation] that timed out. Queued next on the key's lock, so nothing else
  /// touches the key until the write has settled: if it landed, the accepted generation is raised
  /// above it and it is deleted (only a record of that generation or older). It counts as late
  /// until that succeeds; if the platform fails here, it stays counted for the run.
  void _removeWhenLanded(Future<void> writing, int generation) {
    final key = _recordKey;
    _late[key] = (_late[key] ?? 0) + 1;
    void done() {
      final n = (_late[key] ?? 1) - 1;
      if (n <= 0) {
        _late.remove(key);
      } else {
        _late[key] = n;
      }
    }

    unawaited(
      _locked(() async {
        try {
          await writing;
        } catch (_) {
          done(); // It never landed.
          return;
        }
        try {
          final accepted = await _storedGeneration();
          if (accepted <= generation) {
            await _call(() => _platform.write(_genKey, '${generation + 1}'));
          }
          await _deleteUpTo(generation);
          done();
        } on TokenStoreUnavailable {
          // Not cleaned up: never reported as gone in this run.
        }
      }),
    );
  }

  /// Ends the current generation (sign-out, terminal refresh failure): pending writes are dropped
  /// and the stored record goes if it was written in this generation or an earlier one. Returns
  /// whether nothing of it is known to be left (false when the platform store did not answer).
  Future<bool> invalidate() {
    final ending = _generation;
    _generation++;
    _memory = null;
    if (_lateWrites > 0) {
      // A timed-out write may still land: the platform part runs once it has settled, and the
      // tokens cannot be reported as gone now.
      unawaited(_locked(() => _invalidate(ending)));
      return Future.value(false);
    }
    return _locked(() => _invalidate(ending));
  }

  Future<bool> _invalidate(int ending) async {
    if (_memoryOnly && !_platformMayHoldRecord && _lateWrites == 0) {
      return true;
    }
    try {
      final accepted = await _storedGeneration();
      if (_generation > accepted) {
        await _call(() => _platform.write(_genKey, '$_generation'));
      }
      await _deleteUpTo(ending);
      _platformMayHoldRecord = false;
      // A write that timed out may still land: not gone yet as far as anyone can tell.
      return _lateWrites == 0;
    } on TokenStoreUnavailable {
      return false;
    }
  }

  Future<void> _deleteUpTo(int generation) async {
    final record = _decode(await _call(() => _platform.read(_recordKey)));
    if (record != null && record.generation <= generation) {
      await _call(() => _platform.delete(_recordKey));
    }
  }
}
