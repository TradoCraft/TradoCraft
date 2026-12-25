import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import 'calendar_repository.dart';
import '../tutorial/targets.dart';

/// The rooms and other resources meetings can book (ADR 0137), for an administrator: add one,
/// and take one out of use (it keeps its bookings) or back.
class CalendarResourcesSection extends ConsumerStatefulWidget {
  const CalendarResourcesSection({super.key});

  @override
  ConsumerState<CalendarResourcesSection> createState() => _ResourcesState();
}

class _ResourcesState extends ConsumerState<CalendarResourcesSection> {
  List<CalendarResource> _list = const [];
  final _name = TextEditingController();
  final _capacity = TextEditingController();
  ResourceKind _kind = ResourceKind.room;
  bool _loaded = false;
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _reload();
  }

  @override
  void dispose() {
    _name.dispose();
    _capacity.dispose();
    super.dispose();
  }

  Future<void> _reload() async {
    try {
      final list = await ref
          .read(calendarRepositoryProvider)
          .resources(includeInactive: true);
      if (mounted) setState(() => _list = list);
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _loaded = true);
    }
  }

  /// Runs a change and shows its result at once: the list is refreshed after it, but a refresh
  /// that fails keeps the changed resource in view, so that the switch shows what was saved.
  Future<void> _run(
    Future<CalendarResource> Function(CalendarRepository repo) action,
  ) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final done = await action(ref.read(calendarRepositoryProvider));
      if (mounted) {
        setState(() {
          final i = _list.indexWhere((r) => r.id == done.id);
          _list = i < 0
              ? [..._list, done]
              : [..._list.sublist(0, i), done, ..._list.sublist(i + 1)];
        });
      }
      await _reload();
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _add() => _run((repo) async {
    final made = await repo.createResource(
      ResourceInput(
        name: _name.text.trim(),
        kind: _kind,
        capacity: int.tryParse(_capacity.text.trim()),
      ),
    );
    _name.clear();
    _capacity.clear();
    return made;
  });

  Future<void> _setActive(CalendarResource r, bool active) =>
      _run((repo) => repo.updateResource(r.id, ResourcePatch(active: active)));

  String _kindName(AppLocalizations l, ResourceKind k) => switch (k) {
    ResourceKind.vehicle => l.calResourceVehicle,
    ResourceKind.equipment => l.calResourceEquipment,
    _ => l.calResourceRoom,
  };

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    return Column(
      key: const ValueKey('settings-resources-section'),
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.calResources, style: theme.textTheme.titleSmall),
        const SizedBox(height: Space.xs),
        Text(l.calResourcesHint, style: theme.textTheme.bodySmall),
        if (!_loaded)
          const Padding(
            padding: EdgeInsets.all(Space.sm),
            child: LinearProgressIndicator(),
          )
        else ...[
          for (final r in _list)
            SwitchListTile(
              key: ValueKey('settings-resource-${r.id}'),
              contentPadding: EdgeInsets.zero,
              dense: true,
              title: Text(r.name),
              subtitle: Text(
                [
                  _kindName(l, r.kind),
                  if (r.capacity case final c?) l.calResourceSeats(c),
                ].join(' · '),
              ),
              secondary: Icon(switch (r.kind) {
                ResourceKind.vehicle => AppIcons.localShipping,
                ResourceKind.equipment => AppIcons.build,
                _ => AppIcons.meetingRoom,
              }),
              value: r.active,
              onChanged: _busy ? null : (v) => _setActive(r, v),
            ),
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Expanded(
                flex: 3,
                child: TextField(
                  key: const ValueKey('settings-resource-name'),
                  enabled: !_busy,
                  controller: _name,
                  decoration: InputDecoration(labelText: l.calResourceName),
                  onChanged: (_) => setState(() {}),
                ),
              ),
              const SizedBox(width: Space.sm),
              DropdownButton<ResourceKind>(
                key: const ValueKey('settings-resource-kind'),
                value: _kind,
                onChanged: _busy
                    ? null
                    : (k) => setState(() => _kind = k ?? ResourceKind.room),
                items: [
                  for (final k in [
                    ResourceKind.room,
                    ResourceKind.vehicle,
                    ResourceKind.equipment,
                  ])
                    DropdownMenuItem(value: k, child: Text(_kindName(l, k))),
                ],
              ),
              const SizedBox(width: Space.sm),
              SizedBox(
                width: 72,
                child: TextField(
                  key: const ValueKey('settings-resource-capacity'),
                  enabled: !_busy,
                  controller: _capacity,
                  keyboardType: TextInputType.number,
                  inputFormatters: [FilteringTextInputFormatter.digitsOnly],
                  decoration: InputDecoration(labelText: l.calResourceCapacity),
                ),
              ),
            ],
          ),
          if (_error != null)
            Padding(
              padding: const EdgeInsets.only(top: Space.xs),
              child: Text(
                _error!,
                style: TextStyle(color: theme.colorScheme.error),
              ),
            ),
          const SizedBox(height: Space.sm),
          TutorialTarget(
            id: 'cal-resource-add',
            child: OutlinedButton(
              key: const ValueKey('settings-resource-add'),
              onPressed: _busy || _name.text.trim().isEmpty ? null : _add,
              child: Text(l.calResourceAdd),
            ),
          ),
        ],
      ],
    );
  }
}
