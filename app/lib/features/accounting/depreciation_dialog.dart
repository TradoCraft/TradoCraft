import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';

final _dueProvider = FutureProvider.autoDispose
    .family<DepreciationPreview, DateTime>(
      (ref, through) => ref
          .watch(apiProvider)
          .accounting
          .previewDepreciation(through: through),
    );

/// Shows the depreciation that is due up to the end of a month, posts it, and switches the
/// automatic posting on or off (ADR 0143).
class DepreciationDialog extends ConsumerStatefulWidget {
  const DepreciationDialog({super.key});

  @override
  ConsumerState<DepreciationDialog> createState() => _DepreciationDialogState();
}

class _DepreciationDialogState extends ConsumerState<DepreciationDialog> {
  static DateTime _endOf(int year, int month) =>
      DateTime.utc(year, month + 1, 0);

  /// The end of the last month that is over.
  late DateTime _through = () {
    final today = fmt.businessToday();
    return _endOf(today.year, today.month - 1);
  }();
  bool _busy = false;
  int? _posted;
  List<DepreciationProblem> _problems = const [];

  Future<void> _post() async {
    setState(() {
      _busy = true;
      _posted = null;
      _problems = const [];
    });
    var posted = 0;
    final problems = <String, DepreciationProblem>{};
    await runAction(context, () async {
      // The server stops after a number of entries; the same request goes on with the rest.
      while (true) {
        final run = await ref
            .read(apiProvider)
            .accounting
            .postDepreciation(body: DepreciationInput(through: _through));
        posted += run.posted;
        for (final p in run.problems) {
          problems[p.assetId] = p;
        }
        if (!run.more || run.posted == 0) break;
      }
    });
    if (!mounted) return;
    ref.invalidate(_dueProvider);
    setState(() {
      _busy = false;
      _posted = posted;
      _problems = [...problems.values];
    });
  }

  Future<void> _automatic(bool on) async {
    setState(() => _busy = true);
    await runAction(
      context,
      () => ref
          .read(apiProvider)
          .accounting
          .putSettings(
            body: AccountingSettingsInput(automaticDepreciation: on),
          ),
    );
    if (!mounted) return;
    ref.invalidate(_dueProvider);
    setState(() => _busy = false);
  }

  Future<void> _pick() async {
    final today = fmt.businessToday();
    final picked = await showDatePicker(
      context: context,
      initialDate: _through,
      firstDate: DateTime(2000),
      lastDate: _endOf(today.year, today.month),
    );
    if (picked == null || !mounted) return;
    setState(() {
      _through = _endOf(picked.year, picked.month);
      _posted = null;
      _problems = const [];
    });
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final canPost = permissions.contains('accounting.post');
    final canSwitch = canPost && permissions.contains('accounting.admin');
    final loaded = ref.watch(_dueProvider(_through));
    final preview = loaded.isLoading ? null : loaded.value;
    // It stays open while it posts, so that the register is read again after that.
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        scrollable: true,
        title: Text(l.accDepreciation),
        content: SizedBox(
          width: 560,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(l.accDepreciationHint),
              const SizedBox(height: 12),
              TutorialTarget(
                id: 'acc-depreciation-through',
                child: OutlinedButton.icon(
                  key: const ValueKey('acc-depreciation-through'),
                  icon: const Icon(Icons.event, size: 18),
                  label: Text(l.accDepreciationThrough(fmt.date(_through))),
                  onPressed: _busy ? null : _pick,
                ),
              ),
              const SizedBox(height: 8),
              loaded.when(
                skipLoadingOnRefresh: false,
                data: (p) => Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    for (final d in p.due)
                      ListTile(
                        contentPadding: EdgeInsets.zero,
                        title: Text('${d.number}  ${d.name}'),
                        subtitle: Text(l.accDepreciationMonths(d.months)),
                        trailing: Text(fmt.number(d.amount)),
                      ),
                    Text(
                      p.due.isEmpty
                          ? l.accDepreciationNothing
                          : l.accDepreciationTotal(fmt.number(p.amount)),
                      key: const ValueKey('acc-depreciation-total'),
                    ),
                    SwitchListTile(
                      key: const ValueKey('acc-depreciation-automatic'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(l.accDepreciationAutomatic),
                      subtitle: Text(l.accDepreciationAutomaticHint),
                      value: p.automatic,
                      onChanged: _busy || !canSwitch ? null : _automatic,
                    ),
                    if (p.automaticProblem.isNotEmpty)
                      Text(
                        '${l.accDepreciationProblem}\n${p.automaticProblem}',
                      ),
                  ],
                ),
                loading: () => const Center(child: CircularProgressIndicator()),
                error: (e, _) => Text(errorMessage(e)),
              ),
              if (_posted != null)
                Text(
                  l.accDepreciationDone(_posted!),
                  key: const ValueKey('acc-depreciation-done'),
                ),
              for (final p in _problems) Text('${p.number}: ${p.message}'),
            ],
          ),
        ),
        actions: [
          TextButton(
            key: const ValueKey('acc-depreciation-close'),
            onPressed: _busy ? null : () => Navigator.of(context).pop(),
            child: Text(l.close),
          ),
          TutorialTarget(
            // Pointed at once there is something to post.
            id: preview == null || preview.due.isEmpty
                ? 'acc-depreciation-nothing'
                : 'acc-depreciation-post',
            child: FilledButton(
              key: const ValueKey('acc-depreciation-post'),
              onPressed:
                  _busy || !canPost || preview == null || preview.due.isEmpty
                  ? null
                  : _post,
              child: Text(l.accPost),
            ),
          ),
        ],
      ),
    );
  }
}
