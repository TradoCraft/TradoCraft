// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'delivery_package_input.g.dart';

@JsonSerializable()
class DeliveryPackageInput {
  const DeliveryPackageInput({
    this.generateSscc,
    this.heightCm,
    this.id,
    this.lengthCm,
    this.packageType,
    this.sscc,
    this.weightKg,
    this.widthCm,
  });
  
  factory DeliveryPackageInput.fromJson(Map<String, Object?> json) => _$DeliveryPackageInputFromJson(json);
  
  /// Gives a package without an SSCC the next one of the company (needs its GS1 company prefix.
  /// in the delivery settings).
  @JsonKey(includeIfNull: false,name: 'generate_sscc')
  final bool? generateSscc;
  @JsonKey(includeIfNull: false,name: 'height_cm')
  final String? heightCm;

  /// Chosen by the client when creating, so that sending the request again is harmless.
  @JsonKey(includeIfNull: false)
  final String? id;
  @JsonKey(includeIfNull: false,name: 'length_cm')
  final String? lengthCm;

  /// box (default) | pallet | crate | envelope | other
  @JsonKey(includeIfNull: false,name: 'package_type')
  final String? packageType;

  /// The SSCC of a label that is already on the package: 18 digits, also as scanned with its AI.
  /// (00).
  @JsonKey(includeIfNull: false)
  final String? sscc;
  @JsonKey(includeIfNull: false,name: 'weight_kg')
  final String? weightKg;
  @JsonKey(includeIfNull: false,name: 'width_cm')
  final String? widthCm;

  Map<String, Object?> toJson() => _$DeliveryPackageInputToJson(this);
}
