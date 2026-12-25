// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'delivery_package_content.dart';

part 'delivery_package.g.dart';

@JsonSerializable()
class DeliveryPackage {
  const DeliveryPackage({
    required this.contents,
    required this.id,
    required this.packageType,
    required this.position,
    this.heightCm,
    this.lengthCm,
    this.sscc,
    this.weightKg,
    this.widthCm,
  });
  
  factory DeliveryPackage.fromJson(Map<String, Object?> json) => _$DeliveryPackageFromJson(json);
  
  final List<DeliveryPackageContent> contents;
  @JsonKey(includeIfNull: false,name: 'height_cm')
  final String? heightCm;
  final String id;
  @JsonKey(includeIfNull: false,name: 'length_cm')
  final String? lengthCm;

  /// box | pallet | crate | envelope | other
  @JsonKey(name: 'package_type')
  final String packageType;

  /// The number of the package within the delivery note, from 1.
  final int position;

  /// Serial Shipping Container Code: 18 digits.
  @JsonKey(includeIfNull: false)
  final String? sscc;

  /// Gross weight.
  @JsonKey(includeIfNull: false,name: 'weight_kg')
  final String? weightKg;
  @JsonKey(includeIfNull: false,name: 'width_cm')
  final String? widthCm;

  Map<String, Object?> toJson() => _$DeliveryPackageToJson(this);
}
