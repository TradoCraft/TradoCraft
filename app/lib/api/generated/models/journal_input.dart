// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'journal_input.g.dart';

@JsonSerializable()
class JournalInput {
  const JournalInput({
    required this.code,
    required this.kind,
    required this.name,
    this.active,
    this.defaultAccountId,
    this.version,
  });
  
  factory JournalInput.fromJson(Map<String, Object?> json) => _$JournalInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;

  /// Ignored by `PUT`: the code is fixed.
  final String code;
  @JsonKey(includeIfNull: false,name: 'default_account_id')
  final String? defaultAccountId;
  final String kind;
  final String name;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$JournalInputToJson(this);
}
