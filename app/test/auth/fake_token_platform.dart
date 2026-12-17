import 'dart:async';

import 'package:tradocraft_app/auth/token_store.dart';

/// An in-memory [TokenPlatform] that a test can make hang, fail or hold a write.
class FakeTokenPlatform implements TokenPlatform {
  final Map<String, String> data = {};

  /// Every call fails with this.
  Object? fail;

  /// Writes and deletes fail with this (reads still answer).
  Object? failChanges;

  /// Every call waits for this before it answers (a locked keyring).
  Completer<void>? hang;

  /// Writes of the record wait for this (a slow write that completes late).
  Completer<void>? holdRecordWrites;

  int writes = 0;

  /// The next record write fails with this (once).
  Object? failNextRecordWrite;

  /// Only the next write of the generation marker (`#gen`) waits for this.
  Completer<void>? holdNextGenWrite;

  /// Only the next delete waits for this.
  Completer<void>? holdNextDelete;

  /// Only the next record write waits for this.
  Completer<void>? holdNextRecordWrite;

  /// Completes when the record write of [holdNextRecordWrite] has started waiting.
  Completer<void> nextRecordWriteHeld = Completer<void>();

  /// Completes when a record write starts waiting for [holdRecordWrites].
  Completer<void> recordWriteHeld = Completer<void>();

  Future<void> _gate() async {
    final f = fail;
    if (f != null) throw f;
    final h = hang;
    if (h != null) await h.future;
  }

  @override
  Future<String?> read(String key) async {
    await _gate();
    return data[key];
  }

  @override
  Future<void> write(String key, String value) async {
    await _gate();
    final changes = failChanges;
    if (changes != null) throw changes;
    final genHold = key.endsWith('#gen') ? holdNextGenWrite : null;
    if (genHold != null) {
      holdNextGenWrite = null;
      await genHold.future;
    }
    final failNext = key.endsWith('#gen') ? null : failNextRecordWrite;
    if (failNext != null) {
      failNextRecordWrite = null;
      throw failNext;
    }
    final next = key.endsWith('#gen') ? null : holdNextRecordWrite;
    if (next != null) {
      holdNextRecordWrite = null;
      nextRecordWriteHeld.complete();
      await next.future;
    }
    final hold = holdRecordWrites;
    if (hold != null && !key.endsWith('#gen')) {
      if (!recordWriteHeld.isCompleted) recordWriteHeld.complete();
      await hold.future;
    }
    writes++;
    data[key] = value;
  }

  @override
  Future<void> delete(String key) async {
    await _gate();
    final changes = failChanges;
    if (changes != null) throw changes;
    final hold = holdNextDelete;
    if (hold != null) {
      holdNextDelete = null;
      await hold.future;
    }
    data.remove(key);
  }
}
