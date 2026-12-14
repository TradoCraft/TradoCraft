import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import '../purchasing/supplier_price_sets_dialog.dart' show isoDay;

/// Shows what [zone] adds to supplier prices (ADR 0110): the percentage for every supplier and
/// per supplier, the zone prices they give, and stores those as dated zone prices.
Future<void> showZoneMarkupsDialog(BuildContext context, PriceZone zone) =>
    showDialog<void>(
      context: context,
      builder: (_) => ZoneMarkupsDialog(zone: zone),
    );

enum MarkupProblem { supplier, family, percent, duplicate, duplicateFamily }

final _minPercent = Decimal.fromInt(-100);
final _maxPercent = Decimal.fromInt(10000);

String? _percent(String text) {
  final p = parseDecimalInput(text);
  if (p == null) return null;
  final d = Decimal.parse(p);
  return d > _minPercent && d <= _maxPercent ? p : null;
}

/// The markups typed in the form, checked: null with [problem] set when they cannot be stored.
/// [rows] are `(supplier id or null, percent)`, [families] `(family id or null, supplier id or
/// null for every supplier, percent)`; rows left entirely empty are ignored.
({ZoneMarkupsInput? input, MarkupProblem? problem}) readMarkups(
  String defaultText,
  List<(String?, String)> rows, [
  List<(String?, String?, String)> families = const [],
]) {
  String? defaultPercent;
  if (defaultText.trim().isNotEmpty) {
    defaultPercent = _percent(defaultText);
    if (defaultPercent == null) {
      return (input: null, problem: MarkupProblem.percent);
    }
  }
  final suppliers = <SupplierMarkup>[];
  final seen = <String>{};
  for (final (supplier, text) in rows) {
    if (supplier == null && text.trim().isEmpty) continue;
    if (supplier == null) return (input: null, problem: MarkupProblem.supplier);
    final percent = _percent(text);
    if (percent == null) return (input: null, problem: MarkupProblem.percent);
    if (!seen.add(supplier)) {
      return (input: null, problem: MarkupProblem.duplicate);
    }
    suppliers.add(SupplierMarkup(supplierId: supplier, markupPercent: percent));
  }
  final ofFamilies = <FamilyMarkup>[];
  final seenFamilies = <(String, String?)>{};
  for (final (family, supplier, text) in families) {
    if (family == null && supplier == null && text.trim().isEmpty) continue;
    if (family == null) return (input: null, problem: MarkupProblem.family);
    final percent = _percent(text);
    if (percent == null) return (input: null, problem: MarkupProblem.percent);
    if (!seenFamilies.add((family, supplier))) {
      return (input: null, problem: MarkupProblem.duplicateFamily);
    }
    ofFamilies.add(
      FamilyMarkup(
        familyId: family,
        supplierId: supplier,
        markupPercent: percent,
      ),
    );
  }
  return (
    input: ZoneMarkupsInput(
      defaultPercent: defaultPercent,
      suppliers: suppliers,
      families: ofFamilies,
    ),
    problem: null,
  );
}

/// Whether storing the proposal writes a zone price for [line].
bool proposalWrites(PriceProposal line, {required bool includeIndicative}) =>
    (line.status == ProposalStatus.valueNew ||
        line.status == ProposalStatus.change) &&
    (includeIndicative || !line.priceIsIndicative);

class _Row {
  _Row({this.supplierId, this.familyId, String percent = ''})
    : percent = TextEditingController(text: percent);
  String? supplierId;

  /// Only in a row of a product family.
  String? familyId;
  final TextEditingController percent;
}

class ZoneMarkupsDialog extends ConsumerStatefulWidget {
  const ZoneMarkupsDialog({super.key, required this.zone});
  final PriceZone zone;

  @override
  ConsumerState<ZoneMarkupsDialog> createState() => _ZoneMarkupsDialogState();
}

class _ZoneMarkupsDialogState extends ConsumerState<ZoneMarkupsDialog> {
  final _default = TextEditingController();
  List<_Row>? _rows;
  List<_Row> _families = [];
  List<Supplier> _suppliers = const [];
  List<ProductFamily> _productFamilies = const [];
  ZonePriceProposal? _proposal;
  DateTime? _from;
  bool _includeIndicative = false;
  bool _busy = true;
  String? _error;
  String? _message;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _default.dispose();
    for (final r in [...?_rows, ..._families]) {
      r.percent.dispose();
    }
    super.dispose();
  }

  void _show(ZoneMarkups m) {
    for (final r in [...?_rows, ..._families]) {
      r.percent.dispose();
    }
    _default.text = editableDecimal(m.defaultPercent);
    _rows = [
      for (final s in m.suppliers)
        _Row(
          supplierId: s.supplierId,
          percent: editableDecimal(s.markupPercent),
        ),
    ];
    _families = [
      for (final f in m.families)
        _Row(
          familyId: f.familyId,
          supplierId: f.supplierId,
          percent: editableDecimal(f.markupPercent),
        ),
    ];
  }

  /// Runs [call] with the form disabled; a failure is shown in the dialog.
  Future<void> _run(Future<void> Function() call) async {
    setState(() {
      _busy = true;
      _error = null;
      _message = null;
    });
    try {
      await call();
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _load() => _run(() async {
    final api = ref.read(apiProvider).purchasing;
    final markups = await api.getZoneMarkups(id: widget.zone.id);
    final suppliers = await api.listSuppliers();
    final families = await ref.read(apiProvider).products.listFamilies();
    if (!mounted) return;
    setState(() {
      _suppliers = suppliers;
      _productFamilies = families;
      _show(markups);
    });
  });

  Future<void> _save() async {
    final l = context.l10n;
    final read = readMarkups(
      _default.text,
      [for (final r in _rows!) (r.supplierId, r.percent.text)],
      [for (final r in _families) (r.familyId, r.supplierId, r.percent.text)],
    );
    if (read.input == null) {
      setState(() {
        _message = null;
        _error = switch (read.problem!) {
          MarkupProblem.supplier => l.zmPickSupplier,
          MarkupProblem.family => l.zmPickFamily,
          MarkupProblem.duplicateFamily => l.zmDuplicateFamily,
          MarkupProblem.percent => l.zmPercentInvalid,
          MarkupProblem.duplicate => l.zmDuplicateSupplier,
        };
      });
      return;
    }
    await _run(() async {
      final saved = await ref
          .read(apiProvider)
          .purchasing
          .putZoneMarkups(id: widget.zone.id, body: read.input!);
      if (!mounted) return;
      setState(() {
        _show(saved);
        _proposal = null;
        _message = l.zmSaved;
      });
    });
  }

  Future<void> _pickDate() async {
    final today = businessToday();
    final picked = await showDatePicker(
      context: context,
      initialDate: _from ?? today,
      firstDate: today,
      lastDate: DateTime(2100),
    );
    if (picked != null && mounted) {
      setState(() {
        _from = DateTime.utc(picked.year, picked.month, picked.day);
        _proposal = null;
      });
    }
  }

  Future<void> _fetchProposal() async {
    final from = _from;
    final p = await ref
        .read(apiProvider)
        .purchasing
        .getZonePriceProposal(
          id: widget.zone.id,
          validFrom: from == null ? null : isoDay(from),
        );
    if (mounted) setState(() => _proposal = p);
  }

  Future<void> _propose() => _run(_fetchProposal);

  Future<void> _apply() async {
    final l = context.l10n;
    final proposal = _proposal;
    if (proposal == null) return;
    await _run(() async {
      final applied = await ref
          .read(apiProvider)
          .purchasing
          .applyZonePriceProposal(
            id: widget.zone.id,
            body: ApplyProposalInput(
              validFrom: proposal.validFrom,
              includeIndicative: _includeIndicative,
            ),
          );
      await _fetchProposal();
      if (!mounted) return;
      setState(
        () => _message = l.zmStored(
          applied.written,
          date(applied.validFrom),
          applied.skipped,
        ),
      );
    });
  }

  String _status(AppLocalizations l, ProposalStatus s) => switch (s) {
    ProposalStatus.valueNew => l.zmStatusNew,
    ProposalStatus.change => l.zmStatusChange,
    ProposalStatus.unchanged => l.zmStatusUnchanged,
    ProposalStatus.fixed => l.zmStatusFixed,
    ProposalStatus.priceOnRequest => l.zmStatusPriceOnRequest,
    ProposalStatus.noPrice => l.zmStatusNoPrice,
    ProposalStatus.currency => l.zmStatusCurrency,
    ProposalStatus.$unknown => '',
  };

  String _money(String? v) => v == null ? '—' : number(v);

  Widget _form(AppLocalizations l) {
    final rows = _rows!;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        TextField(
          key: const ValueKey('zm-default'),
          controller: _default,
          enabled: !_busy,
          keyboardType: const TextInputType.numberWithOptions(
            decimal: true,
            signed: true,
          ),
          decoration: InputDecoration(
            labelText: l.zmDefault,
            helperText: l.zmDefaultHelp,
          ),
        ),
        for (final (i, r) in rows.indexed)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Row(
              children: [
                Expanded(
                  flex: 3,
                  child: DropdownButtonFormField<String>(
                    key: ValueKey('zm-supplier-$i'),
                    initialValue: _suppliers.any((s) => s.id == r.supplierId)
                        ? r.supplierId
                        : null,
                    isExpanded: true,
                    decoration: InputDecoration(labelText: l.purchSupplier),
                    items: [
                      for (final s in _suppliers)
                        DropdownMenuItem(value: s.id, child: Text(s.name)),
                    ],
                    onChanged: _busy
                        ? null
                        : (v) => setState(() => r.supplierId = v),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  flex: 2,
                  child: TextField(
                    key: ValueKey('zm-percent-$i'),
                    controller: r.percent,
                    enabled: !_busy,
                    keyboardType: const TextInputType.numberWithOptions(
                      decimal: true,
                      signed: true,
                    ),
                    decoration: InputDecoration(labelText: l.zmMarkup),
                  ),
                ),
                IconButton(
                  key: ValueKey('zm-remove-$i'),
                  tooltip: l.remove,
                  icon: const Icon(AppIcons.delete),
                  onPressed: _busy
                      ? null
                      : () => setState(() {
                          rows.removeAt(i).percent.dispose();
                        }),
                ),
              ],
            ),
          ),
        for (final (i, r) in _families.indexed)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Row(
              children: [
                Expanded(
                  flex: 3,
                  child: DropdownButtonFormField<String>(
                    key: ValueKey('zm-family-$i'),
                    initialValue:
                        _productFamilies.any((f) => f.id == r.familyId)
                        ? r.familyId
                        : null,
                    isExpanded: true,
                    decoration: InputDecoration(labelText: l.zmFamily),
                    items: [
                      for (final f in _productFamilies)
                        DropdownMenuItem(
                          value: f.id,
                          child: Text('${f.code}  ${f.name}'),
                        ),
                    ],
                    onChanged: _busy
                        ? null
                        : (v) => setState(() => r.familyId = v),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  flex: 3,
                  child: DropdownButtonFormField<String?>(
                    key: ValueKey('zm-family-supplier-$i'),
                    initialValue: _suppliers.any((s) => s.id == r.supplierId)
                        ? r.supplierId
                        : null,
                    isExpanded: true,
                    decoration: InputDecoration(labelText: l.purchSupplier),
                    items: [
                      DropdownMenuItem(
                        value: null,
                        child: Text(l.zmEverySupplier),
                      ),
                      for (final s in _suppliers)
                        DropdownMenuItem(value: s.id, child: Text(s.name)),
                    ],
                    onChanged: _busy
                        ? null
                        : (v) => setState(() => r.supplierId = v),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  flex: 2,
                  child: TextField(
                    key: ValueKey('zm-family-percent-$i'),
                    controller: r.percent,
                    enabled: !_busy,
                    keyboardType: const TextInputType.numberWithOptions(
                      decimal: true,
                      signed: true,
                    ),
                    decoration: InputDecoration(labelText: l.zmMarkup),
                  ),
                ),
                IconButton(
                  key: ValueKey('zm-family-remove-$i'),
                  tooltip: l.remove,
                  icon: const Icon(AppIcons.delete),
                  onPressed: _busy
                      ? null
                      : () => setState(() {
                          _families.removeAt(i).percent.dispose();
                        }),
                ),
              ],
            ),
          ),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            OutlinedButton.icon(
              key: const ValueKey('zm-add'),
              onPressed: _busy ? null : () => setState(() => rows.add(_Row())),
              icon: const Icon(Icons.add),
              label: Text(l.zmAddSupplier),
            ),
            OutlinedButton.icon(
              key: const ValueKey('zm-add-family'),
              onPressed: _busy
                  ? null
                  : () => setState(() => _families.add(_Row())),
              icon: const Icon(Icons.add),
              label: Text(l.zmAddFamily),
            ),
            FilledButton(
              key: const ValueKey('zm-save'),
              onPressed: _busy ? null : _save,
              child: Text(l.zmSave),
            ),
          ],
        ),
        const Divider(height: 32),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            OutlinedButton.icon(
              key: const ValueKey('zm-from'),
              onPressed: _busy ? null : _pickDate,
              icon: const Icon(AppIcons.editCalendar),
              label: Text(
                '${l.purchPricesStartOn}: ${date(_from ?? businessToday())}',
              ),
            ),
            FilledButton.tonal(
              key: const ValueKey('zm-propose'),
              onPressed: _busy ? null : _propose,
              child: Text(l.zmShowProposal),
            ),
          ],
        ),
      ],
    );
  }

  Widget _proposalView(AppLocalizations l, ZonePriceProposal p) {
    final writable = p.lines
        .where((x) => proposalWrites(x, includeIndicative: _includeIndicative))
        .length;
    return Column(
      key: const ValueKey('zm-proposal'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const SizedBox(height: 16),
        Text(
          l.zmProposalHeader(date(p.validFrom), number(p.rounding)),
          style: Theme.of(context).textTheme.titleSmall,
        ),
        if (p.lines.isEmpty)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 8),
            child: Text(l.zmNoLines),
          )
        else
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: DataTable(
              columnSpacing: 20,
              columns: [
                DataColumn(label: Text(l.product)),
                DataColumn(label: Text(l.purchSupplier)),
                DataColumn(label: Text(l.zmNetPrice), numeric: true),
                DataColumn(label: Text(l.zmMarkup), numeric: true),
                DataColumn(label: Text(l.zmCurrent), numeric: true),
                DataColumn(label: Text(l.zmProposed), numeric: true),
                DataColumn(label: Text(l.status)),
              ],
              rows: [
                for (final x in p.lines)
                  DataRow(
                    key: ValueKey('zm-line-${x.productCode}'),
                    cells: [
                      DataCell(Text('${x.productCode}  ${x.productName}')),
                      DataCell(Text(x.supplierName)),
                      DataCell(
                        Text(
                          x.priceIsIndicative && x.netPrice != null
                              ? '${_money(x.netPrice)} (${l.zmIndicative})'
                              : _money(x.netPrice),
                        ),
                      ),
                      DataCell(Text('${number(x.markupPercent)} %')),
                      DataCell(Text(_money(x.currentPrice))),
                      DataCell(Text(_money(x.proposedPrice))),
                      DataCell(Text(_status(l, x.status))),
                    ],
                  ),
              ],
            ),
          ),
        CheckboxListTile(
          key: const ValueKey('zm-indicative'),
          contentPadding: EdgeInsets.zero,
          controlAffinity: ListTileControlAffinity.leading,
          title: Text(l.zmIncludeIndicative),
          value: _includeIndicative,
          onChanged: _busy
              ? null
              : (v) => setState(() => _includeIndicative = v ?? false),
        ),
        FilledButton(
          key: const ValueKey('zm-apply'),
          onPressed: _busy || writable == 0 ? null : _apply,
          child: Text(l.zmStore(writable)),
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final proposal = _proposal;
    return AlertDialog(
      title: Text(l.zmTitle(widget.zone.code)),
      content: SizedBox(
        width: 860,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(l.zmHelp, style: theme.textTheme.bodySmall),
              const SizedBox(height: 12),
              if (_busy) const LinearProgressIndicator(),
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 8),
                  child: Text(
                    _error!,
                    key: const ValueKey('zm-error'),
                    style: TextStyle(color: theme.colorScheme.error),
                  ),
                ),
              if (_message != null)
                Padding(
                  padding: const EdgeInsets.symmetric(vertical: 8),
                  child: Text(_message!, key: const ValueKey('zm-message')),
                ),
              if (_rows != null) _form(l),
              if (_rows == null && !_busy)
                TextButton(
                  key: const ValueKey('zm-retry'),
                  onPressed: _load,
                  child: Text(l.retry),
                ),
              if (proposal != null) _proposalView(l, proposal),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          key: const ValueKey('zm-close'),
          onPressed: () => Navigator.pop(context),
          child: Text(l.close),
        ),
      ],
    );
  }
}
