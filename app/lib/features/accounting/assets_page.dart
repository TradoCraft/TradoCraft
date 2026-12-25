import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../framework/search/filter_model.dart';
import '../../l10n/l10n.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart' as fmt;
import '../tutorial/targets.dart';
import 'accounting_repository.dart';
import 'asset_categories_dialog.dart';
import 'asset_form.dart';
import 'depreciation_dialog.dart';

/// The localized status of a fixed asset.
String assetStatusLabel(AppLocalizations l, String status) => switch (status) {
  'draft' => l.accDraft,
  'active' => l.active,
  'disposed' => l.accAssetDisposed,
  _ => status,
};

/// The register of fixed assets (ADR 0143), with the categories and the monthly depreciation.
class AssetsPage extends ConsumerStatefulWidget {
  const AssetsPage({super.key});

  @override
  ConsumerState<AssetsPage> createState() => _AssetsPageState();
}

class _AssetsPageState extends ConsumerState<AssetsPage> {
  final _list = GlobalKey<EntityListState<Asset>>();

  Future<void> _open(Widget dialog) async {
    await showDialog<void>(context: context, builder: (_) => dialog);
    if (!mounted) return;
    ref.invalidate(assetCategoriesProvider);
    await _list.currentState?.reload();
  }

  /// Whether an asset was added; it is opened first.
  Future<bool> _create() async {
    final made = await showDialog<AssetDetail>(
      context: context,
      builder: (_) => const AssetForm(),
    );
    if (made != null && mounted) {
      await context.push('/accounting/assets/${made.id}');
    }
    return made != null;
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final repo = ref.watch(assetRepositoryProvider);
    final permissions = ref.watch(meProvider).value?.permissions ?? const [];
    final categories =
        ref.watch(assetCategoriesProvider).value ?? const <AssetCategory>[];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
          child: Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              TutorialTarget(
                id: 'acc-asset-depreciation',
                child: OutlinedButton(
                  key: const ValueKey('acc-asset-depreciation'),
                  onPressed: () => _open(const DepreciationDialog()),
                  child: Text(l.accDepreciation),
                ),
              ),
              TutorialTarget(
                id: 'acc-asset-categories',
                child: OutlinedButton(
                  key: const ValueKey('acc-asset-categories'),
                  onPressed: () => _open(const AssetCategoriesDialog()),
                  child: Text(l.accAssetCategories),
                ),
              ),
            ],
          ),
        ),
        Expanded(
          child: EntityList<Asset>(
            key: _list,
            title: l.accAssets,
            loadQuery: (query) async => (await repo.list(query)).asLoaderResult,
            prefsKey: 'accounting-assets',
            filterDefs: [
              FilterDef(
                key: 'status',
                label: l.status,
                options: [
                  for (final s in const ['draft', 'active', 'disposed'])
                    (s, assetStatusLabel(l, s)),
                ],
              ),
              if (categories.isNotEmpty)
                FilterDef(
                  key: 'category_id',
                  label: l.category,
                  options: [for (final c in categories) (c.id, c.name)],
                ),
            ],
            columns: [
              EntityColumn(l.accNumber, (a) => a.number, flex: 2),
              EntityColumn(l.name, (a) => a.name, flex: 3),
              EntityColumn(l.category, (a) => a.categoryName, flex: 2),
              EntityColumn(l.accAssetStart, (a) => fmt.date(a.startDate)),
              EntityColumn(l.value, (a) => fmt.number(a.value), numeric: true),
              EntityColumn(
                l.accBookValue,
                (a) => fmt.number(a.bookValue),
                numeric: true,
              ),
              EntityColumn(l.status, (a) => assetStatusLabel(l, a.status)),
            ],
            locationOf: (a) => '/accounting/assets/${a.id}',
            createTargetId: 'acc-asset-create',
            createLabel: l.accNewAsset,
            onCreate: permissions.contains('accounting.write') ? _create : null,
            onOpen: (a) => context.push('/accounting/assets/${a.id}'),
          ),
        ),
      ],
    );
  }
}
