// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/agenda.dart';
import '../models/calendar_directory.dart';
import '../models/calendar_event.dart';
import '../models/calendar_resource.dart';
import '../models/calendar_settings.dart';
import '../models/calendar_settings_input.dart';
import '../models/company_time_zone_input.dart';
import '../models/event_input.dart';
import '../models/event_patch.dart';
import '../models/feed_token_created.dart';
import '../models/feed_token_status.dart';
import '../models/free_busy.dart';
import '../models/google_connection_input.dart';
import '../models/google_connection_view.dart';
import '../models/meeting_record_kind.dart';
import '../models/microsoft_connection_input.dart';
import '../models/microsoft_connection_view.dart';
import '../models/recurrence_scope.dart';
import '../models/resource_input.dart';
import '../models/resource_patch.dart';
import '../models/respond_input.dart';
import '../models/suggestions.dart';

part 'calendar_client.g.dart';

@RestApi()
abstract class CalendarClient {
  factory CalendarClient(Dio dio, {String? baseUrl}) = _CalendarClient;

  /// [from] - Start of the window.
  ///
  /// [to] - End of the window (exclusive); at most 100 days after `from`.
  ///
  /// [users] - Comma-separated user ids. With `teams`, the union. Default: the caller.
  ///
  /// [teams] - Comma-separated team ids: all their members.
  @GET('/api/v1/calendar/agenda')
  Future<Agenda> calendarAgenda({
    @Query('from') required DateTime from,
    @Query('to') required DateTime to,
    @Query('users') String? users,
    @Query('teams') String? teams,
  });

  @PUT('/api/v1/calendar/company-time-zone')
  Future<CalendarSettings> calendarCompanyTimeZonePut({
    @Body() required CompanyTimeZoneInput body,
  });

  @GET('/api/v1/calendar/directory')
  Future<CalendarDirectory> calendarDirectory();

  /// [from] - Only meetings that have an occurrence overlapping `from..to`.
  ///
  /// [q] - Part of the title.
  @GET('/api/v1/calendar/events')
  Future<List<CalendarEvent>> calendarEventsList({
    @Query('from') DateTime? from,
    @Query('to') DateTime? to,
    @Query('record_kind') MeetingRecordKind? recordKind,
    @Query('record_id') String? recordId,
    @Query('organizer_id') String? organizerId,
    @Query('q') String? q,
    @Query('include_cancelled') bool? includeCancelled,
  });

  @POST('/api/v1/calendar/events')
  Future<CalendarEvent> calendarEventCreate({
    @Body() required EventInput body,
  });

  /// [occurrence] - Returns this occurrence of a repeating meeting, with its own changes applied.
  @GET('/api/v1/calendar/events/{id}')
  Future<CalendarEvent> calendarEventGet({
    @Path('id') required String id,
    @Query('occurrence') DateTime? occurrence,
  });

  /// [scope] - For a repeating meeting: `this` occurrence, `following` (this and the later ones) or `all`.
  /// (default). With `all`, the times given are those of `occurrence` and the whole series is.
  /// shifted by the same amount.
  ///
  /// [occurrence] - The original start of the occurrence (`recurrence_id` of an agenda item). Required for.
  /// `this` and `following`.
  @DELETE('/api/v1/calendar/events/{id}')
  Future<void> calendarEventCancel({
    @Path('id') required String id,
    @Query('scope') RecurrenceScope? scope,
    @Query('occurrence') DateTime? occurrence,
  });

  /// [scope] - For a repeating meeting: `this` occurrence, `following` (this and the later ones) or `all`.
  /// (default). With `all`, the times given are those of `occurrence` and the whole series is.
  /// shifted by the same amount.
  ///
  /// [occurrence] - The original start of the occurrence (`recurrence_id` of an agenda item). Required for.
  /// `this` and `following`.
  @PATCH('/api/v1/calendar/events/{id}')
  Future<CalendarEvent> calendarEventPatch({
    @Path('id') required String id,
    @Body() required EventPatch body,
    @Query('scope') RecurrenceScope? scope,
    @Query('occurrence') DateTime? occurrence,
  });

  @POST('/api/v1/calendar/events/{id}/respond')
  Future<CalendarEvent> calendarEventRespond({
    @Path('id') required String id,
    @Body() required RespondInput body,
  });

  @GET('/api/v1/calendar/feed-token')
  Future<FeedTokenStatus> calendarFeedTokenGet();

  @POST('/api/v1/calendar/feed-token')
  Future<FeedTokenCreated> calendarFeedTokenCreate();

  @DELETE('/api/v1/calendar/feed-token')
  Future<void> calendarFeedTokenRevoke();

  /// The calendar file of the feed `token` (the path segment may end in `.ics`).
  ///
  /// [token] - The feed token followed by `.ics`.
  @GET('/api/v1/calendar/feed/{token}')
  Future<String> calendarFeed({
    @Path('token') required String token,
  });

  /// [users] - Comma-separated user ids. Default: the caller.
  ///
  /// [resources] - Comma-separated ids of rooms and other resources (ADR 0137).
  ///
  /// [excludeEvent] - Leave this meeting out, when its own times are being edited.
  @GET('/api/v1/calendar/free-busy')
  Future<FreeBusy> calendarFreeBusy({
    @Query('from') required DateTime from,
    @Query('to') required DateTime to,
    @Query('users') String? users,
    @Query('teams') String? teams,
    @Query('resources') String? resources,
    @Query('exclude_event') String? excludeEvent,
  });

  @GET('/api/v1/calendar/google-connection')
  Future<GoogleConnectionView> calendarGoogleConnectionGet();

  @PUT('/api/v1/calendar/google-connection')
  Future<GoogleConnectionView> calendarGoogleConnectionPut({
    @Body() required GoogleConnectionInput body,
  });

  @DELETE('/api/v1/calendar/google-connection')
  Future<void> calendarGoogleConnectionDelete();

  @GET('/api/v1/calendar/microsoft-connection')
  Future<MicrosoftConnectionView> calendarMicrosoftConnectionGet();

  @PUT('/api/v1/calendar/microsoft-connection')
  Future<MicrosoftConnectionView> calendarMicrosoftConnectionPut({
    @Body() required MicrosoftConnectionInput body,
  });

  @DELETE('/api/v1/calendar/microsoft-connection')
  Future<void> calendarMicrosoftConnectionDelete();

  /// [includeInactive] - Also the inactive ones.
  @GET('/api/v1/calendar/resources')
  Future<List<CalendarResource>> calendarResourcesList({
    @Query('include_inactive') bool? includeInactive,
  });

  @POST('/api/v1/calendar/resources')
  Future<CalendarResource> calendarResourceCreate({
    @Body() required ResourceInput body,
  });

  @PATCH('/api/v1/calendar/resources/{id}')
  Future<CalendarResource> calendarResourcePatch({
    @Path('id') required String id,
    @Body() required ResourcePatch body,
  });

  @GET('/api/v1/calendar/settings')
  Future<CalendarSettings> calendarSettingsGet();

  @PUT('/api/v1/calendar/settings')
  Future<CalendarSettings> calendarSettingsPut({
    @Body() required CalendarSettingsInput body,
  });

  /// Times when all the people are free for a meeting of the given length.
  ///
  /// [from] - Start of the search: no time before it (nor before now) is suggested.
  ///
  /// [to] - End of the search: a suggested meeting ends by then. At most 100 days after `from`.
  ///
  /// [durationMinutes] - Length of the meeting, 5 to 1440 minutes.
  ///
  /// [users] - Comma-separated user ids. Default: the caller.
  ///
  /// [resources] - Comma-separated ids of rooms and other resources that must be free too (ADR 0137).
  ///
  /// [excludeEvent] - Leave this meeting out, when its own times are being looked for.
  ///
  /// [limit] - How many times to suggest, 1 to 20; 5 by default.
  ///
  /// [anyTime] - Also outside working hours. Without this, the planning's working hours count (own, else.
  /// the company's, else Monday to Friday 08:00-17:00 in the planning's zone).
  @GET('/api/v1/calendar/suggestions')
  Future<Suggestions> calendarSuggestions({
    @Query('from') required DateTime from,
    @Query('to') required DateTime to,
    @Query('duration_minutes') required int durationMinutes,
    @Query('users') String? users,
    @Query('teams') String? teams,
    @Query('resources') String? resources,
    @Query('exclude_event') String? excludeEvent,
    @Query('limit') int? limit,
    @Query('any_time') bool? anyTime,
  });
}
