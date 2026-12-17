import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../l10n/l10n.dart';
import 'api.dart';
import 'session.dart';

/// Signs out and, when this device could not forget the sign-in, says so: the person is signed
/// out now, but the next start of the app would sign them in again.
///
/// A token is first revoked on the server (ADR 0111), so a copy of it left behind stops working
/// too. When the server cannot be reached, this device is signed out all the same.
Future<void> signOutAndWarn(BuildContext context, WidgetRef ref) async {
  final messenger = ScaffoldMessenger.maybeOf(context);
  final notForgotten = context.l10n.signOutNotForgotten;
  // Read before the call: the page may close while it runs, and the user may switch to another
  // environment, whose session this must then leave alone.
  final sessions = ref.read(sessionProvider.notifier);
  final started = sessions.signInMark;
  if (ref.read(sessionProvider).accessToken?.isNotEmpty ?? false) {
    try {
      await ref
          .read(apiProvider)
          .core
          .signOut()
          .timeout(const Duration(seconds: 5));
    } catch (_) {
      // The token then lives until it expires, as before.
    }
  }
  try {
    await sessions.signOut(only: started);
  } on StateError {
    messenger?.showSnackBar(SnackBar(content: Text(notForgotten)));
  }
}

/// Signs out everywhere (ADR 0117): every token of this person issued until now stops working,
/// on every device, this one included. Asked first. This device is only signed out once the
/// server has done it; otherwise the person stays signed in here and is told, so they can try
/// again rather than believe their other devices are signed out.
Future<void> signOutEverywhereAndWarn(
  BuildContext context,
  WidgetRef ref,
) async {
  final l = context.l10n;
  final messenger = ScaffoldMessenger.maybeOf(context);
  final sure = await showDialog<bool>(
    context: context,
    builder: (context) => AlertDialog(
      title: Text(l.signOutEverywhere),
      content: Text(l.signOutEverywhereBody),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context, false),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('sign-out-everywhere-confirm'),
          onPressed: () => Navigator.pop(context, true),
          child: Text(l.signOutEverywhere),
        ),
      ],
    ),
  );
  if (sure != true) return;
  // Read now: the user may switch to another environment meanwhile, whose session this must
  // leave alone.
  final sessions = ref.read(sessionProvider.notifier);
  final started = sessions.signInMark;
  try {
    await ref
        .read(apiProvider)
        .core
        .signOutEverywhere()
        .timeout(const Duration(seconds: 10));
  } catch (e) {
    messenger?.showSnackBar(
      SnackBar(content: Text(l.signOutEverywhereFailed(errorMessage(e)))),
    );
    return;
  }
  try {
    await sessions.signOut(only: started);
  } on StateError {
    messenger?.showSnackBar(SnackBar(content: Text(l.signOutNotForgotten)));
  }
}
