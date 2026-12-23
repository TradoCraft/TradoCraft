// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'credit_note_line_input.dart';

part 'new_credit_note_input.g.dart';

/// Payload to register a draft credit note for an approved invoice.
@JsonSerializable()
class NewCreditNoteInput {
  const NewCreditNoteInput({
    required this.invoiceDate,
    required this.invoiceNumber,
    required this.lines,
    this.dueDate,
    this.notes,
  });
  
  factory NewCreditNoteInput.fromJson(Map<String, Object?> json) => _$NewCreditNoteInputFromJson(json);
  
  /// Due date; defaults to the credit note date.
  @JsonKey(includeIfNull: false,name: 'due_date')
  final DateTime? dueDate;

  /// Date on the credit note.
  @JsonKey(name: 'invoice_date')
  final DateTime invoiceDate;

  /// The supplier's credit note number.
  @JsonKey(name: 'invoice_number')
  final String invoiceNumber;

  /// What it credits; at least one line.
  final List<CreditNoteLineInput> lines;

  /// Free notes.
  @JsonKey(includeIfNull: false)
  final String? notes;

  Map<String, Object?> toJson() => _$NewCreditNoteInputToJson(this);
}
