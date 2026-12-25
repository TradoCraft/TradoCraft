// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'update_purchase_order_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

UpdatePurchaseOrderInput _$UpdatePurchaseOrderInputFromJson(
  Map<String, dynamic> json,
) => UpdatePurchaseOrderInput(
  analytics: (json['analytics'] as List<dynamic>?)
      ?.map((e) => e as String)
      .toList(),
  clearExpectedDeliveryDate: json['clear_expected_delivery_date'] as bool?,
  currency: json['currency'] as String?,
  expectedDeliveryDate: json['expected_delivery_date'] == null
      ? null
      : DateTime.parse(json['expected_delivery_date'] as String),
  lines: (json['lines'] as List<dynamic>?)
      ?.map((e) => NewPoLineInput.fromJson(e as Map<String, dynamic>))
      .toList(),
  notes: json['notes'] as String?,
);

Map<String, dynamic> _$UpdatePurchaseOrderInputToJson(
  UpdatePurchaseOrderInput instance,
) => <String, dynamic>{
  'analytics': ?instance.analytics,
  'clear_expected_delivery_date': ?instance.clearExpectedDeliveryDate,
  'currency': ?instance.currency,
  'expected_delivery_date': ?instance.expectedDeliveryDate?.toIso8601String(),
  'lines': ?instance.lines,
  'notes': ?instance.notes,
};
