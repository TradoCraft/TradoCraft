import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/auth/token_store.dart';

import 'fake_token_platform.dart';

void main() {
  const key = 'env-1/provider-1';
  const tokens = {'currentToken': '{"refresh_token":"rt-1"}'};

  test('tokens written in one run are read in the next', () async {
    final platform = FakeTokenPlatform();
    final first = TokenStore(platform, key);
    expect(await first.open(), isNull);
    expect(await first.write(tokens), isTrue);

    final next = TokenStore(platform, key);
    expect(await next.open(), tokens);
  });

  test(
    'sign-out removes the tokens and the next run starts signed out',
    () async {
      final platform = FakeTokenPlatform();
      final store = TokenStore(platform, key);
      await store.open();
      await store.write(tokens);
      expect(await store.invalidate(), isTrue);

      expect(await TokenStore(platform, key).open(), isNull);
    },
  );

  test('a write that completes after sign-out does not survive it', () async {
    final platform = FakeTokenPlatform();
    final store = TokenStore(platform, key);
    await store.open();
    platform.holdRecordWrites = Completer<void>();
    final late = store.write(tokens);
    // Sign-out while the platform is still writing.
    final signOut = store.invalidate();
    platform.holdRecordWrites!.complete();
    expect(await late, isFalse);
    expect(await signOut, isTrue);

    expect(await TokenStore(platform, key).open(), isNull);
  });

  test(
    'a write started before sign-out but queued behind it is dropped',
    () async {
      final platform = FakeTokenPlatform();
      final store = TokenStore(platform, key);
      await store.open();
      platform.holdRecordWrites = Completer<void>();
      final first = store.write(tokens);
      final second = store.write({'currentToken': 'second'});
      final signOut = store.invalidate();
      platform.holdRecordWrites!.complete();
      expect(await first, isFalse);
      expect(await second, isFalse);
      await signOut;
      expect(platform.data.containsKey('tradocraft.oidc:$key'), isFalse);
    },
  );

  test(
    'an older generation can neither overwrite nor delete a newer sign-in',
    () async {
      final platform = FakeTokenPlatform();
      // Two stores on one platform: an old run and a newer one (for example a second window).
      final old = TokenStore(platform, key);
      await old.open();
      final newer = TokenStore(platform, key);
      await newer.open();
      await newer.invalidate(); // a sign-out in the newer one: generation 1
      expect(await newer.write({'currentToken': 'new'}), isTrue);

      expect(await old.write({'currentToken': 'stale'}), isFalse);
      expect(await TokenStore(platform, key).open(), {'currentToken': 'new'});

      // The old run ends its own (older) generation: the newer record stays.
      await old.invalidate();
      expect(await TokenStore(platform, key).open(), {'currentToken': 'new'});
    },
  );

  test('a conditional delete leaves a record of a later generation', () async {
    final platform = FakeTokenPlatform();
    final a = TokenStore(platform, key);
    await a.open();
    final b = TokenStore(platform, key);
    await b.open();
    await b.invalidate();
    await b.invalidate();
    expect(await b.write({'currentToken': 'gen-2'}), isTrue);
    // a ends generation 0: only records of generation 0 or older may go, and the accepted
    // generation does not go back.
    await a.invalidate();
    expect(platform.data['tradocraft.oidc:$key'], contains('gen-2'));
    expect(platform.data['tradocraft.oidc:$key#gen'], '2');
  });

  test('a locked keyring switches the session to memory, once', () async {
    final platform = FakeTokenPlatform()..hang = Completer<void>();
    final causes = <Object>[];
    final store = TokenStore(
      platform,
      key,
      timeout: const Duration(milliseconds: 50),
      onMemoryFallback: causes.add,
    );
    expect(await store.open(), isNull);
    expect(store.memoryOnly, isTrue);
    expect(causes, hasLength(1));

    // The session goes on in memory; nothing reaches the platform.
    expect(await store.write(tokens), isFalse);
    expect(await store.open(), tokens);
    expect(await store.write({'currentToken': 'x'}), isFalse);
    expect(causes, hasLength(1));
    platform.hang!.complete();
    expect(platform.writes, 0);
  });

  test('a failing keyring keeps the tokens of the write in memory', () async {
    final platform = FakeTokenPlatform();
    final store = TokenStore(platform, key, onMemoryFallback: (_) {});
    await store.open();
    platform.fail = StateError('no Secret Service');
    expect(await store.write(tokens), isFalse);
    expect(store.memoryOnly, isTrue);
    expect(await store.open(), tokens);
    expect(await store.invalidate(), isTrue);
    expect(await store.open(), isNull);
  });

  test('sign-out reports when the platform did not confirm', () async {
    final platform = FakeTokenPlatform();
    final store = TokenStore(platform, key, onMemoryFallback: (_) {});
    await store.open();
    await store.write(tokens);
    platform.fail = StateError('locked');
    expect(await store.invalidate(), isFalse);
  });

  test('a write that lands after its timeout is removed again', () async {
    final platform = FakeTokenPlatform();
    final store = TokenStore(
      platform,
      key,
      timeout: const Duration(milliseconds: 100),
    );
    await store.open();
    platform.holdRecordWrites = Completer<void>();
    expect(await store.write(tokens), isFalse);
    expect(store.memoryOnly, isTrue);
    // The write may still land: the sign-out cannot say the tokens are gone.
    expect(await store.invalidate(), isFalse);

    platform.holdRecordWrites!.complete();
    await pumpEventQueue();
    expect(platform.data.containsKey('tradocraft.oidc:$key'), isFalse);
    expect(await store.invalidate(), isTrue);
  });

  test('two stores of one key take turns', () async {
    final platform = FakeTokenPlatform();
    final a = TokenStore(platform, key);
    final b = TokenStore(platform, key);
    await a.open();
    await b.open();
    platform.holdRecordWrites = Completer<void>();
    final writing = a.write(tokens);
    await platform.recordWriteHeld.future;
    // Waits for the write instead of running beside it, so it removes what the write leaves.
    final ending = b.invalidate();
    await pumpEventQueue();
    platform.holdRecordWrites!.complete();
    await writing;
    expect(await ending, isTrue);
    expect(platform.data.containsKey('tradocraft.oidc:$key'), isFalse);
  });

  test('another store of the key does not report the tokens gone while a late write is pending', () async {
    final platform = FakeTokenPlatform();
    final a = TokenStore(
      platform,
      key,
      timeout: const Duration(milliseconds: 100),
    );
    await a.open();
    platform.holdRecordWrites = Completer<void>();
    expect(await a.write(tokens), isFalse);
    final b = TokenStore(platform, key);
    expect(await b.invalidate(), isFalse);

    platform.holdRecordWrites!.complete();
    await pumpEventQueue();
    expect(await b.invalidate(), isTrue);
  });

  test('a late write whose clean-up fails is not restored, and is cleaned up later', () async {
    final platform = FakeTokenPlatform();
    final store = TokenStore(
      platform,
      key,
      timeout: const Duration(milliseconds: 100),
    );
    await store.open();
    platform.holdRecordWrites = Completer<void>();
    expect(await store.write(tokens), isFalse);
    // The held write already passed the platform's gate; the clean-up after it fails.
    platform.fail = Exception('keyring gone');
    platform.holdRecordWrites!.complete();
    await pumpEventQueue();
    expect(platform.data.containsKey('tradocraft.oidc:$key'), isTrue);
    expect(await store.invalidate(), isFalse);

    // Reads work again but changes still fail: the record is there, yet not restored.
    platform.fail = null;
    platform.failChanges = Exception('read-only keyring');
    expect(await TokenStore(platform, key).open(), isNull);
    expect(platform.data.containsKey('tradocraft.oidc:$key'), isTrue);

    // The platform answers again: the next store neither restores the record nor keeps it.
    platform.failChanges = null;
    expect(await TokenStore(platform, key).open(), isNull);
    expect(platform.data.containsKey('tradocraft.oidc:$key'), isFalse);
    expect(await TokenStore(platform, key).invalidate(), isTrue);
  });

  test(
    'a late write cannot replace a record queued before its timeout',
    () async {
      final platform = FakeTokenPlatform();
      final old = TokenStore(
        platform,
        key,
        timeout: const Duration(milliseconds: 100),
      );
      final next = TokenStore(platform, key);
      await old.open();
      await next.open();
      final late = platform.holdNextRecordWrite = Completer<void>();
      final oldWrite = old.write(tokens);
      await pumpEventQueue();
      // Queued while the old write is still within its timeout.
      const newer = {'currentToken': '{"refresh_token":"rt-2"}'};
      final ending = next.invalidate();
      final saving = next.write(newer);
      expect(await oldWrite, isFalse);
      // Time for the queued operations to run, if anything let them.
      await Future<void>.delayed(const Duration(milliseconds: 200));
      late.complete();
      await ending;
      expect(await saving, isTrue);
      expect(await TokenStore(platform, key).open(), newer);
    },
  );

  test('a late write cannot replace the record of a newer store', () async {
    final platform = FakeTokenPlatform();
    final old = TokenStore(
      platform,
      key,
      timeout: const Duration(milliseconds: 100),
    );
    await old.open();
    final late = platform.holdNextRecordWrite = Completer<void>();
    expect(await old.write(tokens), isFalse);

    const newer = {'currentToken': '{"refresh_token":"rt-2"}'};
    final next = TokenStore(platform, key);
    var committed = false;
    final saving = () async {
      await next.open();
      await next.write(newer);
      committed = true;
    }();
    await pumpEventQueue();
    // Waits for the late write to settle instead of writing before it.
    expect(committed, isFalse);
    late.complete();
    await saving;
    expect(await TokenStore(platform, key).open(), newer);
  });
}
