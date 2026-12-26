// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'landed_cost.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LandedCost _$LandedCostFromJson(Map<String, dynamic> json) => LandedCost(
  amount: json['amount'] as String,
  basis: LandedCostBasis.fromJson(json['basis'] as String),
  createdAt: DateTime.parse(json['created_at'] as String),
  createdByName: json['created_by_name'] as String,
  currency: json['currency'] as String,
  description: json['description'] as String,
  id: json['id'] as String,
  lines: (json['lines'] as List<dynamic>)
      .map((e) => LandedCostLine.fromJson(e as Map<String, dynamic>))
      .toList(),
  cancelledAt: json['cancelled_at'] == null
      ? null
      : DateTime.parse(json['cancelled_at'] as String),
  invoiceLineId: json['invoice_line_id'] as String?,
);

Map<String, dynamic> _$LandedCostToJson(LandedCost instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'basis': instance.basis,
      'cancelled_at': ?instance.cancelledAt?.toIso8601String(),
      'created_at': instance.createdAt.toIso8601String(),
      'created_by_name': instance.createdByName,
      'currency': instance.currency,
      'description': instance.description,
      'id': instance.id,
      'invoice_line_id': ?instance.invoiceLineId,
      'lines': instance.lines,
    };
