// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'quote.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Quote _$QuoteFromJson(Map<String, dynamic> json) => Quote(
  list: json['list'] as String,
  net: json['net'] as String,
  validFrom: DateTime.parse(json['valid_from'] as String),
);

Map<String, dynamic> _$QuoteToJson(Quote instance) => <String, dynamic>{
  'list': instance.list,
  'net': instance.net,
  'valid_from': instance.validFrom.toIso8601String(),
};
