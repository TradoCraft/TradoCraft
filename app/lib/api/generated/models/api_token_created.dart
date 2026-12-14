// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'api_token_info.dart';

part 'api_token_created.g.dart';

/// A new token. `token` is shown this once and cannot be read again.
@JsonSerializable()
class ApiTokenCreated {
  const ApiTokenCreated({
    required this.info,
    required this.token,
  });
  
  factory ApiTokenCreated.fromJson(Map<String, Object?> json) => _$ApiTokenCreatedFromJson(json);
  
  final ApiTokenInfo info;
  final String token;

  Map<String, Object?> toJson() => _$ApiTokenCreatedToJson(this);
}
