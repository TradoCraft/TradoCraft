// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'supplier_bank_account.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SupplierBankAccount _$SupplierBankAccountFromJson(Map<String, dynamic> json) =>
    SupplierBankAccount(
      bic: json['bic'] as String,
      changedAt: DateTime.parse(json['changed_at'] as String),
      changedBy: json['changed_by'] as String,
      holder: json['holder'] as String,
      iban: json['iban'] as String,
      id: json['id'] as String,
      supplierId: json['supplier_id'] as String,
      supplierName: json['supplier_name'] as String,
      confirmedAt: json['confirmed_at'] == null
          ? null
          : DateTime.parse(json['confirmed_at'] as String),
      confirmedBy: json['confirmed_by'] as String?,
    );

Map<String, dynamic> _$SupplierBankAccountToJson(
  SupplierBankAccount instance,
) => <String, dynamic>{
  'bic': instance.bic,
  'changed_at': instance.changedAt.toIso8601String(),
  'changed_by': instance.changedBy,
  'confirmed_at': ?instance.confirmedAt?.toIso8601String(),
  'confirmed_by': ?instance.confirmedBy,
  'holder': instance.holder,
  'iban': instance.iban,
  'id': instance.id,
  'supplier_id': instance.supplierId,
  'supplier_name': instance.supplierName,
};
