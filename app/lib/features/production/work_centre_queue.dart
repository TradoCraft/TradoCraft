import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../planning/board_model.dart';
import '../tutorial/targets.dart';
import 'work_centre_board_adapter.dart';

/// Shows the first free days for an operation on the work centres that could do it and moves it to
/// the ones the planner chooses (ADR 0163). Returns the order after the move, null without one.
Future<ProductionOrder?> showFreeSlots(
  BuildContext context, {
  required String orderId,
  required String operationId,
  required String title,
  required String workCentreId,
  required DateTime plannedStart,
  required DateTime plannedEnd,
}) => showDialog<ProductionOrder>(
  context: context,
  builder: (_) => _FreeSlotsDialog(
    orderId: orderId,
    operationId: operationId,
    title: title,
    workCentreId: workCentreId,
    plannedStart: plannedStart,
    plannedEnd: plannedEnd,
  ),
);

class _FreeSlotsDialog extends ConsumerStatefulWidget {
  const _FreeSlotsDialog({
    required this.orderId,
    required this.operationId,
    required this.title,
    required this.workCentreId,
    required this.plannedStart,
    required this.plannedEnd,
  });

  final String orderId;
  final String operationId;
  final String title;
  final String workCentreId;
  final DateTime plannedStart;
  final DateTime plannedEnd;

  @override
  ConsumerState<_FreeSlotsDialog> createState() => _FreeSlotsDialogState();
}

class _FreeSlotsDialogState extends ConsumerState<_FreeSlotsDialog> {
  DateTime? _from;
  ProductionOperationSlots? _found;
  String? _error;
  bool _busy = true;

  /// A move is under way: the dialog stays until its answer is there, or the caller would keep
  /// showing the old dates.
  bool _moving = false;

  ProductionClient get _api => ref.read(apiProvider).production;

  @override
  void initState() {
    super.initState();
    _search();
  }

  /// Looks for the slots again; [keepError] leaves the reason of a refused move on screen.
  Future<void> _search({bool keepError = false}) async {
    setState(() {
      _busy = true;
      if (!keepError) _error = null;
    });
    ProductionOperationSlots? found;
    String? error;
    try {
      found = await _api.productionOperationSlots(
        id: widget.orderId,
        operationId: widget.operationId,
        from: _from,
      );
    } catch (e) {
      error = errorMessage(e);
    }
    if (!mounted) return;
    setState(() {
      _busy = false;
      _found = found;
      _error = error ?? _error;
    });
  }

  Future<void> _pickFrom() async {
    final today = dateOnly(DateTime.now());
    final from = _from ?? today;
    final d = await showDatePicker(
      context: context,
      initialDate: from,
      firstDate: from.isBefore(today) ? from : today,
      lastDate: DateTime(today.year + 3),
    );
    if (d == null || !mounted) return;
    _from = dateOnly(d);
    await _search();
  }

  Future<void> _move(ProductionSlot s) async {
    final l = context.l10n;
    final locale = Localizations.localeOf(context).toString();
    setState(() {
      _busy = _moving = true;
      _error = null;
    });
    try {
      final r = await _api.moveProductionOperation(
        id: widget.orderId,
        operationId: widget.operationId,
        body: ProductionOperationUpdate(
          workCentreId: s.workCentreId,
          plannedStart: s.plannedStart,
          plannedEnd: s.plannedEnd,
        ),
      );
      if (mounted) Navigator.pop(context, r.order);
    } catch (e) {
      if (!mounted) return;
      _moving = false;
      // Somebody took the days meanwhile: say so and look again.
      _error = e is DioException ? moveRefusal(l, locale, e) : errorMessage(e);
      await _search(keepError: true);
    }
  }

  bool _isCurrent(ProductionSlot s) =>
      s.workCentreId == widget.workCentreId &&
      calendarDays(s.plannedStart, widget.plannedStart) == 0 &&
      calendarDays(s.plannedEnd, widget.plannedEnd) == 0;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final locale = Localizations.localeOf(context).toString();
    final day = DateFormat('EEE d MMM', locale);
    final slots = _found?.slots;
    return PopScope(
      canPop: !_moving,
      child: AlertDialog(
        title: Text('${l.productionSlotFind} · ${widget.title}'),
        content: SizedBox(
          width: 520,
          child: SingleChildScrollView(
            child: TutorialTarget(
              id: 'slot-search',
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(l.productionSlotHelp),
                  const SizedBox(height: 8),
                  OutlinedButton.icon(
                    key: const ValueKey('slot-from'),
                    onPressed: _busy ? null : _pickFrom,
                    icon: const Icon(AppIcons.event),
                    label: Text(
                      l.productionSlotNotBefore(
                        day.format(_from ?? DateTime.now()),
                      ),
                    ),
                  ),
                  if (_error != null)
                    Padding(
                      padding: const EdgeInsets.only(top: 8),
                      child: Text(
                        _error!,
                        key: const ValueKey('slot-error'),
                        style: TextStyle(
                          color: Theme.of(context).colorScheme.error,
                        ),
                      ),
                    ),
                  const SizedBox(height: 8),
                  if (_busy) const LinearProgressIndicator(),
                  if (!_busy && slots != null && slots.isEmpty)
                    Text(l.productionSlotNone),
                  for (final s in slots ?? const <ProductionSlot>[])
                    ListTile(
                      key: ValueKey('slot-${s.workCentreId}'),
                      contentPadding: EdgeInsets.zero,
                      title: Text('${s.workCentreCode} · ${s.workCentreName}'),
                      subtitle: Text(
                        [
                          calendarDays(s.plannedStart, s.plannedEnd) == 0
                              ? day.format(s.plannedStart)
                              : '${day.format(s.plannedStart)} – ${day.format(s.plannedEnd)}',
                          for (final c in s.conflicts)
                            productionConflictText(l, c, locale),
                        ].join('\n'),
                      ),
                      trailing: _isCurrent(s)
                          ? Text(l.productionSlotCurrent)
                          : FilledButton.tonal(
                              key: ValueKey('slot-move-${s.workCentreId}'),
                              onPressed: _busy ? null : () => _move(s),
                              child: Text(l.productionSlotMove),
                            ),
                    ),
                ],
              ),
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _moving ? null : () => Navigator.pop(context),
            child: Text(l.close),
          ),
        ],
      ),
    );
  }
}

/// Shows the work of one work centre day by day in the order in which it is to be done; a planner
/// drags it into another order (ADR 0163). [load] reads the board again. Returns whether anything
/// may have changed.
Future<bool> showDayQueue(
  BuildContext context, {
  required ProductionPlanningBoard board,
  required ProductionCapacityCentre centre,
  required bool canWrite,
  required Future<ProductionPlanningBoard> Function() load,
}) async {
  var changed = false;
  await showDialog<void>(
    context: context,
    builder: (_) => _DayQueueDialog(
      board: board,
      centre: centre,
      canWrite: canWrite,
      load: load,
      onChanged: () => changed = true,
    ),
  );
  return changed;
}

class _DayQueueDialog extends ConsumerStatefulWidget {
  const _DayQueueDialog({
    required this.board,
    required this.centre,
    required this.canWrite,
    required this.load,
    required this.onChanged,
  });

  final ProductionPlanningBoard board;
  final ProductionCapacityCentre centre;
  final bool canWrite;
  final Future<ProductionPlanningBoard> Function() load;
  final VoidCallback onChanged;

  @override
  ConsumerState<_DayQueueDialog> createState() => _DayQueueDialogState();
}

class _DayQueueDialogState extends ConsumerState<_DayQueueDialog> {
  late List<ProductionBoardOperation> _operations = _own(widget.board);
  late DateTime? _day = _firstDay();
  String? _error;
  bool _busy = false;

  /// The order is being saved: the dialog stays until that is done, or the board would be read
  /// again too early.
  bool _saving = false;

  List<ProductionBoardOperation> _own(ProductionPlanningBoard b) => [
    for (final o in b.operations)
      if (o.workCentreId == widget.centre.id && !o.lateValue) o,
  ];

  /// The days of the period on which there is work.
  List<DateTime> get _days => [
    for (final d in widget.centre.days)
      if (_operations.any((o) => _on(o, d.date))) dateOnly(d.date),
  ];

  static bool _on(ProductionBoardOperation o, DateTime day) =>
      calendarDays(o.plannedStart, day) >= 0 &&
      calendarDays(day, o.plannedEnd) >= 0;

  /// Today when there is work, else the first day with work.
  DateTime? _firstDay() {
    final days = _days;
    final today = dateOnly(DateTime.now());
    return days.contains(today) ? today : days.firstOrNull;
  }

  Future<void> _reload() async {
    final b = await widget.load();
    if (!mounted) return;
    setState(() {
      _operations = _own(b);
      if (!_days.contains(_day)) _day = _firstDay();
    });
  }

  Future<void> _reorder(
    List<ProductionBoardOperation> waiting,
    int from,
    int to,
  ) async {
    if (_busy || from == to) return;
    final before = _operations;
    final order = [...waiting];
    order.insert(to, order.removeAt(from));
    widget.onChanged();
    setState(() {
      _busy = _saving = true;
      _error = null;
      // Shown at once: the rest keeps its place, these come in their new order.
      _operations = [
        for (final o in _operations)
          if (!order.contains(o)) o,
        ...order,
      ];
    });
    try {
      await ref
          .read(apiProvider)
          .production
          .setWorkCentreQueue(
            id: widget.centre.id,
            body: ProductionQueueInput(
              date: _day!,
              operationIds: [for (final o in order) o.id],
            ),
          );
    } catch (e) {
      // Refused, often because somebody else moved the work: back, and read what is there now.
      _error = errorMessage(e);
      _operations = before;
      if (mounted) setState(() => _saving = false);
      try {
        await _reload();
      } catch (_) {
        // The first error says enough.
      }
    }
    if (mounted) setState(() => _busy = _saving = false);
  }

  Future<void> _findSlot(ProductionBoardOperation o) async {
    final moved = await findSlotFor(context, o);
    if (moved == null || !mounted) return;
    widget.onChanged();
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await _reload();
    } catch (e) {
      _error = errorMessage(e);
    }
    if (mounted) setState(() => _busy = false);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final locale = Localizations.localeOf(context).toString();
    final fmt = DateFormat('EEE d MMM', locale);
    final day = _day;
    final today = [
      if (day != null)
        for (final o in _operations)
          if (_on(o, day)) o,
    ];
    bool waits(ProductionBoardOperation o) =>
        o.status == 'pending' && calendarDays(o.plannedStart, day!) == 0;
    final fixed = [
      for (final o in today)
        if (!waits(o)) o,
    ];
    final waiting = [
      for (final o in today)
        if (waits(o)) o,
    ];
    return PopScope(
      canPop: !_saving,
      child: AlertDialog(
        title: Text('${l.productionQueue} · ${widget.centre.code}'),
        content: SizedBox(
          width: 560,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (day == null)
                  Text(l.productionQueueEmpty)
                else ...[
                  Wrap(
                    spacing: 8,
                    runSpacing: 4,
                    children: [
                      for (final d in _days)
                        ChoiceChip(
                          key: ValueKey('queue-day-${dayKey(d)}'),
                          label: Text(fmt.format(d)),
                          selected: d == day,
                          onSelected: _busy
                              ? null
                              : (_) => setState(() {
                                  _day = d;
                                  _error = null;
                                }),
                        ),
                    ],
                  ),
                  const SizedBox(height: 8),
                  if (widget.canWrite && waiting.length > 1)
                    Text(l.productionQueueHelp),
                ],
                if (_error != null)
                  Padding(
                    padding: const EdgeInsets.only(top: 8),
                    child: Text(
                      _error!,
                      key: const ValueKey('queue-error'),
                      style: TextStyle(
                        color: Theme.of(context).colorScheme.error,
                      ),
                    ),
                  ),
                for (final o in fixed)
                  ListTile(
                    key: ValueKey('queue-fixed-${o.id}'),
                    contentPadding: EdgeInsets.zero,
                    leading: Icon(
                      o.status == 'in_progress'
                          ? AppIcons.playArrow
                          : AppIcons.subdirectoryArrowRight,
                    ),
                    title: Text('${o.orderNumber} · ${o.name}'),
                    subtitle: Text(
                      [
                        o.productName,
                        if (o.status == 'in_progress')
                          l.productionOperationStatus(o.status),
                        if (calendarDays(o.plannedStart, day!) > 0)
                          l.productionQueueSince(fmt.format(o.plannedStart)),
                      ].join(' · '),
                    ),
                  ),
                TutorialTarget(
                  id: 'queue-waiting',
                  child: ReorderableListView(
                    shrinkWrap: true,
                    physics: const NeverScrollableScrollPhysics(),
                    buildDefaultDragHandles: false,
                    onReorderItem: (from, to) => _reorder(waiting, from, to),
                    children: [
                      for (final (i, o) in waiting.indexed)
                        ListTile(
                          key: ValueKey('queue-${o.id}'),
                          contentPadding: EdgeInsets.zero,
                          leading:
                              widget.canWrite && !_busy && waiting.length > 1
                              ? ReorderableDragStartListener(
                                  index: i,
                                  child: const Icon(AppIcons.dragHandle),
                                )
                              : const Icon(AppIcons.circleOutlined),
                          title: Text('${i + 1}. ${o.orderNumber} · ${o.name}'),
                          subtitle: Text(
                            '${o.productName} · ${minutesText(o.plannedMinutes)}',
                          ),
                          trailing: widget.canWrite
                              ? IconButton(
                                  key: ValueKey('queue-slot-${o.id}'),
                                  tooltip: l.productionSlotFind,
                                  icon: const Icon(AppIcons.search),
                                  onPressed: _busy ? null : () => _findSlot(o),
                                )
                              : null,
                        ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _saving ? null : () => Navigator.pop(context),
            child: Text(l.close),
          ),
        ],
      ),
    );
  }
}

/// [showFreeSlots] for an operation of the board.
Future<ProductionOrder?> findSlotFor(
  BuildContext context,
  ProductionBoardOperation o,
) => showFreeSlots(
  context,
  orderId: o.productionOrderId,
  operationId: o.id,
  title: '${o.orderNumber} · ${o.name}',
  workCentreId: o.workCentreId,
  plannedStart: o.plannedStart,
  plannedEnd: o.plannedEnd,
);
