import 'package:material_ui/material_ui.dart';

import '../l10n/l10n.dart';
import 'app_icons.dart';
import 'format.dart';

/// The delivery date of an order or quotation line. A line without its own date shows what it
/// follows ([inherited], muted). With [onChanged] the date can be picked and taken away again.
class LineDateField extends StatelessWidget {
  /// Shows [value], or [inherited] when the line has no date of its own.
  const LineDateField({
    super.key,
    required this.value,
    required this.inherited,
    this.onChanged,
  });

  /// The date of the line itself.
  final DateTime? value;

  /// Shown when there is no [value]: the date, or a description, of what the line follows.
  final String inherited;

  /// Called with the picked date, or null when it is taken away. Null: read-only.
  final ValueChanged<DateTime?>? onChanged;

  Future<void> _pick(BuildContext context) async {
    final first = DateTime(2000);
    final last = DateTime(2100);
    final now = DateTime.now();
    final start = value ?? DateTime(now.year, now.month, now.day);
    final picked = await showDatePicker(
      context: context,
      initialDate: start,
      // A stored date may lie outside the usual range; the picker asserts on that.
      firstDate: start.isBefore(first) ? start : first,
      lastDate: start.isAfter(last) ? start : last,
    );
    if (picked != null && context.mounted) onChanged?.call(picked);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final text = Text(
      value == null ? inherited : date(value),
      overflow: TextOverflow.ellipsis,
      style: value == null
          ? TextStyle(color: theme.colorScheme.onSurfaceVariant)
          : null,
    );
    if (onChanged == null) return text;
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Flexible(
          child: TextButton.icon(
            onPressed: () => _pick(context),
            icon: const Icon(AppIcons.editCalendar, size: 18),
            label: text,
          ),
        ),
        if (value != null)
          IconButton(
            tooltip: l.lineDeliveryClear,
            onPressed: () => onChanged!(null),
            icon: const Icon(AppIcons.close, size: 18),
          ),
      ],
    );
  }
}
