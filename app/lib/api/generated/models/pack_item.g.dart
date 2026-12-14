// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack_item.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackItem _$PackItemFromJson(Map<String, dynamic> json) => PackItem(
  key: json['key'] as String,
  kind: PackItemKind.fromJson(json['kind'] as String),
  outcome: PackOutcome.fromJson(json['outcome'] as String),
  message: json['message'] as String?,
);

Map<String, dynamic> _$PackItemToJson(PackItem instance) => <String, dynamic>{
  'key': instance.key,
  'kind': instance.kind,
  'message': ?instance.message,
  'outcome': instance.outcome,
};
