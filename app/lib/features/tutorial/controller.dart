import 'dart:async';
import 'dart:convert';
import 'dart:math';
import 'dart:ui' show Locale, PlatformDispatcher;

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart' show dioProvider, errorMessage, priceZonesProvider;
import '../../app/environments.dart';
import '../../app/session.dart';
import '../../l10n/app_localizations.dart';
import '../accounting/bank_page.dart' show bankStatementsProvider;
import '../admin/attribute_definitions_page.dart'
    show attributeDefinitionsProvider;
import '../field/offline/kv_store.dart';
import '../inventory/inventory_common.dart' show warehousesProvider;
import 'api_events.dart';
import 'missions.dart';
import 'model.dart';
import 'simulated_mail.dart' show newMessageId;

/// Where the tutorial's progress lives: one environment and one user.
class TutorialScope {
  /// Creates a scope.
  const TutorialScope({
    required this.envId,
    required this.kind,
    required this.who,
    this.instanceId,
  });

  /// The environment's id.
  final String envId;

  /// What the environment is for; the tutorial refuses to run on live.
  final EnvironmentKind kind;

  /// The signed-in user (dev e-mail, or the company for a token), empty when signed out.
  final String who;

  /// The database instance id from `/api/v1/meta/environment`, if known.
  final String? instanceId;

  /// Whether a mission may run here (never on live data).
  bool get canRun => kind != EnvironmentKind.live;

  /// The key in the device storage. Includes [instanceId] when known so resetting
  /// the backend database automatically starts with fresh tutorial progress.
  String get storageKey => instanceId != null && instanceId!.isNotEmpty
      ? 'tutorial.v1.$envId.$instanceId.$who'
      : 'tutorial.v1.$envId.$who';

  @override
  bool operator ==(Object other) =>
      other is TutorialScope &&
      other.envId == envId &&
      other.kind == kind &&
      other.who == who &&
      other.instanceId == instanceId;

  @override
  int get hashCode => Object.hash(envId, kind, who, instanceId);
}

/// The environment and user the tutorial currently belongs to.
final tutorialScopeProvider = Provider<TutorialScope>((ref) {
  final env = ref.watch(activeEnvironmentProvider);
  final s = ref.watch(sessionProvider);
  final who = (s.devUser?.isNotEmpty ?? false)
      ? 'dev:${s.devUser}'
      : s.hasToken
      ? 'token:${s.storageSubject ?? ''}:${s.companyId ?? ''}'
      : '';
  return TutorialScope(
    envId: env.id,
    kind: env.kind,
    who: who,
    instanceId: env.instanceId,
  );
});

/// The chapters; tests may override this.
final tutorialMissionsProvider = Provider<List<Mission>>((ref) => allMissions);

/// What came of asking to start a chapter.
enum StartResult {
  /// Running now.
  started,

  /// Refused: the environment is live.
  refusedLive,

  /// Refused: an earlier chapter is not done (or skipped) yet.
  locked,

  /// Refused: no such chapter, or nobody is signed in.
  unavailable,
}

/// Everything the tutorial remembers and shows.
/// Why a step's action failed: the HTTP status when there was one, and a readable reason.
class TutorialActionError {
  /// Creates the error.
  const TutorialActionError(this.status, this.reason, [this.problem]);

  /// The HTTP status, or null.
  final int? status;

  /// The reason in words.
  final String reason;

  /// What the user can do about it, when the step itself found the problem.
  final TutorialProblem? problem;
}

/// The language the app shows, as one of the supported ones: the user's choice when there is
/// one, else the first language of the device's list that the app has (so an unsupported first
/// device language falls through to the next one), else English.
String resolveTutorialLanguage(Locale? chosen, List<Locale> device) {
  final supported = {
    for (final l in AppLocalizations.supportedLocales) l.languageCode,
  };
  if (chosen != null) {
    return supported.contains(chosen.languageCode) ? chosen.languageCode : 'en';
  }
  for (final l in device) {
    if (supported.contains(l.languageCode)) return l.languageCode;
  }
  return 'en';
}

class TutorialState {
  /// Creates a state.
  const TutorialState({
    this.loaded = false,
    this.completed = const {},
    this.skipped = const {},
    this.progress = const {},
    this.values = const {},
    this.activeId,
    this.stepIndex = 0,
    this.paused = false,
    this.offered = false,
    this.location = '',
    this.actionBusy = false,
    this.actionError,
    this.finishedId,
  });

  /// Whether the stored progress has been read.
  final bool loaded;

  /// Chapters finished.
  final Set<String> completed;

  /// Chapters skipped.
  final Set<String> skipped;

  /// The step each started chapter had reached (for resuming).
  final Map<String, int> progress;

  /// Captured values (see [MissionContext]).
  final Map<String, String> values;

  /// The chapter in progress (running or paused), if any.
  final String? activeId;

  /// The current step of [activeId].
  final int stepIndex;

  /// Whether the running chapter is paused.
  final bool paused;

  /// Whether the first-sign-in offer was answered.
  final bool offered;

  /// The location the app shows (not stored).
  final String location;

  /// Whether the step's action button is running (it is disabled meanwhile; not stored).
  final bool actionBusy;

  /// Why the last run of the action button failed (not stored); null when it did not.
  final TutorialActionError? actionError;

  /// The chapter that was just finished and whose completion card is shown (not stored, so a
  /// restart never brings the card back); null when none is.
  final String? finishedId;

  /// A chapter is on and not paused.
  bool get running => activeId != null && !paused;

  /// The captured values as a context.
  MissionContext get context => MissionContext(values);

  /// Whether [id] is finished or skipped.
  bool isDone(String id) => completed.contains(id) || skipped.contains(id);

  /// A copy with the given fields replaced.
  TutorialState copyWith({
    bool? loaded,
    Set<String>? completed,
    Set<String>? skipped,
    Map<String, int>? progress,
    Map<String, String>? values,
    Object? activeId = _keep,
    int? stepIndex,
    bool? paused,
    bool? offered,
    String? location,
    bool? actionBusy,
    Object? actionError = _keep,
    Object? finishedId = _keep,
  }) => TutorialState(
    loaded: loaded ?? this.loaded,
    completed: completed ?? this.completed,
    skipped: skipped ?? this.skipped,
    progress: progress ?? this.progress,
    values: values ?? this.values,
    activeId: identical(activeId, _keep) ? this.activeId : activeId as String?,
    stepIndex: stepIndex ?? this.stepIndex,
    paused: paused ?? this.paused,
    offered: offered ?? this.offered,
    location: location ?? this.location,
    actionBusy: actionBusy ?? this.actionBusy,
    actionError: identical(actionError, _keep)
        ? this.actionError
        : actionError as TutorialActionError?,
    finishedId: identical(finishedId, _keep)
        ? this.finishedId
        : finishedId as String?,
  );

  static const Object _keep = Object();

  /// The stored form.
  Map<String, Object?> toJson() => {
    'completed': completed.toList(),
    'skipped': skipped.toList(),
    'progress': progress,
    'values': values,
    'active': activeId,
    'step': stepIndex,
    'offered': offered,
  };
}

/// Runs the story missions: which step is current, what is done, and how steps finish.
///
/// A step finishes when an API event, a route, a probe, the Next button or an action says so.
/// The state is stored per environment and user; a restart comes back paused.
class TutorialController extends Notifier<TutorialState> {
  late TutorialScope _scope;
  late Future<void> _ready;
  int _gen = 0;

  /// Counts the probes started; the newest one that gets an answer decides.
  int _probeSeq = 0;

  /// Probes from before this one do not count any more: something changed since.
  int _probeFloor = 0;

  /// The probes that wait for an answer.
  final _probesUnderWay = <int>{};

  /// The newest answer since [_probeFloor]; without values when the step was not done.
  ({int seq, Map<String, String>? captured})? _probeAnswer;

  /// Completes when the stored progress has been read (for tests).
  Future<void> get ready => _ready;

  List<Mission> get _missions => ref.read(tutorialMissionsProvider);

  /// The chapter in progress.
  Mission? get mission =>
      _missions.where((m) => m.id == state.activeId).firstOrNull;

  /// The current step.
  MissionStep? get step {
    final m = mission;
    if (m == null || state.stepIndex < 0 || state.stepIndex >= m.steps.length) {
      return null;
    }
    return m.steps[state.stepIndex];
  }

  /// The scope (environment and user) this state belongs to.
  TutorialScope get scope => _scope;

  /// Whether the current step can perform its work in this environment.
  bool get canAssist =>
      _scope.kind == EnvironmentKind.tutorial && step?.assist != null;

  @override
  TutorialState build() {
    _scope = ref.watch(tutorialScopeProvider);
    final bus = ref.read(apiEventBusProvider);
    final sub = bus.stream.listen(_onEvent);
    ref.onDispose(() {
      sub.cancel();
      bus.active = false;
      _gen++;
    });
    bus.active = false;
    _ready = _load();
    return const TutorialState();
  }

  Future<void> _load() async {
    final scope = _scope;
    var loaded = const TutorialState(loaded: true);
    try {
      final raw = await ref.read(kvStoreProvider).get(scope.storageKey);
      if (raw != null) loaded = _parse(raw);
    } catch (_) {
      // Unreadable progress is ignored: the tutorial starts from the beginning.
    }
    if (!ref.mounted || scope != _scope) return;
    // A restart comes back paused, and never on live data.
    final active = scope.canRun ? loaded.activeId : null;
    var at = loaded.stepIndex;
    final stored = _missions.where((m) => m.id == active).firstOrNull;
    // A stored place outside the chapter would give a card without a step: clamp it.
    if (stored != null) at = at.clamp(0, stored.steps.length - 1);
    state = loaded.copyWith(
      paused: active != null,
      activeId: active,
      stepIndex: active == null ? 0 : at,
      location: state.location,
    );
  }

  TutorialState _parse(String raw) {
    try {
      final j = jsonDecode(raw);
      if (j is! Map) return const TutorialState(loaded: true);
      Set<String> strings(Object? v) => v is List
          ? {
              for (final e in v)
                if (e is String) e,
            }
          : <String>{};
      final ids = _missions.map((m) => m.id).toSet();
      final active = j['active'];
      return TutorialState(
        loaded: true,
        completed: strings(j['completed']).intersection(ids),
        skipped: strings(j['skipped']).intersection(ids),
        progress: {
          if (j['progress'] is Map)
            for (final e in (j['progress'] as Map).entries)
              if (e.key is String && e.value is int)
                e.key as String: e.value as int,
        },
        values: {
          if (j['values'] is Map)
            for (final e in (j['values'] as Map).entries)
              if (e.key is String && e.value is String)
                e.key as String: e.value as String,
        },
        activeId: active is String && ids.contains(active) ? active : null,
        stepIndex: j['step'] is int ? j['step'] as int : 0,
        offered: j['offered'] == true,
      );
    } catch (_) {
      return const TutorialState(loaded: true);
    }
  }

  void _set(TutorialState s) {
    state = _assistInFlight && !s.actionBusy ? s.copyWith(actionBusy: true) : s;
    final bus = ref.read(apiEventBusProvider);
    bus.active = s.running && step != null;
    final scope = _scope;
    // Fire and forget: failing to store progress must not stop the tutorial.
    unawaited(
      ref
          .read(kvStoreProvider)
          .set(scope.storageKey, jsonEncode(s.toJson()))
          .catchError((Object _) {}),
    );
  }

  /// Whether the chapter at [index] may be started: every chapter before it is done or skipped.
  bool isUnlocked(int index) {
    final ms = _missions;
    for (var i = 0; i < index && i < ms.length; i++) {
      if (!state.isDone(ms[i].id)) return false;
    }
    return true;
  }

  /// The first chapter that is not done or skipped.
  Mission? get currentChapter =>
      _missions.where((m) => !state.isDone(m.id)).firstOrNull;

  /// Starts chapter [id] from its first step (also to replay a finished one).
  Future<StartResult> start(String id) async {
    await _ready;
    final index = _missions.indexWhere((m) => m.id == id);
    if (index < 0 || _scope.who.isEmpty) return StartResult.unavailable;
    if (!_scope.canRun) return StartResult.refusedLive;
    if (!isUnlocked(index) && !state.isDone(id)) return StartResult.locked;
    _begin(id, 0, fresh: true);
    return StartResult.started;
  }

  /// Carries on with chapter [id] where it stopped (or the paused one when [id] is null).
  Future<StartResult> resume([String? id]) async {
    await _ready;
    final target = id ?? state.activeId;
    final index = _missions.indexWhere((m) => m.id == target);
    if (index < 0 || _scope.who.isEmpty) return StartResult.unavailable;
    if (!_scope.canRun) return StartResult.refusedLive;
    if (!isUnlocked(index) && !state.isDone(target!)) return StartResult.locked;
    final m = _missions[index];
    final at = target == state.activeId
        ? state.stepIndex
        : (state.progress[target] ?? 0);
    _begin(target!, at.clamp(0, m.steps.length - 1));
    return StartResult.started;
  }

  /// [fresh]: a new start, not the same step carried on.
  void _begin(String id, int at, {bool probe = true, bool fresh = false}) {
    _gen++;
    final samePending = _actionKey == '$id/$at';
    if (!samePending) {
      _actionKey = null;
      _actionOwner = null;
      // After a failure the same step sends what it did not finish, also after a pause.
      if (fresh || _retainedFor != _retentionKey(id, at)) _retained.clear();
    }
    _set(
      state.copyWith(
        activeId: id,
        stepIndex: at,
        paused: false,
        finishedId: null,
        actionBusy: samePending ? state.actionBusy : false,
        actionError: samePending ? state.actionError : null,
      ),
    );
    _enterStep(probe: probe);
  }

  /// Checks what the new current step needs: an already satisfied location, then the probe.
  void _enterStep({bool probe = true}) {
    final s = step;
    if (s == null || !state.running) return;
    final c = s.completion;
    if (c is OnRoute && state.location.isNotEmpty) {
      if (c.matches(state.location, state.context)) {
        _complete(const {});
        return;
      }
    }
    final p = s.probe;
    if (probe && p != null) unawaited(_runProbe(s, p, _gen));
  }

  /// Asks whether the step is done. An earlier answer still counts when nothing [changed] since
  /// and this probe fails.
  Future<void> _runProbe(
    MissionStep s,
    Probe p,
    int gen, {
    bool changed = true,
  }) async {
    if (_assistOwnsStep) return;
    final seq = ++_probeSeq;
    if (changed) {
      _probeFloor = seq;
      _probeAnswer = null;
    }
    // The newest state wins.
    bool stale() =>
        !ref.mounted ||
        gen != _gen ||
        step != s ||
        !state.running ||
        seq < _probeFloor ||
        seq < (_probeAnswer?.seq ?? 0);
    _probesUnderWay.add(seq);
    try {
      final captured = await _probeCompletion(
        ref.read(dioProvider),
        p,
        state.context,
        stale,
      );
      if (!stale()) _probeAnswer = (seq: seq, captured: captured);
    } catch (_) {
      // A failed probe only means "not known to be done".
    } finally {
      _probesUnderWay.remove(seq);
    }
    if (stale()) return;
    final answer = _probeAnswer;
    // A newer probe may still say something else.
    if (answer == null || _probesUnderWay.any((n) => n > answer.seq)) return;
    if (answer.captured case final captured?) _complete(captured);
  }

  String get _languageCode => resolveTutorialLanguage(
    ref.read(localeProvider),
    PlatformDispatcher.instance.locales,
  );

  Future<Map<String, String>?> _probeCompletion(
    Dio dio,
    Probe probe,
    MissionContext current,
    bool Function() stale,
  ) async {
    if (stale()) return null;
    final context = MissionContext(current.values, _languageCode);
    final path = context.resolve(probe.path);
    if (path == null || stale()) return null;
    // Query values may hold `{name}` placeholders too.
    Map<String, dynamic>? query;
    if (probe.query != null) {
      query = {};
      for (final e in probe.query!.entries) {
        final v = e.value;
        final r = v is String ? context.resolve(v) : v;
        if (r == null) return null;
        query[e.key] = r;
      }
    }
    final options = Options(extra: {tutorialProbeExtra: true});
    final response = await dio.get<Object?>(
      path,
      queryParameters: query,
      options: options,
    );
    if (stale()) return null;
    Object? data = response.data;
    final expand = probe.expand;
    if (expand != null) {
      final details = <Object?>[];
      for (final path in expand(data, context).take(20)) {
        final detail = await dio.get<Object?>(path, options: options);
        if (stale()) return null;
        details.add(detail.data);
        if (details.length % 5 == 0 && probe.done(details, context)) break;
      }
      data = details;
    }
    return probe.done(data, context)
        ? probe.capture?.call(data, context) ?? const {}
        : null;
  }

  void _onEvent(ApiEvent e) {
    // Calls made as another session (an environment switch in flight) do not count.
    if (e.scope != null &&
        e.scope != tutorialSessionId(ref.read(sessionProvider))) {
      return;
    }
    final s = step;
    if (s == null || !state.running || _assistOwnsStep) return;
    final c = s.completion;
    if (c is OnApi && c.matches(e, state.context)) {
      _complete({...?s.capture?.call(e.json)});
      return;
    }
    if (s.captureOn.any((t) => t.matches(e, state.context))) {
      _set(
        state.copyWith(values: {...state.values, ...?s.capture?.call(e.json)}),
      );
    }
    // A call that may have finished the step without matching `completion`: ask the probe. A
    // stale or overlapping probe is dropped by the guards in `_runProbe` (generation, step,
    // running); probe GETs are never mutations, so they cannot trigger this again.
    final p = s.probe;
    if (p != null && s.recheckOn.any((t) => t.matches(e, state.context))) {
      unawaited(_runProbe(s, p, _gen, changed: e.method != 'GET'));
    }
  }

  /// Tells the tutorial which location the app shows (completes route steps).
  void routeChanged(String location) {
    if (location == state.location) return;
    // On the chapter map the completion card has done its job.
    state = state.copyWith(
      location: location,
      finishedId: location.startsWith('/tutorial') ? null : state.finishedId,
    );
    final s = step;
    if (s == null || !state.running) return;
    final c = s.completion;
    if (c is OnRoute && c.matches(location, state.context)) _complete(const {});
  }

  void _complete(Map<String, String> captured) {
    final m = mission;
    if (m == null) return;
    // Its warehouse is new, also when a probe found the orders after a pause.
    if (m.id == 'picking' && step?.id == 'orders') {
      ref.invalidate(warehousesProvider);
    }
    var values = state.values;
    if (captured.isNotEmpty) values = {...values, ...captured};
    final next = state.stepIndex + 1;
    _gen++;
    _actionKey = null;
    _actionOwner = null;
    _retained.clear();
    if (next >= m.steps.length) {
      _set(
        state.copyWith(
          actionBusy: false,
          actionError: null,
          values: values,
          completed: {...state.completed, m.id},
          progress: {...state.progress, m.id: 0},
          activeId: null,
          stepIndex: 0,
          paused: false,
          finishedId: m.id,
        ),
      );
      return;
    }
    _set(
      state.copyWith(
        actionBusy: false,
        actionError: null,
        values: values,
        stepIndex: next,
        progress: {...state.progress, m.id: next},
      ),
    );
    _enterStep();
  }

  /// The chapter whose completion card is shown, if any.
  Mission? get finishedChapter =>
      _missions.where((m) => m.id == state.finishedId).firstOrNull;

  /// The chapter after the finished one, if there is one.
  Mission? get nextChapter {
    final i = _missions.indexWhere((m) => m.id == state.finishedId);
    return i < 0 || i + 1 >= _missions.length ? null : _missions[i + 1];
  }

  /// Closes the completion card (progress is kept).
  void dismissFinished() {
    if (state.finishedId != null) _set(state.copyWith(finishedId: null));
  }

  /// Finishes a manual step (Next).
  void next() {
    if (!state.running || step == null) return;
    _complete(const {});
  }

  /// Leaves the current step undone and moves on.
  void skipStep() {
    if (!canAssist) next();
  }

  /// Goes back one step (without probing, so it does not jump forward again).
  void back() {
    final m = mission;
    if (m == null || !state.running || state.stepIndex == 0) return;
    _gen++;
    _actionKey = null;
    _actionOwner = null;
    _retained.clear();
    final at = state.stepIndex - 1;
    _set(
      state.copyWith(
        stepIndex: at,
        progress: {...state.progress, m.id: at},
        actionBusy: false,
        actionError: null,
      ),
    );
  }

  /// Marks the running chapter as skipped and stops.
  Future<void> skipChapter([String? id]) async {
    await _ready;
    if (!ref.mounted) return;
    final target = id ?? state.activeId;
    if (target == null) return;
    // Skipping another chapter leaves the active step as it is, so a pending action stays valid.
    if (target == state.activeId) {
      _gen++;
      _actionKey = null;
      _actionOwner = null;
      _retained.clear();
    }
    _set(
      state.copyWith(
        actionBusy: target == state.activeId ? false : state.actionBusy,
        skipped: {...state.skipped, target},
        finishedId: null,
        activeId: target == state.activeId ? null : state.activeId,
        stepIndex: target == state.activeId ? 0 : state.stepIndex,
        paused: target == state.activeId ? false : state.paused,
      ),
    );
  }

  /// Pauses the running chapter (its place is kept).
  void pause() {
    if (!state.running) return;
    _gen++;
    _set(state.copyWith(paused: true));
  }

  /// Stores that the first-sign-in offer was answered.
  void markOffered() {
    if (state.offered) return;
    _set(state.copyWith(offered: true));
  }

  /// Message ids of the simulated e-mails of the running step, kept so that a retry after an
  /// uncertain answer sends the same Message-ID (the server then drops the duplicate).
  final _retained = <String, String>{};

  /// The environment and step that [_retained] belongs to.
  String? _retainedFor;

  String _retentionKey(String? id, int at) => '${_scope.storageKey}/$id/$at';

  /// The step (`chapter/index`) whose action request is in flight, or null. It survives pause and
  /// resume of that step, so the pending request keeps its busy flag and its Message-ID; any other
  /// step change forgets it.
  String? _actionKey;

  /// Identifies the one request that owns the action flags; a request that no longer is the
  /// owner (its step was left or restarted meanwhile) must not touch them.
  Object? _actionOwner;

  // Navigating away invalidates step ownership, but a dispatched write can
  // still commit. Keep the submission lock until the assistance settles.
  bool _assistInFlight = false;

  String get _stepKey => '${state.activeId}/${state.stepIndex}';
  bool get _assistOwnsStep => canAssist && _actionKey == _stepKey;
  final _random = Random();

  String _retainedId(String kind) => _retained.putIfAbsent(
    kind,
    () => newMessageId(DateTime.now(), kind, _random.nextInt(1 << 30)),
  );

  /// Runs the current step's action button. Ignored while a run is in progress; a failure is
  /// shown in the narrator card and the step stays available for another attempt.
  Future<void> runAction() async {
    final s = step;
    final c = s?.completion;
    final assist = canAssist ? s?.assist : null;
    if (s == null ||
        (c is! ActionCompletion && assist == null) ||
        !state.running) {
      return;
    }
    if (state.actionBusy || _assistInFlight) return;
    final gen = _gen;
    final owner = Object();
    final missionId = state.activeId!;
    _actionOwner = owner;
    _actionKey = _stepKey;
    _retainedFor = _retentionKey(state.activeId, state.stepIndex);
    _probeFloor = ++_probeSeq;
    _probeAnswer = null;
    _set(state.copyWith(actionBusy: true, actionError: null));
    bool stale() => !ref.mounted || gen != _gen || _actionOwner != owner;
    Map<String, String>? captured;
    try {
      final dio = ref.read(dioProvider);
      final host = ActionHost(
        dio: assist == null ? dio : _assistClient(dio, stale),
        context: state.context,
        languageCode: _languageCode,
        messageId: _retainedId,
      );
      if (assist == null) {
        captured = await (c as ActionCompletion).run(host);
      } else {
        final probe = s.probe!;
        Future<Map<String, String>?> check() =>
            _probeCompletion(host.dio, probe, host.context, stale);
        captured = await check();
        if (captured == null && !stale()) {
          _assistInFlight = true;
          try {
            await assist(host);
          } catch (error) {
            // A competing request may already have saved the expected record.
            if (error is! DioException || error.response?.statusCode != 409) {
              rethrow;
            }
            captured = await check();
            if (captured == null) rethrow;
          } finally {
            _assistInFlight = false;
            if (ref.mounted && stale()) {
              _set(state.copyWith(actionBusy: false));
            }
          }
          captured ??= await check();
        }
        if (captured == null && !stale()) {
          throw StateError('The required result could not be verified');
        }
      }
    } catch (e) {
      // Another step (or a restarted chapter) owns the flags now: leave them alone.
      if (!ref.mounted || _actionOwner != owner) return;
      _actionKey = null;
      _actionOwner = null;
      _set(
        state.copyWith(
          actionBusy: false,
          actionError: gen == _gen
              ? TutorialActionError(
                  e is DioException ? e.response?.statusCode : null,
                  errorMessage(e),
                  e is TutorialProblem ? e : null,
                )
              : null,
        ),
      );
      return;
    }
    if (!ref.mounted || _actionOwner != owner) return;
    _actionKey = null;
    _actionOwner = null;
    if (gen != _gen || step != s) {
      // Paused and resumed meanwhile: the answer is not used, the button is free again and a
      // new press sends the same Message-ID (kept in _retained), so the server drops a duplicate.
      _set(state.copyWith(actionBusy: false));
      return;
    }
    _retained.clear();
    _set(state.copyWith(actionBusy: false, actionError: null));
    _complete({...?captured});
    if (missionId == 'bank' && s.id == 'statement') {
      ref.invalidate(bankStatementsProvider);
    }
    if (assist != null) {
      if (missionId == 'prices' && s.id == 'zone') {
        ref.invalidate(priceZonesProvider);
      } else if (s.id == 'warehouse') {
        ref.invalidate(warehousesProvider);
      } else if (missionId == 'attributes' &&
          const {
            'relays',
            'fets',
            'digitalInputs',
            'analog420',
            'rs485Ports',
            'i2cBus',
            'licensedOutputs',
          }.contains(s.id)) {
        ref.invalidate(attributeDefinitionsProvider);
      }
      ref
          .read(tutorialAssistCompletedProvider.notifier)
          .completed(missionId, s.id);
    }
  }

  Dio _assistClient(Dio dio, bool Function() stale) {
    final client = dio.clone(
      options: dio.options.copyWith(
        extra: {...dio.options.extra, tutorialProbeExtra: true},
      ),
    );
    client.interceptors.add(
      InterceptorsWrapper(
        onRequest: (options, handler) {
          if (stale()) {
            handler.reject(
              DioException.requestCancelled(
                requestOptions: options,
                reason: 'Tutorial step changed',
              ),
            );
          } else {
            handler.next(options);
          }
        },
      ),
    );
    return client;
  }
}

/// The tutorial's state and commands.
final tutorialProvider = NotifierProvider<TutorialController, TutorialState>(
  TutorialController.new,
);

/// Lets open screens refresh after a verified assisted change.
final tutorialAssistCompletedProvider =
    NotifierProvider<
      TutorialAssistCompleted,
      ({String missionId, String stepId})?
    >(TutorialAssistCompleted.new);

class TutorialAssistCompleted
    extends Notifier<({String missionId, String stepId})?> {
  @override
  ({String missionId, String stepId})? build() => null;

  @override
  bool updateShouldNotify(
    ({String missionId, String stepId})? previous,
    ({String missionId, String stepId})? next,
  ) => true;

  void completed(String missionId, String stepId) {
    state = (missionId: missionId, stepId: stepId);
  }
}
