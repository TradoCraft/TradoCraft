import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:url_launcher/url_launcher.dart';

import '../auth/sign_in_session.dart';
import '../auth/sign_in_sessions.dart';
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
  final session = ref.read(sessionProvider);
  final signIns = ref.read(signInSessionsProvider);
  if (session.hasToken) {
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
  // A sign-in made meanwhile (to this provider too) is not this one's to end. The provider's
  // session ends first: it is started before the login page shows, so a browser sign-in begun
  // there cannot be ended by it (an expiry meanwhile reports on its own, see `api.dart`).
  final ending = identical(sessions.signInMark, started)
      ? _endInteractiveSignIn(signIns, session)
      : null;
  var forgotten = true;
  try {
    await sessions.signOut(only: started);
  } on StateError {
    forgotten = false;
  }
  if (ending != null && !await ending) forgotten = false;
  if (!forgotten) {
    messenger?.showSnackBar(SnackBar(content: Text(notForgotten)));
  }
}

/// Ends an interactive sign-in (ADR 0053) on this device: its tokens go first, then the refresh
/// token is revoked at the identity provider and its end-session page opens in the browser, so
/// the provider's own session ends too. False when the secure store did not confirm the delete.
///
/// The session's sign-out starts before the first await, so it is ordered before anything the
/// caller lets happen afterwards.
Future<bool> _endInteractiveSignIn(SignInSessions signIns, Session session) {
  final provider = session.oidc;
  if (provider == null) return Future.value(true);
  final signIn = signIns.sessionFor(session.serverUrl, provider);
  return _finishSignOut(signIn.signOut());
}

Future<bool> _finishSignOut(Future<SignOutResult> signingOut) async {
  final result = await signingOut;
  final url = result.endSessionUrl;
  if (url != null) {
    try {
      await launchUrl(url, mode: LaunchMode.externalApplication);
    } catch (_) {
      // No browser: the provider's session ends when it expires.
    }
  }
  return result.removedFromDevice;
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
  final session = ref.read(sessionProvider);
  final signIns = ref.read(signInSessionsProvider);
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
  // A sign-in made meanwhile (to this provider too) is not this one's to end. The provider's
  // session ends first: it is started before the login page shows, so a browser sign-in begun
  // there cannot be ended by it (an expiry meanwhile reports on its own, see `api.dart`).
  final ending = identical(sessions.signInMark, started)
      ? _endInteractiveSignIn(signIns, session)
      : null;
  var forgotten = true;
  try {
    await sessions.signOut(only: started);
  } on StateError {
    forgotten = false;
  }
  if (ending != null && !await ending) forgotten = false;
  if (!forgotten) {
    messenger?.showSnackBar(SnackBar(content: Text(l.signOutNotForgotten)));
  }
}
