import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/file_export.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';

/// The statuses of a payment run, in their order.
const paymentRunStatuses = [
  'draft',
  'approved',
  'exported',
  'executed',
  'cancelled',
];

/// The localized status of a payment run.
String paymentRunStatusLabel(AppLocalizations l, String status) =>
    switch (status) {
      'draft' => l.payStatusDraft,
      'approved' => l.payStatusApproved,
      'exported' => l.payStatusExported,
      'executed' => l.payStatusExecuted,
      'cancelled' => l.payStatusCancelled,
      _ => status,
    };

/// The payment runs, newest first, of one status or all.
final paymentRunsProvider = FutureProvider.autoDispose
    .family<List<PaymentRunSummary>, String?>(
      (ref, status) =>
          ref.watch(apiProvider).finance.listPaymentRuns(status: status),
    );

/// A payment run with its transfers.
final paymentRunProvider = FutureProvider.autoDispose
    .family<PaymentRun, String>(
      (ref, id) => ref.watch(apiProvider).finance.getPaymentRun(id: id),
    );

/// Payment runs (ADR 0135): one SEPA credit transfer file pays the approved supplier invoices
/// due by a date, less their credit notes. A second person approves the run before the file is
/// made, and the bank statement line of the batch (or a date entered by hand) executes it.
class PaymentRunsPage extends ConsumerStatefulWidget {
  const PaymentRunsPage({super.key});

  @override
  ConsumerState<PaymentRunsPage> createState() => _PaymentRunsPageState();
}

class _PaymentRunsPageState extends ConsumerState<PaymentRunsPage> {
  String? _status;
  String? _open;

  bool _can(String permission) =>
      (ref.read(meProvider).value?.permissions ?? const []).contains(
        permission,
      );

  Future<void> _create() async {
    final l = context.l10n;
    final messenger = ScaffoldMessenger.of(context);
    var accounts = const <RunBankAccount>[];
    final loaded = await runAction(context, () async {
      accounts = await ref.read(apiProvider).finance.listRunBankAccounts();
    });
    if (!loaded || !mounted) return;
    if (accounts.isEmpty) {
      messenger.showSnackBar(SnackBar(content: Text(l.payNoBankAccount)));
      return;
    }
    final created = await showDialog<PaymentRunCreated>(
      context: context,
      builder: (_) => _NewRunDialog(accounts: accounts),
    );
    if (created == null || !mounted) return;
    ref.invalidate(paymentRunsProvider);
    if (created.skipped.isNotEmpty) {
      messenger.showSnackBar(
        SnackBar(
          key: const ValueKey('pay-skipped'),
          content: Text(l.paySkipped(created.skipped.join('; '))),
          duration: const Duration(seconds: 10),
        ),
      );
    }
    setState(() => _open = created.run.id);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    // The buttons follow the permissions, which may arrive after the first frame.
    ref.watch(meProvider);
    final open = _open;
    if (open != null) {
      return PaymentRunView(
        id: open,
        onBack: () {
          ref.invalidate(paymentRunsProvider);
          setState(() => _open = null);
        },
      );
    }
    final runs = ref.watch(paymentRunsProvider(_status));
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.payHint),
        const SizedBox(height: 12),
        Align(
          alignment: AlignmentDirectional.centerStart,
          child: FilledButton.icon(
            key: const ValueKey('pay-new'),
            icon: const Icon(Icons.add),
            label: TutorialTarget(id: 'pay-new', child: Text(l.payNew)),
            onPressed: _can('payments.write') ? _create : null,
          ),
        ),
        const SizedBox(height: 12),
        Wrap(
          spacing: 6,
          runSpacing: 4,
          children: [
            for (final s in [null, ...paymentRunStatuses])
              FilterChip(
                key: ValueKey('pay-filter-${s ?? 'all'}'),
                label: Text(s == null ? l.all : paymentRunStatusLabel(l, s)),
                selected: _status == s,
                onSelected: (_) => setState(() => _status = s),
              ),
          ],
        ),
        const SizedBox(height: 8),
        runs.when(
          data: (list) => list.isEmpty
              ? Padding(
                  padding: const EdgeInsets.symmetric(vertical: 12),
                  child: Text(l.payNone),
                )
              : Column(
                  children: [
                    for (final r in list)
                      ListTile(
                        key: ValueKey('pay-run-${r.id}'),
                        contentPadding: EdgeInsets.zero,
                        title: Text(
                          '${r.number} · ${paymentRunStatusLabel(l, r.status)}',
                        ),
                        subtitle: Text(
                          [
                            r.executedAt != null
                                ? l.payExecutionOn(fmt.date(r.executedAt!))
                                : l.payPlannedOn(fmt.date(r.executionDate)),
                            l.payTransfers(r.paymentCount),
                            fmt.money(r.total, currency: 'EUR'),
                            r.bankIban,
                          ].join(' · '),
                        ),
                        onTap: () => setState(() => _open = r.id),
                      ),
                  ],
                ),
          loading: () => const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          ),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }
}

/// Picks a date with the platform picker, from [first] on.
Future<DateTime?> _pickDate(
  BuildContext context,
  DateTime initial, {
  DateTime? first,
}) => showDatePicker(
  context: context,
  initialDate: initial,
  firstDate: first ?? DateTime(2000),
  lastDate: DateTime(2100),
);

DateTime _today() {
  final now = DateTime.now();
  return DateTime(now.year, now.month, now.day);
}

/// Prepares a run: the bank account to pay from, the due date of the invoices to pay and the
/// day the bank is to pay.
class _NewRunDialog extends ConsumerStatefulWidget {
  const _NewRunDialog({required this.accounts});

  final List<RunBankAccount> accounts;

  @override
  ConsumerState<_NewRunDialog> createState() => _NewRunDialogState();
}

class _NewRunDialogState extends ConsumerState<_NewRunDialog> {
  late String _account = widget.accounts.first.id;
  DateTime _dueBy = _today().add(const Duration(days: 7));
  DateTime _execution = _today();
  bool _busy = false;

  Future<void> _save() async {
    setState(() => _busy = true);
    PaymentRunCreated? created;
    final ok = await runAction(context, () async {
      created = await ref
          .read(apiProvider)
          .finance
          .createPaymentRun(
            body: NewPaymentRun(
              bankAccountId: _account,
              dueBy: _dueBy,
              executionDate: _execution,
            ),
          );
    });
    if (!mounted) return;
    setState(() => _busy = false);
    if (ok) Navigator.of(context).pop(created);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.payNew),
      content: SizedBox(
        width: 420,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            InputDecorator(
              decoration: InputDecoration(labelText: l.payBankAccount),
              child: DropdownButtonHideUnderline(
                child: DropdownButton<String>(
                  key: const ValueKey('pay-new-account'),
                  isExpanded: true,
                  isDense: true,
                  value: _account,
                  items: [
                    for (final a in widget.accounts)
                      DropdownMenuItem(
                        value: a.id,
                        child: Text('${a.journalCode} · ${a.iban}'),
                      ),
                  ],
                  onChanged: (v) => setState(() => _account = v ?? _account),
                ),
              ),
            ),
            const SizedBox(height: 12),
            ListTile(
              key: const ValueKey('pay-new-due-by'),
              contentPadding: EdgeInsets.zero,
              title: Text(l.payDueBy),
              subtitle: Text(fmt.date(_dueBy)),
              trailing: const Icon(Icons.event),
              onTap: _busy
                  ? null
                  : () async {
                      final d = await _pickDate(context, _dueBy);
                      if (d != null && mounted) setState(() => _dueBy = d);
                    },
            ),
            ListTile(
              key: const ValueKey('pay-new-execution'),
              contentPadding: EdgeInsets.zero,
              title: Text(l.payExecutionDate),
              subtitle: Text(fmt.date(_execution)),
              trailing: const Icon(Icons.event),
              onTap: _busy
                  ? null
                  : () async {
                      final d = await _pickDate(
                        context,
                        _execution,
                        first: _today(),
                      );
                      if (d != null && mounted) setState(() => _execution = d);
                    },
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _busy ? null : () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('pay-new-save'),
          onPressed: _busy ? null : _save,
          child: TutorialTarget(id: 'pay-new-save', child: Text(l.payPrepare)),
        ),
      ],
    );
  }
}

/// One run: its transfers and the invoices they pay, with the actions its status allows.
class PaymentRunView extends ConsumerStatefulWidget {
  const PaymentRunView({super.key, required this.id, required this.onBack});

  final String id;
  final VoidCallback onBack;

  @override
  ConsumerState<PaymentRunView> createState() => _PaymentRunViewState();
}

class _PaymentRunViewState extends ConsumerState<PaymentRunView> {
  bool _can(String permission) =>
      (ref.read(meProvider).value?.permissions ?? const []).contains(
        permission,
      );

  Future<void> _act(Future<PaymentRun> Function() action) async {
    await runAction(context, () async {
      await action();
    });
    if (mounted) ref.invalidate(paymentRunProvider(widget.id));
  }

  Future<void> _download(PaymentRun run) => runAction(context, () async {
    final bytes = await downloadBytes(
      ref.read(dioProvider),
      '/api/v1/finance/payment-runs/${run.id}/file',
    );
    if (!mounted) return;
    await saveExport(
      context,
      ref,
      '${run.number}.xml',
      Uint8List.fromList(bytes),
    );
  });

  Future<void> _export(PaymentRun run) async {
    final api = ref.read(apiProvider).finance;
    final ok = await runAction(context, () async {
      await api.exportPaymentRun(id: run.id);
    });
    if (!mounted) return;
    ref.invalidate(paymentRunProvider(widget.id));
    if (ok) await _download(run);
  }

  /// Asks to confirm [action]; with a [check] the user ticks that first.
  Future<bool> _confirm({
    required String key,
    required String title,
    required String body,
    required String action,
    String? check,
    String checkKey = '',
  }) async {
    final l = context.l10n;
    var ticked = check == null;
    final sure = await showDialog<bool>(
      context: context,
      builder: (c) => StatefulBuilder(
        builder: (c, set) => AlertDialog(
          title: Text(title),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(body),
              if (check != null)
                CheckboxListTile(
                  key: ValueKey(checkKey),
                  contentPadding: EdgeInsets.zero,
                  value: ticked,
                  title: Text(check),
                  onChanged: (v) => set(() => ticked = v ?? false),
                ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.of(c).pop(false),
              child: Text(l.cancel),
            ),
            FilledButton(
              key: ValueKey(key),
              onPressed: ticked ? () => Navigator.of(c).pop(true) : null,
              child: Text(action),
            ),
          ],
        ),
      ),
    );
    return sure == true && mounted;
  }

  Future<void> _cancel(PaymentRun run) async {
    final l = context.l10n;
    final exported = run.status == 'exported';
    final sure = await _confirm(
      key: 'pay-cancel-confirm',
      title: l.payCancelTitle(run.number),
      body: l.payCancelBody,
      action: l.payCancelRun,
      check: exported ? l.payNotUploaded : null,
      checkKey: 'pay-cancel-not-uploaded',
    );
    if (!sure) return;
    await _act(
      () => ref
          .read(apiProvider)
          .finance
          .cancelPaymentRun(
            id: run.id,
            body: CancelPaymentRunInput(notUploaded: exported),
          ),
    );
  }

  /// Takes a transfer out. Once the file was made, only when the bank rejected it: otherwise the
  /// invoices would be paid by that file and by the next run.
  Future<void> _remove(PaymentRun run, RunPayment p) async {
    final l = context.l10n;
    final exported = run.status == 'exported';
    if (exported &&
        !await _confirm(
          key: 'pay-reject-confirm',
          title: l.payRejectTitle(p.supplierName),
          body: l.payRejectBody,
          action: l.payRemove,
          check: l.payBankRejected,
          checkKey: 'pay-bank-rejected',
        )) {
      return;
    }
    await _act(
      () => ref
          .read(apiProvider)
          .finance
          .removeRunPayment(
            id: run.id,
            paymentId: p.id,
            body: RemoveRunPaymentInput(bankRejected: exported),
          ),
    );
  }

  Future<void> _undo(PaymentRun run) async {
    final l = context.l10n;
    final sure = await _confirm(
      key: 'pay-undo-confirm',
      title: l.payUndoTitle(run.number),
      body: l.payUndoBody,
      action: l.payUndo,
    );
    if (!sure) return;
    await _act(
      () => ref.read(apiProvider).finance.undoPaymentRunExecution(id: run.id),
    );
  }

  Future<void> _execute(PaymentRun run) async {
    final date = await _pickDate(context, _today());
    if (date == null || !mounted) return;
    await _act(
      () => ref
          .read(apiProvider)
          .finance
          .executePaymentRun(
            id: run.id,
            body: ExecutePaymentRunInput(date: date),
          ),
    );
  }

  List<Widget> _actions(AppLocalizations l, PaymentRun run) {
    final write = _can('payments.write');
    final approve = _can('payments.approve');
    final api = ref.read(apiProvider).finance;
    return [
      if (run.status == 'draft')
        FilledButton.icon(
          key: const ValueKey('pay-approve'),
          icon: const Icon(Icons.verified_outlined),
          label: TutorialTarget(id: 'pay-approve', child: Text(l.payApprove)),
          onPressed: approve
              ? () => _act(() => api.approvePaymentRun(id: run.id))
              : null,
        ),
      if (run.status == 'approved')
        FilledButton.icon(
          key: const ValueKey('pay-export'),
          icon: const Icon(Icons.file_download_outlined),
          label: Text(l.payExport),
          onPressed: write ? () => _export(run) : null,
        ),
      if (run.status == 'exported') ...[
        // The file still holds a transfer that was taken out of it.
        if (!run.payments.any((p) => p.rejected))
          OutlinedButton.icon(
            key: const ValueKey('pay-download'),
            icon: const Icon(Icons.download),
            label: Text(l.payDownload),
            onPressed: write ? () => _download(run) : null,
          ),
        FilledButton.icon(
          key: const ValueKey('pay-execute'),
          icon: const Icon(Icons.done_all),
          label: Text(l.payExecute),
          onPressed: write ? () => _execute(run) : null,
        ),
      ],
      if (run.status == 'executed')
        TextButton.icon(
          key: const ValueKey('pay-undo'),
          icon: const Icon(Icons.undo),
          label: Text(l.payUndo),
          onPressed: write ? () => _undo(run) : null,
        ),
      if (const ['draft', 'approved', 'exported'].contains(run.status))
        TextButton.icon(
          key: const ValueKey('pay-cancel'),
          icon: const Icon(Icons.cancel_outlined),
          label: Text(l.payCancelRun),
          onPressed: write ? () => _cancel(run) : null,
        ),
    ];
  }

  Widget _payment(AppLocalizations l, PaymentRun run, RunPayment p) {
    final removable =
        !p.removed &&
        const ['draft', 'exported'].contains(run.status) &&
        _can('payments.write');
    final strike = p.removed
        ? const TextStyle(decoration: TextDecoration.lineThrough)
        : null;
    return ExpansionTile(
      key: ValueKey('pay-payment-${p.seq}'),
      tilePadding: EdgeInsets.zero,
      title: Text(
        '${p.seq}. ${p.supplierName} · ${fmt.money(p.amount, currency: 'EUR')}',
        style: strike,
      ),
      subtitle: Text(
        [
          p.iban,
          if (p.bic.isNotEmpty) p.bic,
          p.remittance,
          if (p.removed) l.payRemoved,
        ].join(' · '),
      ),
      trailing: removable
          ? IconButton(
              key: ValueKey('pay-remove-${p.seq}'),
              icon: const Icon(Icons.remove_circle_outline),
              tooltip: l.payRemove,
              onPressed: () => _remove(run, p),
            )
          : null,
      children: [
        for (final i in p.items)
          ListTile(
            dense: true,
            title: Text(
              '${i.invoiceNumber} · ${i.supplierInvoiceNumber}'
              '${i.kind == 'credit_note' ? ' · ${l.payCreditNote}' : ''}',
            ),
            subtitle: Text(l.payDue(fmt.date(i.dueDate))),
            trailing: Text(fmt.money(i.amount, currency: 'EUR')),
          ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    // The buttons follow the permissions, which may arrive after the first frame.
    ref.watch(meProvider);
    final run = ref.watch(paymentRunProvider(widget.id));
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Align(
          alignment: AlignmentDirectional.centerStart,
          child: TextButton.icon(
            key: const ValueKey('pay-back'),
            icon: const Icon(Icons.arrow_back),
            label: Text(l.payRuns),
            onPressed: widget.onBack,
          ),
        ),
        run.when(
          data: (r) => Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                '${r.number} · ${paymentRunStatusLabel(l, r.status)}',
                key: const ValueKey('pay-run-title'),
                style: Theme.of(context).textTheme.titleLarge,
              ),
              const SizedBox(height: 4),
              Text(
                [
                  '${r.journalCode} · ${r.bankIban}',
                  l.payDueByOn(fmt.date(r.dueBy)),
                  r.executedAt != null
                      ? l.payExecutionOn(fmt.date(r.executedAt!))
                      : l.payPlannedOn(fmt.date(r.executionDate)),
                  fmt.money(r.total, currency: 'EUR'),
                  if (r.entryNumber != null) l.payEntry(r.entryNumber!),
                ].join(' · '),
              ),
              const SizedBox(height: 12),
              Wrap(spacing: 8, runSpacing: 8, children: _actions(l, r)),
              const SizedBox(height: 12),
              for (final p in r.payments) _payment(l, r, p),
            ],
          ),
          loading: () => const Padding(
            padding: EdgeInsets.all(16),
            child: Center(child: CircularProgressIndicator()),
          ),
          error: (e, _) => Text(errorMessage(e)),
        ),
      ],
    );
  }
}
