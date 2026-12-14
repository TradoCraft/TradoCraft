import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../l10n/l10n.dart';
import 'session.dart';

/// Signs out and, when this device could not forget the sign-in, says so: the person is signed
/// out now, but the next start of the app would sign them in again.
Future<void> signOutAndWarn(BuildContext context, WidgetRef ref) async {
  final messenger = ScaffoldMessenger.maybeOf(context);
  final notForgotten = context.l10n.signOutNotForgotten;
  try {
    await ref.read(sessionProvider.notifier).signOut();
  } on StateError {
    messenger?.showSnackBar(SnackBar(content: Text(notForgotten)));
  }
}
