import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';

final kbCategoriesProvider = FutureProvider.autoDispose<List<Category>>(
  (ref) => ref.watch(apiProvider).kb.listKbCategories(),
);

/// A list's request to show an article in one language: [seq] grows with every request, so
/// asking again for the same language is a new request too.
typedef KbLanguageRequest = ({String language, int seq});

/// The language a list last asked each article to show, by article id. The article's address
/// stays `/kb/<id>`, so one article keeps one workspace tab whatever row opened it; a tab that
/// is already open switches to the language asked for, keeping its unsaved texts.
final kbOpenLanguageProvider =
    NotifierProvider<KbOpenLanguage, Map<String, KbLanguageRequest>>(
      KbOpenLanguage.new,
    );

class KbOpenLanguage extends Notifier<Map<String, KbLanguageRequest>> {
  var _seq = 0;

  @override
  Map<String, KbLanguageRequest> build() => const {};

  /// Asks article [id] to show [language].
  void request(String id, String language) =>
      state = {...state, id: (language: language, seq: ++_seq)};
}

/// Counts the changes made to articles here. A ticket that stays open in a tab looks for its
/// suggested articles again when it grows.
final kbChangesProvider = NotifierProvider<KbChanges, int>(KbChanges.new);

class KbChanges extends Notifier<int> {
  @override
  int build() => 0;

  /// An article was saved, published or taken back.
  void changed() => state++;
}

const kbStatuses = ['draft', 'published', 'archived'];
const kbAudiences = ['internal', 'portal', 'public'];

String kbStatusLabel(AppLocalizations l, String s) => switch (s) {
  'draft' => l.statusDraft,
  'published' => l.kbStatusPublished,
  'archived' => l.kbStatusArchived,
  _ => s,
};

String kbAudienceLabel(AppLocalizations l, String v) => switch (v) {
  'internal' => l.kbAudienceInternal,
  'portal' => l.kbAudiencePortal,
  'public' => l.kbAudiencePublic,
  _ => v,
};

/// A name in the wanted language, else English, else the first one.
String pickName(List<CategoryName> names, String language) {
  if (names.isEmpty) return '';
  return (names.where((n) => n.language == language).firstOrNull ??
          names.where((n) => n.language == 'en').firstOrNull ??
          names.first)
      .name;
}

/// Categories in tree order with their label ("Parent › Child").
List<(Category, String)> categoryTree(List<Category> all, String language) {
  final out = <(Category, String)>[];
  final parents = all.where((c) => c.parentId == null);
  for (final p in parents) {
    final name = pickName(p.names, language);
    out.add((p, name));
    for (final c in all.where((c) => c.parentId == p.id)) {
      out.add((c, '$name › ${pickName(c.names, language)}'));
    }
  }
  return out;
}

String? categoryLabel(List<Category> all, String? id, String language) {
  if (id == null) return null;
  for (final (c, label) in categoryTree(all, language)) {
    if (c.id == id) return label;
  }
  return null;
}

Color kbStatusColor(BuildContext context, String status) {
  final scheme = Theme.of(context).colorScheme;
  return switch (status) {
    'published' => scheme.primaryContainer,
    'archived' => scheme.surfaceContainerHighest,
    _ => scheme.tertiaryContainer,
  };
}
