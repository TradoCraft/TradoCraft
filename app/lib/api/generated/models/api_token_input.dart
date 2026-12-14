// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'api_token_input.g.dart';

@JsonSerializable()
class ApiTokenInput {
  const ApiTokenInput({
    this.expiresInDays,
    this.label,
  });
  
  factory ApiTokenInput.fromJson(Map<String, Object?> json) => _$ApiTokenInputFromJson(json);
  
  /// 1 to 366; 90 when absent.
  @JsonKey(includeIfNull: false,name: 'expires_in_days')
  final int? expiresInDays;

  /// What the token is for, e.g. the name of the tool or the machine.
  @JsonKey(includeIfNull: false)
  final String? label;

  Map<String, Object?> toJson() => _$ApiTokenInputToJson(this);
}
