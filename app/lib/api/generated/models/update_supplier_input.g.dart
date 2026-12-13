// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'update_supplier_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

UpdateSupplierInput _$UpdateSupplierInputFromJson(Map<String, dynamic> json) =>
    UpdateSupplierInput(
      active: json['active'] as bool?,
      code: json['code'] as String?,
      contactPerson: json['contact_person'] as String?,
      country: json['country'] as String?,
      currency: json['currency'] as String?,
      discountPercent: json['discount_percent'] as String?,
      email: json['email'] as String?,
      expectedVersion: (json['expected_version'] as num?)?.toInt(),
      name: json['name'] as String?,
      notes: json['notes'] as String?,
      orderWeekdays: (json['order_weekdays'] as List<dynamic>?)
          ?.map((e) => (e as num).toInt())
          .toList(),
      paymentTermsDays: (json['payment_terms_days'] as num?)?.toInt(),
      phone: json['phone'] as String?,
      taxId: json['tax_id'] as String?,
    );

Map<String, dynamic> _$UpdateSupplierInputToJson(
  UpdateSupplierInput instance,
) => <String, dynamic>{
  'active': ?instance.active,
  'code': ?instance.code,
  'contact_person': ?instance.contactPerson,
  'country': ?instance.country,
  'currency': ?instance.currency,
  'discount_percent': ?instance.discountPercent,
  'email': ?instance.email,
  'expected_version': ?instance.expectedVersion,
  'name': ?instance.name,
  'notes': ?instance.notes,
  'order_weekdays': ?instance.orderWeekdays,
  'payment_terms_days': ?instance.paymentTermsDays,
  'phone': ?instance.phone,
  'tax_id': ?instance.taxId,
};
