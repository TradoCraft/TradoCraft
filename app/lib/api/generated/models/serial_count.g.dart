// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'serial_count.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SerialCount _$SerialCountFromJson(Map<String, dynamic> json) => SerialCount(
  createdAt: DateTime.parse(json['created_at'] as String),
  createdByName: json['created_by_name'] as String,
  foundCount: (json['found_count'] as num).toInt(),
  id: json['id'] as String,
  location: json['location'] as String,
  locationId: json['location_id'] as String,
  note: json['note'] as String,
  number: json['number'] as String,
  status: json['status'] as String,
  closedAt: json['closed_at'] == null
      ? null
      : DateTime.parse(json['closed_at'] as String),
  expectedCount: (json['expected_count'] as num?)?.toInt(),
  productCode: json['product_code'] as String?,
  productId: json['product_id'] as String?,
);

Map<String, dynamic> _$SerialCountToJson(SerialCount instance) =>
    <String, dynamic>{
      'closed_at': ?instance.closedAt?.toIso8601String(),
      'created_at': instance.createdAt.toIso8601String(),
      'created_by_name': instance.createdByName,
      'expected_count': ?instance.expectedCount,
      'found_count': instance.foundCount,
      'id': instance.id,
      'location': instance.location,
      'location_id': instance.locationId,
      'note': instance.note,
      'number': instance.number,
      'product_code': ?instance.productCode,
      'product_id': ?instance.productId,
      'status': instance.status,
    };
