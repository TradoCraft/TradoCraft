// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'run_item.dart';

part 'run_payment.g.dart';

@JsonSerializable()
class RunPayment {
  const RunPayment({
    required this.amount,
    required this.bic,
    required this.endToEndId,
    required this.holder,
    required this.iban,
    required this.id,
    required this.items,
    required this.rejected,
    required this.remittance,
    required this.removed,
    required this.seq,
    required this.structured,
    required this.supplierId,
    required this.supplierName,
  });
  
  factory RunPayment.fromJson(Map<String, Object?> json) => _$RunPaymentFromJson(json);
  
  final String amount;
  final String bic;

  /// What the bank gives back for the transfer: the run's number and the sequence.
  @JsonKey(name: 'end_to_end_id')
  final String endToEndId;
  final String holder;

  /// The account and reference as they were when the run was prepared.
  final String iban;
  final String id;
  final List<RunItem> items;

  /// Taken out after the file was made: the file is not given out any more.
  final bool rejected;
  final String remittance;

  /// Taken out of the run: while it was prepared, or because the bank rejected it.
  final bool removed;
  final int seq;

  /// BBA (Belgian structured communication) | ISO (ISO 11649) | empty for free text
  final String structured;
  @JsonKey(name: 'supplier_id')
  final String supplierId;
  @JsonKey(name: 'supplier_name')
  final String supplierName;

  Map<String, Object?> toJson() => _$RunPaymentToJson(this);
}
