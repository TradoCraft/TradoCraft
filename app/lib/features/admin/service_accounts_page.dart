import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import 'user_dialog.dart';

final serviceAccountsProvider =
    FutureProvider.autoDispose<List<ServiceAccount>>(
      (ref) => ref.watch(apiProvider).core.listServiceAccounts(),
    );

/// Whether a key still signs in.
bool keyValid(AccessKeyInfo t, DateTime now) =>
    t.revokedAt == null && t.expiresAt.isAfter(now);

/// Service accounts (ADR 0115): sign-ins for external tools, each with roles and access keys.
class ServiceAccountsPage extends ConsumerWidget {
  const ServiceAccountsPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final accounts = ref.watch(serviceAccountsProvider);
    void reload() => ref.invalidate(serviceAccountsProvider);
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.saHelp),
        const SizedBox(height: 12),
        Align(
          alignment: Alignment.centerLeft,
          child: FilledButton.icon(
            key: const ValueKey('sa-new'),
            onPressed: () async {
              if (await showServiceAccountDialog(context) == true) reload();
            },
            icon: const Icon(Icons.add),
            label: Text(l.saNew),
          ),
        ),
        const SizedBox(height: 12),
        accounts.when(
          loading: () => const LinearProgressIndicator(),
          error: (e, _) => Text(errorMessage(e)),
          data: (list) => list.isEmpty
              ? Text(l.saNone)
              : Column(
                  children: [
                    for (final a in list)
                      _AccountCard(account: a, onChanged: reload),
                  ],
                ),
        ),
      ],
    );
  }
}

class _AccountCard extends ConsumerWidget {
  const _AccountCard({required this.account, required this.onChanged});
  final ServiceAccount account;
  final VoidCallback onChanged;

  String _state(BuildContext context, AccessKeyInfo t, DateTime now) {
    final l = context.l10n;
    if (t.revokedAt != null) return l.saKeyRevoked(date(t.revokedAt));
    if (!t.expiresAt.isAfter(now)) return l.saKeyExpired(date(t.expiresAt));
    return [
      l.saKeyExpires(date(t.expiresAt)),
      t.lastUsedAt == null
          ? l.saKeyNeverUsed
          : l.saKeyLastUsed(date(t.lastUsedAt)),
    ].join(' · ');
  }

  Future<void> _revoke(
    BuildContext context,
    WidgetRef ref,
    AccessKeyInfo t,
  ) async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        content: Text(l.saRevokeConfirm),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('sa-revoke-confirm'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(l.saRevoke),
          ),
        ],
      ),
    );
    if (sure != true || !context.mounted) return;
    final ok = await runAction(
      context,
      () => ref
          .read(apiProvider)
          .core
          .revokeAccessKey(id: account.id, keyId: t.id),
    );
    if (ok) onChanged();
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final now = DateTime.now();
    final a = account;
    return Card(
      key: ValueKey('sa-${a.id}'),
      margin: const EdgeInsets.only(bottom: 12),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Wrap(
              spacing: 8,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Text(a.name, style: Theme.of(context).textTheme.titleMedium),
                Chip(
                  label: Text(a.active ? l.active : l.inactive),
                  visualDensity: VisualDensity.compact,
                ),
                Text(a.roles.map(l.roleName).join(', ')),
                TextButton.icon(
                  key: ValueKey('sa-edit-${a.id}'),
                  onPressed: () async {
                    if (await showServiceAccountDialog(context, account: a) ==
                        true) {
                      onChanged();
                    }
                  },
                  icon: const Icon(AppIcons.edit, size: 18),
                  label: Text(l.edit),
                ),
                TextButton.icon(
                  key: ValueKey('sa-key-${a.id}'),
                  onPressed: () async {
                    await showDialog<void>(
                      context: context,
                      barrierDismissible: false,
                      builder: (_) => _KeyDialog(account: a),
                    );
                    onChanged();
                  },
                  icon: const Icon(Icons.key, size: 18),
                  label: Text(l.saNewKey),
                ),
              ],
            ),
            if (a.keys.isEmpty)
              Padding(
                padding: const EdgeInsets.only(top: 4),
                child: Text(
                  l.saNoKeys,
                  style: Theme.of(context).textTheme.bodySmall,
                ),
              ),
            for (final t in a.keys)
              Opacity(
                opacity: keyValid(t, now) ? 1 : 0.5,
                child: ListTile(
                  key: ValueKey('sa-tok-${t.id}'),
                  dense: true,
                  contentPadding: EdgeInsets.zero,
                  leading: const Icon(Icons.key, size: 18),
                  title: Text(
                    [if (t.label.isNotEmpty) t.label, t.hint].join('  '),
                  ),
                  subtitle: Text(_state(context, t, now)),
                  trailing: keyValid(t, now)
                      ? TextButton(
                          key: ValueKey('sa-revoke-${t.id}'),
                          onPressed: () => _revoke(context, ref, t),
                          child: Text(l.saRevoke),
                        )
                      : null,
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// Opens the create dialog ([account] null) or the edit dialog. True when something was saved.
Future<bool?> showServiceAccountDialog(
  BuildContext context, {
  ServiceAccount? account,
}) => showDialog<bool>(
  context: context,
  builder: (_) => _AccountDialog(account: account),
);

class _AccountDialog extends ConsumerStatefulWidget {
  const _AccountDialog({this.account});
  final ServiceAccount? account;

  @override
  ConsumerState<_AccountDialog> createState() => _AccountDialogState();
}

class _AccountDialogState extends ConsumerState<_AccountDialog> {
  late final _name = TextEditingController(text: widget.account?.name);
  late final Set<String> _roles = {...?widget.account?.roles};
  late bool _active = widget.account?.active ?? true;
  bool _busy = false;

  @override
  void dispose() {
    _name.dispose();
    super.dispose();
  }

  Future<void> _save(List<RoleInfo> catalogue) async {
    setState(() => _busy = true);
    final core = ref.read(apiProvider).core;
    final body = ServiceAccountInput(
      name: _name.text.trim(),
      roles: [
        for (final r in catalogue)
          if (_roles.contains(r.role)) r.role,
      ],
      active: _active,
    );
    final a = widget.account;
    final ok = await runAction(
      context,
      () => a == null
          ? core.createServiceAccount(body: body)
          : core.updateServiceAccount(id: a.id, body: body),
      success: context.l10n.saved,
    );
    if (!mounted) return;
    if (ok) {
      Navigator.pop(context, true);
    } else {
      setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final roles = ref.watch(adminRolesProvider);
    final catalogue = roles.value;
    return AlertDialog(
      title: Text(widget.account == null ? l.saNew : l.saEdit),
      content: SizedBox(
        width: 520,
        child: roles.hasError
            ? Text(errorMessage(roles.error!))
            : catalogue == null
            ? const LinearProgressIndicator()
            : SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    TextField(
                      key: const ValueKey('sa-name'),
                      controller: _name,
                      onChanged: (_) => setState(() {}),
                      decoration: InputDecoration(labelText: l.name),
                    ),
                    const SizedBox(height: 16),
                    Text(
                      l.roles,
                      style: Theme.of(context).textTheme.titleSmall,
                    ),
                    Text(
                      l.saRolesHelp,
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                    const SizedBox(height: 4),
                    Wrap(
                      spacing: 8,
                      runSpacing: 4,
                      children: [
                        for (final r in catalogue)
                          FilterChip(
                            key: ValueKey('sa-role-${r.role}'),
                            label: Text(l.roleName(r.role)),
                            selected: _roles.contains(r.role),
                            onSelected: (on) => setState(() {
                              if (on) {
                                _roles.add(r.role);
                              } else {
                                _roles.remove(r.role);
                              }
                            }),
                          ),
                      ],
                    ),
                    if (widget.account != null)
                      SwitchListTile(
                        key: const ValueKey('sa-active'),
                        contentPadding: EdgeInsets.zero,
                        title: Text(l.active),
                        subtitle: Text(l.saActiveHelp),
                        value: _active,
                        onChanged: (v) => setState(() => _active = v),
                      ),
                  ],
                ),
              ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context, false),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('sa-save'),
          onPressed:
              _busy ||
                  catalogue == null ||
                  _name.text.trim().isEmpty ||
                  _roles.isEmpty
              ? null
              : () => _save(catalogue),
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// Asks what a key is for and how long it lives, then shows the key once.
class _KeyDialog extends ConsumerStatefulWidget {
  const _KeyDialog({required this.account});
  final ServiceAccount account;

  @override
  ConsumerState<_KeyDialog> createState() => _KeyDialogState();
}

class _KeyDialogState extends ConsumerState<_KeyDialog> {
  final _label = TextEditingController();
  final _days = TextEditingController(text: '90');
  bool _busy = false;
  bool _copied = false;
  String? _secret;

  @override
  void dispose() {
    _label.dispose();
    _days.dispose();
    super.dispose();
  }

  int? get _lifetime {
    final d = int.tryParse(_days.text.trim());
    return d != null && d >= 1 && d <= 366 ? d : null;
  }

  Future<void> _create() async {
    setState(() => _busy = true);
    AccessKeyCreated? created;
    await runAction(context, () async {
      created = await ref
          .read(apiProvider)
          .core
          .createAccessKey(
            id: widget.account.id,
            body: AccessKeyInput(
              label: _label.text.trim(),
              expiresInDays: _lifetime,
            ),
          );
    });
    if (!mounted) return;
    setState(() {
      _busy = false;
      _secret = created?.key;
    });
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final secret = _secret;
    // While the key is being made the dialog stays open: the server stores it before it answers,
    // and its secret is shown only here.
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text('${l.saNewKey}: ${widget.account.name}'),
        content: SizedBox(
          width: 520,
          child: secret == null
              ? Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    TextField(
                      key: const ValueKey('sa-key-label'),
                      controller: _label,
                      decoration: InputDecoration(labelText: l.saKeyLabel),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      key: const ValueKey('sa-key-days'),
                      controller: _days,
                      keyboardType: TextInputType.number,
                      onChanged: (_) => setState(() {}),
                      decoration: InputDecoration(labelText: l.saKeyDays),
                    ),
                  ],
                )
              : Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(l.saKeyShownOnce),
                    const SizedBox(height: 12),
                    SelectableText(
                      secret,
                      key: const ValueKey('sa-key-value'),
                      style: const TextStyle(fontFamily: 'monospace'),
                    ),
                    const SizedBox(height: 8),
                    OutlinedButton.icon(
                      key: const ValueKey('sa-key-copy'),
                      onPressed: () async {
                        await Clipboard.setData(ClipboardData(text: secret));
                        if (mounted) setState(() => _copied = true);
                      },
                      icon: const Icon(Icons.copy, size: 18),
                      label: Text(_copied ? l.saCopied : l.saCopy),
                    ),
                  ],
                ),
        ),
        actions: secret == null
            ? [
                TextButton(
                  onPressed: _busy ? null : () => Navigator.pop(context),
                  child: Text(l.cancel),
                ),
                FilledButton(
                  key: const ValueKey('sa-key-create'),
                  onPressed: _busy || _lifetime == null ? null : _create,
                  child: Text(l.saKeyCreate),
                ),
              ]
            : [
                FilledButton(
                  key: const ValueKey('sa-key-done'),
                  onPressed: () => Navigator.pop(context),
                  child: Text(l.close),
                ),
              ],
      ),
    );
  }
}
