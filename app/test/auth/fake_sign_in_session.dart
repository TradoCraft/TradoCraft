import 'dart:async';

import 'package:tradocraft_app/auth/sign_in_session.dart';

/// A [SignInSession] the test drives: [signIn] waits until [finish] or [fail] (or a cancel), and
/// [bearerToken] answers from [tokens] in turn, or throws [bearerError].
class FakeSignInSession implements SignInSession {
  FakeSignInSession({this.url});

  /// The authorization URL [signIn] reports.
  final Uri? url;

  final _states = StreamController<SignInState>.broadcast();
  SignInState _state = const SignedOut();
  Completer<void>? _flow;

  /// How often [signIn] was called.
  int signIns = 0;

  final List<String> tokens = [];
  Object? bearerError;
  final List<bool> bearerCalls = [];
  int signOuts = 0;

  void _set(SignInState s) {
    _state = s;
    _states.add(s);
  }

  @override
  SignInState get state => _state;

  @override
  Stream<SignInState> get states => _states.stream;

  @override
  Future<void> restore() async {}

  @override
  Future<void> signIn({required Future<bool> Function(Uri url) present}) async {
    signIns++;
    final flow = _flow = Completer<void>();
    _set(const SigningIn(null));
    await Future<void>.delayed(Duration.zero);
    if (url != null) {
      _set(SigningIn(url));
      // Like the real flow: opening the browser does not hold up the wait.
      unawaited(present(url!).then((_) {}, onError: (Object _) {}));
    }
    return flow.future;
  }

  void finish(String subject) {
    _set(SignedIn(subject: subject));
    _flow?.complete();
  }

  void fail(SignInFailure failure) {
    _set(const SignedOut());
    _flow?.completeError(SignInException(failure));
  }

  @override
  void cancelSignIn() {
    final flow = _flow;
    if (flow == null || flow.isCompleted) return;
    fail(SignInFailure.cancelled);
  }

  @override
  Future<String> bearerToken({
    Duration minValidity = const Duration(seconds: 120),
    bool forceRefresh = false,
  }) async {
    bearerCalls.add(forceRefresh);
    final e = bearerError;
    if (e != null) throw e;
    return tokens.length > 1 ? tokens.removeAt(0) : tokens.single;
  }

  @override
  Future<SignOutResult> signOut() async {
    signOuts++;
    _set(const SignedOut());
    return const SignOutResult();
  }

  @override
  Future<void> dispose() => _states.close();
}
