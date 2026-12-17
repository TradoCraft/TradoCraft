// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'lookup.dart';
import 'translate.dart';

part 'column_pair.g.dart';

/// One field of a mapping, fed by a file column (`column`) or by a fixed value that every row.
/// gets (`value`, read like a text cell of the file): exactly one of the two. File columns are.
/// compared trimmed and case-insensitively. The old shape `{column, field}` is a pair with a.
/// column.
///
/// A pair with a `column` may change the cells before the entity reads them (ADR 0119): at most.
/// one of `translate`, `date_format` and `lookup`. A pair with a fixed `value` takes none. Keys.
/// this server does not know are refused rather than dropped, so a client that is older than the.
/// server cannot silently strip a transform by saving the mapping again.
@JsonSerializable()
class ColumnPair {
  const ColumnPair({
    required this.field,
    this.column,
    this.dateFormat,
    this.lookup,
    this.translate,
    this.value,
  });
  
  factory ColumnPair.fromJson(Map<String, Object?> json) => _$ColumnPairFromJson(json);
  
  /// The column as the file names it.
  @JsonKey(includeIfNull: false)
  final String? column;

  /// How `column` writes dates, e.g. `DD/MM/YYYY`; the cells are rewritten as `YYYY-MM-DD`.
  /// Tokens: `YYYY`, `YY` (00-69 is 20xx, 70-99 is 19xx), `MM`, `M`, `DD`, `D`, separators, and.
  /// `[time]` at the end to allow and drop a time of day.
  @JsonKey(includeIfNull: false,name: 'date_format')
  final String? dateFormat;

  /// The entity's field it feeds.
  final String field;

  /// The cells of `column` are ids another system gave to records of `entity`; they become the.
  /// keys of those records.
  @JsonKey(includeIfNull: false)
  final Lookup? lookup;

  /// Replaces the cells of `column` that match an entry (e.g. a code by a number of days).
  @JsonKey(includeIfNull: false)
  final Translate? translate;

  /// A fixed value for the field in every row, e.g. a date or the code of a list.
  @JsonKey(includeIfNull: false)
  final String? value;

  Map<String, Object?> toJson() => _$ColumnPairToJson(this);
}
