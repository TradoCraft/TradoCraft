// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'registered_payment.g.dart';

/// A payment registered by hand in the statement's journal, of the movement's amount, that no.
/// movement is linked to yet.
@JsonSerializable()
class RegisteredPayment {
  const RegisteredPayment({
    required this.entryDate,
    required this.entryId,
    required this.memo,
    required this.reference,
    this.entryNumber,
  });
  
  factory RegisteredPayment.fromJson(Map<String, Object?> json) => _$RegisteredPaymentFromJson(json);
  
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String memo;
  final String reference;

  Map<String, Object?> toJson() => _$RegisteredPaymentToJson(this);
}
