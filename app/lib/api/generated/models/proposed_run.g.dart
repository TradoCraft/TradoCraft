// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'proposed_run.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProposedRun _$ProposedRunFromJson(Map<String, dynamic> json) => ProposedRun(
  executionDate: DateTime.parse(json['execution_date'] as String),
  id: json['id'] as String,
  number: json['number'] as String,
  paymentCount: (json['payment_count'] as num).toInt(),
);

Map<String, dynamic> _$ProposedRunToJson(ProposedRun instance) =>
    <String, dynamic>{
      'execution_date': instance.executionDate.toIso8601String(),
      'id': instance.id,
      'number': instance.number,
      'payment_count': instance.paymentCount,
    };
