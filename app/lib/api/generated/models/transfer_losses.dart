// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'transfer_loss.dart';

part 'transfer_losses.g.dart';

@JsonSerializable()
class TransferLosses {
  const TransferLosses({
    required this.entries,
    required this.note,
  });
  
  factory TransferLosses.fromJson(Map<String, Object?> json) => _$TransferLossesFromJson(json);
  
  final List<TransferLoss> entries;

  /// What happened; required.
  final String note;

  Map<String, Object?> toJson() => _$TransferLossesToJson(this);
}
