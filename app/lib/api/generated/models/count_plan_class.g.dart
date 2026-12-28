// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'count_plan_class.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CountPlanClass _$CountPlanClassFromJson(Map<String, dynamic> json) =>
    CountPlanClass(
      classValue: json['class'] as String,
      due: (json['due'] as num).toInt(),
      perDay: (json['per_day'] as num).toInt(),
      places: (json['places'] as num).toInt(),
      products: (json['products'] as num).toInt(),
      value: json['value'] as String?,
    );

Map<String, dynamic> _$CountPlanClassToJson(CountPlanClass instance) =>
    <String, dynamic>{
      'class': instance.classValue,
      'due': instance.due,
      'per_day': instance.perDay,
      'places': instance.places,
      'products': instance.products,
      'value': ?instance.value,
    };
