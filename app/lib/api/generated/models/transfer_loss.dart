// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'transfer_loss.g.dart';

@JsonSerializable()
class TransferLoss {
  const TransferLoss({
    required this.id,
    required this.lineId,
    required this.quantity,
  });
  
  factory TransferLoss.fromJson(Map<String, Object?> json) => _$TransferLossFromJson(json);
  
  /// Chosen by the client for the stock move.
  final String id;
  @JsonKey(name: 'line_id')
  final String lineId;
  final String quantity;

  Map<String, Object?> toJson() => _$TransferLossToJson(this);
}
