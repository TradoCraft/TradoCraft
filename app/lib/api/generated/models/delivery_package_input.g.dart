// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'delivery_package_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DeliveryPackageInput _$DeliveryPackageInputFromJson(
  Map<String, dynamic> json,
) => DeliveryPackageInput(
  generateSscc: json['generate_sscc'] as bool?,
  heightCm: json['height_cm'] as String?,
  id: json['id'] as String?,
  lengthCm: json['length_cm'] as String?,
  packageType: json['package_type'] as String?,
  sscc: json['sscc'] as String?,
  weightKg: json['weight_kg'] as String?,
  widthCm: json['width_cm'] as String?,
);

Map<String, dynamic> _$DeliveryPackageInputToJson(
  DeliveryPackageInput instance,
) => <String, dynamic>{
  'generate_sscc': ?instance.generateSscc,
  'height_cm': ?instance.heightCm,
  'id': ?instance.id,
  'length_cm': ?instance.lengthCm,
  'package_type': ?instance.packageType,
  'sscc': ?instance.sscc,
  'weight_kg': ?instance.weightKg,
  'width_cm': ?instance.widthCm,
};
