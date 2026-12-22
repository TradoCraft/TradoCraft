import 'package:material_ui/material_ui.dart';

import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import 'calendar_zone.dart';

/// A time-zone field: shows the chosen IANA zone and opens a searchable list to pick another.
/// With [emptyLabel] the list starts with that choice, which leaves the field empty.
class ZoneField extends StatelessWidget {
  const ZoneField({
    super.key,
    required this.controller,
    required this.label,
    this.helperText,
    this.emptyLabel,
    this.onChanged,
  });

  final TextEditingController controller;
  final String label;
  final String? helperText;
  final String? emptyLabel;
  final VoidCallback? onChanged;

  Future<void> _pick(BuildContext context) async {
    final picked = await showZonePicker(
      context,
      current: controller.text.trim(),
      emptyLabel: emptyLabel,
    );
    if (picked == null) return;
    controller.text = picked;
    onChanged?.call();
  }

  @override
  Widget build(BuildContext context) {
    return TextField(
      controller: controller,
      readOnly: true,
      onTap: () => _pick(context),
      decoration: InputDecoration(
        labelText: label,
        hintText: emptyLabel,
        helperText: helperText,
        helperMaxLines: 2,
        suffixIcon: const Icon(AppIcons.expandMore),
      ),
    );
  }
}

/// Lets the user pick a zone: the zone's name, `''` for [emptyLabel], null when closed.
Future<String?> showZonePicker(
  BuildContext context, {
  String current = '',
  String? emptyLabel,
}) {
  return showDialog<String>(
    context: context,
    builder: (_) => _ZonePicker(current: current, emptyLabel: emptyLabel),
  );
}

/// Whether [zone] matches what was typed: any order of words, `_` read as a space.
bool zoneMatches(String zone, String query) {
  final hay = zone.toLowerCase().replaceAll('_', ' ');
  return query
      .toLowerCase()
      .split(RegExp(r'\s+'))
      .where((w) => w.isNotEmpty)
      .every(hay.contains);
}

class _ZonePicker extends StatefulWidget {
  const _ZonePicker({required this.current, required this.emptyLabel});
  final String current;
  final String? emptyLabel;

  @override
  State<_ZonePicker> createState() => _ZonePickerState();
}

class _ZonePickerState extends State<_ZonePicker> {
  final _search = TextEditingController();
  final List<String> _all = zoneNames();

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final q = _search.text.trim();
    final shown = [
      for (final z in _all)
        if (zoneMatches(z, q)) z,
    ];
    final empty = widget.emptyLabel;
    return AlertDialog(
      title: Text(l.calZonePick),
      content: SizedBox(
        width: 420,
        height: 460,
        child: Column(
          children: [
            TextField(
              key: const ValueKey('zone-search'),
              controller: _search,
              autofocus: true,
              decoration: InputDecoration(
                prefixIcon: const Icon(AppIcons.search),
                hintText: l.calZoneSearch,
              ),
              onChanged: (_) => setState(() {}),
            ),
            const SizedBox(height: Space.sm),
            if (empty != null && q.isEmpty)
              ListTile(
                key: const ValueKey('zone-none'),
                dense: true,
                title: Text(empty),
                selected: widget.current.isEmpty,
                trailing: widget.current.isEmpty
                    ? const Icon(AppIcons.check)
                    : null,
                onTap: () => Navigator.pop(context, ''),
              ),
            Expanded(
              child: shown.isEmpty
                  ? Center(child: Text(l.calZoneNoMatch))
                  : ListView.builder(
                      itemCount: shown.length,
                      itemExtent: 44,
                      itemBuilder: (context, i) {
                        final z = shown[i];
                        final on = z == widget.current;
                        return ListTile(
                          key: ValueKey('zone-$z'),
                          dense: true,
                          selected: on,
                          title: Text(z.replaceAll('_', ' ')),
                          trailing: Text(
                            zoneOffsetLabel(z),
                            style: theme.textTheme.labelSmall,
                          ),
                          onTap: () => Navigator.pop(context, z),
                        );
                      },
                    ),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
      ],
    );
  }
}
