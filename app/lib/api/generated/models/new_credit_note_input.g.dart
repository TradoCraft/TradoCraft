// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'new_credit_note_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

NewCreditNoteInput _$NewCreditNoteInputFromJson(Map<String, dynamic> json) =>
    NewCreditNoteInput(
      invoiceDate: DateTime.parse(json['invoice_date'] as String),
      invoiceNumber: json['invoice_number'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => CreditNoteLineInput.fromJson(e as Map<String, dynamic>))
          .toList(),
      dueDate: json['due_date'] == null
          ? null
          : DateTime.parse(json['due_date'] as String),
      notes: json['notes'] as String?,
    );

Map<String, dynamic> _$NewCreditNoteInputToJson(NewCreditNoteInput instance) =>
    <String, dynamic>{
      'due_date': ?instance.dueDate?.toIso8601String(),
      'invoice_date': instance.invoiceDate.toIso8601String(),
      'invoice_number': instance.invoiceNumber,
      'lines': instance.lines,
      'notes': ?instance.notes,
    };
