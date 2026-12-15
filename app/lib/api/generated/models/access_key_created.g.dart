// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'access_key_created.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccessKeyCreated _$AccessKeyCreatedFromJson(Map<String, dynamic> json) =>
    AccessKeyCreated(
      info: AccessKeyInfo.fromJson(json['info'] as Map<String, dynamic>),
      key: json['key'] as String,
    );

Map<String, dynamic> _$AccessKeyCreatedToJson(AccessKeyCreated instance) =>
    <String, dynamic>{'info': instance.info, 'key': instance.key};
