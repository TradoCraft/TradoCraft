// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'revaluation.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Revaluation _$RevaluationFromJson(Map<String, dynamic> json) => Revaluation(
  createdAt: DateTime.parse(json['created_at'] as String),
  day: DateTime.parse(json['day'] as String),
  entryId: json['entry_id'] as String,
  gain: json['gain'] as String,
  id: json['id'] as String,
  loss: json['loss'] as String,
  rates: Map<String, String>.from(json['rates'] as Map),
  reversalId: json['reversal_id'] as String,
  entryNumber: json['entry_number'] as String?,
  undoneAt: json['undone_at'] == null
      ? null
      : DateTime.parse(json['undone_at'] as String),
);

Map<String, dynamic> _$RevaluationToJson(Revaluation instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'day': instance.day.toIso8601String(),
      'entry_id': instance.entryId,
      'entry_number': ?instance.entryNumber,
      'gain': instance.gain,
      'id': instance.id,
      'loss': instance.loss,
      'rates': instance.rates,
      'reversal_id': instance.reversalId,
      'undone_at': ?instance.undoneAt?.toIso8601String(),
    };
