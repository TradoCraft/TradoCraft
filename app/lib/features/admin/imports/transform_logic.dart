import 'dart:convert';

import '../../../app/api.dart';

/// Pure rules of the value transforms of a mapped column (ADR 0119), kept apart so they can be
/// tested alone. They mirror `crates/core/src/import/transform.rs`; the server decides.

/// Limits of the server.
const maxTranslateEntries = 500;
const maxTranslateFrom = 200;
const maxTranslateTo = 1000;
const maxDateFormat = 40;
const maxLookupName = 64;

/// The pattern token that allows (and drops) a time of day after the date.
const timeToken = '[time]';

/// What a mapped file column does to its cells: exactly one of a translation, a date pattern
/// and a lookup. Compared by what it sends.
class ColumnChange {
  const ColumnChange.translate(Translate this.translate)
    : dateFormat = null,
      lookup = null;
  const ColumnChange.date(String this.dateFormat)
    : translate = null,
      lookup = null;
  const ColumnChange.lookup(Lookup this.lookup)
    : translate = null,
      dateFormat = null;

  final Translate? translate;
  final String? dateFormat;
  final Lookup? lookup;

  /// The pair that sends this change for file column [column] and entity field [field].
  ColumnPair pair(String column, String field) => ColumnPair(
    column: column,
    field: field,
    translate: translate,
    dateFormat: dateFormat,
    lookup: lookup,
  );

  /// The change a saved pair carries; null for a plain pair or a fixed value.
  static ColumnChange? ofPair(ColumnPair p) {
    if (p.column == null) return null;
    final t = p.translate;
    if (t != null) {
      // An answer this client does not know how to send back is made the strictest one.
      final o = t.otherwise;
      return ColumnChange.translate(
        o == Otherwise.$unknown
            ? Translate(values: t.values, otherwise: Otherwise.error)
            : t,
      );
    }
    final d = p.dateFormat;
    if (d != null) return ColumnChange.date(d);
    final l = p.lookup;
    if (l != null) return ColumnChange.lookup(l);
    return null;
  }

  /// The change as comparable text.
  String get key => jsonEncode([
    translate == null
        ? null
        : [
            [
              for (final e in translate!.values) [e.from, e.to],
            ],
            (translate!.otherwise ?? Otherwise.keep).json,
          ],
    dateFormat,
    lookup == null ? null : [lookup!.entity, lookup!.source],
  ]);

  @override
  bool operator ==(Object other) => other is ColumnChange && other.key == key;

  @override
  int get hashCode => key.hashCode;
}

/// What is wrong with the entries of a translation.
enum TranslateIssue { noEntries, tooMany, fromTooLong, toTooLong, duplicate }

int _chars(String s) => s.runes.length;

/// The problem of the list as a whole: none or too many entries.
TranslateIssue? translateListIssue(List<TranslateEntry> entries) {
  if (entries.isEmpty) return TranslateIssue.noEntries;
  if (entries.length > maxTranslateEntries) return TranslateIssue.tooMany;
  return null;
}

/// Full case foldings that `toLowerCase` leaves apart, so that keys compare as the server folds
/// them (Unicode case folding): `Straße` and `STRASSE` are one value there.
const _fullFoldings = {
  'ß': 'ss',
  'ς': 'σ',
  'ŉ': 'ʼn',
  'ﬀ': 'ff',
  'ﬁ': 'fi',
  'ﬂ': 'fl',
  'ﬃ': 'ffi',
  'ﬄ': 'ffl',
  'ﬅ': 'st',
  'ﬆ': 'st',
};

/// A translation key as the server compares it: trimmed and case folded.
String foldValue(String value) {
  final lower = value.trim().toLowerCase();
  if (!lower.runes.any((r) => r > 0x7f)) return lower;
  final out = StringBuffer();
  for (final r in lower.runes) {
    final c = String.fromCharCode(r);
    out.write(_fullFoldings[c] ?? c);
  }
  return out.toString();
}

/// The problem of each entry (null = fine): a `from` or `to` too long, or a `from` that an
/// earlier entry has too (trimmed, case folded as the server does).
List<TranslateIssue?> translateRowIssues(List<TranslateEntry> entries) {
  final seen = <String>{};
  return [
    for (final e in entries)
      if (_chars(e.from.trim()) > maxTranslateFrom)
        TranslateIssue.fromTooLong
      else if (_chars(e.to) > maxTranslateTo)
        TranslateIssue.toTooLong
      else if (!seen.add(foldValue(e.from)))
        TranslateIssue.duplicate
      else
        null,
  ];
}

/// Whether the translation can be sent.
bool translateOk(List<TranslateEntry> entries) =>
    translateListIssue(entries) == null &&
    translateRowIssues(entries).every((i) => i == null);

/// The entries as they are saved: `from` trimmed, and rows with nothing in them left out (an
/// empty `from` with an empty `to` changes nothing).
List<TranslateEntry> cleanEntries(List<TranslateEntry> entries) => [
  for (final e in entries)
    if (e.from.trim().isNotEmpty || e.to.isNotEmpty)
      TranslateEntry(from: e.from.trim(), to: e.to),
];

/// Whether a lookup names an entity and a source within the limit.
bool lookupOk(String entity, String source) =>
    entity.trim().isNotEmpty &&
    source.trim().isNotEmpty &&
    _chars(entity.trim()) <= maxLookupName &&
    _chars(source.trim()) <= maxLookupName;

/// The lookup with both names trimmed.
Lookup cleanLookup(String entity, String source) =>
    Lookup(entity: entity.trim(), source: source.trim());

/// What the source of a lookup becomes when the [sources] in use for the chosen entity arrive,
/// or null when the field stays as it is. Only a field that is empty, or that still holds the
/// earlier suggestion ([suggested]), changes: it takes the one source in use, and is emptied when
/// there is none or more than one to choose from. What the user typed stays.
String? suggestSource(String current, String? suggested, List<String> sources) {
  if (current.trim().isNotEmpty && current != suggested) return null;
  final next = sources.length == 1 ? sources.first : '';
  return next == current ? null : next;
}

/// The sources that contain what is typed, without regard to case; all of them for nothing typed.
List<String> matchingSources(String typed, List<String> sources) {
  final t = typed.trim().toLowerCase();
  return [
    for (final s in sources)
      if (t.isEmpty || s.toLowerCase().contains(t)) s,
  ];
}

/// Why a date pattern is refused.
enum DatePatternIssue { empty, tooLong, unknownToken, parts, adjacent }

/// A refused date pattern; [token] is the character of [DatePatternIssue.unknownToken].
class DatePatternException implements Exception {
  const DatePatternException(this.issue, [this.token = '']);
  final DatePatternIssue issue;
  final String token;
  @override
  String toString() => 'DatePatternException($issue $token)';
}

enum _Part { year4, year2, month2, month1, day2, day1, literal }

class _Tok {
  const _Tok(this.part, [this.literal = 0]);
  final _Part part;
  final int literal;
  bool get numeric => part != _Part.literal;
  bool get fixedWidth =>
      part == _Part.year4 ||
      part == _Part.year2 ||
      part == _Part.month2 ||
      part == _Part.day2;
}

/// A date pattern: how a text cell writes a date (see the grammar in ADR 0119): `YYYY` or `YY`,
/// `MM` or `M`, `DD` or `D` once each, separators, and `[time]` at the end.
class DatePattern {
  DatePattern._(this._tokens, this.time);
  final List<_Tok> _tokens;

  /// A time of day may follow the date; it is checked and dropped.
  final bool time;

  /// Parses [pattern] as given (the caller trims it); throws [DatePatternException].
  factory DatePattern.parse(String pattern) {
    if (pattern.isEmpty) {
      throw const DatePatternException(DatePatternIssue.empty);
    }
    if (_chars(pattern) > maxDateFormat) {
      throw const DatePatternException(DatePatternIssue.tooLong);
    }
    final time = pattern.endsWith(timeToken);
    final body = time
        ? pattern.substring(0, pattern.length - timeToken.length)
        : pattern;
    final tokens = <_Tok>[];
    var rest = body;
    while (rest.isNotEmpty) {
      if (rest.startsWith('YYYY')) {
        tokens.add(const _Tok(_Part.year4));
        rest = rest.substring(4);
      } else if (rest.startsWith('YY')) {
        tokens.add(const _Tok(_Part.year2));
        rest = rest.substring(2);
      } else if (rest.startsWith('MM')) {
        tokens.add(const _Tok(_Part.month2));
        rest = rest.substring(2);
      } else if (rest.startsWith('M')) {
        tokens.add(const _Tok(_Part.month1));
        rest = rest.substring(1);
      } else if (rest.startsWith('DD')) {
        tokens.add(const _Tok(_Part.day2));
        rest = rest.substring(2);
      } else if (rest.startsWith('D')) {
        tokens.add(const _Tok(_Part.day1));
        rest = rest.substring(1);
      } else {
        final c = rest.runes.first;
        final ch = String.fromCharCode(c);
        final alnum = RegExp(r'^[A-Za-z0-9]$').hasMatch(ch);
        if (alnum || ch == '[' || ch == ']') {
          throw DatePatternException(DatePatternIssue.unknownToken, ch);
        }
        tokens.add(_Tok(_Part.literal, c));
        rest = rest.substring(ch.length);
      }
    }
    int count(_Part a, _Part b) =>
        tokens.where((t) => t.part == a || t.part == b).length;
    if (count(_Part.year4, _Part.year2) != 1 ||
        count(_Part.month2, _Part.month1) != 1 ||
        count(_Part.day2, _Part.day1) != 1) {
      throw const DatePatternException(DatePatternIssue.parts);
    }
    for (var i = 0; i + 1 < tokens.length; i++) {
      final a = tokens[i];
      final b = tokens[i + 1];
      if (a.numeric && b.numeric && !(a.fixedWidth && b.fixedWidth)) {
        throw const DatePatternException(DatePatternIssue.adjacent);
      }
    }
    return DatePattern._(tokens, time);
  }

  /// The pattern or null when it is refused.
  static DatePattern? tryParse(String pattern) {
    try {
      return DatePattern.parse(pattern);
    } on DatePatternException {
      return null;
    }
  }

  /// Reads [text] (trimmed) with the pattern; null when it does not match or the day does not
  /// exist in the month.
  DateTime? read(String text) {
    var rest = text.trim().runes.toList();
    var year = 0, month = 0, day = 0;
    bool digit(int c) => c >= 0x30 && c <= 0x39;
    for (final t in _tokens) {
      if (t.part == _Part.literal) {
        if (rest.isEmpty || rest.first != t.literal) return null;
        rest = rest.sublist(1);
        continue;
      }
      final (min, max) = switch (t.part) {
        _Part.year4 => (4, 4),
        _Part.year2 || _Part.month2 || _Part.day2 => (2, 2),
        _ => (1, 2),
      };
      var digits = 0;
      while (digits < rest.length && digit(rest[digits])) {
        digits++;
      }
      final n = digits < max ? digits : max;
      if (n < min) return null;
      final value = int.parse(String.fromCharCodes(rest.sublist(0, n)));
      rest = rest.sublist(n);
      switch (t.part) {
        case _Part.year4:
          year = value;
        case _Part.year2:
          year = (value < 70 ? 2000 : 1900) + value;
        case _Part.month2 || _Part.month1:
          month = value;
        default:
          day = value;
      }
    }
    if (rest.isNotEmpty && !(time && _timeSuffix(String.fromCharCodes(rest)))) {
      return null;
    }
    final d = DateTime.utc(year, month, day);
    return d.year == year && d.month == month && d.day == day ? d : null;
  }

  /// The text of a cell as `YYYY-MM-DD`; null when it is not a date of this pattern.
  String? apply(String text) {
    final d = read(text);
    if (d == null) return null;
    String pad(int n, int w) => n.toString().padLeft(w, '0');
    return '${pad(d.year, 4)}-${pad(d.month, 2)}-${pad(d.day, 2)}';
  }
}

/// `" 10:30"`, `"T10:30:05"`, `" 10:30:05.250"`: a space or `T`, then `HH:MM[:SS[.fraction]]`.
bool _timeSuffix(String s) {
  if (s.isEmpty || (s[0] != ' ' && s[0] != 'T')) return false;
  final t = s.substring(1);
  final dot = t.indexOf('.');
  final clock = dot < 0 ? t : t.substring(0, dot);
  final fraction = dot < 0 ? null : t.substring(dot + 1);
  if (clock.length != 5 && clock.length != 8) return false;
  final parts = clock.split(':');
  if (parts.length < 2 || parts.length > 3) return false;
  if (fraction != null && parts.length != 3) return false;
  bool two(String p, int max) =>
      RegExp(r'^[0-9]{2}$').hasMatch(p) && int.parse(p) < max;
  return two(parts[0], 24) &&
      two(parts[1], 60) &&
      (parts.length < 3 || two(parts[2], 60)) &&
      (fraction == null || RegExp(r'^[0-9]+$').hasMatch(fraction));
}

/// The patterns offered first; any other can be typed.
const commonDatePatterns = [
  'DD/MM/YYYY',
  'DD-MM-YYYY',
  'DD.MM.YYYY',
  'MM/DD/YYYY',
  'YYYY/MM/DD',
  'YYYYMMDD',
  'D/M/YYYY',
  'DD/MM/YY',
];

/// [pattern] without its `[time]` token.
String dateBase(String pattern) => pattern.endsWith(timeToken)
    ? pattern.substring(0, pattern.length - timeToken.length)
    : pattern;

/// [pattern] with or without its `[time]` token.
String withTime(String pattern, bool time) =>
    dateBase(pattern) + (time ? timeToken : '');
