import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../app/session.dart';
import '../../auth/sign_in_session.dart';
import '../../auth/sign_in_sessions.dart';
import '../setup/setup_api.dart';

/// A provider the sign-in screen offers a button for (ADR 0053, phase 3).
class SignInOption {
  const SignInOption({required this.name, required this.provider});

  /// The display name the server gives.
  final String name;
  final SignInProvider provider;
}

/// The providers a server offers for the interactive sign-in: those with a public client id.
/// Empty when the server has none (dev mode) or cannot be asked.
final signInOptionsProvider =
    Provider<Future<List<SignInOption>> Function(String serverUrl)>((ref) {
      final make = ref.watch(setupDioProvider);
      return (url) async {
        final dio = make(url);
        try {
          final res = await dio.get<Object?>('/api/v1/auth/providers');
          final d = res.data;
          if (d is! List) return const [];
          return [
            for (final p in d)
              if (p is Map &&
                  p['client_id'] is String &&
                  '${p['client_id']}'.isNotEmpty &&
                  Uri.tryParse('${p['issuer'] ?? ''}')?.hasScheme == true)
                SignInOption(
                  name: '${p['name'] ?? p['issuer']}',
                  provider: SignInProvider(
                    issuer: Uri.parse('${p['issuer']}'),
                    clientId: p['client_id'] as String,
                    scopes: SignInProvider.parseScopes('${p['scopes'] ?? ''}'),
                    tokenUse: TokenUse.parse(p['token_use'] as String?),
                  ),
                ),
          ];
        } finally {
          dio.close();
        }
      };
    });

/// Whether this platform has the interactive sign-in (a redirect URI to listen on).
final interactiveSignInAvailableProvider = Provider<bool>(
  (ref) => signInRedirectUri() != null,
);

/// Checks a session against the server before it is stored: answers the company the server chose
/// (`GET /me`). [sessions] carries the tokens of an interactive sign-in.
final signInProbeProvider =
    Provider<Future<String> Function(Session session, SignInSessions sessions)>(
      (ref) => (session, sessions) async {
        final probe = ProviderContainer(
          overrides: [
            initialSessionProvider.overrideWithValue(session),
            signInSessionsProvider.overrideWithValue(sessions),
          ],
        );
        try {
          return (await probe.read(apiProvider).core.me()).company.id;
        } finally {
          probe.dispose();
        }
      },
    );
