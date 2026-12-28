// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'serial_count_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SerialCountInput _$SerialCountInputFromJson(Map<String, dynamic> json) =>
    SerialCountInput(
      locationId: json['location_id'] as String,
      note: json['note'] as String?,
      productId: json['product_id'] as String?,
    );

Map<String, dynamic> _$SerialCountInputToJson(SerialCountInput instance) =>
    <String, dynamic>{
      'location_id': instance.locationId,
      'note': ?instance.note,
      'product_id': ?instance.productId,
    };
