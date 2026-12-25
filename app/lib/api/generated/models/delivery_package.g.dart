// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'delivery_package.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DeliveryPackage _$DeliveryPackageFromJson(Map<String, dynamic> json) =>
    DeliveryPackage(
      contents: (json['contents'] as List<dynamic>)
          .map(
            (e) => DeliveryPackageContent.fromJson(e as Map<String, dynamic>),
          )
          .toList(),
      id: json['id'] as String,
      packageType: json['package_type'] as String,
      position: (json['position'] as num).toInt(),
      heightCm: json['height_cm'] as String?,
      lengthCm: json['length_cm'] as String?,
      sscc: json['sscc'] as String?,
      weightKg: json['weight_kg'] as String?,
      widthCm: json['width_cm'] as String?,
    );

Map<String, dynamic> _$DeliveryPackageToJson(DeliveryPackage instance) =>
    <String, dynamic>{
      'contents': instance.contents,
      'height_cm': ?instance.heightCm,
      'id': instance.id,
      'length_cm': ?instance.lengthCm,
      'package_type': instance.packageType,
      'position': instance.position,
      'sscc': ?instance.sscc,
      'weight_kg': ?instance.weightKg,
      'width_cm': ?instance.widthCm,
    };
