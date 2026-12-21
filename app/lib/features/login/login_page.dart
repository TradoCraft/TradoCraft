import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../app/api.dart';
import '../../app/brand.dart';
import '../../app/environment_ui.dart';
import '../../app/profile.dart';
import '../../app/session.dart';
import '../../auth/sign_in_session.dart';
import '../../auth/sign_in_sessions.dart';
import '../field/offline/kv_store.dart';
import '../setup/setup_api.dart';
import 'sign_in_providers.dart';
import '../../l10n/l10n.dart';

/// Seeded demo users (SEED_DEV_DATA=true), one per role, for quick switching in dev mode.
const _demoUsers = [
  'admin',
  'sales',
  'manager',
  'support',
  'production',
  'viewer',
];

class LoginPage extends ConsumerStatefulWidget {
  const LoginPage({super.key});

  @override
  ConsumerState<LoginPage> createState() => _LoginPageState();
}

class _LoginPageState extends ConsumerState<LoginPage> {
  late final _server = TextEditingController(
    text: ref.read(sessionProvider).serverUrl,
  );
  final _user = TextEditingController(text: 'sales@example.com');
  final _token = TextEditingController();
  bool _useToken = false;
  bool _busy = false;

  /// The tokens of a sign-in the server refused could not be removed from this device; the next
  /// sign-in replaces them.
  bool _removalFailed = false;
  String? _error;

  /// Whether the server in the address field has no company yet (offers the setup wizard).
  bool _needsSetup = false;

  /// The identity providers the server in the address field offers for the interactive sign-in.
  List<SignInOption> _options = const [];

  /// The interactive sign-in waiting for the browser, if any.
  SignInSession? _pending;

  /// The authorization URL of [_pending], once known, for "Copy link".
  Uri? _pendingUrl;
  StreamSubscription<SignInState>? _pendingStates;

  /// Counts interactive sign-ins and their cancels (also by leaving the page): an attempt goes on
  /// only while its number is current, also after the browser part, while the server is asked.
  int _attempt = 0;

  /// The address [_needsSetup] was asked for, so a late answer for another address is ignored.
  String? _setupAskedFor;

  /// Pending timer of the debounced setup check.
  Timer? _setupDebounce;

  /// Counts address edits and setup checks; an answer counts only while its number is current,
  /// so a slow answer for an earlier address (even one typed again later) is dropped.
  int _setupGeneration = 0;

  /// The address was edited: the earlier answer no longer applies, so the offer goes away and the
  /// new address is asked after a short pause. A late answer for an older address is ignored.
  void _serverEdited(String _) {
    _setupDebounce?.cancel();
    _setupAskedFor = null;
    _setupGeneration++;
    if (_needsSetup || _options.isNotEmpty) {
      setState(() {
        _needsSetup = false;
        _options = const [];
      });
    }
    _setupDebounce = Timer(const Duration(milliseconds: 500), _checkSetup);
  }

  @override
  void dispose() {
    _setupDebounce?.cancel();
    _pendingStates?.cancel();
    // Leaving the page (another environment, a closed window) ends a sign-in still waiting.
    _cancelPending();
    super.dispose();
  }

  /// Asks the server in the address field whether it needs setting up, and which identity
  /// providers it offers. Failures (unreachable, not a TradoCraft server) just mean no offer.
  Future<void> _checkSetup() async {
    final url = _server.text.trim();
    _setupAskedFor = url;
    final generation = ++_setupGeneration;
    final status = ref.read(setupStatusProvider);
    final listOptions = ref.read(interactiveSignInAvailableProvider)
        ? ref.read(signInOptionsProvider)
        : null;
    var needs = false;
    var options = const <SignInOption>[];
    if (url.isNotEmpty) {
      Future<bool> askNeeds() async {
        try {
          return (await status(url)).needsSetup;
        } catch (_) {
          return false;
        }
      }

      Future<List<SignInOption>> askOptions() async {
        if (listOptions == null) return const [];
        try {
          return await listOptions(url);
        } catch (_) {
          return const [];
        }
      }

      final (n, o) = await (askNeeds(), askOptions()).wait;
      needs = n;
      options = o;
    }
    if (mounted && generation == _setupGeneration && _setupAskedFor == url) {
      setState(() {
        _needsSetup = needs;
        _options = options;
      });
    }
  }

  @override
  void initState() {
    super.initState();
    _checkSetup();
    // A named profile remembers who signed in last, so a window per role opens ready to go.
    if (ref.read(profileProvider) != null) {
      ref.read(kvStoreProvider).get(SessionStore.lastDevUserKey).then((u) {
        if (u != null && u.isNotEmpty && mounted && !_userEdited) {
          _user.text = u;
        }
      }, onError: (Object _) {});
    }
  }

  /// Set by typing in the field (not by assigning [_user]'s text), so a remembered user never
  /// overwrites what the person typed, even when they typed the default back.
  bool _userEdited = false;

  Future<void> _signIn() async {
    var session = Session(
      serverUrl: _server.text.trim(),
      devUser: _useToken ? null : _user.text.trim(),
      accessToken: _useToken ? _token.text.trim() : null,
    );
    // A token is a secret: never send it in clear text to another computer (same rule as the
    // setup token).
    if (_useToken && !isSecureServerUrl(session.serverUrl)) {
      setState(() => _error = context.l10n.loginErrInsecure);
      return;
    }
    setState(() {
      _busy = true;
      _error = null;
    });
    final probe = ref.read(signInProbeProvider);
    final sessions = ref.read(signInSessionsProvider);
    final notifier = ref.read(sessionProvider.notifier);
    final cause = ref.read(signedOutCauseProvider.notifier);
    try {
      // Verify the credentials before storing them, and pin the company the server chose; later
      // requests name it explicitly.
      session = session.withCompany(await probe(session, sessions));
      cause.set(null);
      await notifier.signIn(session);
    } catch (e) {
      // Signing in publishes the session before storing it, so the router may already have left
      // this page when the storing fails.
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  /// The interactive sign-in with [option] (ADR 0053): the browser opens the provider's page, this
  /// page waits with Cancel and Copy link, then the server is asked who signed in.
  Future<void> _signInWith(SignInOption option) async {
    final server = _server.text.trim();
    final l10n = context.l10n;
    // The tokens go to the server with every request: same rule as a pasted token.
    if (!isSecureServerUrl(server)) {
      setState(() => _error = l10n.signInErrInsecure);
      return;
    }
    final sessions = ref.read(signInSessionsProvider);
    final probe = ref.read(signInProbeProvider);
    final notifier = ref.read(sessionProvider.notifier);
    final cause = ref.read(signedOutCauseProvider.notifier);
    final signIn = sessions.sessionFor(server, option.provider);
    final attempt = ++_attempt;
    final notForgotten = ref.read(notForgottenNoticeProvider);
    setState(() {
      _busy = true;
      _error = null;
      _removalFailed = false;
      _pending = signIn;
      _pendingUrl = null;
    });
    _pendingStates = signIn.states.listen((s) {
      if (s is SigningIn && mounted) setState(() => _pendingUrl = s.url);
    });
    try {
      await signIn.signIn(present: _openBrowser);
      final state = signIn.state;
      if (state is! SignedIn || attempt != _attempt) {
        if (state is SignedIn) await _forget(signIn);
        throw const SignInException(SignInFailure.cancelled);
      }
      sessions.markRestored(server, option.provider);
      var session = Session(
        serverUrl: server,
        oidc: option.provider,
        oidcSubject: state.subject,
      );
      try {
        session = session.withCompany(await probe(session, sessions));
      } catch (e) {
        // The server did not accept this person: keep no tokens for them on the device.
        if (!await _forget(signIn) && mounted) {
          setState(() => _removalFailed = true);
        }
        rethrow;
      }
      // Cancelled (or the page left) while the server was asked: nobody is signed in.
      if (attempt != _attempt) {
        await _forget(signIn);
        throw const SignInException(SignInFailure.cancelled);
      }
      cause.set(null);
      notForgotten.value = false;
      await notifier.signIn(session);
    } on SignInException catch (e) {
      final text = switch (e.failure) {
        SignInFailure.cancelled => null,
        SignInFailure.noBrowserAnswer => l10n.signInErrNoBrowserAnswer,
        SignInFailure.rejected => l10n.signInErrRejected,
        SignInFailure.unreachable => l10n.signInErrUnreachable,
      };
      if (mounted) setState(() => _error = text);
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      unawaited(_pendingStates?.cancel());
      _pendingStates = null;
      if (mounted) {
        setState(() {
          _busy = false;
          _pending = null;
          _pendingUrl = null;
        });
      }
    }
  }

  /// Ends the browser wait of the current attempt and makes it stop at its next step.
  void _cancelPending() {
    _attempt++;
    _pending?.cancelSignIn();
  }

  /// Drops the tokens of an attempt that does not go on; false when the device did not confirm.
  static Future<bool> _forget(SignInSession signIn) => signIn.signOut().then(
    (r) => r.removedFromDevice,
    onError: (Object _) => false,
  );

  /// Opens [url] in the system browser; false when none opened (the page then offers the link).
  static Future<bool> _openBrowser(Uri url) async {
    try {
      return await launchUrl(url, mode: LaunchMode.externalApplication);
    } catch (_) {
      return false;
    }
  }

  Future<void> _copyLink() async {
    final url = _pendingUrl;
    if (url == null) return;
    final messenger = ScaffoldMessenger.of(context);
    final copied = context.l10n.signInLinkCopied;
    await Clipboard.setData(ClipboardData(text: '$url'));
    messenger.showSnackBar(SnackBar(content: Text(copied)));
  }

  /// The interactive sign-in: a button per provider, or the panel waiting for the browser.
  List<Widget> _interactive(BuildContext context) {
    final pending = _pending;
    if (pending != null) {
      return [
        const SizedBox(height: 16),
        Row(
          children: [
            const SizedBox.square(
              dimension: 20,
              child: CircularProgressIndicator(strokeWidth: 2),
            ),
            const SizedBox(width: 12),
            Expanded(child: Text(context.l10n.signInWaiting)),
          ],
        ),
        const SizedBox(height: 8),
        Text(
          context.l10n.signInNoBrowserHint,
          style: Theme.of(context).textTheme.bodySmall,
        ),
        const SizedBox(height: 8),
        Row(
          mainAxisAlignment: MainAxisAlignment.end,
          children: [
            TextButton.icon(
              key: const ValueKey('login-copy-link'),
              icon: const Icon(Icons.link),
              label: Text(context.l10n.signInCopyLink),
              onPressed: _pendingUrl == null ? null : _copyLink,
            ),
            const SizedBox(width: 8),
            OutlinedButton(
              key: const ValueKey('login-cancel-sign-in'),
              onPressed: _cancelPending,
              child: Text(context.l10n.cancel),
            ),
          ],
        ),
      ];
    }
    if (_options.isEmpty) return const [];
    return [
      const SizedBox(height: 16),
      for (final o in _options) ...[
        FilledButton.icon(
          icon: const Icon(Icons.login),
          label: Text(context.l10n.signInWith(o.name)),
          onPressed: _busy ? null : () => _signInWith(o),
        ),
        const SizedBox(height: 8),
      ],
      Row(
        children: [
          const Expanded(child: Divider()),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 8),
            child: Text(context.l10n.signInOrOther),
          ),
          const Expanded(child: Divider()),
        ],
      ),
    ];
  }

  @override
  Widget build(BuildContext context) {
    // Another environment chosen in the switcher: show its address.
    ref.listen(sessionProvider, (_, s) {
      _server.text = s.serverUrl;
      _checkSetup();
    });
    return Scaffold(
      body: Column(
        children: [
          const EnvironmentBanner(),
          Expanded(child: _form(context)),
        ],
      ),
    );
  }

  Widget _form(BuildContext context) {
    return Center(
      // Scrolls in short windows, so the sign-in button stays reachable.
      child: SingleChildScrollView(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 420),
          child: Card(
            child: Padding(
              padding: const EdgeInsets.all(24),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text(
                    brandName,
                    style: Theme.of(context).textTheme.headlineMedium,
                  ),
                  const SizedBox(height: 24),
                  TextField(
                    controller: _server,
                    decoration: InputDecoration(labelText: context.l10n.server),
                    onChanged: _serverEdited,
                    onSubmitted: (_) => _checkSetup(),
                  ),
                  if (ref.watch(signedOutCauseProvider) ==
                      SignedOutCause.expired) ...[
                    const SizedBox(height: 12),
                    Text(
                      context.l10n.signInExpired,
                      key: const ValueKey('login-expired'),
                    ),
                  ],
                  ValueListenableBuilder<bool>(
                    valueListenable: ref.watch(memoryFallbackNoticeProvider),
                    builder: (context, memoryOnly, _) => memoryOnly
                        ? Padding(
                            padding: const EdgeInsets.only(top: 12),
                            child: Text(
                              context.l10n.signInMemoryOnly,
                              style: Theme.of(context).textTheme.bodySmall,
                            ),
                          )
                        : const SizedBox.shrink(),
                  ),
                  ValueListenableBuilder<bool>(
                    valueListenable: ref.watch(notForgottenNoticeProvider),
                    builder: (context, notForgotten, _) =>
                        notForgotten || _removalFailed
                        ? Padding(
                            padding: const EdgeInsets.only(top: 12),
                            child: Text(
                              context.l10n.signOutNotForgotten,
                              key: const ValueKey('login-not-forgotten'),
                            ),
                          )
                        : const SizedBox.shrink(),
                  ),
                  ..._interactive(context),
                  SizedBox(height: 12),
                  SegmentedButton<bool>(
                    segments: [
                      ButtonSegment(
                        value: false,
                        label: Text(context.l10n.developmentUser),
                      ),
                      ButtonSegment(
                        value: true,
                        label: Text(context.l10n.accessToken),
                      ),
                    ],
                    selected: {_useToken},
                    onSelectionChanged: (s) =>
                        setState(() => _useToken = s.first),
                  ),
                  const SizedBox(height: 12),
                  if (_useToken)
                    TextField(
                      controller: _token,
                      obscureText: true,
                      decoration: InputDecoration(
                        labelText: context.l10n.oidcAccessToken,
                      ),
                    )
                  else
                    TextField(
                      controller: _user,
                      onChanged: (_) => _userEdited = true,
                      decoration: InputDecoration(
                        labelText: context.l10n.email,
                        helperText: context.l10n.devModeHelp,
                      ),
                      onSubmitted: (_) => _signIn(),
                    ),
                  if (!_useToken) ...[
                    const SizedBox(height: 12),
                    Wrap(
                      spacing: 8,
                      runSpacing: 4,
                      children: [
                        for (final u in _demoUsers)
                          ActionChip(
                            label: Text(u),
                            onPressed: _busy
                                ? null
                                : () {
                                    // Keeps a remembered user from replacing this choice.
                                    _userEdited = true;
                                    _user.text = '$u@example.com';
                                    _signIn();
                                  },
                          ),
                      ],
                    ),
                  ],
                  if (_error != null) ...[
                    const SizedBox(height: 12),
                    Text(
                      _error!,
                      style: TextStyle(
                        color: Theme.of(context).colorScheme.error,
                      ),
                    ),
                  ],
                  const SizedBox(height: 20),
                  FilledButton(
                    onPressed: _busy ? null : _signIn,
                    child: Text(context.l10n.signIn),
                  ),
                  if (_needsSetup) ...[
                    const SizedBox(height: 8),
                    Text(
                      context.l10n.setupOfferHint,
                      textAlign: TextAlign.center,
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                    OutlinedButton.icon(
                      key: const ValueKey('login-setup'),
                      icon: const Icon(Icons.add_business),
                      label: Text(context.l10n.setupOffer),
                      onPressed: _busy
                          ? null
                          : () => context.go(
                              '/setup?server=${Uri.encodeQueryComponent(_server.text.trim())}',
                            ),
                    ),
                  ],
                  const SizedBox(height: 8),
                  TextButton.icon(
                    key: const ValueKey('login-environments'),
                    icon: const Icon(Icons.swap_horiz),
                    label: Text(context.l10n.envSwitcherTitle),
                    onPressed: _busy
                        ? null
                        : () => showEnvironmentSwitcher(context),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
