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
/// * Every operation on a key runs alone and in order, one queue per key for the whole process: an
///   operation keeps the queue until its platform calls have settled, even after its caller stopped
///   waiting. So a write can never land after an operation queued behind it, and two stores of the
///   same key (there is normally one: `SignInSessions`) cannot interleave. Two processes on the same
///   profile are not coordinated: the platform stores have no compare-and-swap, and a profile is
///   meant for one window (see `profile.dart`).
/// * A caller waits at most [timeout] (3 s) for its operation: a locked keyring without a prompter
///   never answers. The first failure or timeout switches the session to memory for the rest of the
///   run ([memoryOnly], [onMemoryFallback]); nothing is written to a plain file. The operation
///   itself stays queued and still runs, so a sign-out that timed out still removes the record once
///   the platform answers.
/// * Generations: [generation] goes up on sign-out ([invalidate]), on a terminal refresh failure and
///   on the switch to memory. A write captures the generation it started in and is dropped if the
///   generation changed before it runs; a write that lands after its generation ended removes its
///   record again (best effort; a sign-out queued behind it removes it in any case).
/// * The platform keeps the highest generation it has accepted (`<key>#gen`). A write in a lower
///   one is refused there, and a delete is conditional ([invalidate] removes the record only if it
///   was written in a generation at most the one being ended), so a store that is behind can
///   neither overwrite nor delete the tokens of a newer sign-in.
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

  /// One queue per record key in this process.
  static final Map<String, Future<void>> _queues = {};

  /// True once the platform store failed or timed out in this run.
  bool get memoryOnly => _memoryOnly;

  /// The current generation.
  int get generation => _generation;

  /// Queues [op] behind every earlier operation on this key; the queue moves on only once [op] has
  /// settled. The caller waits at most [timeout]: on a timeout or a platform error the session
  /// switches to memory and gets [fallback]'s answer, while [op] still runs in its turn.
  Future<T> _run<T>(Future<T> Function() op, T Function() fallback) async {
    final key = _recordKey;
    final run = (_queues[key] ?? Future<void>.value()).then((_) => op());
    final done = run.then<void>((_) {}, onError: (Object _) {});
    _queues[key] = done;
    // Forget the queue once it is idle, so the map does not grow.
    done.then((_) {
      if (identical(_queues[key], done)) _queues.remove(key);
    });
    try {
      return await run.timeout(timeout);
    } catch (e) {
      _fallBack(e);
      return fallback();
    }
  }

  void _fallBack(Object cause) {
    if (_memoryOnly) return;
    _memoryOnly = true;
    // Writes started before the switch belong to the platform era: they must not stay.
    _generation++;
    onMemoryFallback?.call(cause);
  }

  Future<int> _storedGeneration() async =>
      int.tryParse(await _platform.read(_genKey) ?? '') ?? 0;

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
    if (_memoryOnly) return Future.value(_memory);
    return _run(_open, () => _memory);
  }

  Future<Map<String, String>?> _open() async {
    if (_memoryOnly) return _memory;
    final accepted = await _storedGeneration();
    final record = _decode(await _platform.read(_recordKey));
    _generation = [
      accepted,
      record?.generation ?? 0,
      _generation,
    ].reduce((a, b) => a > b ? a : b);
    _platformMayHoldRecord = record != null;
    if (record == null || record.generation < accepted) return null;
    return record.values;
  }

  /// Stores [values] for the current generation. Returns false when the write was dropped (the
  /// generation moved on, or the platform has accepted a newer one) or went to memory only.
  Future<bool> write(Map<String, String> values) {
    final started = _generation;
    if (_memoryOnly) {
      _memory = Map.of(values);
      return Future.value(false);
    }
    return _run(() => _write(started, values), () {
      // The switch to memory raised the generation by one; anything more is a sign-out.
      if (started == _generation - 1) _memory = Map.of(values);
      return false;
    });
  }

  Future<bool> _write(int started, Map<String, String> values) async {
    if (started != _generation || _memoryOnly) return false;
    final accepted = await _storedGeneration();
    if (started < accepted || started != _generation) return false;
    final record = jsonEncode({'generation': started, 'values': values});
    await _platform.write(_genKey, '$started');
    _platformMayHoldRecord = true;
    await _platform.write(_recordKey, record);
    if (started == _generation) return true;
    // The generation ended while the write ran (a sign-out, or the caller stopped waiting): take
    // the record back while the queue is still ours. A sign-out queued behind removes it anyway.
    try {
      await _fence(started);
    } catch (_) {}
    return false;
  }

  /// Raises the accepted generation above [ending] and removes a record written up to it.
  Future<void> _fence(int ending) async {
    final accepted = await _storedGeneration();
    final next = _generation > ending ? _generation : ending + 1;
    if (next > accepted) await _platform.write(_genKey, '$next');
    final record = _decode(await _platform.read(_recordKey));
    if (record != null && record.generation <= ending) {
      await _platform.delete(_recordKey);
    }
  }

  /// Ends the current generation (sign-out, terminal refresh failure): pending writes are dropped
  /// and the stored record goes if it was written in this generation or an earlier one. Returns
  /// whether nothing of it is known to be left (false when the platform store did not answer in
  /// time; the removal still runs once it does).
  Future<bool> invalidate() {
    final ending = _generation;
    _generation++;
    _memory = null;
    if (_memoryOnly && !_platformMayHoldRecord) return Future.value(true);
    return _run(() async {
      await _fence(ending);
      _platformMayHoldRecord = false;
      return true;
    }, () => false);
  }
}
