// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'warehouse_transfer_send.g.dart';

@JsonSerializable()
class WarehouseTransferSend {
  const WarehouseTransferSend({
    required this.version,
  });
  
  factory WarehouseTransferSend.fromJson(Map<String, Object?> json) => _$WarehouseTransferSendFromJson(json);
  
  /// The version that is sent. When the draft has another one by now, it is refused.
  final int version;

  Map<String, Object?> toJson() => _$WarehouseTransferSendToJson(this);
}
