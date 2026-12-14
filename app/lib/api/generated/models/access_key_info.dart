// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'access_key_info.g.dart';

/// A key of a service account, without the key itself.
@JsonSerializable()
class AccessKeyInfo {
  const AccessKeyInfo({
    required this.createdAt,
    required this.expiresAt,
    required this.hint,
    required this.id,
    required this.label,
    this.lastUsedAt,
    this.revokedAt,
  });
  
  factory AccessKeyInfo.fromJson(Map<String, Object?> json) => _$AccessKeyInfoFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  @JsonKey(name: 'expires_at')
  final DateTime expiresAt;

  /// The last characters of the key.
  final String hint;
  final String id;
  final String label;

  /// When the key last signed in (to the minute); null if never.
  @JsonKey(includeIfNull: false,name: 'last_used_at')
  final DateTime? lastUsedAt;

  /// Set when the key was revoked; it no longer signs in.
  @JsonKey(includeIfNull: false,name: 'revoked_at')
  final DateTime? revokedAt;

  Map<String, Object?> toJson() => _$AccessKeyInfoToJson(this);
}
