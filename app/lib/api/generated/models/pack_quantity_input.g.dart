// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pack_quantity_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PackQuantityInput _$PackQuantityInputFromJson(Map<String, dynamic> json) =>
    PackQuantityInput(
      quantity: json['quantity'] as String,
      expectedQuantity: json['expected_quantity'] as String?,
    );

Map<String, dynamic> _$PackQuantityInputToJson(PackQuantityInput instance) =>
    <String, dynamic>{
      'expected_quantity': ?instance.expectedQuantity,
      'quantity': instance.quantity,
    };
