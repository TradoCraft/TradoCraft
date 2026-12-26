import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../framework/search/filter_model.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/analytic_fields.dart';
import '../../shared/entity_list.dart';
import '../tutorial/targets.dart';
import 'accounting_repository.dart';

/// The cost centres, projects and values of the other dimensions (ADR 0127). One is switched off
/// rather than deleted, so that what was booked on it stays.
class AnalyticAccountsPage extends ConsumerStatefulWidget {
  const AnalyticAccountsPage({super.key});

  @override
  ConsumerState<AnalyticAccountsPage> createState() =>
      _AnalyticAccountsPageState();
}

class _AnalyticAccountsPageState extends ConsumerState<AnalyticAccountsPage> {
  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final repo = ref.watch(analyticAccountRepositoryProvider);
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canAdmin = permissions.contains('accounting.admin');
    final choices = ref.watch(analyticChoicesProvider);
    if (choices.hasError && !choices.hasValue) {
      return Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(errorMessage(choices.error!)),
            TextButton(
              onPressed: () => ref.invalidate(analyticChoicesProvider),
              child: Text(l.retry),
            ),
          ],
        ),
      );
    }
    final dimensions = choices.value?.dimensions;
    if (dimensions == null) {
      return const Center(child: CircularProgressIndicator());
    }
    final names = {for (final d in dimensions) d.id: d.name};
    Future<bool?> open(AnalyticAccount? account) async {
      final saved = await showDialog<bool>(
        context: context,
        builder: (_) => _AnalyticAccountForm(
          account: account,
          dimensions: dimensions,
          readOnly: !canAdmin,
        ),
      );
      // The fields of an order or invoice that is open show it too.
      if (saved == true && mounted) ref.invalidate(analyticChoicesProvider);
      return saved;
    }

    return EntityList<AnalyticAccount>(
      title: l.accAnalyticAccounts,
      loadQuery: (query) async => (await repo.list(query)).asLoaderResult,
      prefsKey: 'accounting-analytic-accounts',
      filterDefs: [
        FilterDef(
          key: 'dimension_id',
          label: l.accAnalyticDimension,
          options: [for (final d in dimensions) (d.id, d.name)],
        ),
        FilterDef(
          key: 'active',
          label: l.status,
          options: [('true', l.active), ('false', l.inactive)],
        ),
      ],
      columns: [
        EntityColumn(
          l.accAnalyticDimension,
          (a) => names[a.dimensionId] ?? a.dimensionCode,
          flex: 2,
        ),
        EntityColumn(l.code, (a) => a.code),
        EntityColumn(l.name, (a) => a.name, flex: 3),
        EntityColumn(l.status, (a) => a.active ? '' : l.inactive),
      ],
      createTargetId: 'acc-analytic-create',
      createLabel: l.accNewAnalyticAccount,
      // Without a dimension, before accounting is set up, there is nothing to add one to.
      onCreate: canAdmin && dimensions.any((d) => d.active)
          ? () => open(null)
          : null,
      onOpen: open,
    );
  }
}

class _AnalyticAccountForm extends ConsumerStatefulWidget {
  const _AnalyticAccountForm({
    this.account,
    required this.dimensions,
    required this.readOnly,
  });
  final AnalyticAccount? account;
  final List<AnalyticDimension> dimensions;
  final bool readOnly;

  @override
  ConsumerState<_AnalyticAccountForm> createState() =>
      _AnalyticAccountFormState();
}

class _AnalyticAccountFormState extends ConsumerState<_AnalyticAccountForm> {
  late final AnalyticAccount? _old = widget.account;
  late final _code = TextEditingController(text: _old?.code ?? '');
  late final _name = TextEditingController(text: _old?.name ?? '');
  late String? _dimension = _old?.dimensionId;
  late bool _active = _old?.active ?? true;
  bool _saving = false;

  @override
  void dispose() {
    _code.dispose();
    _name.dispose();
    super.dispose();
  }

  bool get _complete =>
      _dimension != null &&
      _code.text.trim().isNotEmpty &&
      _name.text.trim().isNotEmpty;

  Future<void> _save() async {
    setState(() => _saving = true);
    final repo = ref.read(analyticAccountRepositoryProvider);
    final input = AnalyticAccountInput(
      dimensionId: _dimension!,
      code: _code.text.trim(),
      name: _name.text.trim(),
      active: _active,
    );
    final ok = await runAction(
      context,
      () => _old == null ? repo.create(input) : repo.update(_old.id, input),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final editable = !widget.readOnly;
    // While it is saved it stays, so that the list hears of it.
    return PopScope(
      canPop: !_saving,
      child: AlertDialog(
        scrollable: true,
        title: Text(_old?.name ?? l.accNewAnalyticAccount),
        content: SizedBox(
          width: 420,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            spacing: 12,
            children: [
              DropdownButtonFormField<String>(
                key: const ValueKey('acc-analytic-dimension'),
                initialValue: _dimension,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.accAnalyticDimension),
                items: [
                  for (final d in widget.dimensions)
                    if (d.active || d.id == _dimension)
                      DropdownMenuItem(value: d.id, child: Text(d.name)),
                ],
                // It stays what it is once it exists.
                onChanged: editable && _old == null
                    ? (v) => setState(() => _dimension = v)
                    : null,
              ),
              TextField(
                key: const ValueKey('acc-analytic-code'),
                controller: _code,
                enabled: editable,
                decoration: InputDecoration(labelText: l.code),
                onChanged: (_) => setState(() {}),
              ),
              TextField(
                key: const ValueKey('acc-analytic-name'),
                controller: _name,
                enabled: editable,
                decoration: InputDecoration(labelText: l.name),
                onChanged: (_) => setState(() {}),
              ),
              SwitchListTile(
                key: const ValueKey('acc-analytic-active'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.active),
                subtitle: Text(l.accAnalyticActiveHint),
                value: _active,
                onChanged: editable ? (v) => setState(() => _active = v) : null,
              ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: _saving ? null : () => Navigator.of(context).pop(false),
            child: Text(editable ? l.cancel : l.close),
          ),
          if (editable)
            TutorialTarget(
              id: 'acc-analytic-save',
              child: FilledButton(
                key: const ValueKey('acc-analytic-save'),
                onPressed: _saving || !_complete ? null : _save,
                child: Text(l.save),
              ),
            ),
        ],
      ),
    );
  }
}
