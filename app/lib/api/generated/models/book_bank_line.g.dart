// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'book_bank_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BookBankLine _$BookBankLineFromJson(Map<String, dynamic> json) => BookBankLine(
  parts: (json['parts'] as List<dynamic>?)
      ?.map((e) => BankLinePart.fromJson(e as Map<String, dynamic>))
      .toList(),
  paymentRunId: json['payment_run_id'] as String?,
);

Map<String, dynamic> _$BookBankLineToJson(BookBankLine instance) =>
    <String, dynamic>{
      'parts': ?instance.parts,
      'payment_run_id': ?instance.paymentRunId,
    };
