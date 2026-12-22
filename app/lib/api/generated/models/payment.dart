// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'reconciliation.dart';

part 'payment.g.dart';

@JsonSerializable()
class Payment {
  const Payment({
    required this.entryId,
    this.entryNumber,
    this.reconciliation,
  });
  
  factory Payment.fromJson(Map<String, Object?> json) => _$PaymentFromJson(json);
  
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;

  /// The reconciliation with the open items, when some were given.
  @JsonKey(includeIfNull: false)
  final Reconciliation? reconciliation;

  Map<String, Object?> toJson() => _$PaymentToJson(this);
}
