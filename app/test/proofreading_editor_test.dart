import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/helpdesk/proofreading_editor.dart';

import 'fake_http.dart';

void main() {
  testWidgets('live proofreading marks and replaces the current draft', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/helpdesk/writing-settings': (_) => {
        'proofreading': true,
        'proofreading_language': 'fr',
        'proofreading_languages': ['fr'],
        'tools': [],
      },
      'POST /api/v1/helpdesk/proofreading': (body) => {
        'matches': (body as Map)['text'] == '🛠 Il es parti.'
            ? [
                {
                  'message': 'Conjugaison erronée.',
                  'offset': 6,
                  'length': 2,
                  'replacements': [
                    {'value': 'est'},
                  ],
                },
              ]
            : [],
      },
    });
    final controller = ProofreadingController();
    addTearDown(controller.dispose);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
        child: MaterialApp(
          home: Scaffold(
            body: ProofreadingEditor(
              controller: controller,
              language: 'fr-BE',
              decoration: const InputDecoration(labelText: 'Reply'),
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), '🛠 Il es parti.');
    await tester.pump(const Duration(milliseconds: 749));
    expect(
      http.requests,
      isNot(contains('POST /api/v1/helpdesk/proofreading')),
    );
    await tester.pump(const Duration(milliseconds: 1));
    await tester.pumpAndSettle();

    final editor = tester.element(find.byType(EditableText));
    final spans = controller.buildTextSpan(
      context: editor,
      withComposing: false,
    );
    expect(
      spans.children!
          .whereType<TextSpan>()
          .singleWhere((span) => span.text == 'es')
          .style!
          .decorationStyle,
      TextDecorationStyle.wavy,
    );
    await tester.tap(find.widgetWithText(TextButton, 'est'));
    await tester.pumpAndSettle();
    expect(controller.text, '🛠 Il est parti.');
    expect(controller.matches, isEmpty);
  });

  testWidgets('French-only proofreading skips English drafts', (tester) async {
    final http = FakeHttp({
      'GET /api/v1/helpdesk/writing-settings': (_) => {
        'proofreading': true,
        'proofreading_language': 'fr',
        'proofreading_languages': ['fr'],
        'tools': [],
      },
    });
    final controller = ProofreadingController();
    addTearDown(controller.dispose);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
        child: MaterialApp(
          home: Scaffold(
            body: ProofreadingEditor(
              controller: controller,
              language: 'en',
              decoration: const InputDecoration(labelText: 'Reply'),
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Check the pump.');
    await tester.pump(const Duration(seconds: 1));
    final check = tester.widget<TextButton>(
      find.widgetWithText(TextButton, 'Check spelling and grammar'),
    );
    expect(check.onPressed, isNull);
    expect(
      http.requests,
      isNot(contains('POST /api/v1/helpdesk/proofreading')),
    );
  });

  testWidgets('Harper plus Grammalecte allows English and French drafts', (
    tester,
  ) async {
    final http = FakeHttp({
      'GET /api/v1/helpdesk/writing-settings': (_) => {
        'proofreading': true,
        'proofreading_languages': ['en', 'fr'],
        'tools': [],
      },
    });
    final controller = ProofreadingController();
    addTearDown(controller.dispose);
    await tester.pumpWidget(
      ProviderScope(
        overrides: [dioProvider.overrideWithValue(fakeDio(http))],
        child: MaterialApp(
          home: Scaffold(
            body: ProofreadingEditor(
              controller: controller,
              language: 'en-GB',
              decoration: const InputDecoration(labelText: 'Reply'),
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.enterText(find.byType(TextField), 'Check the pump.');
    await tester.pump(const Duration(seconds: 1));
    final check = tester.widget<TextButton>(
      find.widgetWithText(TextButton, 'Check spelling and grammar'),
    );
    expect(check.onPressed, isNotNull);
  });
}
