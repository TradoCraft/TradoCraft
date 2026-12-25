import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/entity_list.dart';
import '../../shared/format.dart';
import '../inventory/inventory_common.dart' show hasPermission;
import 'pick_pack_repository.dart';

/// The pick lists (ADR 0144): open ones first in mind, so the filter starts there.
class PickListsPage extends ConsumerStatefulWidget {
  const PickListsPage({super.key});

  @override
  ConsumerState<PickListsPage> createState() => _PickListsPageState();
}

class _PickListsPageState extends ConsumerState<PickListsPage> {
  final _list = GlobalKey<EntityListState<PickListSummary>>();
  String? _status = 'open';
  bool _mine = false;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final repo = ref.watch(pickPackRepositoryProvider);
    return EntityList<PickListSummary>(
      key: _list,
      title: l.whPickLists,
      load: (q, offset, limit) async {
        final page = await repo.lists(
          q: q,
          status: _status,
          mine: _mine,
          offset: offset,
          limit: limit,
        );
        return (page.items, page.total);
      },
      moreFilters: Wrap(
        spacing: 12,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          DropdownButton<String?>(
            value: _status,
            hint: Text(l.allStatuses),
            items: [
              DropdownMenuItem(value: null, child: Text(l.allStatuses)),
              for (final s in const ['open', 'completed', 'cancelled'])
                DropdownMenuItem(value: s, child: Text(l.pickListStatus(s))),
            ],
            onChanged: (s) {
              setState(() => _status = s);
              _list.currentState?.reload();
            },
          ),
          FilterChip(
            key: const ValueKey('pick-lists-mine'),
            label: Text(l.whMine),
            selected: _mine,
            onSelected: (v) {
              setState(() => _mine = v);
              _list.currentState?.reload();
            },
          ),
        ],
      ),
      columns: [
        EntityColumn(l.number, (p) => p.number, flex: 2),
        EntityColumn(l.whWave, (p) => p.waveNumber ?? '', flex: 2),
        EntityColumn(
          l.stockWarehouse,
          (p) => [p.warehouseCode, if (p.zone.isNotEmpty) p.zone].join(' · '),
          flex: 2,
        ),
        EntityColumn(l.deliveries, (p) => '${p.noteCount}', numeric: true),
        EntityColumn(
          l.whProgress,
          (p) => '${p.lineCount - p.openCount} / ${p.lineCount}',
          numeric: true,
        ),
        EntityColumn(
          l.whAssignedTo,
          (p) => p.assignedToName ?? l.whAnybody,
          flex: 2,
        ),
        EntityColumn(l.date, (p) => date(p.createdAt)),
        EntityColumn(l.status, (p) => l.pickListStatus(p.status)),
      ],
      createLabel: l.whWavePlan,
      createTargetId: 'pick-lists-plan',
      onCreate: hasPermission(ref, 'delivery.write')
          ? () async {
              await context.push<bool>('/delivery/pick-lists/new');
              return true;
            }
          : null,
      locationOf: (p) => '/delivery/pick-lists/${p.id}',
      onOpen: (p) async =>
          await context.push<bool>('/delivery/pick-lists/${p.id}') ?? true,
    );
  }
}
