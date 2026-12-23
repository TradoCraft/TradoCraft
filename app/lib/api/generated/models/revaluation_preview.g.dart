// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'revaluation_preview.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RevaluationPreview _$RevaluationPreviewFromJson(Map<String, dynamic> json) =>
    RevaluationPreview(
      balances: (json['balances'] as List<dynamic>)
          .map((e) => RevaluedBalance.fromJson(e as Map<String, dynamic>))
          .toList(),
      currency: json['currency'] as String,
      day: DateTime.parse(json['day'] as String),
      gain: json['gain'] as String,
      loss: json['loss'] as String,
      bookedId: json['booked_id'] as String?,
    );

Map<String, dynamic> _$RevaluationPreviewToJson(RevaluationPreview instance) =>
    <String, dynamic>{
      'balances': instance.balances,
      'booked_id': ?instance.bookedId,
      'currency': instance.currency,
      'day': instance.day.toIso8601String(),
      'gain': instance.gain,
      'loss': instance.loss,
    };
