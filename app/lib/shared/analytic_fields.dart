import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../app/api.dart';
import '../l10n/l10n.dart';

/// The dimensions (cost centre, project, ...) and the values to choose from.
typedef AnalyticChoices = ({
  List<AnalyticDimension> dimensions,
  List<AnalyticAccount> accounts,
});

/// Read by everyone who sees the books, purchase orders or supplier invoices.
final analyticChoicesProvider = FutureProvider.autoDispose<AnalyticChoices>((
  ref,
) async {
  final api = ref.watch(apiProvider).accounting;
  final all = (api.listDimensions(), api.listAnalyticAccounts());
  // Listens to both, so that a second failure is not left unhandled.
  await Future.wait<Object>([all.$1, all.$2]);
  return (dimensions: await all.$1, accounts: await all.$2);
});

/// The chosen analytic account per dimension id.
typedef ChosenAnalytics = Map<String, String>;

/// What a document carries, as a choice.
ChosenAnalytics chosenAnalytics(List<AnalyticTag> tags) => {
  for (final t in tags) t.dimensionId: t.analyticAccountId,
};

/// The values of [d] that can be chosen, with the one that is chosen already.
List<AnalyticAccount> _valuesOf(
  AnalyticChoices choices,
  AnalyticDimension d,
  String? chosen,
) => [
  for (final a in choices.accounts)
    if (a.dimensionId == d.id && ((a.active && d.active) || a.id == chosen)) a,
];

/// Whether there is anything to choose: a company without analytic accounts sees no fields.
bool hasAnalytics(AnalyticChoices? choices) =>
    choices != null &&
    choices.dimensions.any((d) => _valuesOf(choices, d, null).isNotEmpty);

/// A field per dimension that has values.
class AnalyticFields extends ConsumerWidget {
  /// Shows [value]; [onChanged] gets the whole choice after a change.
  const AnalyticFields({
    super.key,
    required this.value,
    required this.onChanged,
    this.enabled = true,
  });

  final ChosenAnalytics value;
  final ValueChanged<ChosenAnalytics> onChanged;
  final bool enabled;

  @override
  Widget build(BuildContext context, WidgetRef ref) => ref
      .watch(analyticChoicesProvider)
      .when(
        skipLoadingOnReload: true,
        loading: () => const SizedBox.shrink(),
        // What was chosen before is kept when the choices cannot be read.
        error: (e, _) => Text(
          errorMessage(e),
          key: const ValueKey('analytic-error'),
          style: TextStyle(color: Theme.of(context).colorScheme.error),
        ),
        data: (choices) => Wrap(
          spacing: 12,
          runSpacing: 12,
          children: [
            for (final d in choices.dimensions)
              if (_valuesOf(choices, d, value[d.id]) case final values
                  when values.isNotEmpty)
                SizedBox(
                  width: 240,
                  child: DropdownButtonFormField<String?>(
                    key: ValueKey('analytic-${d.code}'),
                    initialValue: value[d.id],
                    isExpanded: true,
                    decoration: InputDecoration(labelText: d.name),
                    items: [
                      const DropdownMenuItem(value: null, child: Text('')),
                      for (final a in values)
                        DropdownMenuItem(
                          value: a.id,
                          child: Text(
                            '${a.code} ${a.name}',
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                    ],
                    onChanged: enabled
                        ? (v) => onChanged({
                            for (final e in value.entries)
                              if (e.key != d.id) e.key: e.value,
                            d.id: ?v,
                          })
                        : null,
                  ),
                ),
          ],
        ),
      );
}

/// The choice of one line as the codes, which opens the fields in a dialog.
class AnalyticLineButton extends ConsumerWidget {
  /// Shows [value]; null is a line on which nothing was chosen yet.
  const AnalyticLineButton({
    super.key,
    required this.value,
    required this.onChanged,
  });

  final ChosenAnalytics? value;
  final ValueChanged<ChosenAnalytics> onChanged;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final chosen = value?.values.toSet() ?? const <String>{};
    final codes = [
      for (final a
          in ref.watch(analyticChoicesProvider).value?.accounts ??
              const <AnalyticAccount>[])
        if (chosen.contains(a.id)) a.code,
    ];
    return TextButton(
      onPressed: () async {
        final result = await showDialog<ChosenAnalytics>(
          context: context,
          builder: (_) => _AnalyticDialog(value: value ?? const {}),
        );
        if (result != null) onChanged(result);
      },
      child: Text(
        codes.isEmpty ? l.analyticChoose : codes.join(', '),
        overflow: TextOverflow.ellipsis,
      ),
    );
  }
}

class _AnalyticDialog extends StatefulWidget {
  const _AnalyticDialog({required this.value});
  final ChosenAnalytics value;

  @override
  State<_AnalyticDialog> createState() => _AnalyticDialogState();
}

class _AnalyticDialogState extends State<_AnalyticDialog> {
  late ChosenAnalytics _value = widget.value;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.accReportAnalytic),
      content: SizedBox(
        width: 260,
        child: AnalyticFields(
          value: _value,
          onChanged: (v) => setState(() => _value = v),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('analytic-ok'),
          onPressed: () => Navigator.pop(context, _value),
          child: Text(l.save),
        ),
      ],
    );
  }
}
