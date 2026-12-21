import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../framework/search/filter_model.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/entity_list.dart';
import 'accounting_repository.dart';

/// The kinds of journal.
const journalKinds = [
  'general',
  'sales',
  'purchase',
  'bank',
  'cash',
  'stock',
  'opening',
  'closing',
];

/// The localized name of a journal kind.
String journalKindLabel(AppLocalizations l, String kind) => switch (kind) {
  'general' => l.accJournalGeneral,
  'sales' => l.accJournalSales,
  'purchase' => l.accJournalPurchase,
  'bank' => l.accJournalBank,
  'cash' => l.accJournalCash,
  'stock' => l.accJournalStock,
  'opening' => l.accJournalOpening,
  'closing' => l.accJournalClosing,
  _ => kind,
};

/// The journals: search, a status filter and the journal form.
class JournalsList extends ConsumerStatefulWidget {
  const JournalsList({super.key});

  @override
  ConsumerState<JournalsList> createState() => _JournalsListState();
}

class _JournalsListState extends ConsumerState<JournalsList> {
  final _list = GlobalKey<EntityListState<Journal>>();

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final repo = ref.watch(journalRepositoryProvider);
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canAdmin = permissions.contains('accounting.admin');
    Future<bool?> open(Journal? journal) => showDialog<bool>(
      context: context,
      builder: (_) => _JournalForm(journal: journal, readOnly: !canAdmin),
    );

    return EntityList<Journal>(
      key: _list,
      title: l.accJournals,
      loadQuery: (query) async => (await repo.list(query)).asLoaderResult,
      prefsKey: 'accounting-journals',
      filterDefs: [
        FilterDef(
          key: 'active',
          label: l.status,
          options: [('true', l.active), ('false', l.inactive)],
        ),
      ],
      columns: [
        EntityColumn(l.code, (j) => j.code),
        EntityColumn(l.name, (j) => j.name, flex: 3),
        EntityColumn(l.accKind, (j) => journalKindLabel(l, j.kind), flex: 2),
        EntityColumn(l.status, (j) => j.active ? '' : l.inactive),
      ],
      createTargetId: 'acc-journal-create',
      createLabel: l.accNewJournal,
      onCreate: canAdmin ? () => open(null) : null,
      onOpen: open,
    );
  }
}

class _JournalForm extends ConsumerStatefulWidget {
  const _JournalForm({this.journal, this.readOnly = false});
  final Journal? journal;
  final bool readOnly;

  @override
  ConsumerState<_JournalForm> createState() => _JournalFormState();
}

class _JournalFormState extends ConsumerState<_JournalForm> {
  late final _code = TextEditingController(text: widget.journal?.code ?? '');
  late final _name = TextEditingController(text: widget.journal?.name ?? '');
  late String _kind = widget.journal?.kind ?? 'general';
  late bool _active = widget.journal?.active ?? true;
  bool _saving = false;

  @override
  void dispose() {
    _code.dispose();
    _name.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_code.text.trim().isEmpty || _name.text.trim().isEmpty) return;
    setState(() => _saving = true);
    final repo = ref.read(journalRepositoryProvider);
    final j = widget.journal;
    final input = JournalInput(
      code: _code.text.trim(),
      name: _name.text.trim(),
      kind: _kind,
      active: _active,
      defaultAccountId: j?.defaultAccountId,
      version: j?.version,
    );
    final ok = await runAction(
      context,
      () => j == null ? repo.create(input) : repo.update(j.id, input),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final editable = !widget.readOnly;
    return AlertDialog(
      title: Text(
        widget.journal == null ? l.accNewJournal : widget.journal!.name,
      ),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              key: const ValueKey('acc-journal-code'),
              controller: _code,
              // The code of a journal is kept once it exists.
              enabled: editable && widget.journal == null,
              autofocus: editable,
              decoration: InputDecoration(labelText: l.code),
            ),
            TextField(
              key: const ValueKey('acc-journal-name'),
              controller: _name,
              enabled: editable,
              decoration: InputDecoration(labelText: l.name),
            ),
            DropdownButtonFormField<String>(
              key: const ValueKey('acc-journal-kind'),
              initialValue: _kind,
              decoration: InputDecoration(labelText: l.accKind),
              items: [
                for (final k in journalKinds)
                  DropdownMenuItem(
                    value: k,
                    child: Text(journalKindLabel(l, k)),
                  ),
              ],
              onChanged: editable ? (v) => setState(() => _kind = v!) : null,
            ),
            SwitchListTile(
              key: const ValueKey('acc-journal-active'),
              contentPadding: EdgeInsets.zero,
              title: Text(l.active),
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
          FilledButton(
            key: const ValueKey('acc-journal-save'),
            onPressed: _saving ? null : _save,
            child: Text(l.save),
          ),
      ],
    );
  }
}
