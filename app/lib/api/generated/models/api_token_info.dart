// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'api_token_info.g.dart';

/// A token of a service account, without the token itself.
@JsonSerializable()
class ApiTokenInfo {
  const ApiTokenInfo({
    required this.createdAt,
    required this.expiresAt,
    required this.hint,
    required this.id,
    required this.label,
    this.lastUsedAt,
    this.revokedAt,
  });
  
  factory ApiTokenInfo.fromJson(Map<String, Object?> json) => _$ApiTokenInfoFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'expires_at')
  final DateTime expiresAt;

  /// The last characters of the token.
  final String hint;
  final String id;
  final String label;

  /// When the token last signed in (to the minute); null if never.
  @JsonKey(includeIfNull: false,name: 'last_used_at')
  final DateTime? lastUsedAt;

  /// Set when the token was revoked; it no longer signs in.
  @JsonKey(includeIfNull: false,name: 'revoked_at')
  final DateTime? revokedAt;

  Map<String, Object?> toJson() => _$ApiTokenInfoToJson(this);
}
