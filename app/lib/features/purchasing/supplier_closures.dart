import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import '../tutorial/targets.dart';

String _period(SupplierClosure c) => c.startsOn == c.endsOn
    ? date(c.startsOn)
    : '${date(c.startsOn)} – ${date(c.endsOn)}';

/// The periods in which a supplier is closed (ADR 0105): the planning neither orders nor expects
/// goods in them. Past periods are hidden until asked for.
class SupplierClosures extends ConsumerStatefulWidget {
  /// The closures of [supplierId]; [canWrite] offers to add and remove them.
  const SupplierClosures({
    super.key,
    required this.supplierId,
    required this.canWrite,
    this.generation = 0,
  });

  /// The supplier whose closures are shown.
  final String supplierId;

  /// The closures are read again when this changes: the supplier was reloaded.
  final int generation;

  /// Whether closures can be added and removed.
  final bool canWrite;

  @override
  ConsumerState<SupplierClosures> createState() => _SupplierClosuresState();
}

class _SupplierClosuresState extends ConsumerState<SupplierClosures> {
  List<SupplierClosure>? _list;
  bool _showPast = false;
  String? _error;
  int _request = 0;

  PurchasingClient get _api => ref.read(apiProvider).purchasing;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void didUpdateWidget(SupplierClosures old) {
    super.didUpdateWidget(old);
    if (old.generation != widget.generation) _load();
  }

  /// Only the latest request may update the screen.
  Future<void> _load() async {
    final request = ++_request;
    try {
      final list = await _api.listSupplierClosures(id: widget.supplierId);
      if (!mounted || request != _request) return;
      setState(() {
        _list = list;
        _error = null;
      });
    } catch (e) {
      if (!mounted || request != _request) return;
      setState(() => _error = errorMessage(e));
    }
  }

  Future<void> _add() async {
    final added = await showDialog<bool>(
      context: context,
      builder: (_) => _ClosureDialog(supplierId: widget.supplierId),
    );
    if (added == true && mounted) await _load();
  }

  Future<void> _remove(SupplierClosure c) async {
    final l = context.l10n;
    final ok = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(l.remove),
        content: Text(
          [_period(c), if (c.reason.isNotEmpty) c.reason].join('\n'),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('closure-remove-confirm'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(l.remove),
          ),
        ],
      ),
    );
    if (ok != true || !mounted) return;
    await runAction(
      context,
      () => _api.deleteSupplierClosure(id: widget.supplierId, closureId: c.id),
    );
    // Also after a refusal: someone else may have removed it.
    if (mounted) await _load();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final now = DateTime.now();
    final today = DateTime(now.year, now.month, now.day);
    final all = _list ?? const <SupplierClosure>[];
    final shown = [
      for (final c in all)
        if (_showPast || !c.endsOn.isBefore(today)) c,
    ]..sort((a, b) => a.startsOn.compareTo(b.startsOn));
    final hasPast = all.any((c) => c.endsOn.isBefore(today));
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          children: [
            Text(l.closures, style: theme.textTheme.titleLarge),
            const Spacer(),
            if (widget.canWrite)
              TutorialTarget(
                id: 'closure-add',
                child: OutlinedButton.icon(
                  key: const ValueKey('closure-add'),
                  onPressed: _add,
                  icon: const Icon(AppIcons.add),
                  label: Text(l.addClosure),
                ),
              ),
          ],
        ),
        Text(
          l.purchClosuresHelp,
          style: theme.textTheme.bodySmall?.copyWith(
            color: theme.colorScheme.onSurfaceVariant,
          ),
        ),
        const SizedBox(height: 8),
        if (_error != null)
          Row(
            children: [
              Flexible(
                child: Text(
                  _error!,
                  style: TextStyle(color: theme.colorScheme.error),
                ),
              ),
              TextButton(onPressed: _load, child: Text(l.retry)),
            ],
          )
        else if (_list != null && shown.isEmpty)
          Text(l.noClosures),
        for (final c in shown)
          ListTile(
            key: ValueKey('closure-${c.id}'),
            dense: true,
            contentPadding: EdgeInsets.zero,
            leading: const Icon(AppIcons.eventBusy),
            title: Text(_period(c)),
            subtitle: c.reason.isEmpty ? null : Text(c.reason),
            trailing: widget.canWrite
                ? IconButton(
                    key: ValueKey('closure-remove-${c.id}'),
                    tooltip: l.remove,
                    onPressed: () => _remove(c),
                    icon: const Icon(AppIcons.delete),
                  )
                : null,
          ),
        if (hasPast)
          SwitchListTile(
            key: const ValueKey('closures-past'),
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: Text(l.closuresShowPast),
            value: _showPast,
            onChanged: (v) => setState(() => _showPast = v),
          ),
      ],
    );
  }
}

/// Adds a closure; pops `true` once saved.
class _ClosureDialog extends ConsumerStatefulWidget {
  const _ClosureDialog({required this.supplierId});
  final String supplierId;

  @override
  ConsumerState<_ClosureDialog> createState() => _ClosureDialogState();
}

class _ClosureDialogState extends ConsumerState<_ClosureDialog> {
  late DateTime _from;
  late DateTime _to;
  final _reason = TextEditingController();
  String? _error;
  bool _saving = false;

  @override
  void initState() {
    super.initState();
    final now = DateTime.now();
    _from = _to = DateTime(now.year, now.month, now.day);
  }

  @override
  void dispose() {
    _reason.dispose();
    super.dispose();
  }

  Future<void> _pick(bool from) async {
    final d = await showDatePicker(
      context: context,
      initialDate: from ? _from : _to,
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (d == null || !mounted) return;
    setState(() {
      if (from) {
        _from = d;
        if (_to.isBefore(d)) _to = d;
      } else {
        _to = d;
        if (d.isBefore(_from)) _from = d;
      }
    });
  }

  Future<void> _save() async {
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await ref
          .read(apiProvider)
          .purchasing
          .addSupplierClosure(
            id: widget.supplierId,
            body: NewSupplierClosureInput(
              startsOn: _from,
              endsOn: _to,
              reason: _reason.text.trim(),
            ),
          );
      if (mounted) Navigator.pop(context, true);
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _error = errorMessage(e);
        _saving = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    Widget day(bool from) => Expanded(
      child: OutlinedButton(
        key: ValueKey(from ? 'closure-from' : 'closure-until'),
        onPressed: _saving ? null : () => _pick(from),
        child: Text(
          from ? '${l.from} ${date(_from)}' : '${l.until} ${date(_to)}',
        ),
      ),
    );
    return AlertDialog(
      title: Text(l.addClosure),
      content: SizedBox(
        width: 440,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(children: [day(true), const SizedBox(width: 12), day(false)]),
            const SizedBox(height: 12),
            TextField(
              key: const ValueKey('closure-reason'),
              controller: _reason,
              enabled: !_saving,
              decoration: InputDecoration(labelText: l.reason),
            ),
            if (_error != null) ...[
              const SizedBox(height: 12),
              Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        TutorialTarget(
          id: 'closure-save',
          child: FilledButton(
            key: const ValueKey('closure-save'),
            onPressed: _saving ? null : _save,
            child: Text(l.save),
          ),
        ),
      ],
    );
  }
}
