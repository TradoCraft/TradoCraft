import 'package:material_ui/material_ui.dart';

import '../../api/generated/models/recurrence_scope.dart';
import '../../l10n/l10n.dart';

/// Asks which occurrences of a repeating meeting a change (or a cancellation, [cancel]) is for.
/// Null when the user backs out.
Future<RecurrenceScope?> askRecurrenceScope(
  BuildContext context, {
  required bool cancel,
}) {
  final l = context.l10n;
  return showDialog<RecurrenceScope>(
    context: context,
    builder: (ctx) => SimpleDialog(
      title: Text(l.calScopeTitle),
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(24, 0, 24, 8),
          child: Text(cancel ? l.calScopeCancel : l.calScopeChange),
        ),
        SimpleDialogOption(
          key: const ValueKey('scope-this'),
          onPressed: () => Navigator.pop(ctx, RecurrenceScope.valueThis),
          child: Text(l.calScopeThis),
        ),
        SimpleDialogOption(
          key: const ValueKey('scope-following'),
          onPressed: () => Navigator.pop(ctx, RecurrenceScope.following),
          child: Text(l.calScopeFollowing),
        ),
        SimpleDialogOption(
          key: const ValueKey('scope-all'),
          onPressed: () => Navigator.pop(ctx, RecurrenceScope.all),
          child: Text(l.calScopeAll),
        ),
      ],
    ),
  );
}
