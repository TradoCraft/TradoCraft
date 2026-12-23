// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'bank_line_part.dart';

part 'book_bank_line.g.dart';

@JsonSerializable()
class BookBankLine {
  const BookBankLine({
    this.parts,
    this.paymentRunId,
  });
  
  factory BookBankLine.fromJson(Map<String, Object?> json) => _$BookBankLineFromJson(json);
  
  /// Empty with `payment_run_id`.
  @JsonKey(includeIfNull: false)
  final List<BankLinePart>? parts;

  /// The payment run the payment executes, instead of parts: the run books its transfers.
  @JsonKey(includeIfNull: false,name: 'payment_run_id')
  final String? paymentRunId;

  Map<String, Object?> toJson() => _$BookBankLineToJson(this);
}
