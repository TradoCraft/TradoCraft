// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'choice_option.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ChoiceOption _$ChoiceOptionFromJson(Map<String, dynamic> json) => ChoiceOption(
  value: json['value'] as String,
  labels: (json['labels'] as Map<String, dynamic>?)?.map(
    (k, e) => MapEntry(k, e as String),
  ),
);

Map<String, dynamic> _$ChoiceOptionToJson(ChoiceOption instance) =>
    <String, dynamic>{'labels': ?instance.labels, 'value': instance.value};
