// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'supplier.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Supplier _$SupplierFromJson(Map<String, dynamic> json) => Supplier(
  active: json['active'] as bool,
  code: json['code'] as String,
  companyId: json['company_id'] as String,
  contactPerson: json['contact_person'] as String,
  country: json['country'] as String,
  createdAt: DateTime.parse(json['created_at'] as String),
  currency: json['currency'] as String,
  discountPercent: json['discount_percent'] as String,
  email: json['email'] as String,
  id: json['id'] as String,
  name: json['name'] as String,
  notes: json['notes'] as String,
  orderWeekdays: (json['order_weekdays'] as List<dynamic>)
      .map((e) => (e as num).toInt())
      .toList(),
  paymentTermsDays: (json['payment_terms_days'] as num).toInt(),
  phone: json['phone'] as String,
  taxId: json['tax_id'] as String,
  updatedAt: DateTime.parse(json['updated_at'] as String),
  version: (json['version'] as num?)?.toInt(),
);

Map<String, dynamic> _$SupplierToJson(Supplier instance) => <String, dynamic>{
  'active': instance.active,
  'code': instance.code,
  'company_id': instance.companyId,
  'contact_person': instance.contactPerson,
  'country': instance.country,
  'created_at': instance.createdAt.toIso8601String(),
  'currency': instance.currency,
  'discount_percent': instance.discountPercent,
  'email': instance.email,
  'id': instance.id,
  'name': instance.name,
  'notes': instance.notes,
  'order_weekdays': instance.orderWeekdays,
  'payment_terms_days': instance.paymentTermsDays,
  'phone': instance.phone,
  'tax_id': instance.taxId,
  'updated_at': instance.updatedAt.toIso8601String(),
  'version': ?instance.version,
};
