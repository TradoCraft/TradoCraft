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
      keys: (json['keys'] as List<dynamic>)
          .map((e) => AccessKeyInfo.fromJson(e as Map<String, dynamic>))
          .toList(),
      name: json['name'] as String,
      roles: (json['roles'] as List<dynamic>).map((e) => e as String).toList(),
    );

Map<String, dynamic> _$ServiceAccountToJson(ServiceAccount instance) =>
    <String, dynamic>{
      'active': instance.active,
      'created_at': instance.createdAt.toIso8601String(),
      'id': instance.id,
      'keys': instance.keys,
      'name': instance.name,
      'roles': instance.roles,
    };
