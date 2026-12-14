// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'access_key_info.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccessKeyInfo _$AccessKeyInfoFromJson(Map<String, dynamic> json) =>
    AccessKeyInfo(
      createdAt: DateTime.parse(json['created_at'] as String),
      expiresAt: DateTime.parse(json['expires_at'] as String),
      hint: json['hint'] as String,
      id: json['id'] as String,
      label: json['label'] as String,
      lastUsedAt: json['last_used_at'] == null
          ? null
          : DateTime.parse(json['last_used_at'] as String),
      revokedAt: json['revoked_at'] == null
          ? null
          : DateTime.parse(json['revoked_at'] as String),
    );

Map<String, dynamic> _$AccessKeyInfoToJson(AccessKeyInfo instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'expires_at': instance.expiresAt.toIso8601String(),
      'hint': instance.hint,
      'id': instance.id,
      'label': instance.label,
      'last_used_at': ?instance.lastUsedAt?.toIso8601String(),
      'revoked_at': ?instance.revokedAt?.toIso8601String(),
    };
