import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../api/generated/export.dart';
import '../auth/bearer_interceptor.dart';
import '../auth/sign_in_session.dart';
import '../auth/sign_in_sessions.dart';
import '../features/tutorial/api_events.dart';
import 'session.dart';
import '../l10n/l10n.dart' show companyLanguagesOf, setContentLanguages;

// The generated import-column model `Column` would shadow Flutter's `Column` widget in every file
// that imports this barrel; import it from api/generated/models/column.dart (prefixed) where needed.
export '../api/generated/export.dart';

final Provider<Dio> dioProvider = Provider<Dio>((ref) {
  final session = ref.watch(sessionProvider);
  final dio = Dio(
    BaseOptions(
      baseUrl: session.serverUrl,
      headers: session.headers,
      connectTimeout: const Duration(seconds: 10),
      receiveTimeout: const Duration(seconds: 60),
      // The headers carry the bearer token: a redirect (say to http://) must not take it along.
      // The API never redirects, so a 3xx is an error.
      followRedirects: false,
      maxRedirects: 0,
    ),
  );
  final container = ref.container;
  // The token of an interactive sign-in (ADR 0053), renewed as needed.
  if (session.oidc != null) {
    dio.interceptors.add(
      BearerInterceptor(
        session,
        ref.read(signInSessionsProvider),
        dio,
        onSignedOut: (built, cause) {
          // Only if that sign-in is still the current one.
          final now = container.read(sessionProvider);
          if (now.serverUrl != built.serverUrl ||
              now.credentialKey != built.credentialKey) {
            return;
          }
          container.read(signedOutCauseProvider.notifier).set(cause);
          // The session already dropped its tokens; signing it out again (before the login page
          // shows, so no new sign-in is touched) tells whether the device confirmed that.
          final notice = container.read(notForgottenNoticeProvider);
          final confirming = container
              .read(signInSessionsProvider)
              .sessionFor(built.serverUrl, built.oidc!)
              .signOut();
          unawaited(
            confirming.then(
              (r) => notice.value = notice.value || !r.removedFromDevice,
              onError: (Object _) => notice.value = true,
            ),
          );
          container.read(sessionProvider.notifier).signOut().catchError((_) {});
        },
      ),
    );
  }
  // A client kept by an open screen still names the company pinned after it was made.
  dio.interceptors.add(
    CompanyPinInterceptor(
      session,
      () => container.read(sessionProvider),
      pinned: () async {
        await container.read(meProvider.future);
        // `meProvider` pins in a microtask after it answers.
        await Future<void>.delayed(Duration.zero);
      },
    ),
  );
  // Tells the tutorial which calls finished; silent unless a mission is running.
  dio.interceptors.add(
    ApiEventInterceptor(
      ref.read(apiEventBusProvider),
      scope: tutorialSessionId(session),
    ),
  );
  return dio;
});

/// Typed client generated from the backend's OpenAPI document.
final Provider<TradocraftApi> apiProvider = Provider<TradocraftApi>(
  (ref) => TradocraftApi(ref.watch(dioProvider)),
);

final FutureProvider<Me> meProvider = FutureProvider<Me>((ref) async {
  final me = await ref.watch(apiProvider).core.me();
  // Language pickers offer the company's content languages (ADR 0101).
  setContentLanguages(companyLanguagesOf(me.company));
  // Keep the company the server chose for a first request, so a later deactivation of it is
  // rejected instead of redirecting writes to another company.
  if (ref.read(sessionProvider).companyId == null) {
    Future.microtask(() {
      if (ref.mounted) {
        ref.read(sessionProvider.notifier).pinCompany(me.company.id);
      }
    });
  }
  return me;
});

/// Whether the signed-in user holds [permission]. False while `me` is loading or failed, so
/// controls guarded by it stay hidden until the server has answered. Watches [meProvider].
bool can(WidgetRef ref, String permission) =>
    ref.watch(meProvider).value?.permissions.contains(permission) ?? false;

/// Power grids, optionally of one country (ISO alpha-2; empty = all).
final powerGridsProvider = FutureProvider.autoDispose
    .family<List<PowerGrid>, String>(
      (ref, country) => ref
          .watch(apiProvider)
          .products
          .listPowerGrids(country: country.isEmpty ? null : country),
    );

final priceZonesProvider = FutureProvider<List<PriceZone>>(
  (ref) => ref.watch(apiProvider).products.listPriceZones(),
);

final vatRatesProvider = FutureProvider<List<CountryVatRate>>(
  (ref) => ref.watch(apiProvider).core.listVatRates(),
);

const _euVatCountries = <String>{
  'AT',
  'BE',
  'BG',
  'CY',
  'CZ',
  'DE',
  'DK',
  'EE',
  'EL',
  'ES',
  'FI',
  'FR',
  'GR',
  'HR',
  'HU',
  'IE',
  'IT',
  'LT',
  'LU',
  'LV',
  'MT',
  'NL',
  'PL',
  'PT',
  'RO',
  'SE',
  'SI',
  'SK',
  'XI',
};

/// Whether [countryCode] is in the EU VAT area (EU-27 plus XI).
bool isEuVatCountry(String countryCode) =>
    _euVatCountries.contains(countryCode.trim().toUpperCase());

/// Mirrors backend `tradocraft_core::vat::default_vat_regime`.
String deriveDefaultVatRegime({
  required String companyCountry,
  required String customerCountry,
  required String? vatNumber,
}) {
  final co = companyCountry.trim().toUpperCase();
  final cu = customerCountry.trim().toUpperCase();
  if (co == cu) return 'domestic';
  final hasVat = vatNumber != null && vatNumber.trim().isNotEmpty;
  if (isEuVatCountry(co) && isEuVatCountry(cu)) {
    return hasVat ? 'intra_eu' : 'domestic';
  }
  return 'outside_eu';
}

/// Resolves the active rate for a country + category on [asOf] from loaded rules.
String? resolveCountryCategoryRate(
  List<CountryVatRate> rules, {
  required String countryCode,
  required String category,
  DateTime? asOf,
}) {
  final date = asOf ?? DateTime.now();
  final day = DateTime(date.year, date.month, date.day);
  final cc = countryCode.trim().toUpperCase();
  final active = rules.where((r) {
    if (r.countryCode.toUpperCase() != cc) return false;
    final start = DateTime(
      r.startDate.year,
      r.startDate.month,
      r.startDate.day,
    );
    final end = r.endDate == null
        ? null
        : DateTime(r.endDate!.year, r.endDate!.month, r.endDate!.day);
    return !start.isAfter(day) && (end == null || !day.isAfter(end));
  }).toList()..sort((a, b) => b.startDate.compareTo(a.startDate));
  String? findCat(String cat) {
    for (final r in active) {
      if (r.category == cat) return r.rate;
    }
    return null;
  }

  return switch (category) {
    'zero' => findCat('zero') ?? '0',
    'reduced' => findCat('reduced') ?? findCat('standard'),
    'intermediate' => findCat('intermediate') ?? findCat('standard'),
    _ => findCat('standard'),
  };
}

/// The stable `code` the API adds to errors a client must tell apart (null when absent).
String? errorCode(Object error) {
  if (error is DioException) {
    final data = error.response?.data;
    if (data is Map && data['code'] is String) return data['code'] as String;
  }
  return null;
}

/// The HTTP status of a failed API call (null for other errors, e.g. no connection). A detail
/// screen uses it to tell "this record is gone" (404) from other failures.
int? errorStatus(Object error) =>
    error is DioException ? error.response?.statusCode : null;

/// Turns API errors into a sentence for the user (the server sends `{error, message}`).
String errorMessage(Object error) {
  if (error is DioException && error.error is IdentityProviderUnreachable) {
    return 'Cannot reach the identity provider to renew the sign-in. Try again in a moment.';
  }
  if (error is DioException && error.error is SignedOutException) {
    return 'The sign-in has ended. Sign in again.';
  }
  if (error is DioException) {
    var data = error.response?.data;
    // A file asked for as bytes brings the server's `{error, message}` as bytes too.
    if (data is List<int>) {
      try {
        data = jsonDecode(utf8.decode(data));
      } on FormatException {
        // Not the API's error body: the general sentence below.
      }
    }
    if (data is Map && data['message'] is String) {
      return data['message'] as String;
    }
    if (error.response == null) {
      return 'Cannot reach the server (${error.message ?? error.type.name}).';
    }
    return 'Server error ${error.response?.statusCode}.';
  }
  return error.toString();
}

/// Downloads a file produced by the API (a PDF, a CSV, a spreadsheet).
Future<List<int>> downloadBytes(
  Dio dio,
  String path, {
  Map<String, dynamic>? queryParameters,
}) async {
  final res = await dio.get<List<int>>(
    path,
    queryParameters: queryParameters,
    options: Options(responseType: ResponseType.bytes),
  );
  return res.data ?? const [];
}

/// Sends the company pinned to the session at the moment a request goes out, not when the
/// client was made: a screen that took its client before `/me` pinned the company would
/// otherwise send no `X-Company-Id`, and the server could pick another company for its write.
/// Only a company pinned for the client's own sign-in counts, so a client from an earlier
/// session never takes a later one's company. A write with no such company waits for [pinned]
/// (the first `/me`) while its sign-in is still current, and is refused, not sent, if there is
/// still none; reads, including `/me` itself, go out at once.
class CompanyPinInterceptor extends Interceptor {
  CompanyPinInterceptor(this.built, this.current, {this.pinned});

  final Session built;
  final Session Function() current;

  /// Completes once `/me` has answered and the session is pinned; null when nothing waits.
  final Future<void> Function()? pinned;

  static const _reads = {'GET', 'HEAD', 'OPTIONS'};

  @override
  Future<void> onRequest(
    RequestOptions options,
    RequestInterceptorHandler handler,
  ) async {
    if (built.companyId == null && built.isSignedIn) {
      var company = _company();
      if (company == null && !_reads.contains(options.method.toUpperCase())) {
        if (pinned != null && _sameSignIn(_now())) {
          try {
            await pinned!();
          } catch (_) {
            // `/me` failed: no company is known, so the write is not sent at all.
          }
          company = _company();
        }
        if (company == null) {
          // No company for this sign-in (or the session has moved on): the server would
          // pick one for an unpinned write, so it is not sent.
          handler.reject(
            DioException(
              requestOptions: options,
              type: DioExceptionType.cancel,
              error: StateError('no company is selected for this session'),
            ),
          );
          return;
        }
      }
      if (company != null) {
        options.headers['X-Company-Id'] = company;
      }
    }
    handler.next(options);
  }

  /// The company pinned for this client's sign-in, if the current session is still it.
  String? _company() {
    final now = _now();
    return _sameSignIn(now) ? now!.companyId : null;
  }

  bool _sameSignIn(Session? now) =>
      now != null &&
      now.serverUrl == built.serverUrl &&
      now.devUser == built.devUser &&
      now.credentialKey == built.credentialKey;

  Session? _now() {
    try {
      return current();
    } catch (_) {
      // The provider container is gone; keep the request as it was made.
      return null;
    }
  }
}
