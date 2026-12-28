// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'count_accuracy.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CountAccuracy _$CountAccuracyFromJson(Map<String, dynamic> json) =>
    CountAccuracy(
      classes: (json['classes'] as List<dynamic>)
          .map((e) => AccuracyGroup.fromJson(e as Map<String, dynamic>))
          .toList(),
      from: DateTime.parse(json['from'] as String),
      months: (json['months'] as List<dynamic>)
          .map((e) => AccuracyGroup.fromJson(e as Map<String, dynamic>))
          .toList(),
      products: (json['products'] as List<dynamic>)
          .map((e) => AccuracyProduct.fromJson(e as Map<String, dynamic>))
          .toList(),
      to: DateTime.parse(json['to'] as String),
      total: AccuracyFigures.fromJson(json['total'] as Map<String, dynamic>),
    );

Map<String, dynamic> _$CountAccuracyToJson(CountAccuracy instance) =>
    <String, dynamic>{
      'classes': instance.classes,
      'from': instance.from.toIso8601String(),
      'months': instance.months,
      'products': instance.products,
      'to': instance.to.toIso8601String(),
      'total': instance.total,
    };
