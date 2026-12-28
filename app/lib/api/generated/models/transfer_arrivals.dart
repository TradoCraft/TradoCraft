// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'transfer_arrival.dart';

part 'transfer_arrivals.g.dart';

@JsonSerializable()
class TransferArrivals {
  const TransferArrivals({
    required this.entries,
  });
  
  factory TransferArrivals.fromJson(Map<String, Object?> json) => _$TransferArrivalsFromJson(json);
  
  final List<TransferArrival> entries;

  Map<String, Object?> toJson() => _$TransferArrivalsToJson(this);
}
