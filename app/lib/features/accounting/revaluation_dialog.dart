import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/format.dart' as fmt;

final _previewProvider = FutureProvider.autoDispose
    .family<RevaluationPreview, DateTime>(
      (ref, day) =>
          ref.watch(apiProvider).accounting.previewRevaluation(day: day),
    );

final _revaluationsProvider = FutureProvider.autoDispose<List<Revaluation>>(
  (ref) => ref.watch(apiProvider).accounting.listRevaluations(),
);

/// Revalues the open items in a foreign currency at the rates of a day (ADR 0140): shows what
/// it would book, books it, and undoes earlier ones.
class RevaluationDialog extends ConsumerStatefulWidget {
  const RevaluationDialog({super.key});

  @override
  ConsumerState<RevaluationDialog> createState() => _RevaluationDialogState();
}

class _RevaluationDialogState extends ConsumerState<RevaluationDialog> {
  /// The last day of the month before.
  late DateTime _day = () {
    final today = fmt.businessToday();
    return DateTime.utc(today.year, today.month, 0);
  }();
  bool _busy = false;

  Future<void> _run(Future<void> Function() action) async {
    setState(() => _busy = true);
    await runAction(context, action);
    if (!mounted) return;
    ref.invalidate(_previewProvider);
    ref.invalidate(_revaluationsProvider);
    setState(() => _busy = false);
  }

  Future<void> _undo(Revaluation r) async {
    final l = context.l10n;
    final yes = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        content: Text(l.accRevalueUndoAsk(fmt.date(r.day))),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('acc-revalue-undo-yes'),
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(l.accUndo),
          ),
        ],
      ),
    );
    if (yes != true || !mounted) return;
    await _run(
      () => ref.read(apiProvider).accounting.undoRevaluation(id: r.id),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final canPost = (ref.watch(meProvider).value?.permissions ?? const [])
        .contains('accounting.post');
    final loaded = ref.watch(_previewProvider(_day));
    final preview = loaded.isLoading ? null : loaded.value;
    final earlier =
        ref.watch(_revaluationsProvider).value ?? const <Revaluation>[];
    final nothing =
        preview == null ||
        (Decimal.parse(preview.gain) == Decimal.zero &&
            Decimal.parse(preview.loss) == Decimal.zero);
    // It stays open while it books or undoes, so that the balances are read again after that.
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        scrollable: true,
        title: Text(l.accRevalue),
        content: SizedBox(
          width: 640,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(l.accRevalueHint),
              const SizedBox(height: 12),
              OutlinedButton.icon(
                key: const ValueKey('acc-revalue-day'),
                icon: const Icon(Icons.event, size: 18),
                label: Text(l.accAgedOn(fmt.date(_day))),
                onPressed: _busy
                    ? null
                    : () async {
                        final picked = await showDatePicker(
                          context: context,
                          initialDate: _day,
                          firstDate: DateTime(2000),
                          lastDate: fmt.businessToday(),
                        );
                        if (picked != null && mounted) {
                          setState(() => _day = picked);
                        }
                      },
              ),
              const SizedBox(height: 8),
              loaded.when(
                skipLoadingOnRefresh: false,
                data: (p) => Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    for (final b in p.balances)
                      ListTile(
                        contentPadding: EdgeInsets.zero,
                        title: Text(
                          '${b.accountCode} ${b.accountName} · '
                          '${b.currency} ${fmt.number(b.open)}',
                        ),
                        subtitle: Text(
                          l.accRevalueLine(
                            fmt.number(b.booked),
                            fmt.number(b.value),
                            fmt.number(b.rate),
                            fmt.date(b.rateDate),
                          ),
                        ),
                      ),
                    Text(
                      p.bookedId != null
                          ? l.accRevalueBooked
                          : nothing
                          ? l.accRevalueNothing
                          : l.accRevalueTotals(
                              '${fmt.number(p.gain)} ${p.currency}',
                              '${fmt.number(p.loss)} ${p.currency}',
                            ),
                      key: const ValueKey('acc-revalue-result'),
                    ),
                  ],
                ),
                loading: () => const Center(child: CircularProgressIndicator()),
                error: (e, _) => Text(errorMessage(e)),
              ),
              if (earlier.isNotEmpty) ...[
                const Divider(height: 24),
                Text(
                  l.accRevalueEarlier,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                for (final r in earlier)
                  ListTile(
                    contentPadding: EdgeInsets.zero,
                    title: Text('${fmt.date(r.day)} · ${r.entryNumber ?? ''}'),
                    subtitle: Text(
                      l.accRevalueTotals(
                        fmt.number(r.gain),
                        fmt.number(r.loss),
                      ),
                    ),
                    trailing: r.undoneAt != null
                        ? Text(l.accRevalueUndone)
                        : TextButton(
                            key: ValueKey('acc-revalue-undo-${r.id}'),
                            onPressed: _busy || !canPost
                                ? null
                                : () => _undo(r),
                            child: Text(l.accUndo),
                          ),
                  ),
              ],
            ],
          ),
        ),
        actions: [
          TextButton(
            key: const ValueKey('acc-revalue-close'),
            onPressed: _busy ? null : () => Navigator.of(context).pop(),
            child: Text(l.close),
          ),
          FilledButton(
            key: const ValueKey('acc-revalue-book'),
            onPressed: _busy || !canPost || nothing || preview.bookedId != null
                ? null
                : () => _run(
                    () => ref
                        .read(apiProvider)
                        .accounting
                        .createRevaluation(
                          body: RevaluationInput(
                            day: _day,
                            gain: preview.gain,
                            loss: preview.loss,
                          ),
                        ),
                  ),
            child: Text(l.accRevalueBook),
          ),
        ],
      ),
    );
  }
}
