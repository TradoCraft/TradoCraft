// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'invoice_line_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

InvoiceLineInput _$InvoiceLineInputFromJson(Map<String, dynamic> json) =>
    InvoiceLineInput(
      quantity: json['quantity'] as String,
      unitPrice: json['unit_price'] as String,
      analytics: (json['analytics'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      description: json['description'] as String?,
      nature: json['nature'] as String?,
      productId: json['product_id'] as String?,
      purchaseOrderLineId: json['purchase_order_line_id'] as String?,
      reverseChargeRate: json['reverse_charge_rate'] as String?,
      vatRate: json['vat_rate'] as String?,
    );

Map<String, dynamic> _$InvoiceLineInputToJson(InvoiceLineInput instance) =>
    <String, dynamic>{
      'analytics': ?instance.analytics,
      'description': ?instance.description,
      'nature': ?instance.nature,
      'product_id': ?instance.productId,
      'purchase_order_line_id': ?instance.purchaseOrderLineId,
      'quantity': instance.quantity,
      'reverse_charge_rate': ?instance.reverseChargeRate,
      'unit_price': instance.unitPrice,
      'vat_rate': ?instance.vatRate,
    };
