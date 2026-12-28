// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'accuracy_figures.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccuracyFigures _$AccuracyFiguresFromJson(Map<String, dynamic> json) =>
    AccuracyFigures(
      correct: (json['correct'] as num).toInt(),
      counted: (json['counted'] as num).toInt(),
      recounted: (json['recounted'] as num).toInt(),
      shortage: json['shortage'] as String?,
      surplus: json['surplus'] as String?,
    );

Map<String, dynamic> _$AccuracyFiguresToJson(AccuracyFigures instance) =>
    <String, dynamic>{
      'correct': instance.correct,
      'counted': instance.counted,
      'recounted': instance.recounted,
      'shortage': ?instance.shortage,
      'surplus': ?instance.surplus,
    };
