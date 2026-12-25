import 'package:decimal/decimal.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/format.dart';

/// The analytic accounts of which the order goes over the budget.
List<OrderBudgetValue> overBudget(OrderBudgetCheck check) => [
  for (final v in check.values)
    if ((Decimal.tryParse(v.exceededBy) ?? Decimal.zero) > Decimal.zero) v,
];

/// Says which budgets an order goes over, or that they could not be checked. Nothing when the
/// order stays within them.
class OrderBudgetWarning extends StatelessWidget {
  /// Shows [check], or [error] when it could not be made.
  const OrderBudgetWarning({super.key, this.check, this.error});

  final OrderBudgetCheck? check;
  final String? error;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final c = check;
    final over = c == null ? const <OrderBudgetValue>[] : overBudget(c);
    if (error == null && over.isEmpty) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    String m(String v) => money(v, currency: c!.currency);
    return Padding(
      key: const ValueKey('po-budget-warning'),
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(Icons.warning_amber, color: scheme.error),
          const SizedBox(width: 8),
          Expanded(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                if (error != null) Text(l.purchBudgetCheckFailed(error!)),
                for (final v in over) ...[
                  Text(
                    l.purchBudgetOver(
                      '${v.dimensionName} ${v.name}',
                      m(v.exceededBy),
                    ),
                    style: TextStyle(color: scheme.error),
                  ),
                  if (v.budget != null && v.used != null)
                    Text(
                      l.purchBudgetDetail(
                        m(v.budget!),
                        m(v.used!),
                        m(c!.amount),
                      ),
                    ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Asks whether to approve an order that goes over a budget.
Future<bool> confirmOverBudget(
  BuildContext context, {
  OrderBudgetCheck? check,
  String? error,
}) async =>
    await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(context.l10n.purchBudgetConfirm),
        content: SizedBox(
          width: 460,
          child: OrderBudgetWarning(check: check, error: error),
        ),
        actions: [
          TextButton(
            key: const ValueKey('po-budget-cancel'),
            onPressed: () => Navigator.pop(context, false),
            child: Text(context.l10n.cancel),
          ),
          FilledButton(
            key: const ValueKey('po-budget-approve'),
            onPressed: () => Navigator.pop(context, true),
            child: Text(context.l10n.purchApprove),
          ),
        ],
      ),
    ) ??
    false;
