// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'service_account_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ServiceAccountInput _$ServiceAccountInputFromJson(Map<String, dynamic> json) =>
    ServiceAccountInput(
      name: json['name'] as String,
      roles: (json['roles'] as List<dynamic>).map((e) => e as String).toList(),
      active: json['active'] as bool?,
    );

Map<String, dynamic> _$ServiceAccountInputToJson(
  ServiceAccountInput instance,
) => <String, dynamic>{
  'active': ?instance.active,
  'name': instance.name,
  'roles': instance.roles,
};
