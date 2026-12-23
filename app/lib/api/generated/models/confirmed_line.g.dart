// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'confirmed_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ConfirmedLine _$ConfirmedLineFromJson(Map<String, dynamic> json) =>
    ConfirmedLine(
      id: json['id'] as String,
      lineIds: (json['line_ids'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
      paymentRunId: json['payment_run_id'] as String?,
    );

Map<String, dynamic> _$ConfirmedLineToJson(ConfirmedLine instance) =>
    <String, dynamic>{
      'id': instance.id,
      'line_ids': instance.lineIds,
      'payment_run_id': ?instance.paymentRunId,
    };
