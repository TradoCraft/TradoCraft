// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'label_request.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LabelRequest _$LabelRequestFromJson(Map<String, dynamic> json) => LabelRequest(
  items: (json['items'] as List<dynamic>)
      .map((e) => LabelItem.fromJson(e as Map<String, dynamic>))
      .toList(),
  lang: json['lang'] as String?,
  size: json['size'] as String?,
);

Map<String, dynamic> _$LabelRequestToJson(LabelRequest instance) =>
    <String, dynamic>{
      'items': instance.items,
      'lang': ?instance.lang,
      'size': ?instance.size,
    };
