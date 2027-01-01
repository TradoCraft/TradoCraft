// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'run_payment.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RunPayment _$RunPaymentFromJson(Map<String, dynamic> json) => RunPayment(
  amount: json['amount'] as String,
  bic: json['bic'] as String,
  endToEndId: json['end_to_end_id'] as String,
  holder: json['holder'] as String,
  iban: json['iban'] as String,
  id: json['id'] as String,
  items: (json['items'] as List<dynamic>)
      .map((e) => RunItem.fromJson(e as Map<String, dynamic>))
      .toList(),
  rejected: json['rejected'] as bool,
  remittance: json['remittance'] as String,
  removed: json['removed'] as bool,
  seq: (json['seq'] as num).toInt(),
  structured: json['structured'] as String,
  supplierId: json['supplier_id'] as String,
  supplierName: json['supplier_name'] as String,
);

Map<String, dynamic> _$RunPaymentToJson(RunPayment instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'bic': instance.bic,
      'end_to_end_id': instance.endToEndId,
      'holder': instance.holder,
      'iban': instance.iban,
      'id': instance.id,
      'items': instance.items,
      'rejected': instance.rejected,
      'remittance': instance.remittance,
      'removed': instance.removed,
      'seq': instance.seq,
      'structured': instance.structured,
      'supplier_id': instance.supplierId,
      'supplier_name': instance.supplierName,
    };
