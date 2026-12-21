import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/calendar/meeting_detail.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _event({
  required String response,
  String title = 'Weekly sync',
  String start = '2027-03-01T08:00:00Z',
  String? recurrenceId,
}) => {
  'id': 'e1',
  'uid': 'u@x',
  'sequence': 0,
  'title': title,
  'description': '',
  'location': '',
  'online_url': '',
  'starts_at': start,
  'ends_at': start.replaceFirst('08:00', '09:00'),
  'all_day': false,
  'time_zone': 'Europe/Brussels',
  'rrule': 'FREQ=WEEKLY;BYDAY=MO',
  'recurrence_id': ?recurrenceId,
  'organizer_id': 'u2',
  'organizer_name': 'Anna',
  'visibility': 'public',
  'status': 'confirmed',
  'attendees': [
    {
      'id': 'a1',
      'user_id': 'u1',
      'display_name': 'Support Agent',
      'role': 'required',
      'response': response,
      'is_organizer': false,
    },
  ],
  'my_response': response,
  'can_edit': false,
  'created_at': '2027-02-01T08:00:00Z',
  'updated_at': '2027-02-01T08:00:00Z',
};

void main() {
  testWidgets(
    'answering an occurrence keeps showing that occurrence; a later dismissal reloads',
    (t) async {
      t.view.physicalSize = const Size(1000, 900);
      t.view.devicePixelRatio = 1;
      addTearDown(t.view.reset);
      var answered = false;
      final occ = DateTime.utc(2027, 3, 15, 8);
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['calendar.read', 'calendar.write']),
        'GET /api/v1/calendar/events/e1': (_) => _event(
          response: answered ? 'accepted' : 'needs_action',
          title: 'Moved sync',
          start: '2027-03-15T08:00:00Z',
          recurrenceId: '2027-03-15T08:00:00Z',
        ),
        'POST /api/v1/calendar/events/e1/respond': (_) {
          answered = true;
          // The server answers with the series, not the occurrence.
          return _event(response: 'accepted');
        },
      });
      bool? result;
      await t.pumpWidget(
        ProviderScope(
          overrides: [dioProvider.overrideWithValue(fakeDio(http))],
          child: MaterialApp(
            locale: const Locale('en'),
            localizationsDelegates: [
              AppLocalizations.delegate,
              ...GlobalMaterialLocalizations.delegates,
            ],
            supportedLocales: AppLocalizations.supportedLocales,
            home: Builder(
              builder: (context) => Scaffold(
                body: TextButton(
                  onPressed: () async => result = await showMeetingDetail(
                    context,
                    eventId: 'e1',
                    occurrence: occ,
                  ),
                  child: const Text('open'),
                ),
              ),
            ),
          ),
        ),
      );
      await t.tap(find.text('open'));
      await t.pumpAndSettle();
      expect(find.text('Moved sync'), findsOneWidget);

      await t.tap(find.byKey(const ValueKey('respond-accepted')));
      await t.pumpAndSettle();
      // Still the occurrence, reloaded with its date.
      expect(find.text('Moved sync'), findsOneWidget);
      expect(find.text('Weekly sync'), findsNothing);
      final gets = [
        for (var i = 0; i < http.requests.length; i++)
          if (http.requests[i] == 'GET /api/v1/calendar/events/e1')
            http.queries[i]['occurrence'],
      ];
      expect(gets, hasLength(2));
      expect(gets.every((o) => o != null), isTrue);

      // Dismissed with the barrier, not with Close: the calendar still reloads.
      await t.tapAt(const Offset(5, 5));
      await t.pumpAndSettle();
      expect(find.text('Moved sync'), findsNothing);
      expect(result, isTrue);
    },
  );
  test('if the reload after an answer fails, the occurrence keeps its details and gets the answer', () {
    final occurrence = CalendarEvent.fromJson(
      _event(
        response: 'needs_action',
        title: 'Moved sync',
        start: '2027-03-15T08:00:00Z',
        recurrenceId: '2027-03-15T08:00:00Z',
      ),
    );
    final master = CalendarEvent.fromJson(_event(response: 'accepted'));
    final shown = withAnswersOf(occurrence, master);
    expect(shown.title, 'Moved sync');
    expect(shown.startsAt, DateTime.utc(2027, 3, 15, 8));
    expect(shown.recurrenceId, DateTime.utc(2027, 3, 15, 8));
    expect(shown.myResponse, AttendeeResponse.accepted);
    expect(shown.attendees.single.response, AttendeeResponse.accepted);
  });
}
