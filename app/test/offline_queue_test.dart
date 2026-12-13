import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/app/session.dart';
import 'package:tradocraft_app/features/field/offline/kv_store.dart';
import 'package:tradocraft_app/features/field/offline/offline_queue.dart';

/// A server that answers from a script and records what it was sent.
class _Server implements HttpClientAdapter {
  /// Decides the answer for each request: a status code, or `null` for "no connection".
  int? Function(RequestOptions o) answer = (_) => 200;
  final sent = <String>[];
  final bodies = <Object?>[];
  final queries = <Map<String, dynamic>>[];

  @override
  Future<ResponseBody> fetch(
    RequestOptions o,
    Stream<Uint8List>? body,
    Future<void>? cancel,
  ) async {
    sent.add('${o.method} ${o.path}');
    queries.add(o.queryParameters);
    bodies.add(o.data);
    final status = answer(o);
    if (status == null) {
      throw DioException.connectionError(
        requestOptions: o,
        reason: 'no signal',
      );
    }
    return ResponseBody.fromString(
      jsonEncode(
        status < 300
            ? {'job': {}}
            : {'error': 'conflict', 'message': 'The job is cancelled'},
      ),
      status,
      headers: {
        Headers.contentTypeHeader: [Headers.jsonContentType],
      },
    );
  }

  @override
  void close({bool force = false}) {}
}

const _a = '/api/v1/field/jobs/a';
const _b = '/api/v1/field/jobs/b';

void main() {
  late _Server server;
  late MemoryKvStore store;
  var clock = DateTime.utc(2026, 11, 9, 8);

  OfflineQueue open() => OfflineQueue(
    dio: Dio(BaseOptions(baseUrl: 'http://test'))..httpClientAdapter = server,
    store: store,
    now: () => clock,
    maxBytesPerFile: 100,
    maxBytesTotal: 150,
  );

  setUp(() {
    server = _Server();
    store = MemoryKvStore();
    clock = DateTime.utc(2026, 11, 9, 8);
  });

  Future<void> add(
    OfflineQueue q,
    OpType type,
    String job, {
    String? id,
    String? entityId,
    Map<String, Object?> payload = const {},
    Uint8List? data,
  }) => q.enqueue(
    type: type,
    jobId: job,
    jobLabel: 'J-$job',
    id: id,
    entityId: entityId,
    payload: payload,
    data: data,
  );

  test(
    'changes are sent in the order they were made, then forgotten',
    () async {
      final q = open();
      await add(q, OpType.start, 'a');
      await add(
        q,
        OpType.taskDone,
        'a',
        entityId: 't1',
        payload: {'done': true},
      );
      await add(q, OpType.workLog, 'a', id: 'w1', payload: {'kind': 'work'});
      await add(q, OpType.complete, 'a', payload: {'notes': 'Done'});
      expect(q.count, 4);
      await q.process();
      expect(server.sent, [
        'POST $_a/start',
        'POST $_a/tasks/t1/done',
        'POST $_a/work-logs',
        'POST $_a/complete',
      ]);
      expect(q.count, 0);
      expect((server.bodies[2] as Map)['id'], 'w1', reason: 'the client id');
      expect(
        store.data.keys.where(
          (k) => k.contains('_op_') || k.contains('_data_'),
        ),
        isEmpty,
        reason: 'nothing is left on the device',
      );
      expect(store.data['offline_queue_v1'], '[]');
    },
  );

  test(
    'no connection: the change stays, with a waiting time that grows',
    () async {
      final q = open();
      await add(q, OpType.start, 'a');
      await add(q, OpType.start, 'b');
      server.answer = (_) => null;
      await q.process();
      expect(server.sent, hasLength(1), reason: 'a dead network stops the run');
      expect(q.count, 2);
      final first = q.ops.first;
      expect(first.attempts, 1);
      expect(first.failed, isFalse);
      expect(first.nextAttemptAt, clock.add(const Duration(seconds: 5)));

      // Too early: it is not tried again by the timer ...
      await q.process();
      expect(server.sent, hasLength(1));
      // ... but "Sync now" ignores the waiting time.
      server.answer = (_) => 200;
      await q.process(force: true);
      expect(q.count, 0);
      expect(server.sent, hasLength(3));

      expect(OfflineQueue.backoff(1), const Duration(seconds: 5));
      expect(OfflineQueue.backoff(3), const Duration(seconds: 20));
      expect(OfflineQueue.backoff(30), const Duration(minutes: 5));
    },
  );

  test('after the waiting time the timer retries by itself', () async {
    final q = open();
    await add(q, OpType.start, 'a');
    server.answer = (_) => null;
    await q.process();
    server.answer = (_) => 200;
    clock = clock.add(const Duration(seconds: 6));
    await q.process();
    expect(q.count, 0);
  });

  test('server errors 5xx, 408 and 429 are retried, not given up', () async {
    final q = open();
    await add(q, OpType.start, 'a');
    await add(q, OpType.start, 'b');
    for (final code in [503, 408, 429]) {
      server.answer = (_) => code;
      await q.process(force: true);
      expect(q.count, 2, reason: '$code');
      expect(q.ops.every((o) => !o.failed), isTrue, reason: '$code');
    }
    expect(q.ops.first.attempts, 3);
  });

  test(
    'a refusal is kept with the server message and blocks only its job',
    () async {
      final q = open();
      await add(q, OpType.start, 'a', id: 'a1');
      await add(q, OpType.complete, 'a', id: 'a2', payload: {'notes': 'x'});
      await add(q, OpType.start, 'b', id: 'b1');
      server.answer = (o) => o.path.startsWith(_a) ? 409 : 200;
      await q.process();
      // The first change of job a is refused; its second waits behind it; job b still goes.
      expect(server.sent, ['POST $_a/start', 'POST $_b/start']);
      expect(q.ops.map((o) => o.id), ['a1', 'a2']);
      expect(q.ops.first.failed, isTrue);
      expect(q.ops.first.lastError, 'The job is cancelled');
      expect(q.failedCount, 1);

      // Running again does not resend it and does not drop it.
      await q.process(force: true);
      expect(server.sent, hasLength(2));
      expect(q.count, 2);

      // Retry after the server agrees: it goes, and so does the one behind it.
      server.answer = (_) => 200;
      await q.retry('a1');
      expect(q.count, 0);
      expect(server.sent.skip(2), ['POST $_a/start', 'POST $_a/complete']);
    },
  );

  test(
    'discarding removes a change, and what was behind it moves on',
    () async {
      final q = open();
      await add(q, OpType.start, 'a', id: 'a1');
      await add(q, OpType.complete, 'a', id: 'a2', payload: {'notes': 'x'});
      server.answer = (_) => 404;
      await q.process();
      expect(q.ops.first.failed, isTrue);
      await q.discard('a1');
      expect(q.ops.map((o) => o.id), ['a2']);
      server.answer = (_) => 200;
      await q.process();
      expect(q.count, 0);
      expect(server.sent.last, 'POST $_a/complete');
    },
  );

  test(
    'the queue survives a restart; the same change is never queued twice',
    () async {
      var q = open();
      await add(
        q,
        OpType.taskAdd,
        'a',
        id: 'x1',
        payload: {'description': 'Check'},
      );
      await add(
        q,
        OpType.taskAdd,
        'a',
        id: 'x1',
        payload: {'description': 'Check'},
      );
      await add(q, OpType.workLog, 'a', id: 'x2', payload: {'kind': 'work'});
      expect(q.count, 2, reason: 'saving a dialog twice queues it once');
      server.answer = (_) => null;
      await q.process();
      expect(q.ops.first.attempts, 1);
      q.dispose();

      q = open(); // the app was closed and opened again
      await q.ready;
      expect(q.ops.map((o) => o.id), ['x1', 'x2']);
      expect(q.ops.first.attempts, 1, reason: 'the history is kept');
      expect(q.ops.first.payload['description'], 'Check');
      expect(q.ops.first.lastError, isNotEmpty);

      server.answer = (_) => 200;
      await q.process(force: true);
      expect(q.count, 0);
      // The replay carries the client id, which is what makes it safe on the server.
      expect((server.bodies.last as Map)['id'], 'x2');
      expect(server.bodies[server.bodies.length - 2], {
        'description': 'Check',
        'client_id': 'x1',
      });

      q.dispose();
      q = open();
      await q.ready;
      expect(q.count, 0, reason: 'once sent it is gone for good');
      q.dispose();
    },
  );

  test('a photo is kept as a file next to the change and sent as is', () async {
    var q = open();
    final bytes = Uint8List.fromList(List.generate(60, (i) => i));
    await add(
      q,
      OpType.photo,
      'a',
      id: 'p1',
      payload: {'filename': 'IMG.jpg', 'caption': ''},
      data: bytes,
    );
    server.answer = (_) => null;
    await q.process();
    q.dispose();

    q = open();
    server.answer = (_) => 200;
    await q.process(force: true);
    expect(server.sent.last, 'POST $_a/photos');
    expect(server.bodies.last, bytes);
    expect(server.queries.last['client_id'], 'p1');
    expect(server.queries.last['filename'], 'IMG.jpg');
    expect(store.data.keys, ['offline_queue_v1']);
    expect(store.data['offline_queue_v1'], '[]');
    q.dispose();
  });

  test(
    'files that are too big for the device queue are refused, not lost',
    () async {
      final q = open();
      await expectLater(
        add(q, OpType.photo, 'a', data: Uint8List(101)),
        throwsA(isA<QueueFullException>()),
      );
      await add(q, OpType.photo, 'a', data: Uint8List(100));
      await expectLater(
        add(q, OpType.photo, 'a', data: Uint8List(60)),
        throwsA(isA<QueueFullException>()),
        reason: 'the total is limited as well',
      );
      expect(q.count, 1);
      q.dispose();
    },
  );

  test(
    'submitWrite sends at once, queues on no signal, and keeps the order',
    () async {
      final q = open();
      Future<Never> live() async => throw StateError('not used');
      expect(live, isA<Function>());
      var calls = 0;
      Future<Never> offline() async {
        calls++;
        throw DioException.connectionError(
          requestOptions: RequestOptions(),
          reason: 'x',
        );
      }

      final r = await submitWrite(
        q,
        type: OpType.start,
        jobId: 'a',
        jobLabel: 'J',
        online: offline,
      );
      expect(r, isNull);
      expect(q.count, 1);
      // A second change of the same job is queued without trying the network (order!).
      server.answer = (_) => null;
      await submitWrite(
        q,
        type: OpType.complete,
        jobId: 'a',
        jobLabel: 'J',
        payload: const {'notes': 'x'},
        online: offline,
      );
      expect(calls, 1);
      expect(q.count, 2);
      // A refusal from the server is not queued: it is reported.
      await expectLater(
        submitWrite(
          q,
          type: OpType.start,
          jobId: 'z',
          jobLabel: 'J',
          online: () async => throw DioException(
            requestOptions: RequestOptions(),
            response: Response(
              requestOptions: RequestOptions(),
              statusCode: 409,
            ),
          ),
        ),
        throwsA(isA<DioException>()),
      );
      expect(q.count, 2);
      q.dispose();
    },
  );

  test(
    'pinning a token sign-in keeps the writes it saved before, data included',
    () async {
      final before = ScopedKvStore(store, 'http://test|token:');
      final unpinned = OfflineQueue(
        dio: Dio(BaseOptions(baseUrl: 'http://test'))
          ..httpClientAdapter = server,
        store: before,
        now: () => clock,
        maxBytesPerFile: 100,
        maxBytesTotal: 150,
      );
      await add(unpinned, OpType.start, 'a', id: 's1');
      await add(
        unpinned,
        OpType.photo,
        'a',
        id: 'p1',
        data: Uint8List.fromList([1, 2, 3]),
      );
      unpinned.dispose();

      final pinned = ScopedKvStore(store, 'http://test|token:co');
      await add(open2(pinned, server, clock), OpType.start, 'b', id: 'b1');
      final q = open2(pinned, server, clock, earlier: before);
      await q.ready;
      expect([for (final o in q.ops) o.id], ['b1', 's1', 'p1']);
      expect(
        store.data.keys.where((k) => k.startsWith('http://test|token::')),
        isEmpty,
        reason: 'nothing is left under the unpinned name',
      );
      await q.process();
      expect(server.sent, [
        'POST $_b/start',
        'POST $_a/start',
        'POST $_a/photos',
      ]);
      expect(q.count, 0);
      q.dispose();
    },
  );

  test(
    'a write the replaced queue saves during the move is sent, not lost',
    () async {
      final base = ScopedKvStore(store, 'http://test|token:');
      late OfflineQueue unpinned;
      Future<void>? late;
      // The old queue saves a change just as the new one removes what it moved.
      final before = _OnRemove(base, () async {
        late ??= add(unpinned, OpType.start, 'b', id: 'late');
        for (var i = 0; i < 20; i++) {
          await Future<void>.delayed(Duration.zero);
        }
      });
      unpinned = open2(base, server, clock);
      await add(unpinned, OpType.start, 'a', id: 's1');
      final q = open2(
        ScopedKvStore(store, 'http://test|token:co'),
        server,
        clock,
        earlier: before,
      );
      await q.ready;
      expect(late, isNotNull);
      await late;
      await q.process();
      expect(server.sent, ['POST $_a/start', 'POST $_b/start']);
      expect(q.count, 0);
      expect(
        store.data.keys.where((k) => k.startsWith('http://test|token::')),
        isEmpty,
      );
      unpinned.dispose();
      q.dispose();
    },
  );

  test(
    'a write saved after the move last reads the old list is not lost',
    () async {
      final base = ScopedKvStore(store, 'http://test|token:');
      late OfflineQueue unpinned;
      Future<void>? late;
      var reads = 0;
      // The old queue saves a change right after the move reads the old list for the last time.
      final before = _OnIndexRead(base, () async {
        if (++reads != 2) return;
        late = add(unpinned, OpType.start, 'b', id: 'late');
        for (var i = 0; i < 20; i++) {
          await Future<void>.delayed(Duration.zero);
        }
      });
      unpinned = open2(base, server, clock);
      await add(unpinned, OpType.start, 'a', id: 's1');
      final q = open2(
        ScopedKvStore(store, 'http://test|token:co'),
        server,
        clock,
        earlier: before,
      );
      await q.ready;
      expect(late, isNotNull);
      await late;
      await q.process();
      expect(server.sent, ['POST $_a/start', 'POST $_b/start']);
      expect(q.count, 0);
      unpinned.dispose();
      q.dispose();
    },
  );

  test(
    'the queue of a pinned token sign-in looks where the unpinned one saved',
    () async {
      final pinned = Session(
        serverUrl: 'http://test',
        accessToken: _jwt('tech-1'),
        companyId: 'co',
      );
      final c = ProviderContainer(
        overrides: [
          initialSessionProvider.overrideWithValue(pinned),
          kvStoreProvider.overrideWithValue(store),
          dioProvider.overrideWithValue(
            Dio(BaseOptions(baseUrl: 'http://test'))
              ..httpClientAdapter = server,
          ),
        ],
      );
      addTearDown(c.dispose);
      final before = c.read(unpinnedKvStoreProvider);
      expect(before, isNotNull);
      final unpinned = open2(before!, server, clock);
      await add(unpinned, OpType.start, 'a', id: 's1');
      unpinned.dispose();
      final q = c.read(offlineQueueProvider);
      await q.ready;
      expect([for (final o in q.ops) o.id], ['s1']);
    },
  );

  test(
    'a replaced queue does not touch the shared list when its request ends',
    () async {
      final answer = Completer<void>();
      final slow = _Server()..answer = (_) => 200;
      final dio = Dio(BaseOptions(baseUrl: 'http://test'))
        ..httpClientAdapter = _Delayed(slow, answer.future);
      final old = OfflineQueue(dio: dio, store: store, now: () => clock);
      await add(old, OpType.start, 'a', id: 's1');
      final run = old.process();
      await Future<void>.delayed(const Duration(milliseconds: 10));
      old.dispose();
      // The queue that replaced it saves a newer change in the meantime.
      final next = open();
      await next.ready;
      await add(next, OpType.start, 'b', id: 'b1');
      answer.complete();
      await run;
      expect(jsonDecode(store.data['offline_queue_v1']!), ['s1', 'b1']);
      next.dispose();
    },
  );

  test('two token sign-ins of one company keep separate storage', () async {
    ProviderContainer signedIn(String sub) {
      final c = ProviderContainer(
        overrides: [
          initialSessionProvider.overrideWithValue(
            Session(
              serverUrl: 'http://test',
              accessToken: _jwt(sub),
              companyId: 'co',
            ),
          ),
          kvStoreProvider.overrideWithValue(store),
          dioProvider.overrideWithValue(
            Dio(BaseOptions(baseUrl: 'http://test'))
              ..httpClientAdapter = server,
          ),
        ],
      );
      addTearDown(c.dispose);
      return c;
    }

    server.answer = (_) => null;
    final first = signedIn('tech-1').read(offlineQueueProvider);
    await add(first, OpType.start, 'a', id: 's1');
    final second = signedIn('tech-2').read(offlineQueueProvider);
    await second.ready;
    expect(second.count, 0, reason: 'the other technician sees nothing');
    final again = signedIn('tech-1').read(offlineQueueProvider);
    await again.ready;
    expect([for (final o in again.ops) o.id], ['s1']);

    // A token without a readable subject keeps nothing on the device.
    final c = ProviderContainer(
      overrides: [
        initialSessionProvider.overrideWithValue(
          const Session(
            serverUrl: 'http://test',
            accessToken: 'opaque',
            companyId: 'co',
          ),
        ),
        kvStoreProvider.overrideWithValue(store),
      ],
    );
    addTearDown(c.dispose);
    expect(c.read(userKvStoreProvider), isA<MemoryKvStore>());
  });

  test('an expired sign-in pauses the run and fails nothing', () async {
    final q = open();
    await add(q, OpType.start, 'a', id: 'a1');
    await add(q, OpType.start, 'b', id: 'b1');
    server.answer = (_) => 401;
    await q.process();
    expect(server.sent, ['POST $_a/start'], reason: 'the run stops');
    expect(q.failedCount, 0);
    expect(q.ops.first.nextAttemptAt, isNull);
    q.dispose();

    // After the next sign-in the new queue sends both at once.
    server.answer = (_) => 200;
    final next = open();
    await next.process();
    expect(next.count, 0);
    expect(server.sent.skip(1), ['POST $_a/start', 'POST $_b/start']);
    next.dispose();
  });

  test(
    'a write queued by a replaced queue is kept and sent by the new one',
    () async {
      final old = open();
      await old.ready;
      old.dispose();
      final next = open();
      await add(next, OpType.start, 'b', id: 'b1');
      // The replaced queue queues a change after a request it started failed.
      await add(old, OpType.start, 'a', id: 'late');
      expect(jsonDecode(store.data['offline_queue_v1']!), ['b1', 'late']);
      await add(next, OpType.start, 'c', id: 'c1');
      expect(jsonDecode(store.data['offline_queue_v1']!), ['b1', 'late', 'c1']);
      await next.process();
      expect(server.sent, [
        'POST $_b/start',
        'POST $_a/start',
        'POST /api/v1/field/jobs/c/start',
      ]);
      expect(next.count, 0);
      next.dispose();
    },
  );

  test('a change whose list cannot be saved is reported, not kept', () async {
    final failing = _FailIndexWrites(store);
    final q = open2(failing, server, clock);
    await q.ready;
    failing.fail = true;
    await expectLater(
      add(q, OpType.start, 'a', id: 's1'),
      throwsA(isA<StateError>()),
    );
    expect(q.count, 0);
    expect(store.data.keys.where((k) => k.contains('_op_')), isEmpty);
    failing.fail = false;
    await add(q, OpType.start, 'a', id: 's1');
    expect(q.count, 1, reason: 'the same id can be saved again');
    q.dispose();
  });
}

/// An unsigned JWT with subject [sub] (the app only reads the claim).
String _jwt(String sub) {
  String part(Object o) =>
      base64Url.encode(utf8.encode(jsonEncode(o))).replaceAll('=', '');
  return '${part({'alg': 'none'})}.${part({'sub': sub})}.sig';
}

/// Fails writes of the list of waiting operations while [fail] is set.
class _FailIndexWrites implements KvStore {
  _FailIndexWrites(this.inner);
  final KvStore inner;
  bool fail = false;

  @override
  Future<String?> get(String key) => inner.get(key);

  @override
  Future<void> set(String key, String value) {
    if (fail && key == 'offline_queue_v1') {
      throw StateError('Could not save $key on this device');
    }
    return inner.set(key, value);
  }

  @override
  Future<void> remove(String key) => inner.remove(key);
}

OfflineQueue open2(
  KvStore store,
  HttpClientAdapter server,
  DateTime clock, {
  KvStore? earlier,
}) => OfflineQueue(
  dio: Dio(BaseOptions(baseUrl: 'http://test'))..httpClientAdapter = server,
  store: store,
  earlier: earlier,
  now: () => clock,
  maxBytesPerFile: 100,
  maxBytesTotal: 150,
);

/// Answers like [inner], but only once [gate] completes.
class _Delayed implements HttpClientAdapter {
  _Delayed(this.inner, this.gate);
  final HttpClientAdapter inner;
  final Future<void> gate;

  @override
  Future<ResponseBody> fetch(
    RequestOptions o,
    Stream<Uint8List>? body,
    Future<void>? cancel,
  ) async {
    await gate;
    return inner.fetch(o, body, cancel);
  }

  @override
  void close({bool force = false}) {}
}

/// Runs [hook] before the first removal from [inner].
class _OnRemove implements KvStore {
  _OnRemove(this.inner, this.hook);
  final KvStore inner;
  final Future<void> Function() hook;

  @override
  Future<String?> get(String key) => inner.get(key);

  @override
  Future<void> set(String key, String value) => inner.set(key, value);

  @override
  Future<void> remove(String key) async {
    await hook();
    await inner.remove(key);
  }
}

/// Runs [hook] each time the list of waiting operations is read from [inner].
class _OnIndexRead implements KvStore {
  _OnIndexRead(this.inner, this.hook);
  final KvStore inner;
  final Future<void> Function() hook;

  @override
  Future<String?> get(String key) async {
    final value = await inner.get(key);
    if (key == 'offline_queue_v1') await hook();
    return value;
  }

  @override
  Future<void> set(String key, String value) => inner.set(key, value);

  @override
  Future<void> remove(String key) => inner.remove(key);
}
