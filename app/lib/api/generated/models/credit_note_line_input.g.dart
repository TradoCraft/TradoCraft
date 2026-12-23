// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'credit_note_line_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CreditNoteLineInput _$CreditNoteLineInputFromJson(Map<String, dynamic> json) =>
    CreditNoteLineInput(
      creditedLineId: json['credited_line_id'] as String,
      quantity: json['quantity'] as String,
      unitPrice: json['unit_price'] as String?,
    );

Map<String, dynamic> _$CreditNoteLineInputToJson(
  CreditNoteLineInput instance,
) => <String, dynamic>{
  'credited_line_id': instance.creditedLineId,
  'quantity': instance.quantity,
  'unit_price': ?instance.unitPrice,
};
