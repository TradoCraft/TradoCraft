// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'label_item.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LabelItem _$LabelItemFromJson(Map<String, dynamic> json) => LabelItem(
  id: json['id'] as String,
  kind: json['kind'] as String,
  copies: (json['copies'] as num?)?.toInt(),
);

Map<String, dynamic> _$LabelItemToJson(LabelItem instance) => <String, dynamic>{
  'copies': ?instance.copies,
  'id': instance.id,
  'kind': instance.kind,
};
