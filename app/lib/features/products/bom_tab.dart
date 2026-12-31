import 'dart:async';

import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../shared/actions.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/live_record_watcher.dart';
import '../../shared/search_picker.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../production/cost_rollup_dialog.dart';
import '../production/work_centres_page.dart' show workCentresProvider;
import '../tutorial/controller.dart';
import '../tutorial/targets.dart';

/// An editable operation of the routing of a draft BOM revision.
class _EditOp {
  _EditOp({
    required this.centreId,
    String name = '',
    String setup = '0',
    String run = '0',
    this.notes = '',
  }) : name = TextEditingController(text: name),
       setup = TextEditingController(text: setup),
       run = TextEditingController(text: run);

  String? centreId;
  final TextEditingController name;
  final TextEditingController setup;
  final TextEditingController run;
  final String notes;

  void dispose() {
    name.dispose();
    setup.dispose();
    run.dispose();
  }
}

/// An editable line of a draft BOM.
class _EditLine {
  _EditLine({
    required this.productId,
    required this.code,
    required this.name,
    required this.unit,
    String quantity = '1',
    String scrap = '0',
  }) : quantity = DecimalInputController(text: quantity),
       scrap = DecimalInputController(
         text: scrap,
         scale: 2,
         percentagePoints: true,
       );

  final String productId;
  final String code;
  final String name;
  final String unit;
  final DecimalInputController quantity;
  final DecimalInputController scrap;

  void dispose() {
    quantity.dispose();
    scrap.dispose();
  }
}

/// Bill of materials of a product: revisions, editing the draft, activation and explosion.
class BomTab extends ConsumerStatefulWidget {
  const BomTab({super.key, required this.product});
  final Product product;

  @override
  ConsumerState<BomTab> createState() => _BomTabState();
}

class _BomTabState extends ConsumerState<BomTab> {
  List<BomSummary> _revisions = [];
  Bom? _bom;
  final List<_EditLine> _lines = [];

  /// The routing of the revision that is shown (loaded when the user may see production).
  final List<_EditOp> _ops = [];
  bool _routingDirty = false;

  /// Counts the edits of the routing, so that a save that was under way when the user edited again
  /// does not mark the newer edits as saved.
  int _routingEdits = 0;

  /// The revision whose routing was loaded successfully. The routing can only be edited (and so
  /// saved, which replaces it as a whole) once it is known: a routing that failed to load is not an
  /// empty one.
  String? _routingLoadedFor;
  bool _routingFailed = false;
  final _notes = TextEditingController();
  final _explodeQty = DecimalInputController(text: '1');
  Explosion? _explosion;
  bool _loading = true;

  /// A save or activation is under way; the editor is locked meanwhile.
  bool _saving = false;
  int _loadGeneration = 0;

  /// The revision list has a counter of its own: picking a revision while a reload runs makes the
  /// reload's revision stale, not its list (an activation changes the status of two revisions).
  int _listGeneration = 0;

  /// The explosion is of the product, not of the revision on screen: picking another revision
  /// must not drop it, so it has a counter of its own.
  int _explodeGeneration = 0;
  String? _error;

  TradocraftApi get _api => ref.read(apiProvider);
  bool get _isDraft => _bom?.status == 'draft';
  Set<String> get _perms =>
      ref.read(meProvider).value?.permissions.toSet() ?? const {};
  bool get _canSeeRouting => _perms.contains('production.read');

  void _touchRouting() {
    _routingDirty = true;
    _routingEdits++;
  }

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load({String? select}) async {
    final generation = ++_loadGeneration;
    final listGeneration = ++_listGeneration;
    setState(() => _loading = true);
    try {
      final revisions = await _api.engineering.listBoms(id: widget.product.id);
      if (!mounted) return;
      if (listGeneration == _listGeneration) {
        setState(() => _revisions = revisions);
      }
      if (generation != _loadGeneration) return;
      final active = revisions.where((b) => b.status == 'active').firstOrNull;
      final id = select ?? active?.id ?? revisions.firstOrNull?.id;
      final bom = id == null ? null : await _api.engineering.getBom(id: id);
      if (!mounted || generation != _loadGeneration) return;
      setState(() {
        _setBom(bom);
        _error = null;
      });
      // Not tied to the revision shown, so it runs alongside the routing and survives a switch.
      final explosion = active != null && _explosion == null
          ? _explode()
          : Future<void>.value();
      if (bom != null) await _loadRouting(bom.id);
      await explosion;
    } catch (e) {
      if (mounted && generation == _loadGeneration) {
        setState(() => _error = errorMessage(e));
      }
    } finally {
      // A revision picked meanwhile does not end loading on its own: the newest reload does.
      if (mounted && listGeneration == _listGeneration) {
        setState(() => _loading = false);
      }
    }
  }

  /// Loads the routing of a revision for those who may see production (waits for the permissions
  /// when they have not arrived yet). A routing that cannot be read is shown as empty.
  Future<void> _loadRouting(String bomId) async {
    final generation = _loadGeneration;
    try {
      final me = await ref.read(meProvider.future);
      if (!mounted ||
          generation != _loadGeneration ||
          !me.permissions.contains('production.read')) {
        return;
      }
      final r = await _api.production.getRouting(id: bomId);
      if (!mounted || generation != _loadGeneration || _bom?.id != bomId) {
        return;
      }
      // Edits made to this revision's routing meanwhile win over what the server sent.
      if (_routingLoadedFor == bomId && _routingDirty) return;
      setState(() {
        _routingLoadedFor = bomId;
        _routingFailed = false;
        _dropOps(_ops);
        _ops
          ..clear()
          ..addAll(
            r.operations.map(
              (o) => _EditOp(
                centreId: o.workCentreId,
                name: o.name,
                setup: o.setupMinutes.toString(),
                run: number(o.runMinutesPerUnit),
                notes: o.notes,
              ),
            ),
          );
        _routingDirty = false;
      });
    } catch (_) {
      if (mounted &&
          generation == _loadGeneration &&
          _bom?.id == bomId &&
          _routingLoadedFor != bomId) {
        setState(() => _routingFailed = true);
      }
    }
  }

  /// Disposes the controllers of rows taken off the screen, once their fields are gone.
  void _dropLines(Iterable<_EditLine> lines) {
    final gone = [...lines];
    if (gone.isEmpty) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      for (final l in gone) {
        l.dispose();
      }
    });
  }

  void _dropOps(Iterable<_EditOp> ops) {
    final gone = [...ops];
    if (gone.isEmpty) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      for (final o in gone) {
        o.dispose();
      }
    });
  }

  @override
  void dispose() {
    for (final l in _lines) {
      l.dispose();
    }
    for (final o in _ops) {
      o.dispose();
    }
    _notes.dispose();
    _explodeQty.dispose();
    super.dispose();
  }

  void _setBom(Bom? bom) {
    // The routing belongs to the revision: it stays when the same revision is shown again (after
    // a save) and is loaded when another one is.
    if (bom?.id != _bom?.id) {
      _dropOps(_ops);
      _ops.clear();
      _routingDirty = false;
      _routingLoadedFor = null;
      _routingFailed = false;
    }
    _bom = bom;
    _notes.text = bom?.notes ?? '';
    _dropLines(_lines);
    _lines
      ..clear()
      ..addAll(
        (bom?.lines ?? const []).map(
          (l) => _EditLine(
            productId: l.componentProductId,
            code: l.componentCode,
            name: l.componentName,
            unit: l.componentUnit,
            quantity: editableDecimal(l.quantity),
            scrap: editableDecimal(l.scrapPercent),
          ),
        ),
      );
  }

  Future<void> _select(String id) async {
    // A later choice (or reload) wins over an answer that arrives late.
    final generation = ++_loadGeneration;
    try {
      final bom = await _api.engineering.getBom(id: id);
      if (!mounted || generation != _loadGeneration) return;
      setState(() {
        _setBom(bom);
        _error = null;
      });
      await _loadRouting(bom.id);
    } catch (e) {
      if (mounted && generation == _loadGeneration) {
        setState(() => _error = errorMessage(e));
        // The switch invalidated the routing load of the revision still on screen: start it
        // again, or its section would wait forever.
        final shown = _bom;
        if (shown != null && _routingLoadedFor != shown.id) {
          await _loadRouting(shown.id);
        }
      }
    }
  }

  Future<void> _newRevision() async {
    Bom? created;
    final ok = await runAction(context, () async {
      created = await _api.engineering.createBom(
        id: widget.product.id,
        body: const NewBomInput(),
      );
    });
    if (ok) await _load(select: created!.id);
  }

  /// Runs [action] with the editor locked, so nothing changes on screen between taking the
  /// payload and showing the server's answer (which replaces the lines and notes).
  Future<bool> _whileSaving(Future<bool> Function() action) async {
    if (_saving) return false;
    setState(() => _saving = true);
    try {
      return await action();
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<bool> _saveDraft() => _whileSaving(_doSaveDraft);

  /// Saves the routing, the lines and the notes; true only when all of it went to the revision
  /// that is still shown.
  Future<bool> _doSaveDraft() async {
    // Everything this save needs is taken now: the user may pick another revision while the
    // requests are under way, and the lines, the notes and the routing must all go to this one.
    final bomId = _bom!.id;
    final notes = _notes.text;
    final lines = <BomLineInput>[];
    for (final (i, l) in _lines.indexed) {
      final q = l.quantity.decimal;
      final s = l.scrap.text.trim().isEmpty ? '0' : l.scrap.decimal;
      if (q == null || s == null) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text(context.l10n.enterValidNumbersLine(i + 1))),
        );
        return false;
      }
      lines.add(
        BomLineInput(
          componentProductId: l.productId,
          quantity: q,
          scrapPercent: s,
        ),
      );
    }
    // The routing is part of the revision: saved first, so a routing that is refused leaves the
    // lines as they were and nothing is lost on screen.
    if (_isDraft && _routingDirty && _perms.contains('bom.write')) {
      if (!await _saveRouting(bomId)) return false;
      if (!mounted || _bom?.id != bomId) return false;
    }
    Bom? saved;
    final ok = await runAction(
      context,
      () async => saved = await _api.engineering.updateBom(
        id: bomId,
        body: BomInput(notes: notes, lines: lines),
      ),
      success: context.l10n.draftSaved,
    );
    if (!ok || !mounted || _bom?.id != bomId) return false;
    setState(() => _setBom(saved));
    return true;
  }

  Future<bool> _saveRouting(String bomId) async {
    final edits = _routingEdits;
    final ops = <RoutingOperationInput>[];
    for (final (i, o) in _ops.indexed) {
      final setup = int.tryParse(
        o.setup.text.trim().isEmpty ? '0' : o.setup.text.trim(),
      );
      final run = parseDecimalInput(o.run.text.isEmpty ? '0' : o.run.text);
      if (setup == null ||
          run == null ||
          o.centreId == null ||
          o.name.text.trim().isEmpty) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text(context.l10n.enterValidNumbersLine(i + 1))),
        );
        return false;
      }
      ops.add(
        RoutingOperationInput(
          name: o.name.text.trim(),
          workCentreId: o.centreId!,
          setupMinutes: setup,
          runMinutesPerUnit: run,
          notes: o.notes,
        ),
      );
    }
    final ok = await runAction(
      context,
      () => _api.production.setRouting(
        id: bomId,
        body: BomRoutingInput(operations: ops),
      ),
    );
    if (!ok) return false;
    // Edits made while the request was under way are not saved yet: the draft is not saved (and
    // so not activated) as the user sees it until they save again.
    if (_routingEdits != edits) {
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(context.l10n.productionRoutingChangedWhileSaving),
          ),
        );
      }
      return false;
    }
    _routingDirty = false;
    return true;
  }

  Future<void> _activate() async {
    final bomId = _bom!.id;
    var activated = false;
    await _whileSaving(() async {
      if (!await _doSaveDraft() || !mounted) return false;
      activated = await runAction(
        context,
        () => _api.engineering.activateBom(id: bomId),
        success: context.l10n.revisionActivated,
      );
      return activated;
    });
    if (activated && mounted) {
      // An explosion still under way was computed for the revision active before.
      _explodeGeneration++;
      _explosion = null;
      await _load(select: bomId);
    }
  }

  Future<void> _explode() async {
    final q = _explodeQty.decimal;
    if (q == null) return;
    final generation = ++_explodeGeneration;
    try {
      final e = await _api.engineering.explodeBom(
        id: widget.product.id,
        quantity: q,
      );
      if (mounted && generation == _explodeGeneration) {
        setState(() => _explosion = e);
      }
    } catch (_) {
      if (mounted && generation == _explodeGeneration) {
        setState(() => _explosion = null);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    ref.listen(tutorialAssistCompletedProvider, (_, completed) {
      if (completed?.missionId != 'conveyors' ||
          !const {
            'revision',
            'lines',
            'activate',
          }.contains(completed?.stepId)) {
        return;
      }
      final values = ref.read(tutorialProvider).values;
      if (values['cartId'] == widget.product.id) {
        unawaited(_load(select: values['bomId']));
      }
    });
    if (_loading && _bom == null) {
      return const Center(child: CircularProgressIndicator());
    }
    final canWrite =
        ref.watch(meProvider).value?.permissions.contains('bom.write') ?? false;
    final theme = Theme.of(context);
    final hasDraft = _revisions.any((r) => r.status == 'draft');
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        // The revision choice, the lines and the notes are locked while saving: the answer
        // replaces them. The routing counts its own edits and stays open.
        if (_error != null)
          Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
        Wrap(
          spacing: 12,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            if (_revisions.isEmpty) Text(context.l10n.noBom),
            if (_revisions.isNotEmpty)
              DropdownButton<String>(
                value: _bom?.id,
                items: [
                  for (final r in _revisions)
                    DropdownMenuItem(
                      value: r.id,
                      child: Text(
                        context.l10n.revisionItem(
                          r.revision,
                          context.l10n.bomStatus(r.status),
                          r.lineCount,
                        ),
                      ),
                    ),
                ],
                onChanged: (id) => id == null ? null : _select(id),
              ),
            if (canWrite && !hasDraft)
              TutorialTarget(
                id: 'bom-new-revision',
                child: OutlinedButton.icon(
                  onPressed: _newRevision,
                  icon: const Icon(AppIcons.add),
                  label: Text(context.l10n.newRevision),
                ),
              ),
            if (_perms.contains('inventory.cost') &&
                _canSeeRouting &&
                _revisions.any((r) => r.status == 'active'))
              TutorialTarget(
                id: 'bom-cost-rollup',
                child: OutlinedButton.icon(
                  key: const ValueKey('cost-rollup'),
                  onPressed: () => showDialog<void>(
                    context: context,
                    builder: (_) => CostRollupDialog(product: widget.product),
                  ),
                  icon: const Icon(AppIcons.calculate),
                  label: Text(context.l10n.productionCostRollup),
                ),
              ),
            if (canWrite && _isDraft) ...[
              TutorialTarget(
                id: 'bom-save-draft',
                child: OutlinedButton.icon(
                  onPressed: _saving ? null : _saveDraft,
                  icon: const Icon(AppIcons.save),
                  label: Text(context.l10n.saveDraft),
                ),
              ),
              TutorialTarget(
                id: 'bom-activate',
                child: FilledButton.icon(
                  onPressed: _saving ? null : _activate,
                  icon: const Icon(AppIcons.check),
                  label: Text(context.l10n.activate),
                ),
              ),
            ],
          ],
        ).lockRecordEditing(_saving),
        if (_bom != null) ...[
          const SizedBox(height: 8),
          if (!_isDraft)
            Text(
              _bom!.status == 'active'
                  ? 'Active since ${date(_bom!.activatedAt)}. Changes go through a new revision.'
                  : context.l10n.obsoleteRevision,
              style: theme.textTheme.bodySmall,
            ),
          const SizedBox(height: 8),
          _linesTable(
            theme,
            editable: canWrite && _isDraft,
          ).lockRecordEditing(_saving),
          if (canWrite && _isDraft) ...[
            const SizedBox(height: 8),
            Align(
              alignment: Alignment.centerLeft,
              child: SizedBox(
                width: 420,
                child: TutorialTarget(
                  id: 'bom-add-component',
                  child: SearchPicker<Product>(
                    label: context.l10n.addComponent,
                    clearOnSelect: true,
                    display: (p) => '${p.code} · ${p.name}',
                    search: (q) async =>
                        (await _api.products.listProducts(
                              q: q,
                              active: true,
                              limit: 20,
                            )).items
                            .where(
                              (p) =>
                                  p.id != widget.product.id &&
                                  p.productType != 'service',
                            )
                            .toList(),
                    onSelected: (p) => setState(
                      () => _lines.add(
                        _EditLine(
                          productId: p.id,
                          code: p.code,
                          name: p.name,
                          unit: p.unit,
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ).lockRecordEditing(_saving),
            const SizedBox(height: 8),
            TextField(
              controller: _notes,
              decoration: InputDecoration(
                labelText: context.l10n.revisionNotes,
              ),
            ).lockRecordEditing(_saving),
          ],
        ],
        if (_bom != null && _canSeeRouting)
          ..._routingSection(
            theme,
            editable: canWrite && _isDraft && _routingLoadedFor == _bom!.id,
            loaded: _routingLoadedFor == _bom!.id,
          ),
        const Divider(height: 40),
        Text(
          context.l10n.materialRequirements,
          style: theme.textTheme.titleMedium,
        ),
        const SizedBox(height: 8),
        Row(
          children: [
            SizedBox(
              width: 140,
              child: DecimalField(
                controller: _explodeQty,
                decoration: InputDecoration(
                  labelText: context.l10n.quantity,
                  suffixText: widget.product.unit,
                ),
                onSubmitted: (_) => _explode(),
              ),
            ),
            const SizedBox(width: 12),
            OutlinedButton(
              onPressed: _explode,
              child: Text(context.l10n.explode),
            ),
          ],
        ),
        const SizedBox(height: 12),
        if (_explosion == null)
          Text(context.l10n.noActiveBom)
        else
          _explosionView(theme, _explosion!),
      ],
    );
  }

  /// The routing of the revision: operations in order, each on a work centre. Editable on a
  /// draft by whoever may edit BOMs; saved together with the lines.
  List<Widget> _routingSection(
    ThemeData theme, {
    required bool editable,
    required bool loaded,
  }) {
    final l = context.l10n;
    final centres =
        ref.watch(workCentresProvider).value ?? const <WorkCentre>[];
    String centreLabel(String? id) {
      final c = centres.where((w) => w.id == id).firstOrNull;
      return c == null ? '' : '${c.code} · ${c.name}';
    }

    return [
      const Divider(height: 40),
      Text(l.productionRouting, style: theme.textTheme.titleMedium),
      const SizedBox(height: 8),
      TutorialTarget(
        id: 'bom-routing',
        // The colour makes the space between the parts count as the table too.
        child: ColoredBox(
          color: Colors.transparent,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              if (!loaded)
                // Not known yet, or not readable: never shown as an empty routing.
                if (_routingFailed)
                  Row(
                    children: [
                      Expanded(
                        child: Text(
                          l.productionRoutingLoadFailed,
                          style: theme.textTheme.bodySmall,
                        ),
                      ),
                      TextButton(
                        key: const ValueKey('retry-routing'),
                        onPressed: () {
                          setState(() => _routingFailed = false);
                          _loadRouting(_bom!.id);
                        },
                        child: Text(l.retry),
                      ),
                    ],
                  )
                else
                  const LinearProgressIndicator()
              else if (_ops.isEmpty && !editable)
                Text(l.productionRoutingNone, style: theme.textTheme.bodySmall)
              else if (_ops.isNotEmpty)
                Table(
                  columnWidths: const {
                    0: FixedColumnWidth(40),
                    1: FlexColumnWidth(),
                    2: FixedColumnWidth(220),
                    3: FixedColumnWidth(110),
                    4: FixedColumnWidth(130),
                    5: FixedColumnWidth(144),
                  },
                  defaultVerticalAlignment: TableCellVerticalAlignment.middle,
                  children: [
                    TableRow(
                      children: [
                        for (final h in [
                          '#',
                          l.productionRoutingOperation,
                          l.productionWorkCentres,
                          l.productionRoutingSetup,
                          l.productionRoutingRun,
                          '',
                        ])
                          Padding(
                            padding: const EdgeInsets.all(6),
                            child: Text(h, style: theme.textTheme.labelLarge),
                          ),
                      ],
                    ),
                    for (final (i, o) in _ops.indexed)
                      TableRow(
                        key: ObjectKey(o),
                        children: [
                          Padding(
                            padding: const EdgeInsets.all(6),
                            child: Text('${i + 1}'),
                          ),
                          Padding(
                            padding: const EdgeInsets.all(4),
                            child: editable
                                ? Semantics(
                                    label:
                                        '${l.productionRoutingOperation} ${i + 1}',
                                    child: TextField(
                                      key: ValueKey('op-name-$i'),
                                      controller: o.name,
                                      onChanged: (_) => _touchRouting(),
                                    ),
                                  )
                                : Text(o.name.text),
                          ),
                          Padding(
                            padding: const EdgeInsets.all(4),
                            child: editable
                                ? DropdownButton<String>(
                                    key: ValueKey('op-centre-$i'),
                                    isExpanded: true,
                                    value:
                                        centres.any((w) => w.id == o.centreId)
                                        ? o.centreId
                                        : null,
                                    items: [
                                      for (final w in centres.where(
                                        (w) => w.active || w.id == o.centreId,
                                      ))
                                        DropdownMenuItem(
                                          value: w.id,
                                          enabled:
                                              w.active || w.id == o.centreId,
                                          child: Text('${w.code} · ${w.name}'),
                                        ),
                                    ],
                                    onChanged: (v) => setState(() {
                                      o.centreId = v;
                                      _touchRouting();
                                    }),
                                  )
                                : Text(centreLabel(o.centreId)),
                          ),
                          Padding(
                            padding: const EdgeInsets.all(4),
                            child: editable
                                ? Semantics(
                                    label:
                                        '${l.productionRoutingSetup} ${i + 1}',
                                    child: TextField(
                                      key: ValueKey('op-setup-$i'),
                                      controller: o.setup,
                                      textAlign: TextAlign.right,
                                      keyboardType: TextInputType.number,
                                      onChanged: (_) => _touchRouting(),
                                    ),
                                  )
                                : Text(
                                    o.setup.text,
                                    textAlign: TextAlign.right,
                                  ),
                          ),
                          Padding(
                            padding: const EdgeInsets.all(4),
                            child: editable
                                ? Semantics(
                                    label: '${l.productionRoutingRun} ${i + 1}',
                                    child: TextField(
                                      key: ValueKey('op-run-$i'),
                                      controller: o.run,
                                      textAlign: TextAlign.right,
                                      keyboardType:
                                          const TextInputType.numberWithOptions(
                                            decimal: true,
                                          ),
                                      onChanged: (_) => _touchRouting(),
                                    ),
                                  )
                                : Text(o.run.text, textAlign: TextAlign.right),
                          ),
                          editable
                              ? Row(
                                  mainAxisSize: MainAxisSize.min,
                                  children: [
                                    IconButton(
                                      key: ValueKey('op-up-$i'),
                                      tooltip: l.moveUp,
                                      onPressed: i == 0
                                          ? null
                                          : () => setState(() {
                                              _ops.insert(
                                                i - 1,
                                                _ops.removeAt(i),
                                              );
                                              _touchRouting();
                                            }),
                                      icon: const Icon(AppIcons.arrowUpward),
                                    ),
                                    IconButton(
                                      key: ValueKey('op-down-$i'),
                                      tooltip: l.moveDown,
                                      onPressed: i == _ops.length - 1
                                          ? null
                                          : () => setState(() {
                                              _ops.insert(
                                                i + 1,
                                                _ops.removeAt(i),
                                              );
                                              _touchRouting();
                                            }),
                                      icon: const Icon(AppIcons.arrowDownward),
                                    ),
                                    IconButton(
                                      key: ValueKey('op-remove-$i'),
                                      tooltip: l.remove,
                                      onPressed: () => setState(() {
                                        _dropOps([_ops.removeAt(i)]);
                                        _touchRouting();
                                      }),
                                      icon: const Icon(AppIcons.close),
                                    ),
                                  ],
                                )
                              : const SizedBox.shrink(),
                        ],
                      ),
                  ],
                ),
              if (editable) ...[
                const SizedBox(height: 8),
                Align(
                  alignment: Alignment.centerLeft,
                  child: OutlinedButton.icon(
                    key: const ValueKey('add-operation'),
                    onPressed: centres.where((w) => w.active).isEmpty
                        ? null
                        : () => setState(() {
                            _ops.add(
                              _EditOp(
                                centreId: centres
                                    .firstWhere((w) => w.active)
                                    .id,
                              ),
                            );
                            _touchRouting();
                          }),
                    icon: const Icon(AppIcons.add),
                    label: Text(l.productionRoutingAddOperation),
                  ),
                ),
                if (centres.where((w) => w.active).isEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: 4),
                    child: Text(
                      l.productionRoutingNoWorkCentres,
                      style: theme.textTheme.bodySmall,
                    ),
                  ),
              ],
            ],
          ),
        ),
      ),
    ];
  }

  Widget _linesTable(ThemeData theme, {required bool editable}) {
    final bom = _bom!;
    return Table(
      columnWidths: const {
        0: FixedColumnWidth(40),
        1: FixedColumnWidth(130),
        2: FlexColumnWidth(),
        3: FixedColumnWidth(130),
        4: FixedColumnWidth(110),
        5: FixedColumnWidth(48),
      },
      defaultVerticalAlignment: TableCellVerticalAlignment.middle,
      children: [
        TableRow(
          children: [
            for (final h in [
              '#',
              context.l10n.component,
              context.l10n.description,
              context.l10n.quantity,
              context.l10n.scrapPercent,
              '',
            ])
              Padding(
                padding: const EdgeInsets.all(6),
                child: Text(h, style: theme.textTheme.labelLarge),
              ),
          ],
        ),
        for (final (i, l) in _lines.indexed)
          TableRow(
            children: [
              Padding(
                padding: const EdgeInsets.all(6),
                child: Text('${i + 1}'),
              ),
              Padding(padding: const EdgeInsets.all(6), child: Text(l.code)),
              Padding(
                padding: const EdgeInsets.all(6),
                child: Row(
                  children: [
                    Flexible(child: Text(l.name)),
                    if (!editable &&
                        bom.lines.elementAtOrNull(i)?.componentHasBom == true)
                      Padding(
                        padding: EdgeInsets.only(left: 6),
                        child: Chip(label: Text(context.l10n.subassembly)),
                      ),
                    if (!editable &&
                        bom.lines.elementAtOrNull(i)?.componentTracking ==
                            'serial')
                      Padding(
                        padding: EdgeInsets.only(left: 6),
                        child: Chip(label: Text(context.l10n.serial)),
                      ),
                  ],
                ),
              ),
              Padding(
                padding: const EdgeInsets.all(4),
                child: editable
                    ? DecimalField(
                        controller: l.quantity,
                        textAlign: TextAlign.right,
                        decoration: InputDecoration(suffixText: l.unit),
                      )
                    : Text(
                        '${l.quantity.text} ${l.unit}',
                        textAlign: TextAlign.right,
                      ),
              ),
              Padding(
                padding: const EdgeInsets.all(4),
                child: editable
                    ? DecimalField(
                        controller: l.scrap,
                        textAlign: TextAlign.right,
                      )
                    : Text(
                        l.scrap.text == '0' ? '' : '${l.scrap.text} %',
                        textAlign: TextAlign.right,
                      ),
              ),
              editable
                  ? IconButton(
                      tooltip: context.l10n.removeLine,
                      onPressed: () =>
                          setState(() => _dropLines([_lines.removeAt(i)])),
                      icon: const Icon(AppIcons.close),
                    )
                  : const SizedBox.shrink(),
            ],
          ),
      ],
    );
  }

  Widget _explosionView(ThemeData theme, Explosion e) => Wrap(
    spacing: 32,
    runSpacing: 16,
    children: [
      ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 560),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Structure (revision ${e.bomRevision})',
              style: theme.textTheme.labelLarge,
            ),
            for (final n in e.nodes)
              Padding(
                padding: EdgeInsets.only(left: (n.level - 1) * 24.0, top: 4),
                child: Row(
                  children: [
                    Icon(
                      n.isLeaf ? AppIcons.circleOutlined : AppIcons.accountTree,
                      size: 16,
                    ),
                    const SizedBox(width: 6),
                    Expanded(child: Text('${n.code}  ${n.name}')),
                    Text('${number(n.requiredQuantity)} ${n.unit}'),
                  ],
                ),
              ),
          ],
        ),
      ),
      ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 420),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              context.l10n.totalsToBuyOrMake,
              style: theme.textTheme.labelLarge,
            ),
            for (final r in e.requirements)
              Padding(
                padding: const EdgeInsets.only(top: 4),
                child: Row(
                  children: [
                    Expanded(child: Text('${r.code}  ${r.name}')),
                    Text('${number(r.quantity)} ${r.unit}'),
                  ],
                ),
              ),
          ],
        ),
      ),
    ],
  );
}
