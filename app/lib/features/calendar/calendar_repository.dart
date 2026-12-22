import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';

/// The calendar endpoints (ADR 0124) over the generated client (ADR 0078 pattern). Errors pass
/// through unchanged.
class CalendarRepository {
  const CalendarRepository(this._c);
  final CalendarClient _c;

  static String? _csv(Iterable<String> ids) =>
      ids.isEmpty ? null : ids.join(',');

  /// What is on the calendar of the people and teams, from `from` (inclusive) to `to`.
  Future<Agenda> agenda(
    DateTime from,
    DateTime to, {
    Iterable<String> users = const [],
    Iterable<String> teams = const [],
  }) => _c.calendarAgenda(
    from: from.toUtc(),
    to: to.toUtc(),
    users: _csv(users),
    teams: _csv(teams),
  );

  Future<CalendarDirectory> directory() => _c.calendarDirectory();

  Future<CalendarEvent> event(String id, {DateTime? occurrence}) =>
      _c.calendarEventGet(id: id, occurrence: occurrence?.toUtc());

  Future<CalendarEvent> create(EventInput input) =>
      _c.calendarEventCreate(body: input);

  Future<CalendarEvent> update(
    String id,
    EventPatch patch, {
    RecurrenceScope? scope,
    DateTime? occurrence,
  }) => _c.calendarEventPatch(
    id: id,
    body: patch,
    scope: scope,
    occurrence: occurrence?.toUtc(),
  );

  Future<void> cancel(
    String id, {
    RecurrenceScope? scope,
    DateTime? occurrence,
  }) => _c.calendarEventCancel(
    id: id,
    scope: scope,
    occurrence: occurrence?.toUtc(),
  );

  Future<CalendarEvent> respond(String id, AttendeeResponse response) =>
      _c.calendarEventRespond(
        id: id,
        body: RespondInput(response: response),
      );

  Future<FreeBusy> freeBusy(
    DateTime from,
    DateTime to, {
    Iterable<String> users = const [],
    Iterable<String> resources = const [],
    String? excludeEvent,
  }) => _c.calendarFreeBusy(
    from: from.toUtc(),
    to: to.toUtc(),
    users: _csv(users),
    resources: resources.isEmpty ? null : resources.join(','),
    excludeEvent: excludeEvent,
  );

  Future<Suggestions> suggestions(
    DateTime from,
    DateTime to,
    int minutes, {
    Iterable<String> users = const [],
    Iterable<String> resources = const [],
    String? excludeEvent,
    int? limit,
  }) => _c.calendarSuggestions(
    from: from.toUtc(),
    to: to.toUtc(),
    durationMinutes: minutes,
    users: _csv(users),
    resources: resources.isEmpty ? null : resources.join(','),
    excludeEvent: excludeEvent,
    limit: limit,
  );

  /// The rooms and other resources (ADR 0137).
  Future<List<CalendarResource>> resources({bool includeInactive = false}) =>
      _c.calendarResourcesList(includeInactive: includeInactive ? true : null);

  Future<CalendarResource> createResource(ResourceInput input) =>
      _c.calendarResourceCreate(body: input);

  Future<CalendarResource> updateResource(String id, ResourcePatch patch) =>
      _c.calendarResourcePatch(id: id, body: patch);

  Future<CalendarSettings> settings() => _c.calendarSettingsGet();

  Future<CalendarSettings> saveSettings(CalendarSettingsInput input) =>
      _c.calendarSettingsPut(body: input);

  Future<CalendarSettings> saveCompanyTimeZone(String zone) =>
      _c.calendarCompanyTimeZonePut(body: CompanyTimeZoneInput(timeZone: zone));

  /// Whether the caller has a feed link in force (ADR 0126).
  Future<FeedTokenStatus> feedToken() => _c.calendarFeedTokenGet();

  /// A new feed link; the one before, if any, stops working. Shown once.
  Future<FeedTokenCreated> createFeedToken() => _c.calendarFeedTokenCreate();

  Future<void> revokeFeedToken() => _c.calendarFeedTokenRevoke();

  /// The company's Microsoft 365 connection (ADR 0128); null when it has none. Administrators.
  Future<MicrosoftConnection?> microsoftConnection() async =>
      (await _c.calendarMicrosoftConnectionGet()).connection;

  Future<MicrosoftConnection?> saveMicrosoftConnection(
    MicrosoftConnectionInput input,
  ) async => (await _c.calendarMicrosoftConnectionPut(body: input)).connection;

  Future<void> deleteMicrosoftConnection() =>
      _c.calendarMicrosoftConnectionDelete();

  /// The company's Google connection (ADR 0130); null when it has none. Administrators.
  Future<GoogleConnection?> googleConnection() async =>
      (await _c.calendarGoogleConnectionGet()).connection;

  Future<GoogleConnection?> saveGoogleConnection(
    GoogleConnectionInput input,
  ) async => (await _c.calendarGoogleConnectionPut(body: input)).connection;

  Future<void> deleteGoogleConnection() => _c.calendarGoogleConnectionDelete();
}

/// The full address of a feed link: the server's address and the path the API returned.
String feedUrl(String serverUrl, String path) {
  final base = serverUrl.endsWith('/')
      ? serverUrl.substring(0, serverUrl.length - 1)
      : serverUrl;
  return '$base$path';
}

final calendarRepositoryProvider = Provider<CalendarRepository>(
  (ref) => CalendarRepository(ref.watch(apiProvider).calendar),
);
