// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'account_input.g.dart';

@JsonSerializable()
class AccountInput {
  const AccountInput({
    required this.code,
    required this.kind,
    required this.name,
    this.active,
    this.nameTranslations,
    this.parentId,
    this.reconcilable,
    this.subkind,
    this.version,
  });
  
  factory AccountInput.fromJson(Map<String, Object?> json) => _$AccountInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;
  final String code;
  final String kind;
  final String name;
  @JsonKey(includeIfNull: false,name: 'name_translations')
  final Map<String, String>? nameTranslations;
  @JsonKey(includeIfNull: false,name: 'parent_id')
  final String? parentId;
  @JsonKey(includeIfNull: false)
  final bool? reconcilable;
  @JsonKey(includeIfNull: false)
  final String? subkind;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$AccountInputToJson(this);
}
