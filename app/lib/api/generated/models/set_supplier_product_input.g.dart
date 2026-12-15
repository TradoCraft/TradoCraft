// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'set_supplier_product_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SetSupplierProductInput _$SetSupplierProductInputFromJson(
  Map<String, dynamic> json,
) => SetSupplierProductInput(
  currency: json['currency'] as String?,
  isPreferred: json['is_preferred'] as bool?,
  leadTimeDays: (json['lead_time_days'] as num?)?.toInt(),
  moq: json['moq'] as String?,
  nonDiscountable: json['non_discountable'] as bool?,
  orderMultiple: json['order_multiple'] as String?,
  priceIsIndicative: json['price_is_indicative'] as bool?,
  priceOnRequest: json['price_on_request'] as bool?,
  supplierProductCode: json['supplier_product_code'] as String?,
  supplierProductName: json['supplier_product_name'] as String?,
  unitPrice: json['unit_price'] as String?,
  url: json['url'] as String?,
);

Map<String, dynamic> _$SetSupplierProductInputToJson(
  SetSupplierProductInput instance,
) => <String, dynamic>{
  'currency': ?instance.currency,
  'is_preferred': ?instance.isPreferred,
  'lead_time_days': ?instance.leadTimeDays,
  'moq': ?instance.moq,
  'non_discountable': ?instance.nonDiscountable,
  'order_multiple': ?instance.orderMultiple,
  'price_is_indicative': ?instance.priceIsIndicative,
  'price_on_request': ?instance.priceOnRequest,
  'supplier_product_code': ?instance.supplierProductCode,
  'supplier_product_name': ?instance.supplierProductName,
  'unit_price': ?instance.unitPrice,
  'url': ?instance.url,
};
