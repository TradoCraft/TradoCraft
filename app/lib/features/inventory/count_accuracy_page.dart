import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import 'inventory_common.dart';

typedef _Choice = ({String? warehouse, int months});

final _accuracyProvider = FutureProvider.autoDispose
    .family<CountAccuracy, _Choice>((ref, c) {
      final today = businessToday();
      return ref
          .watch(apiProvider)
          .inventory
          .countAccuracy(
            warehouseId: c.warehouse,
            // The same day of an earlier month, or the last day of that month.
            from: DateTime(
              today.year,
              today.month - c.months,
              today.day.clamp(
                1,
                DateTime(today.year, today.month - c.months + 1, 0).day,
              ),
            ),
            to: DateTime(today.year, today.month, today.day),
          );
    });

/// How well the stock in the system matches what was counted, from the posted counts (ADR 0158).
class CountAccuracyPage extends ConsumerStatefulWidget {
  const CountAccuracyPage({super.key});

  @override
  ConsumerState<CountAccuracyPage> createState() => _CountAccuracyPageState();
}

class _CountAccuracyPageState extends ConsumerState<CountAccuracyPage> {
  String? _warehouse;
  int _months = 12;

  /// Rounded down to a tenth, so that 100 means every line.
  String _share(AccuracyFigures f) =>
      number('${f.correct * 1000 ~/ f.counted / 10}');

  String _details(AccuracyFigures f) {
    final l = context.l10n;
    final currency = ref.watch(meProvider).value?.company.currency ?? 'EUR';
    return [
      l.accuracyLines(f.correct, f.counted),
      if (f.recounted > 0) l.accuracyRecounted(f.recounted),
      if (f.surplus != null)
        l.accuracySurplus(money(f.surplus, currency: currency)),
      if (f.shortage != null)
        l.accuracyShortage(money(f.shortage, currency: currency)),
    ].join(' · ');
  }

  Widget _row(String key, String name, AccuracyFigures f, {String? product}) =>
      ListTile(
        key: ValueKey('accuracy-$key'),
        title: Text(name),
        subtitle: Text(_details(f)),
        trailing: Text(context.l10n.accuracyShare(_share(f))),
        onTap: product == null
            ? null
            : () => context.push('/stock/products/$product'),
      );

  List<Widget> _report(CountAccuracy a) {
    final l = context.l10n;
    final theme = Theme.of(context).textTheme;
    if (a.total.counted == 0) return [Text(l.accuracyNone)];
    Widget title(String text) => Padding(
      padding: const EdgeInsets.only(top: 16),
      child: Text(text, style: theme.titleMedium),
    );
    return [
      Text(
        l.accuracyShare(_share(a.total)),
        key: const ValueKey('accuracy-total'),
        style: theme.headlineMedium,
      ),
      Text(_details(a.total)),
      if (a.classes.isNotEmpty) title(l.accuracyByClass),
      for (final c in a.classes)
        _row('class-${c.name}', l.countPlanClass(c.name), c.figures),
      title(l.accuracyByMonth),
      for (final m in a.months.reversed)
        _row('month-${m.name}', m.name, m.figures),
      if (a.products.isNotEmpty) title(l.accuracyProducts),
      for (final p in a.products)
        _row(
          'product-${p.productId}',
          '${p.productCode} · ${p.productName}',
          p.figures,
          product: p.productId,
        ),
    ];
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final warehouses =
        ref.watch(warehousesProvider).value ?? const <Warehouse>[];
    final report = ref.watch(
      _accuracyProvider((warehouse: _warehouse, months: _months)),
    );
    return Scaffold(
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Wrap(
            spacing: 12,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              IconButton(
                tooltip: MaterialLocalizations.of(context).backButtonTooltip,
                onPressed: () => context.canPop()
                    ? context.pop()
                    : context.go('/stock/counts'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                l.accuracyTitle,
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              DropdownButton<String?>(
                key: const ValueKey('accuracy-warehouse'),
                value: _warehouse,
                items: [
                  DropdownMenuItem(
                    value: null,
                    child: Text(l.accuracyAllWarehouses),
                  ),
                  for (final w in warehouses)
                    DropdownMenuItem(
                      value: w.id,
                      child: Text('${w.code} · ${w.name}'),
                    ),
                ],
                onChanged: (v) => setState(() => _warehouse = v),
              ),
              DropdownButton<int>(
                key: const ValueKey('accuracy-months'),
                value: _months,
                items: [
                  for (final m in const [1, 3, 12, 24])
                    DropdownMenuItem(
                      value: m,
                      child: Text(l.accuracyMonths(m)),
                    ),
                ],
                onChanged: (v) => setState(() => _months = v!),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Text(l.accuracyHelp),
          const SizedBox(height: 12),
          ...report.when(
            data: _report,
            error: (e, _) => [Text(errorMessage(e))],
            loading: () => const [Center(child: CircularProgressIndicator())],
          ),
        ],
      ),
    );
  }
}
