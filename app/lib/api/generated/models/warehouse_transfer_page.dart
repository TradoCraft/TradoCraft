// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'warehouse_transfer.dart';

part 'warehouse_transfer_page.g.dart';

@JsonSerializable()
class WarehouseTransferPage {
  const WarehouseTransferPage({
    required this.items,
    required this.total,
  });
  
  factory WarehouseTransferPage.fromJson(Map<String, Object?> json) => _$WarehouseTransferPageFromJson(json);
  
  final List<WarehouseTransfer> items;
  final int total;

  Map<String, Object?> toJson() => _$WarehouseTransferPageToJson(this);
}
