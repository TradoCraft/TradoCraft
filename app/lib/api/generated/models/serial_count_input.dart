// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'serial_count_input.g.dart';

@JsonSerializable()
class SerialCountInput {
  const SerialCountInput({
    required this.locationId,
    this.note,
    this.productId,
  });
  
  factory SerialCountInput.fromJson(Map<String, Object?> json) => _$SerialCountInputFromJson(json);
  
  @JsonKey(name: 'location_id')
  final String locationId;
  @JsonKey(includeIfNull: false)
  final String? note;

  /// Only the units of this product.
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;

  Map<String, Object?> toJson() => _$SerialCountInputToJson(this);
}
