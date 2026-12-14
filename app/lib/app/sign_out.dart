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
  final started = ref.read(sessionProvider);
  if (started.accessToken?.isNotEmpty ?? false) {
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
