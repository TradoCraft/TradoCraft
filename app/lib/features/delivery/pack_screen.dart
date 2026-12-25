import 'dart:async';
import 'dart:typed_data';

import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/workspace.dart' show TabScope;
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/decimal_field.dart';
import '../../shared/file_export.dart';
import '../../shared/format.dart';
import '../../shared/photos.dart' show newClientId;
import '../../shared/scan/scan_repository.dart';
import '../../shared/scan/scan_service.dart';
import '../../shared/scan/scan_widgets.dart';
import '../inventory/inventory_common.dart' show hasPermission;
import '../tutorial/targets.dart';
import 'pick_pack_repository.dart';

/// Packing a delivery note (ADR 0144): scan its goods into packages, give those a weight, a size
/// and an SSCC, print the slips and labels, and ship. Everything can be done by hand as well.
class PackScreen extends ConsumerStatefulWidget {
  const PackScreen({super.key, required this.id});

  /// The delivery note.
  final String id;

  @override
  ConsumerState<PackScreen> createState() => _PackScreenState();
}

class _PackScreenState extends ConsumerState<PackScreen> {
  Packing? _packing;
  String? _error;
  ScanMessage? _message;
  bool _busy = false;

  /// Completes when the running request is done; scans wait for it.
  Completer<void>? _idle;

  /// A change failed and the packages could not be read again: they are, before the next scan.
  bool _stale = false;

  /// While a dialog is open, scans do not change the packages under it.
  bool _dialog = false;

  /// The package that scanned goods go into.
  String? _packageId;

  /// The id of a package whose creation was not confirmed yet: used again when the user retries.
  String? _newId;

  /// Scans are handled one after the other, in the order they came in.
  Future<void> _scanChain = Future.value();

  PickPackRepository get _repo => ref.read(pickPackRepositoryProvider);

  DeliveryPackage? get _package {
    final packages = _packing?.packages ?? const <DeliveryPackage>[];
    return packages.where((p) => p.id == _packageId).firstOrNull ??
        packages.lastOrNull;
  }

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    setState(() => _error = null);
    try {
      final p = await _repo.packing(widget.id);
      if (!mounted) return;
      setState(() => _packing = p);
      TabScope.reportTitle(
        context,
        '${context.l10n.whPack} ${p.deliveryNoteNumber}',
      );
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    }
  }

  /// Runs a change of the packages; false when it failed, with the reason shown.
  Future<bool> _run(Future<Packing> Function() action) async {
    _setBusy(true);
    try {
      final p = await action();
      if (mounted) setState(() => _packing = p);
      return true;
    } catch (e) {
      // Somebody else may have packed, or the answer got lost: show what is packed really.
      try {
        final p = await _repo.packing(widget.id);
        if (mounted) setState(() => _packing = p);
      } catch (_) {
        _stale = true;
      }
      if (mounted) _fail(errorMessage(e));
      return false;
    } finally {
      _setBusy(false);
    }
  }

  void _setBusy(bool busy) {
    if (busy) {
      _idle = Completer();
    } else {
      _idle?.complete();
      _idle = null;
    }
    if (mounted) setState(() => _busy = busy);
  }

  void _fail(String text) =>
      setState(() => _message = ScanMessage.error(text).play());

  static Decimal _left(PackingLine l) =>
      Decimal.parse(l.quantity) - Decimal.parse(l.packed);

  Future<bool> _addPackage() async {
    final id = _newId ??= newClientId();
    final ok = await _run(() => _repo.addPackage(widget.id, id: id));
    if (ok) {
      _newId = null;
      _packageId = id;
    }
    return ok;
  }

  /// Puts [quantity] more of [line] in a package ([into], or the current one), making one when
  /// there is none.
  Future<void> _pack(
    PackingLine line,
    Decimal quantity, {
    DeliveryPackage? into,
  }) async {
    if (_package == null && !await _addPackage()) return;
    if (!mounted) return;
    final l = context.l10n;
    final package =
        _packing!.packages.where((p) => p.id == into?.id).firstOrNull ??
        _package!;
    final inside = package.contents
        .where((c) => c.deliveryNoteLineId == line.deliveryNoteLineId)
        .fold(Decimal.zero, (sum, c) => sum + Decimal.parse(c.quantity));
    if (await _run(
          () => _repo.pack(
            widget.id,
            package.id,
            line.deliveryNoteLineId,
            '${inside + quantity}',
            expected: '$inside',
          ),
        ) &&
        mounted) {
      setState(
        () => _message = ScanMessage.ok(
          _packing!.complete
              ? l.whPackComplete
              : l.whPackedInto(
                  '${number('$quantity')} ${line.unit} ${line.productCode}',
                  package.position,
                ),
        ).play(),
      );
    }
  }

  Future<void> _edit(DeliveryPackage p) async {
    _dialog = true;
    final input = await showDialog<DeliveryPackageInput>(
      context: context,
      builder: (_) => _PackageDialog(package: p),
    ).whenComplete(() => _dialog = false);
    if (input == null || !mounted) return;
    if (await _run(() => _repo.updatePackage(widget.id, p.id, input)) &&
        mounted) {
      setState(() => _message = null);
    }
  }

  Future<void> _remove(DeliveryPackage p) async {
    final l = context.l10n;
    if (p.contents.isNotEmpty) {
      _dialog = true;
      final ok = await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          title: Text(l.whPackageRemove),
          content: Text(l.whPackageRemoveConfirm),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: Text(l.cancel),
            ),
            FilledButton(
              key: const ValueKey('package-remove-confirm'),
              onPressed: () => Navigator.pop(context, true),
              child: Text(l.whPackageRemove),
            ),
          ],
        ),
      ).whenComplete(() => _dialog = false);
      if (ok != true || !mounted) return;
    }
    await _run(() => _repo.removePackage(widget.id, p.id));
  }

  Future<void> _ship() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    final p = _packing!;
    _dialog = true;
    final to = await showDialog<({String carrier, String tracking})>(
      context: context,
      builder: (_) =>
          _ShipDialog(carrier: p.carrier, tracking: p.trackingNumber),
    ).whenComplete(() => _dialog = false);
    if (to == null || !mounted) return;
    _setBusy(true);
    try {
      await _repo.ship(
        widget.id,
        carrier: to.carrier,
        trackingNumber: to.tracking,
      );
    } catch (e) {
      _setBusy(false);
      if (mounted) _fail(errorMessage(e));
      return;
    }
    _setBusy(false);
    messenger.showSnackBar(SnackBar(content: Text(l.deliveryShippedSnack)));
    if (!mounted) return;
    // Shipped, whatever happens next: nothing of the planned note is shown any more, and when
    // reading it again fails the screen says so and offers to retry.
    setState(() {
      _packing = null;
      _message = null;
    });
    await _load();
  }

  Future<void> _export(
    String suffix,
    Future<Uint8List> Function() download,
  ) async {
    _setBusy(true);
    await runAction(context, () async {
      final bytes = await download();
      if (!mounted) return;
      await saveExport(
        context,
        ref,
        '${_packing!.deliveryNoteNumber}-$suffix.pdf',
        bytes,
      );
    });
    _setBusy(false);
  }

  Future<void> _labels({String? packageId}) async {
    _dialog = true;
    final size = await showDialog<String>(
      context: context,
      builder: (context) => SimpleDialog(
        title: Text(context.l10n.labelsSize),
        children: [
          for (final s in packageLabelSizes)
            SimpleDialogOption(
              key: ValueKey('package-label-$s'),
              onPressed: () => Navigator.pop(context, s),
              child: Text('${s.replaceAll('x', ' × ')} mm'),
            ),
        ],
      ),
    ).whenComplete(() => _dialog = false);
    if (size == null || !mounted) return;
    await _export(
      'labels',
      () => _repo.packageLabels(widget.id, size: size, packageId: packageId),
    );
  }

  // ---- scanning ----

  void _onScan(ScanEvent event) {
    _scanChain = _scanChain.then((_) => _handleScan(event));
  }

  /// Whether scans count now, once the running request is done.
  Future<bool> _scannable() async {
    while (_idle != null) {
      await _idle!.future;
    }
    return mounted && !_dialog && _packing?.status == 'planned';
  }

  Future<void> _handleScan(ScanEvent event) async {
    if (!await _scannable() || !mounted) return;
    final l = context.l10n;
    final DeliveryPackage? into;
    final ScanResult r;
    // Nothing is packed, removed or shipped by hand while the code is looked up.
    _setBusy(true);
    try {
      if (_stale) {
        final p = await _repo.packing(widget.id);
        if (!mounted) return;
        setState(() => _packing = p);
        _stale = false;
      }
      // The package as it was chosen at the scan, also when another is tapped meanwhile.
      into = _package;
      r = await ref.read(scanRepositoryProvider).resolve(event.code);
    } catch (e) {
      if (mounted) _fail(errorMessage(e));
      return;
    } finally {
      _setBusy(false);
    }
    if (!await _scannable()) return;
    final p = _packing!;
    // The label of a package of this note: the next goods go into that one.
    final package = r.matches
        .where((m) => m.kind == 'package')
        .map((m) => p.packages.where((x) => x.id == m.id).firstOrNull)
        .nonNulls
        .firstOrNull;
    if (package != null) {
      setState(() {
        _packageId = package.id;
        _message = ScanMessage.ok(l.whPackage(package.position)).play();
      });
      return;
    }
    final goods = r.matches.where(
      (m) => const {'product', 'lot', 'serial_unit'}.contains(m.kind),
    );
    PackingLine? full;
    for (final m in goods) {
      for (final line in p.lines) {
        if (!_fits(line, m)) continue;
        if (_left(line) <= Decimal.zero) {
          full = line;
          continue;
        }
        if (line.toPick) {
          _fail('${line.productCode}: ${l.whStillToPick}');
          return;
        }
        // The code names no lot while several are packed: which one it is, matters.
        if (line.tracking == 'lot' &&
            m.lotNumber == null &&
            p.lines.any(
              (x) => x.productId == line.productId && x.lotId != line.lotId,
            )) {
          _fail(l.whScanAnyLot);
          return;
        }
        final quantity = Decimal.parse(m.quantity ?? '1');
        if (quantity > _left(line)) {
          _fail(l.whTooMany('${number('${_left(line)}')} ${line.unit}'));
          return;
        }
        await _pack(line, quantity, into: into);
        return;
      }
    }
    _fail(
      full != null
          ? l.whPackedAlready(full.productCode)
          : r.matches.isNotEmpty
          ? l.scanDoesNotFit(event.code)
          : (r.problem ?? l.scanNothingFound(event.code)),
    );
  }

  /// Whether a scanned code is of the goods of a line: its product, and its lot or unit where the
  /// code says which.
  static bool _fits(PackingLine line, ScanMatch m) =>
      m.productId == line.productId &&
      (line.tracking != 'serial' || m.serialUnitId == line.serialUnitId) &&
      (m.lotNumber == null ||
          line.lotNumber == null ||
          m.lotNumber == line.lotNumber);

  // ---- build ----

  Widget _packageCard(DeliveryPackage p, bool current, bool canPack) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final size = [p.lengthCm, p.widthCm, p.heightCm];
    return Card(
      key: ValueKey('package-${p.id}'),
      margin: const EdgeInsets.only(bottom: 12),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(12),
        side: current && canPack
            ? BorderSide(color: theme.colorScheme.primary, width: 2)
            : BorderSide(color: theme.colorScheme.outlineVariant),
      ),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: canPack ? () => setState(() => _packageId = p.id) : null,
        child: Padding(
          padding: const EdgeInsets.all(12),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Expanded(
                    child: Text(
                      '${l.whPackage(p.position)} · ${l.packageType(p.packageType)}',
                      style: theme.textTheme.titleMedium,
                    ),
                  ),
                  IconButton(
                    key: ValueKey('package-label-${p.id}'),
                    tooltip: l.whPackageLabels,
                    icon: const Icon(AppIcons.printLabels),
                    onPressed: _busy ? null : () => _labels(packageId: p.id),
                  ),
                  if (canPack) ...[
                    TutorialTarget(
                      id: 'package-edit',
                      child: IconButton(
                        key: ValueKey('package-edit-${p.id}'),
                        tooltip: l.edit,
                        icon: const Icon(AppIcons.edit),
                        onPressed: _busy ? null : () => _edit(p),
                      ),
                    ),
                    IconButton(
                      key: ValueKey('package-remove-${p.id}'),
                      tooltip: l.whPackageRemove,
                      icon: const Icon(AppIcons.delete),
                      onPressed: _busy ? null : () => _remove(p),
                    ),
                  ],
                ],
              ),
              Text(
                [
                  if (p.weightKg != null) '${number(p.weightKg)} kg',
                  if (size.every((s) => s != null))
                    '${size.map(number).join(' × ')} cm',
                  if (p.sscc != null) '${l.whSscc} ${p.sscc}',
                  if (p.contents.isEmpty) l.whPackageEmpty,
                ].join(' · '),
              ),
              for (final c in p.contents) _content(p, c, canPack),
            ],
          ),
        ),
      ),
    );
  }

  Widget _content(DeliveryPackage p, DeliveryPackageContent c, bool canPack) {
    final line = _packing!.lines
        .where((x) => x.deliveryNoteLineId == c.deliveryNoteLineId)
        .firstOrNull;
    if (line == null) return const SizedBox.shrink();
    return ListTile(
      dense: true,
      contentPadding: EdgeInsets.zero,
      title: Text(
        [
          '${number(c.quantity)} ${line.unit} ${line.productCode}',
          ?(line.serialNumber ?? line.lotNumber),
        ].join(' · '),
      ),
      trailing: canPack
          ? IconButton(
              tooltip: context.l10n.remove,
              icon: const Icon(AppIcons.close),
              onPressed: _busy
                  ? null
                  : () => _run(
                      () => _repo.pack(
                        widget.id,
                        p.id,
                        line.deliveryNoteLineId,
                        '0',
                        expected: c.quantity,
                      ),
                    ),
            )
          : null,
    );
  }

  Widget _lineTile(PackingLine x, bool canPack) {
    final l = context.l10n;
    final left = _left(x);
    return ListTile(
      key: ValueKey('to-pack-${x.deliveryNoteLineId}'),
      minTileHeight: 56,
      contentPadding: EdgeInsets.zero,
      leading: Icon(
        left == Decimal.zero ? AppIcons.checkCircle : AppIcons.inventory2,
      ),
      title: Text('${x.productCode} ${x.productName}'),
      subtitle: Text(
        [
          l.whPackedOf(number(x.packed), '${number(x.quantity)} ${x.unit}'),
          ?(x.serialNumber ?? x.lotNumber),
          if (x.toPick) l.whStillToPick,
        ].join(' · '),
      ),
      trailing:
          canPack &&
              left > Decimal.zero &&
              !x.toPick &&
              // Without its lot or unit it could not ship.
              (x.tracking != 'lot' || x.lotId != null) &&
              (x.tracking != 'serial' || x.serialUnitId != null)
          ? FilledButton.tonal(
              key: ValueKey('pack-rest-${x.deliveryNoteLineId}'),
              onPressed: _busy ? null : () => _pack(x, left),
              child: Text(l.whPackRest(_package?.position ?? 1)),
            )
          : null,
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final p = _packing;
    if (p == null) {
      return Scaffold(
        appBar: AppBar(title: Text(l.whPack)),
        body: Center(
          child: _error == null
              ? const CircularProgressIndicator()
              : Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(_error!),
                    TextButton(onPressed: _load, child: Text(l.retry)),
                  ],
                ),
        ),
      );
    }
    final theme = Theme.of(context);
    final canPack =
        p.status == 'planned' && hasPermission(ref, 'delivery.ship');
    final big = FilledButton.styleFrom(
      minimumSize: const Size.fromHeight(56),
      textStyle: theme.textTheme.titleMedium,
    );
    // A note without packages may ship as it is, once everything is picked.
    final canShip = p.packages.isEmpty
        ? p.lines.isNotEmpty && !p.lines.any((x) => x.toPick)
        : p.complete && p.packages.every((x) => x.contents.isNotEmpty);
    final lines = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(l.whToPack, style: theme.textTheme.titleMedium),
        for (final x in p.lines) _lineTile(x, canPack),
        if (p.lines.isEmpty) Text(l.deliveryNoLines),
      ],
    );
    final packages = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(l.whPackages, style: theme.textTheme.titleMedium),
        const SizedBox(height: 8),
        for (final x in p.packages)
          _packageCard(x, x.id == _package?.id, canPack),
        if (canPack) ...[
          OutlinedButton.icon(
            key: const ValueKey('package-new'),
            style: OutlinedButton.styleFrom(
              minimumSize: const Size.fromHeight(56),
            ),
            onPressed: _busy ? null : _addPackage,
            icon: const Icon(AppIcons.add),
            label: Text(l.whNewPackage),
          ),
          const SizedBox(height: 12),
          TutorialTarget(
            id: 'pack-ship',
            child: FilledButton.icon(
              key: const ValueKey('pack-ship'),
              style: big,
              onPressed: _busy || !canShip ? null : _ship,
              icon: const Icon(AppIcons.outbox),
              label: Text(l.deliveryShip),
            ),
          ),
        ],
      ],
    );
    return ScanListener(
      onScan: _onScan,
      child: Scaffold(
        appBar: AppBar(
          title: Text(
            '${p.deliveryNoteNumber} · ${l.deliveryStatus(p.status)}',
          ),
          actions: [
            if (p.packages.isNotEmpty) ...[
              TutorialTarget(
                id: 'packing-slips',
                child: IconButton(
                  key: const ValueKey('packing-slips'),
                  tooltip: l.whPackingSlips,
                  icon: const Icon(AppIcons.pictureAsPdf),
                  onPressed: _busy
                      ? null
                      : () => _export(
                          'packing',
                          () => _repo.packingSlips(widget.id),
                        ),
                ),
              ),
              IconButton(
                key: const ValueKey('package-labels'),
                tooltip: l.whPackageLabels,
                icon: const Icon(AppIcons.printLabels),
                onPressed: _busy ? null : _labels,
              ),
            ],
          ],
        ),
        body: LayoutBuilder(
          builder: (context, box) => ListView(
            padding: const EdgeInsets.all(16),
            children: [
              Wrap(
                children: [
                  InfoItem(l.customer, p.customerName),
                  if (p.carrier.isNotEmpty) InfoItem(l.carrier, p.carrier),
                  if (p.trackingNumber.isNotEmpty)
                    InfoItem(l.trackingNumber, p.trackingNumber),
                ],
              ),
              if (canPack) ...[
                const SizedBox(height: 12),
                TutorialTarget(
                  id: 'pack-scan',
                  child: ScanField(
                    label: l.whPackingInto(_package?.position ?? 1),
                    message: _message?.error == false ? _message!.text : null,
                    error: _message?.error == true ? _message!.text : null,
                  ),
                ),
                const SizedBox(height: 12),
              ],
              if (box.maxWidth >= 840)
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(child: lines),
                    const SizedBox(width: 24),
                    Expanded(child: packages),
                  ],
                )
              else ...[
                lines,
                const SizedBox(height: 16),
                packages,
              ],
            ],
          ),
        ),
      ),
    );
  }
}

/// The type, weight, size and SSCC of a package. A scan while it is open fills in the SSCC.
class _PackageDialog extends StatefulWidget {
  const _PackageDialog({required this.package});
  final DeliveryPackage package;

  @override
  State<_PackageDialog> createState() => _PackageDialogState();
}

class _PackageDialogState extends State<_PackageDialog> {
  late String _type = widget.package.packageType;
  late final _weight = _decimal(widget.package.weightKg);
  late final _length = _decimal(widget.package.lengthCm);
  late final _width = _decimal(widget.package.widthCm);
  late final _height = _decimal(widget.package.heightCm);
  late final _sscc = TextEditingController(text: widget.package.sscc);
  bool _generate = false;
  String? _error;

  static DecimalInputController _decimal(String? value) =>
      DecimalInputController(text: editableDecimal(value));

  @override
  void dispose() {
    for (final c in [_weight, _length, _width, _height]) {
      c.dispose();
    }
    _sscc.dispose();
    super.dispose();
  }

  void _save() {
    for (final c in [_weight, _length, _width, _height]) {
      if (c.text.trim().isNotEmpty && c.decimal == null) {
        setState(() => _error = context.l10n.cfgInvalidNumber);
        return;
      }
    }
    final sscc = _sscc.text.trim();
    Navigator.pop(
      context,
      DeliveryPackageInput(
        packageType: _type,
        weightKg: _weight.decimal,
        lengthCm: _length.decimal,
        widthCm: _width.decimal,
        heightCm: _height.decimal,
        sscc: sscc.isEmpty ? null : sscc,
        generateSscc: sscc.isEmpty && _generate,
      ),
    );
  }

  Widget _number(String key, DecimalInputController c, String label) =>
      DecimalField(
        fieldKey: ValueKey(key),
        controller: c,
        decoration: InputDecoration(labelText: label),
      );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    const gap = SizedBox(height: 12);
    return ScanListener(
      onScan: (e) => setState(() => _sscc.text = e.code),
      child: AlertDialog(
        title: Text(l.whPackage(widget.package.position)),
        content: SizedBox(
          width: 440,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                DropdownButtonFormField<String>(
                  key: const ValueKey('package-type'),
                  initialValue: _type,
                  decoration: InputDecoration(labelText: l.whPackageType),
                  items: [
                    for (final t in const [
                      'box',
                      'pallet',
                      'crate',
                      'envelope',
                      'other',
                    ])
                      DropdownMenuItem(value: t, child: Text(l.packageType(t))),
                  ],
                  onChanged: (v) => setState(() => _type = v ?? _type),
                ),
                gap,
                _number('package-weight', _weight, l.whWeight),
                gap,
                // Three next to each other, or two where the screen is narrow.
                Wrap(
                  spacing: 12,
                  runSpacing: 12,
                  children: [
                    for (final (key, c, label) in [
                      ('package-length', _length, l.whLength),
                      ('package-width', _width, l.whWidth),
                      ('package-height', _height, l.whHeight),
                    ])
                      SizedBox(width: 132, child: _number(key, c, label)),
                  ],
                ),
                gap,
                TextField(
                  key: const ValueKey('package-sscc'),
                  controller: _sscc,
                  onChanged: (_) => setState(() {}),
                  decoration: InputDecoration(
                    labelText: l.whSscc,
                    helperText: l.whSsccHelp,
                    helperMaxLines: 2,
                    suffixIcon: const ScanButton(),
                  ),
                ),
                if (_sscc.text.trim().isEmpty)
                  SwitchListTile(
                    key: const ValueKey('package-generate'),
                    contentPadding: EdgeInsets.zero,
                    title: Text(l.whSsccGenerate),
                    value: _generate,
                    onChanged: (v) => setState(() => _generate = v),
                  ),
                if (_error != null)
                  Text(
                    _error!,
                    style: TextStyle(
                      color: Theme.of(context).colorScheme.error,
                    ),
                  ),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          TutorialTarget(
            id: 'package-save',
            child: FilledButton(
              key: const ValueKey('package-save'),
              onPressed: _save,
              child: Text(l.save),
            ),
          ),
        ],
      ),
    );
  }
}

/// The carrier and tracking number to ship with. A scan while it is open is the tracking number.
class _ShipDialog extends StatefulWidget {
  const _ShipDialog({required this.carrier, required this.tracking});
  final String carrier;
  final String tracking;

  @override
  State<_ShipDialog> createState() => _ShipDialogState();
}

class _ShipDialogState extends State<_ShipDialog> {
  late final _carrier = TextEditingController(text: widget.carrier);
  late final _tracking = TextEditingController(text: widget.tracking);

  @override
  void dispose() {
    _carrier.dispose();
    _tracking.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return ScanListener(
      onScan: (e) => setState(() => _tracking.text = e.code),
      child: AlertDialog(
        title: Text(l.deliveryShip),
        content: SizedBox(
          width: 440,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                TextField(
                  key: const ValueKey('ship-carrier'),
                  controller: _carrier,
                  decoration: InputDecoration(labelText: l.carrier),
                ),
                const SizedBox(height: 12),
                TextField(
                  key: const ValueKey('ship-tracking'),
                  controller: _tracking,
                  autofocus: true,
                  decoration: InputDecoration(
                    labelText: l.trackingNumber,
                    helperText: l.whScanTracking,
                    helperMaxLines: 2,
                    suffixIcon: const ScanButton(),
                  ),
                ),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          TutorialTarget(
            id: 'pack-ship-confirm',
            child: FilledButton(
              key: const ValueKey('ship-confirm'),
              onPressed: () => Navigator.pop(context, (
                carrier: _carrier.text.trim(),
                tracking: _tracking.text.trim(),
              )),
              child: Text(l.deliveryShip),
            ),
          ),
        ],
      ),
    );
  }
}
