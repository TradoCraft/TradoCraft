// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'transfer_arrival.g.dart';

/// Goods of one line that arrive or go back.
@JsonSerializable()
class TransferArrival {
  const TransferArrival({
    required this.id,
    required this.lineId,
    required this.locationId,
    required this.quantity,
  });
  
  factory TransferArrival.fromJson(Map<String, Object?> json) => _$TransferArrivalFromJson(json);
  
  /// Chosen by the client for the stock move; a retry with the same id books nothing twice.
  final String id;
  @JsonKey(name: 'line_id')
  final String lineId;

  /// Where the goods are put: in the warehouse they go to, or for a return in the one they left.
  @JsonKey(name: 'location_id')
  final String locationId;
  final String quantity;

  Map<String, Object?> toJson() => _$TransferArrivalToJson(this);
}
