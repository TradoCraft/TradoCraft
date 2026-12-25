// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'delivery_package_content.g.dart';

@JsonSerializable()
class DeliveryPackageContent {
  const DeliveryPackageContent({
    required this.deliveryNoteLineId,
    required this.quantity,
  });
  
  factory DeliveryPackageContent.fromJson(Map<String, Object?> json) => _$DeliveryPackageContentFromJson(json);
  
  @JsonKey(name: 'delivery_note_line_id')
  final String deliveryNoteLineId;

  /// In the stock unit of the product.
  final String quantity;

  Map<String, Object?> toJson() => _$DeliveryPackageContentToJson(this);
}
