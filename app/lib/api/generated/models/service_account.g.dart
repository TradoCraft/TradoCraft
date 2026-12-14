// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'service_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ServiceAccount _$ServiceAccountFromJson(Map<String, dynamic> json) =>
    ServiceAccount(
      active: json['active'] as bool,
      createdAt: DateTime.parse(json['created_at'] as String),
      id: json['id'] as String,
      name: json['name'] as String,
      roles: (json['roles'] as List<dynamic>).map((e) => e as String).toList(),
      tokens: (json['tokens'] as List<dynamic>)
          .map((e) => ApiTokenInfo.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$ServiceAccountToJson(ServiceAccount instance) =>
    <String, dynamic>{
      'active': instance.active,
      'created_at': instance.createdAt.toIso8601String(),
      'id': instance.id,
      'name': instance.name,
      'roles': instance.roles,
      'tokens': instance.tokens,
    };
