import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import 'calendar_repository.dart';

/// The status line of a connection: the last error, else when it last synced.
String microsoftStatus(AppLocalizations l, MicrosoftConnection c) =>
    syncStatus(l, c.lastError, c.lastOkAt);

/// The status line of a calendar connection (Microsoft 365 or Google).
String syncStatus(AppLocalizations l, String? error, DateTime? at) {
  if (error != null) return l.calMicrosoftError(error);
  if (at == null) return l.calMicrosoftWaiting;
  final u = at.toUtc();
  String two(int n) => n.toString().padLeft(2, '0');
  return l.calMicrosoftOk(
    '${u.year}-${two(u.month)}-${two(u.day)} ${two(u.hour)}:${two(u.minute)} UTC',
  );
}

/// The company's Microsoft 365 connection for the calendar sync (ADR 0128), for an
/// administrator: the Entra application and the name of the worker's secret.
class CalendarMicrosoftSection extends ConsumerStatefulWidget {
  const CalendarMicrosoftSection({super.key, this.onChanged});

  /// Called after the connection was saved or removed, so the dialog can ask again whether the
  /// personal sync is on offer.
  final VoidCallback? onChanged;

  @override
  ConsumerState<CalendarMicrosoftSection> createState() => _MicrosoftState();
}

class _MicrosoftState extends ConsumerState<CalendarMicrosoftSection> {
  MicrosoftConnection? _current;
  final _tenant = TextEditingController();
  final _client = TextEditingController();
  final _secret = TextEditingController();
  bool _active = true;
  bool _loaded = false;
  bool _busy = false;
  bool _saved = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    ref
        .read(calendarRepositoryProvider)
        .microsoftConnection()
        .then((c) {
          if (mounted) setState(() => _show(c));
        })
        .catchError((Object e) {
          if (mounted) setState(() => _error = errorMessage(e));
        })
        .whenComplete(() {
          if (mounted) setState(() => _loaded = true);
        });
  }

  @override
  void dispose() {
    _tenant.dispose();
    _client.dispose();
    _secret.dispose();
    super.dispose();
  }

  void _show(MicrosoftConnection? c) {
    _current = c;
    _tenant.text = c?.tenantId ?? '';
    _client.text = c?.clientId ?? '';
    _secret.text = c?.secretRef ?? '';
    _active = c?.active ?? true;
  }

  Future<void> _run(
    Future<MicrosoftConnection?> Function(CalendarRepository repo) action, {
    required bool saved,
  }) async {
    final repo = ref.read(calendarRepositoryProvider);
    setState(() {
      _busy = true;
      _saved = false;
      _error = null;
    });
    try {
      final c = await action(repo);
      if (mounted) {
        setState(() {
          _show(c);
          _saved = saved;
        });
        widget.onChanged?.call();
      }
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _save() => _run(
    (repo) => repo.saveMicrosoftConnection(
      MicrosoftConnectionInput(
        tenantId: _tenant.text.trim(),
        clientId: _client.text.trim(),
        secretRef: _secret.text.trim(),
        active: _active,
      ),
    ),
    saved: true,
  );

  Future<void> _remove() => _run((repo) async {
    await repo.deleteMicrosoftConnection();
    return null;
  }, saved: false);

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final current = _current;
    final theme = Theme.of(context);
    return Column(
      key: const ValueKey('settings-microsoft-section'),
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.calMicrosoftTitle, style: theme.textTheme.titleSmall),
        const SizedBox(height: Space.xs),
        Text(l.calMicrosoftHint, style: theme.textTheme.bodySmall),
        if (!_loaded)
          const Padding(
            padding: EdgeInsets.all(Space.sm),
            child: LinearProgressIndicator(),
          )
        else ...[
          TextField(
            key: const ValueKey('settings-microsoft-tenant'),
            enabled: !_busy,
            controller: _tenant,
            decoration: InputDecoration(labelText: l.calMicrosoftTenant),
          ),
          TextField(
            key: const ValueKey('settings-microsoft-client'),
            enabled: !_busy,
            controller: _client,
            decoration: InputDecoration(labelText: l.calMicrosoftClient),
          ),
          TextField(
            key: const ValueKey('settings-microsoft-secret'),
            enabled: !_busy,
            controller: _secret,
            decoration: InputDecoration(
              labelText: l.calMicrosoftSecretRef,
              hintText: 'CALENDAR',
            ),
          ),
          SwitchListTile(
            key: const ValueKey('settings-microsoft-active'),
            contentPadding: EdgeInsets.zero,
            title: Text(l.calMicrosoftActive),
            value: _active,
            onChanged: _busy ? null : (v) => setState(() => _active = v),
          ),
          if (current != null)
            Text(
              microsoftStatus(l, current),
              key: const ValueKey('settings-microsoft-status'),
              style: theme.textTheme.bodySmall,
            ),
          if (_saved)
            Text(l.calMicrosoftSaved, style: theme.textTheme.bodySmall),
          if (_error != null)
            Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
          const SizedBox(height: Space.sm),
          Wrap(
            spacing: Space.sm,
            children: [
              OutlinedButton(
                key: const ValueKey('settings-microsoft-save'),
                onPressed: _busy ? null : _save,
                child: Text(l.calMicrosoftSave),
              ),
              if (current != null)
                TextButton(
                  key: const ValueKey('settings-microsoft-remove'),
                  onPressed: _busy ? null : _remove,
                  child: Text(l.calMicrosoftRemove),
                ),
            ],
          ),
        ],
      ],
    );
  }
}
