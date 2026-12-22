// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_other_delivery.g.dart';

/// How an invoice reached the customer without Peppol.
@JsonSerializable()
class EinvoiceOtherDelivery {
  const EinvoiceOtherDelivery({
    required this.deliveredOn,
    required this.method,
    required this.note,
    required this.recordedAt,
  });
  
  factory EinvoiceOtherDelivery.fromJson(Map<String, Object?> json) => _$EinvoiceOtherDeliveryFromJson(json);
  
  @JsonKey(name: 'delivered_on')
  final DateTime deliveredOn;

  /// `email`, `post`, `portal` or `other`.
  final String method;
  final String note;
  @JsonKey(name: 'recorded_at')
  final DateTime recordedAt;

  Map<String, Object?> toJson() => _$EinvoiceOtherDeliveryToJson(this);
}
