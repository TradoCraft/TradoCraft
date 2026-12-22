// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'credit_note_line_input.g.dart';

/// A line of a credit note: what it credits of a line of the invoice.
@JsonSerializable()
class CreditNoteLineInput {
  const CreditNoteLineInput({
    required this.creditedLineId,
    required this.quantity,
    this.unitPrice,
  });
  
  factory CreditNoteLineInput.fromJson(Map<String, Object?> json) => _$CreditNoteLineInputFromJson(json);
  
  /// The invoice line credited.
  @JsonKey(name: 'credited_line_id')
  final String creditedLineId;

  /// Quantity credited (greater than zero, at most 4 decimals).
  final String quantity;

  /// Unit price credited, excluding VAT; defaults to the invoice line's.
  @JsonKey(includeIfNull: false,name: 'unit_price')
  final String? unitPrice;

  Map<String, Object?> toJson() => _$CreditNoteLineInputToJson(this);
}
