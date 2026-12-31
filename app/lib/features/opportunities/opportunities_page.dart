import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../shared/app_icons.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import 'opportunities_board.dart';
import 'opportunity_form.dart';
import '../../l10n/l10n.dart';
import '../tutorial/targets.dart';

final pipelineProvider = FutureProvider.autoDispose<List<PipelineStage>>(
  (ref) => ref.watch(apiProvider).crm.pipeline(),
);

class OpportunitiesPage extends ConsumerStatefulWidget {
  const OpportunitiesPage({super.key});

  @override
  ConsumerState<OpportunitiesPage> createState() => _OpportunitiesPageState();
}

class _OpportunitiesPageState extends ConsumerState<OpportunitiesPage> {
  final _list = GlobalKey<EntityListState<Opportunity>>();
  final _boardKey = GlobalKey<OpportunitiesBoardState>();
  OpportunityStage? _stage;
  bool _openOnly = true;
  bool _board = false;
  bool _shown = true;

  /// Behind a tab the page stays as it was, while a quotation there can move an opportunity to
  /// another stage: read again when the page is shown again.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final shown = TickerMode.valuesOf(context).enabled;
    if (shown && !_shown) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!mounted) return;
        _reload();
        _boardKey.currentState?.reload();
      });
    }
    _shown = shown;
  }

  void _reload() {
    ref.invalidate(pipelineProvider);
    _list.currentState?.reload();
  }

  Future<bool> _openOpportunity(Opportunity opportunity) async {
    await context.push<bool>('/opportunities/${opportunity.id}');
    if (mounted) _reload();
    return false;
  }

  @override
  Widget build(BuildContext context) {
    final api = ref.watch(apiProvider);
    final canWrite =
        ref
            .watch(meProvider)
            .value
            ?.permissions
            .contains('opportunities.write') ??
        false;
    final list = Column(
      children: [
        _Pipeline(
          selected: _stage,
          onSelect: (s) {
            setState(() {
              _stage = _stage == s ? null : s;
              if (_stage != null) _openOnly = false;
            });
            _list.currentState?.reload();
          },
        ),
        Expanded(
          child: EntityList<Opportunity>(
            key: _list,
            title: context.l10n.opportunities,
            load: (q, offset, limit) async {
              final page = await api.crm.listOpportunities(
                q: q,
                stage: _stage?.json,
                open: _openOnly ? true : null,
                offset: offset,
                limit: limit,
              );
              return (page.items, page.total);
            },
            filters: FilterChip(
              label: Text(context.l10n.openOnly),
              selected: _openOnly,
              onSelected: (v) {
                setState(() => _openOnly = v);
                _list.currentState?.reload();
              },
            ),
            columns: [
              EntityColumn(context.l10n.numberRequired, (o) => o.number),
              EntityColumn(context.l10n.title, (o) => o.title, flex: 3),
              EntityColumn(
                context.l10n.customer,
                (o) => o.customerName,
                flex: 3,
              ),
              EntityColumn(
                context.l10n.stage,
                (o) => context.l10n.opportunityStage(o.stage.json ?? ''),
              ),
              EntityColumn(context.l10n.close, (o) => date(o.expectedClose)),
              EntityColumn(
                context.l10n.value,
                (o) => money(o.expectedValue),
                numeric: true,
                flex: 2,
              ),
              EntityColumn(
                context.l10n.probabilityShort,
                (o) => '${o.probability} %',
                numeric: true,
              ),
            ],
            createLabel: context.l10n.newOpportunity,
            onCreate: canWrite
                ? () async {
                    final created = await showOpportunityForm(context);
                    if (created == null || !mounted) return false;
                    return _openOpportunity(created);
                  }
                : null,
            locationOf: (o) => '/opportunities/${o.id}',
            onOpen: _openOpportunity,
          ),
        ),
      ],
    );
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
          child: Align(
            alignment: Alignment.centerRight,
            child: TutorialTarget(
              id: _board ? 'opportunities-board' : 'opportunities-view',
              child: SegmentedButton<bool>(
                key: const ValueKey('opportunities-view'),
                showSelectedIcon: false,
                segments: [
                  ButtonSegment(
                    value: false,
                    icon: const Icon(AppIcons.viewList),
                    label: Text(context.l10n.kanbanViewList),
                  ),
                  ButtonSegment(
                    value: true,
                    icon: const Icon(AppIcons.viewKanban),
                    label: Text(context.l10n.kanbanViewBoard),
                  ),
                ],
                selected: {_board},
                onSelectionChanged: (s) => setState(() => _board = s.first),
              ),
            ),
          ),
        ),
        Expanded(child: _board ? OpportunitiesBoard(key: _boardKey) : list),
      ],
    );
  }
}

/// Pipeline summary: one card per stage; tap to filter.
class _Pipeline extends ConsumerWidget {
  const _Pipeline({required this.selected, required this.onSelect});
  final OpportunityStage? selected;
  final void Function(OpportunityStage) onSelect;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final stages = ref.watch(pipelineProvider).value ?? const [];
    final theme = Theme.of(context);
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
      child: Row(
        children: [
          for (final s in stages)
            Padding(
              padding: const EdgeInsets.only(right: 8),
              child: SizedBox(
                width: 170,
                child: Card(
                  color: selected == s.stage
                      ? theme.colorScheme.primaryContainer
                      : null,
                  child: InkWell(
                    onTap: () => onSelect(s.stage),
                    child: Padding(
                      padding: const EdgeInsets.all(12),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            '${context.l10n.opportunityStage(s.stage.json ?? '')}  (${s.count})',
                            style: theme.textTheme.labelLarge,
                          ),
                          Text(
                            money(s.totalValue),
                            style: theme.textTheme.titleMedium,
                          ),
                          Text(
                            context.l10n.weighted(money(s.weightedValue)),
                            style: theme.textTheme.bodySmall,
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}
