import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';

/// Where an electronic invoice stands, in words. A status this app does not know stays as it is.
String einvoiceStatusText(AppLocalizations l, String status) =>
    switch (status) {
      'not_sent' => l.eiStatusNotSent,
      'queued' => l.eiStatusQueued,
      'sending' => l.eiStatusSending,
      'accepted' => l.eiStatusAccepted,
      'delivered' => l.eiStatusDelivered,
      'rejected' => l.eiStatusRejected,
      'failed' => l.eiStatusFailed,
      'unknown' => l.eiStatusUnknown,
      'other_delivery' => l.eiStatusOther,
      _ => status,
    };

String _methodText(AppLocalizations l, String method) => switch (method) {
  'email' => l.eiMethodEmail,
  'post' => l.eiMethodPost,
  'portal' => l.eiMethodPortal,
  _ => l.eiMethodOther,
};

String _when(BuildContext context, DateTime at) {
  final m = MaterialLocalizations.of(context);
  final local = at.toLocal();
  return '${m.formatCompactDate(local)} '
      '${m.formatTimeOfDay(TimeOfDay.fromDateTime(local), alwaysUse24HourFormat: true)}';
}

/// Sending a posted document: how far it is, what happened, and what a person can do.
class EinvoiceSendingSection extends ConsumerWidget {
  const EinvoiceSendingSection({
    super.key,
    required this.state,
    required this.documentId,
    required this.busy,
    required this.onAct,
  });

  final EinvoiceState state;
  final String documentId;
  final bool busy;
  final void Function(Future<EinvoiceState> Function()) onAct;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final client = ref.read(apiProvider).einvoicing;
    final sent = state.transmission;
    final other = state.otherDelivery;
    final status = sent?.status;
    final over = sent == null || status == 'failed' || status == 'rejected';
    final trouble =
        other == null && (status == 'unknown' || sent != null && over);
    final noRoute = const {
      'recipient_not_found',
      'document_not_supported',
    }.contains(sent?.errorCode);

    Widget button(
      String key,
      String label,
      Future<EinvoiceState> Function() action, {
      bool main = false,
    }) {
      final onPressed = busy ? null : () => onAct(action);
      return main
          ? FilledButton(
              key: ValueKey('einvoice-$key'),
              onPressed: onPressed,
              child: Text(label),
            )
          : OutlinedButton(
              key: ValueKey('einvoice-$key'),
              onPressed: onPressed,
              child: Text(label),
            );
    }

    Future<EinvoiceState> resolve(EinvoiceOutcome outcome) =>
        client.resolveEinvoice(
          id: documentId,
          body: EinvoiceResolveInput(
            outcome: outcome,
            transmissionId: sent!.id,
          ),
        );

    final actions = [
      if (state.canSend)
        button(
          'send',
          sent == null ? l.eiSend : l.eiSendAgain,
          () => client.sendEinvoice(
            id: documentId,
            body: EinvoiceSendInput(recipientId: state.recipientId ?? ''),
          ),
          main: true,
        ),
      if (status == 'queued' || status == 'accepted' || status == 'unknown')
        button('retry', l.eiRetry, () => client.retryEinvoice(id: documentId)),
      if (status == 'queued')
        button(
          'withdraw',
          l.eiWithdraw,
          () => resolve(EinvoiceOutcome.notSent),
        ),
      if (status == 'unknown') ...[
        button(
          'arrived',
          l.eiArrived,
          () => resolve(EinvoiceOutcome.delivered),
        ),
        button(
          'not-arrived',
          l.eiNotArrived,
          () => resolve(EinvoiceOutcome.notSent),
        ),
      ],
      if (over)
        OutlinedButton(
          key: const ValueKey('einvoice-record-other'),
          onPressed: busy
              ? null
              : () async {
                  final input = await showDialog<EinvoiceOtherDeliveryInput>(
                    context: context,
                    builder: (_) => const _OtherDeliveryDialog(),
                  );
                  if (input == null) return;
                  onAct(
                    () => client.recordEinvoiceDelivery(
                      id: documentId,
                      body: input,
                    ),
                  );
                },
          child: Text(l.eiRecordOther),
        ),
    ];

    return Column(
      key: const ValueKey('einvoice-sending'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const SizedBox(height: 8),
        if (sent != null)
          Text(
            sent.errorCode == 'withdrawn'
                ? l.eiStatusWithdrawn
                : einvoiceStatusText(l, sent.status),
            style: theme.textTheme.titleSmall?.copyWith(
              color: trouble ? theme.colorScheme.error : null,
            ),
          )
        else if (other == null)
          Text(state.connected ? l.eiStatusNotSent : l.eiNotConnected),
        if (other != null)
          Text(
            [
              '${l.eiStatusOther}: ${_methodText(l, other.method)}',
              MaterialLocalizations.of(context)
                  .formatCompactDate(other.deliveredOn),
              if (other.note.isNotEmpty) other.note,
            ].join(' · '),
          ),
        if (sent?.lastError case final error?)
          Text(error, key: const ValueKey('einvoice-error')),
        if (status == 'unknown')
          Text(l.eiUnknownHelp)
        else if (noRoute && over && other == null)
          Text(l.eiNotOnPeppol),
        if (sent?.nextTryAt case final next? when status != 'accepted')
          Text(
            l.eiNextTry(_when(context, next)),
            style: theme.textTheme.bodySmall,
          ),
        if (can(ref, 'billing.post') && actions.isNotEmpty)
          Padding(
            padding: const EdgeInsets.only(top: 8),
            child: Wrap(spacing: 8, runSpacing: 8, children: actions),
          ),
        if (state.history.isNotEmpty)
          ExpansionTile(
            key: const ValueKey('einvoice-history'),
            tilePadding: EdgeInsets.zero,
            title: Text(l.eiHistory, style: theme.textTheme.bodyMedium),
            children: [
              for (final e in state.history)
                ListTile(
                  dense: true,
                  contentPadding: EdgeInsets.zero,
                  title: Text(einvoiceStatusText(l, e.status)),
                  subtitle: Text(
                    [
                      _when(context, e.createdAt),
                      ?e.userName,
                      if (e.message.isNotEmpty) e.message,
                    ].join(' · '),
                  ),
                ),
            ],
          ),
      ],
    );
  }
}

class _OtherDeliveryDialog extends StatefulWidget {
  const _OtherDeliveryDialog();

  @override
  State<_OtherDeliveryDialog> createState() => _OtherDeliveryDialogState();
}

class _OtherDeliveryDialogState extends State<_OtherDeliveryDialog> {
  final _note = TextEditingController();
  String _method = 'email';
  DateTime _day = DateUtils.dateOnly(DateTime.now());

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.eiRecordOther),
      content: SizedBox(
        width: 400,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              DropdownButtonFormField<String>(
                key: const ValueKey('einvoice-method'),
                isExpanded: true,
                initialValue: _method,
                decoration: InputDecoration(labelText: l.eiMethod),
                items: [
                  for (final m in const ['email', 'post', 'portal', 'other'])
                    DropdownMenuItem(value: m, child: Text(_methodText(l, m))),
                ],
                onChanged: (v) => setState(() => _method = v ?? _method),
              ),
              const SizedBox(height: 12),
              OutlinedButton.icon(
                key: const ValueKey('einvoice-day'),
                icon: const Icon(Icons.calendar_today),
                label: Text(
                  '${l.eiDeliveredOn}: '
                  '${MaterialLocalizations.of(context).formatCompactDate(_day)}',
                ),
                onPressed: () async {
                  final day = await showDatePicker(
                    context: context,
                    initialDate: _day,
                    firstDate: DateTime(2020),
                    lastDate: DateTime.now(),
                  );
                  if (day != null && mounted) setState(() => _day = day);
                },
              ),
              const SizedBox(height: 12),
              TextField(
                key: const ValueKey('einvoice-note'),
                controller: _note,
                maxLength: 500,
                decoration: InputDecoration(labelText: l.eiNote),
              ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('einvoice-other-save'),
          onPressed: () => Navigator.of(context).pop(
            EinvoiceOtherDeliveryInput(
              method: _method,
              deliveredOn: _day,
              note: _note.text.trim(),
            ),
          ),
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// The company's account at the access point, with what the worker says about it.
class EinvoiceConnectionForm extends ConsumerStatefulWidget {
  const EinvoiceConnectionForm({super.key});

  @override
  ConsumerState<EinvoiceConnectionForm> createState() =>
      _EinvoiceConnectionFormState();
}

class _EinvoiceConnectionFormState
    extends ConsumerState<EinvoiceConnectionForm> {
  final _company = TextEditingController();
  final _secret = TextEditingController();
  EinvoiceConnection? _saved;
  bool _active = false;
  bool _auto = false;
  bool _test = false;
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _run(() => ref.read(apiProvider).einvoicing.getEinvoiceConnection());
  }

  @override
  void dispose() {
    _company.dispose();
    _secret.dispose();
    super.dispose();
  }

  Future<void> _run(Future<EinvoiceConnection> Function() action) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final c = await action();
      if (!mounted) return;
      final first = c.providerCompanyId.isEmpty;
      _saved = c;
      _company.text = c.providerCompanyId;
      _secret.text = c.secretRef;
      _active = c.active;
      _auto = c.autoSend;
      _test = first ? c.needsTestAccount : c.testAccount;
    } catch (error) {
      _error = errorMessage(error);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _save() => _run(
    () => ref
        .read(apiProvider)
        .einvoicing
        .updateEinvoiceConnection(
          body: EinvoiceConnectionInput(
            providerCompanyId: _company.text.trim(),
            secretRef: _secret.text.trim(),
            active: _active,
            autoSend: _auto,
            testAccount: _test,
          ),
        ),
  );

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final saved = _saved;
    const gap = SizedBox(height: 12);
    final reference = _secret.text.trim().isEmpty
        ? 'PEPPOL'
        : _secret.text.trim();
    return Column(
      key: const ValueKey('einvoice-connection'),
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.eiConnection, style: theme.textTheme.titleMedium),
        const SizedBox(height: 4),
        Text(l.eiConnectionHelp),
        if (saved?.needsTestAccount ?? false) Text(l.eiTestOnly),
        if (_error != null)
          Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
        if (saved != null) ...[
          if (saved.active)
            Padding(
              key: const ValueKey('einvoice-connection-state'),
              padding: const EdgeInsets.only(top: 8),
              child: switch ((saved.lastError, saved.checkedAt)) {
                (final String error, _) => Text(
                  error,
                  style: TextStyle(color: theme.colorScheme.error),
                ),
                (_, final DateTime at) => Text(l.eiWorks(_when(context, at))),
                _ => Text(l.eiChecking),
              },
            ),
          gap,
          TextField(
            key: const ValueKey('einvoice-provider-company'),
            controller: _company,
            enabled: !_busy,
            decoration: InputDecoration(labelText: l.eiProviderCompany),
          ),
          gap,
          TextField(
            key: const ValueKey('einvoice-secret-ref'),
            controller: _secret,
            enabled: !_busy,
            textCapitalization: TextCapitalization.characters,
            decoration: InputDecoration(
              labelText: l.eiSecretRef,
              helperText: l.eiSecretHelp(reference),
              helperMaxLines: 3,
            ),
            onChanged: (_) => setState(() {}),
          ),
          SwitchListTile(
            key: const ValueKey('einvoice-active'),
            contentPadding: EdgeInsets.zero,
            title: Text(l.eiConnectionActive),
            value: _active,
            onChanged: _busy ? null : (v) => setState(() => _active = v),
          ),
          if (saved.needsTestAccount || _test)
            SwitchListTile(
              key: const ValueKey('einvoice-test-account'),
              contentPadding: EdgeInsets.zero,
              title: Text(l.eiTestAccount),
              value: _test,
              onChanged: _busy ? null : (v) => setState(() => _test = v),
            ),
          SwitchListTile(
            key: const ValueKey('einvoice-auto-send'),
            contentPadding: EdgeInsets.zero,
            title: Text(l.eiAutoSend),
            subtitle: Text(l.eiAutoSendHelp),
            value: _auto,
            onChanged: _busy ? null : (v) => setState(() => _auto = v),
          ),
          gap,
          FilledButton(
            key: const ValueKey('einvoice-connection-save'),
            onPressed: _busy ? null : _save,
            child: Text(l.eiConnectionSave),
          ),
        ],
      ],
    );
  }
}
