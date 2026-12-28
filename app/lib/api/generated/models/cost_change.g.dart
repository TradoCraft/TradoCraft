// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'cost_change.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CostChange _$CostChangeFromJson(Map<String, dynamic> json) => CostChange(
  amount: json['amount'] as String,
  note: json['note'] as String,
  occurredAt: DateTime.parse(json['occurred_at'] as String),
  priceDifference: json['price_difference'] as String,
  quantity: json['quantity'] as String,
  reason: json['reason'] as String,
  seq: (json['seq'] as num).toInt(),
  averageAfter: json['average_after'] as String?,
  averageBefore: json['average_before'] as String?,
  createdByName: json['created_by_name'] as String?,
  documentId: json['document_id'] as String?,
  documentNumber: json['document_number'] as String?,
  documentType: json['document_type'] as String?,
);

Map<String, dynamic> _$CostChangeToJson(CostChange instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'average_after': ?instance.averageAfter,
      'average_before': ?instance.averageBefore,
      'created_by_name': ?instance.createdByName,
      'document_id': ?instance.documentId,
      'document_number': ?instance.documentNumber,
      'document_type': ?instance.documentType,
      'note': instance.note,
      'occurred_at': instance.occurredAt.toIso8601String(),
      'price_difference': instance.priceDifference,
      'quantity': instance.quantity,
      'reason': instance.reason,
      'seq': instance.seq,
    };
