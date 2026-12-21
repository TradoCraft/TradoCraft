import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import 'calendar_microsoft_section.dart' show syncStatus;
import 'calendar_repository.dart';

/// The company's Google connection for the calendar sync (ADR 0129), for an administrator: the
/// service account and the name of the worker's secret that holds its key.
class CalendarGoogleSection extends ConsumerStatefulWidget {
  const CalendarGoogleSection({super.key, this.onChanged});

  /// Called after the connection was saved or removed, so the dialog can ask again whether the
  /// personal sync is on offer.
  final VoidCallback? onChanged;

  @override
  ConsumerState<CalendarGoogleSection> createState() => _GoogleState();
}

class _GoogleState extends ConsumerState<CalendarGoogleSection> {
  GoogleConnection? _current;
  final _account = TextEditingController();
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
        .googleConnection()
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
    _account.dispose();
    _secret.dispose();
    super.dispose();
  }

  void _show(GoogleConnection? c) {
    _current = c;
    _account.text = c?.clientEmail ?? '';
    _secret.text = c?.secretRef ?? '';
    _active = c?.active ?? true;
  }

  Future<void> _run(
    Future<GoogleConnection?> Function(CalendarRepository repo) action, {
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
    (repo) => repo.saveGoogleConnection(
      GoogleConnectionInput(
        clientEmail: _account.text.trim(),
        secretRef: _secret.text.trim(),
        active: _active,
      ),
    ),
    saved: true,
  );

  Future<void> _remove() => _run((repo) async {
    await repo.deleteGoogleConnection();
    return null;
  }, saved: false);

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final current = _current;
    final theme = Theme.of(context);
    return Column(
      key: const ValueKey('settings-google-section'),
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.calGoogleTitle, style: theme.textTheme.titleSmall),
        const SizedBox(height: Space.xs),
        Text(l.calGoogleHint, style: theme.textTheme.bodySmall),
        if (!_loaded)
          const Padding(
            padding: EdgeInsets.all(Space.sm),
            child: LinearProgressIndicator(),
          )
        else ...[
          TextField(
            key: const ValueKey('settings-google-account'),
            enabled: !_busy,
            controller: _account,
            decoration: InputDecoration(
              labelText: l.calGoogleAccount,
              hintText: 'sync@project.iam.gserviceaccount.com',
            ),
          ),
          TextField(
            key: const ValueKey('settings-google-secret'),
            enabled: !_busy,
            controller: _secret,
            decoration: InputDecoration(
              labelText: l.calMicrosoftSecretRef,
              hintText: 'GOOGLE_CALENDAR',
            ),
          ),
          SwitchListTile(
            key: const ValueKey('settings-google-active'),
            contentPadding: EdgeInsets.zero,
            title: Text(l.calMicrosoftActive),
            value: _active,
            onChanged: _busy ? null : (v) => setState(() => _active = v),
          ),
          if (current != null)
            Text(
              syncStatus(l, current.lastError, current.lastOkAt),
              key: const ValueKey('settings-google-status'),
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
                key: const ValueKey('settings-google-save'),
                onPressed: _busy ? null : _save,
                child: Text(l.calMicrosoftSave),
              ),
              if (current != null)
                TextButton(
                  key: const ValueKey('settings-google-remove'),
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
