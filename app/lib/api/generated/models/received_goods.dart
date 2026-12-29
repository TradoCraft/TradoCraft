// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'received_goods.g.dart';

/// What one customer received.
@JsonSerializable()
class ReceivedGoods {
  const ReceivedGoods({
    required this.kind,
    required this.number,
    required this.productCode,
    required this.productName,
    required this.quantity,
    required this.unit,
    this.documentNumber,
    this.documentType,
    this.shippedAt,
  });
  
  factory ReceivedGoods.fromJson(Map<String, Object?> json) => _$ReceivedGoodsFromJson(json);
  
  /// The delivery note or order, when there is one that the user may see.
  @JsonKey(includeIfNull: false,name: 'document_number')
  final String? documentNumber;

  /// delivery_note | sales_order
  @JsonKey(includeIfNull: false,name: 'document_type')
  final String? documentType;

  /// lot | serial
  final String kind;

  /// The lot or serial number.
  final String number;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_name')
  final String productName;
  final String quantity;
  @JsonKey(includeIfNull: false,name: 'shipped_at')
  final DateTime? shippedAt;
  final String unit;

  Map<String, Object?> toJson() => _$ReceivedGoodsToJson(this);
}
