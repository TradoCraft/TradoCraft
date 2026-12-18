import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../app/api.dart';
import '../../../l10n/l10n.dart';
import '../../../shared/actions.dart';
import '../../../shared/app_icons.dart';
import 'import_wizard.dart';

/// The entity whose rows refer to price zones, and the field that holds the zone code.
const zonePricesEntity = 'zone_prices';
const zoneField = 'zone';

/// Which column of which file to read: the file, the sheet and the column.
typedef ColumnRef = ({
  String fileId,
  String? sheet,
  String column,
  String? label,
});

/// The distinct values of a file column, each with a label from another column.
final importColumnValuesProvider = FutureProvider.autoDispose
    .family<ColumnValues, ColumnRef>(
      (ref, c) => ref
          .watch(apiProvider)
          .imports
          .importFileColumnValues(
            id: c.fileId,
            sheet: c.sheet,
            column: c.column,
            label: c.label,
          ),
    );

/// The zone codes a mapping refers to that are not price zones yet, or null while unknown.
/// [values] are the distinct values of the file column, or the one fixed value.
List<String>? missingZoneCodes(
  Iterable<String> values,
  List<PriceZone>? zones,
) {
  if (zones == null) return null;
  final known = {for (final z in zones) z.code};
  return [
    for (final v in values)
      if (!known.contains(v)) v,
  ];
}

/// The first other file column whose name says it holds a name: proposed as the column the new
/// zones take their names from. Null when there is none.
String? guessNameColumn(List<String> header, String codeColumn) {
  for (final h in header) {
    if (h != codeColumn && h.toLowerCase().contains('name')) return h;
  }
  return null;
}

/// Above the check of zone prices: the price zones the file refers to that do not exist yet, with
/// a way to create them (named from a column of the file) without leaving the import.
class MissingZonesPanel extends ConsumerWidget {
  const MissingZonesPanel({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final s = ref.watch(importWizardProvider);
    final file = s.file;
    if (s.entity?.key != zonePricesEntity || file == null || !s.mappable) {
      return const SizedBox.shrink();
    }
    final i = s.fields.indexOf(zoneField);
    final fixed = s.fixed[zoneField]?.trim();
    // A column whose values are changed (ADR 0119) no longer holds the codes the file has.
    if (i >= 0 && s.changeAt(i) != null) return const SizedBox.shrink();
    final String? column = i < 0 ? null : s.header[i];
    final List<String>? values;
    // The server lists at most 500 distinct codes; with more, codes after those are unknown here.
    var truncated = false;
    if (column != null) {
      final answer = ref
          .watch(
            importColumnValuesProvider((
              fileId: file.id,
              sheet: s.sheet,
              column: column,
              label: null,
            )),
          )
          .value;
      values = answer == null ? null : [for (final x in answer.values) x.value];
      truncated = answer?.truncated ?? false;
    } else if (fixed != null && fixed.isNotEmpty) {
      values = [fixed];
    } else {
      return const SizedBox.shrink();
    }
    final zones = ref.watch(priceZonesProvider).value;
    final missing = missingZoneCodes(values ?? const [], zones);
    if (values == null || missing == null || (missing.isEmpty && !truncated)) {
      return const SizedBox.shrink();
    }
    final l = context.l10n;
    final scheme = Theme.of(context).colorScheme;
    final canCreate = can(ref, 'prices.write');
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Card(
        key: const ValueKey('imp-missing-zones'),
        color: scheme.tertiaryContainer,
        child: Padding(
          padding: const EdgeInsets.all(12),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Icon(
                    AppIcons.warningAmber,
                    size: 18,
                    color: scheme.onTertiaryContainer,
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Semantics(
                      liveRegion: true,
                      child: Text(
                        [
                          if (missing.isNotEmpty)
                            l.impZonesMissing(missing.join(', ')),
                          if (truncated) l.impZonesTruncated,
                        ].join(' '),
                        style: TextStyle(color: scheme.onTertiaryContainer),
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              if (missing.isEmpty)
                const SizedBox.shrink()
              else if (canCreate)
                FilledButton.tonalIcon(
                  key: const ValueKey('imp-create-zones'),
                  onPressed: () => _create(context, ref, missing, column),
                  icon: const Icon(AppIcons.add),
                  label: Text(l.impZonesCreate),
                )
              else
                Text(
                  l.impZonesNoPermission,
                  style: TextStyle(color: scheme.onTertiaryContainer),
                ),
            ],
          ),
        ),
      ),
    );
  }

  Future<void> _create(
    BuildContext context,
    WidgetRef ref,
    List<String> missing,
    String? codeColumn,
  ) async {
    final created = await showDialog<int>(
      context: context,
      builder: (_) =>
          CreateZonesDialog(missing: missing, codeColumn: codeColumn),
    );
    if (created == null || created == 0 || !context.mounted) return;
    ref.invalidate(priceZonesProvider);
    // A check that already ran failed on these zones: run it again for the same settings.
    final s = ref.read(importWizardProvider);
    if (s.dry.job != null && !s.checkOutdated) {
      await ref.read(importWizardProvider.notifier).run(dryRun: true);
    }
  }
}

/// Lists the missing zone codes, each with a name proposed from a chosen file column, and creates
/// them. Pops with the number created.
class CreateZonesDialog extends ConsumerStatefulWidget {
  const CreateZonesDialog({
    super.key,
    required this.missing,
    required this.codeColumn,
  });
  final List<String> missing;

  /// The file column with the codes; null when the code is a fixed value.
  final String? codeColumn;

  @override
  ConsumerState<CreateZonesDialog> createState() => _CreateZonesDialogState();
}

class _CreateZonesDialogState extends ConsumerState<CreateZonesDialog> {
  // Value of the "no column" entry: a dropdown cannot select a null value.
  static const _none = '';

  late final Map<String, TextEditingController> _names = {
    for (final c in widget.missing) c: TextEditingController(),
  };

  /// Codes whose name the person typed: a new name column does not overwrite them.
  final _edited = <String>{};
  late String _labelColumn;
  String? _filledFrom;
  bool _saving = false;

  @override
  void initState() {
    super.initState();
    final header = ref.read(importWizardProvider).header;
    _labelColumn = widget.codeColumn == null
        ? _none
        : guessNameColumn(header, widget.codeColumn!) ?? _none;
  }

  @override
  void dispose() {
    for (final c in _names.values) {
      c.dispose();
    }
    super.dispose();
  }

  /// Fills the names the person did not type from [values], once per chosen column.
  void _fill(ColumnValues values) {
    if (_filledFrom == _labelColumn) return;
    _filledFrom = _labelColumn;
    final labels = {for (final v in values.values) v.value: v.label};
    for (final e in _names.entries) {
      if (!_edited.contains(e.key)) e.value.text = labels[e.key] ?? '';
    }
  }

  bool get _ok =>
      !_saving && _names.values.every((c) => c.text.trim().isNotEmpty);

  Future<void> _save() async {
    final l = context.l10n;
    setState(() => _saving = true);
    final products = ref.read(apiProvider).products;
    var created = 0;
    // The names as validated: the fields are locked while saving, and this copy is what is sent.
    final zones = [
      for (final e in _names.entries) (code: e.key, name: e.value.text.trim()),
    ];
    final ok = await runAction(context, () async {
      for (final z in zones) {
        try {
          await products.createPriceZone(
            body: PriceZoneInput(code: z.code, name: z.name),
          );
        } on DioException catch (err) {
          // 409: the code exists already, e.g. created by an earlier attempt whose answer was
          // lost. The zone is there, which is all the import needs: go on with the others.
          if (err.response?.statusCode != 409) rethrow;
        }
        created++;
      }
    }, success: l.impZonesCreated(widget.missing.length));
    if (!mounted) return;
    // Zones created before a failure exist: report them so the caller refreshes.
    if (ok || created > 0) {
      Navigator.pop(context, created);
    } else {
      setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final s = ref.watch(importWizardProvider);
    final file = s.file;
    final codeColumn = widget.codeColumn;
    if (_labelColumn != _none && file != null && codeColumn != null) {
      final values = ref.watch(
        importColumnValuesProvider((
          fileId: file.id,
          sheet: s.sheet,
          column: codeColumn,
          label: _labelColumn,
        )),
      );
      if (values.value case final v? when _filledFrom != _labelColumn) {
        WidgetsBinding.instance.addPostFrameCallback((_) {
          if (mounted) setState(() => _fill(v));
        });
      }
    }
    // No closing by the barrier or Back while saving: the zones created would not reach the
    // caller, which refreshes the zones and the check with them.
    return PopScope(
      canPop: !_saving,
      child: AlertDialog(
        title: Text(l.impZonesDialogTitle),
        content: SizedBox(
          width: 560,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (codeColumn != null)
                  DropdownButtonFormField<String>(
                    key: const ValueKey('imp-zones-name-column'),
                    isExpanded: true,
                    initialValue: _labelColumn,
                    decoration: InputDecoration(
                      labelText: l.impZonesNameColumn,
                    ),
                    items: [
                      DropdownMenuItem(
                        value: _none,
                        child: Text(l.impZonesNoNameColumn),
                      ),
                      for (final h in s.header)
                        if (h != codeColumn)
                          DropdownMenuItem(
                            value: h,
                            child: Text(h, overflow: TextOverflow.ellipsis),
                          ),
                    ],
                    onChanged: _saving
                        ? null
                        : (v) => setState(() => _labelColumn = v ?? _none),
                  ),
                const SizedBox(height: 12),
                for (final code in widget.missing)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 8),
                    child: Row(
                      children: [
                        SizedBox(
                          width: 80,
                          child: Text(
                            code,
                            style: Theme.of(context).textTheme.titleSmall,
                          ),
                        ),
                        Expanded(
                          child: TextField(
                            key: ValueKey('imp-zone-name-$code'),
                            controller: _names[code],
                            enabled: !_saving,
                            decoration: InputDecoration(
                              labelText: l.name,
                              isDense: true,
                            ),
                            onChanged: (_) => setState(() => _edited.add(code)),
                          ),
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
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('imp-zones-create'),
            onPressed: _ok ? _save : null,
            child: Text(l.create),
          ),
        ],
      ),
    );
  }
}
