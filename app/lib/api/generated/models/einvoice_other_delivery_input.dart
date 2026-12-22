// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_other_delivery_input.g.dart';

@JsonSerializable()
class EinvoiceOtherDeliveryInput {
  const EinvoiceOtherDeliveryInput({
    required this.deliveredOn,
    required this.method,
    this.note,
  });
  
  factory EinvoiceOtherDeliveryInput.fromJson(Map<String, Object?> json) => _$EinvoiceOtherDeliveryInputFromJson(json);
  
  @JsonKey(name: 'delivered_on')
  final DateTime deliveredOn;

  /// `email`, `post`, `portal` or `other`.
  final String method;
  @JsonKey(includeIfNull: false)
  final String? note;

  Map<String, Object?> toJson() => _$EinvoiceOtherDeliveryInputToJson(this);
}
