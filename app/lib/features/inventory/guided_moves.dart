import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/session.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';

/// A move that was sent without a clear answer yet: how to send exactly the same again, and what
/// it says when it is done.
typedef UnansweredMove = ({
  String id,
  String done,
  Future<void> Function(TradocraftApi api) send,
});

/// Who sent it, for which company and from which page. The person as the server knows them:
/// signing in again with another token does not lose the move.
typedef MoveSender = ({
  String page,
  String server,
  String? user,
  String? company,
});

/// The moves without a clear answer. They outlive the page: leaving it and coming back does not
/// make a new move of one that may be booked already.
class UnansweredMoves extends Notifier<Map<MoveSender, UnansweredMove>> {
  @override
  Map<MoveSender, UnansweredMove> build() => const {};

  void add(MoveSender sender, UnansweredMove move) =>
      state = {...state, sender: move};

  void answered(MoveSender sender, UnansweredMove move) {
    if (state[sender]?.id != move.id) return;
    state = {...state}..remove(sender);
  }
}

final unansweredMovesProvider =
    NotifierProvider<UnansweredMoves, Map<MoveSender, UnansweredMove>>(
      UnansweredMoves.new,
    );

/// What putting away and filling picking locations have in common: a list [L] of what is to be
/// done in a warehouse, computed by the server, and moves booked by a button or by scanning the
/// goods and then the place. It sees to it that no goods are booked twice.
mixin GuidedMoves<T extends ConsumerStatefulWidget, L> on ConsumerState<T> {
  List<Warehouse> warehouses = const [];
  String? warehouse;

  /// The warehouses are known, and there are none.
  bool noWarehouses = false;
  L? list;
  String? error;
  ScanMessage? message;
  bool busy = false;

  /// The list is from before the last move, so nothing is booked with it.
  bool _stale = false;

  /// Counts the loads: only the last one is shown.
  int _loads = 0;

  /// Counts the starts, for the same reason.
  int _starts = 0;

  /// Counts the moves that were sent.
  int _sends = 0;

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scans = Future.value();

  // ---- what the page says ----

  /// Names the page among those that book moves.
  String get movesPage;

  /// The type of location that makes a warehouse the first choice.
  String get homePurpose;

  Future<L> fetchList(String warehouse);

  /// Selects what was selected in the new [list], when it is still there.
  void reselect();

  void clearSelection();

  /// Handles a scan. Called only while [ready].
  Future<void> handleMatches(ScanEvent event, ScanResult result);

  // ---- state ----

  /// Without a user while the server has not said yet who that is.
  MoveSender get _sender {
    final me = ref.read(meProvider);
    final known = me.isLoading ? null : me.value;
    return (
      page: movesPage,
      server: ref.read(sessionProvider).serverUrl,
      user: known?.userId,
      company: known?.company.id,
    );
  }

  /// Perhaps booked, perhaps not: it is sent again as it was before anything else is.
  UnansweredMove? get _unanswered => ref.read(unansweredMovesProvider)[_sender];

  /// Whether goods can be chosen and booked now.
  bool get ready =>
      !busy &&
      !_stale &&
      error == null &&
      list != null &&
      _sender.user != null &&
      _unanswered == null;

  @override
  void initState() {
    super.initState();
    start();
  }

  /// Follows the session and the moves without an answer; called by every build. Returns the
  /// move that has to be sent again.
  UnansweredMove? watchMoves() {
    ref.watch(meProvider);
    ref.listen(
      sessionProvider.select(
        (s) => (s.serverUrl, s.devUser, s.credentialKey, s.companyId),
      ),
      (before, now) {
        // At first the server chooses the company; naming it changes nothing.
        if (before != (now.$1, now.$2, now.$3, null)) _restart();
      },
    );
    ref.listen(unansweredMovesProvider, (before, now) {
      // The answer to a move that was sent before this page was opened: the list is from before it.
      if (busy || before?[_sender] == null || now[_sender] != null) return;
      setState(() => _stale = true);
      load();
    });
    // While it is under way there is nothing to do about it.
    return busy ? null : ref.watch(unansweredMovesProvider)[_sender];
  }

  /// Tells that [move] got no answer, with a button to send it again.
  List<Widget> unansweredNotice(UnansweredMove move, {required Key retryKey}) {
    final l = context.l10n;
    return [
      Text(l.transferUnanswered),
      const SizedBox(height: 8),
      Align(
        alignment: AlignmentDirectional.centerStart,
        child: FilledButton.icon(
          key: retryKey,
          icon: const Icon(AppIcons.refresh),
          label: Text(l.retry),
          onPressed: busy ? null : () => send(move, again: true),
        ),
      ),
      const SizedBox(height: 12),
    ];
  }

  // ---- loading ----

  /// Another server, person or company: nothing of the one before is left.
  void _restart() {
    _loads++;
    setState(() {
      warehouses = const [];
      noWarehouses = false;
      warehouse = null;
      list = null;
      message = null;
      clearSelection();
    });
    start();
  }

  Future<void> start() async {
    final start = ++_starts;
    setState(() => error = null);
    try {
      await ref.read(meProvider.future);
      if (!mounted || start != _starts) return;
      final all = await ref.read(apiProvider).inventory.listWarehouses();
      if (!mounted || start != _starts) return;
      warehouses = [
        for (final w in all)
          if (w.active) w,
      ];
      noWarehouses = warehouses.isEmpty;
      warehouse ??=
          (warehouses
                      .where(
                        (w) => w.locations.any(
                          (l) => l.active && l.purpose == homePurpose,
                        ),
                      )
                      .firstOrNull ??
                  warehouses.firstOrNull)
              ?.id;
      await load();
    } catch (e) {
      if (mounted && start == _starts) {
        setState(() => error = errorMessage(e));
      }
    }
  }

  Future<void> load() async {
    final here = warehouse;
    final load = ++_loads;
    if (here == null) {
      setState(() {});
      return;
    }
    try {
      final loaded = await fetchList(here);
      // Another warehouse may have been chosen meanwhile, or a later load started.
      if (!mounted || load != _loads) return;
      setState(() {
        error = null;
        _stale = false;
        list = loaded;
        reselect();
      });
    } catch (e) {
      if (mounted && load == _loads) {
        setState(() => error = errorMessage(e));
      }
    }
  }

  void chooseWarehouse(String? id) {
    setState(() {
      warehouse = id;
      list = null;
      message = null;
      clearSelection();
    });
    load();
  }

  // ---- booking ----

  void fail(String text) =>
      setState(() => message = ScanMessage.error(text).play());

  Future<void> send(UnansweredMove move, {bool again = false}) async {
    final moves = ref.read(unansweredMovesProvider.notifier);
    final sender = _sender;
    _sends++;
    setState(() => busy = true);
    moves.add(sender, move);
    try {
      await move.send(ref.read(apiProvider));
      moves.answered(sender, move);
      if (!mounted) return;
      setState(() {
        _stale = true;
        message = ScanMessage.ok(move.done).play();
      });
      await load();
    } catch (e) {
      final status = e is DioException ? e.response?.statusCode ?? 500 : 500;
      // These say nothing about whether an earlier try was booked: the server did not look.
      final refused =
          status < 500 &&
          !const {401, 408, 429}.contains(status) &&
          !(again && status == 403);
      if (refused) moves.answered(sender, move);
      if (mounted) fail(errorMessage(e));
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  // ---- scanning ----

  void onScan(ScanEvent event) {
    // At once: by its turn the move is booked, and it would book another one.
    if (busy || _unanswered != null) {
      return fail(context.l10n.transferScanAgain);
    }
    final sends = _sends;
    // One that goes wrong does not stop the next.
    _scans = _scans.then((_) => _handleScan(event, sends)).catchError((
      Object e,
    ) {
      if (mounted) fail(errorMessage(e));
    });
  }

  /// `sends` is what [_sends] was when the scan came in.
  Future<void> _handleScan(ScanEvent event, int sends) async {
    if (!mounted) return;
    // A move is under way or its answer got lost, the scan was meant for the one before, or
    // there is no list that can be trusted.
    if (!ready || sends != _sends) {
      return fail(context.l10n.transferScanAgain);
    }
    final here = warehouse;
    final result = await ref.read(scanRepositoryProvider).resolve(event.code);
    // Another warehouse may have been chosen meanwhile.
    if (!mounted || here != warehouse) return;
    if (!ready || sends != _sends) {
      return fail(context.l10n.transferScanAgain);
    }
    await handleMatches(event, result);
  }
}
