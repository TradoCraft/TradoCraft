// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'statement_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StatementLine _$StatementLineFromJson(Map<String, dynamic> json) =>
    StatementLine(
      amount: json['amount'] as String,
      bankReference: json['bank_reference'] as String,
      batchReference: json['batch_reference'] as String,
      bookingDate: DateTime.parse(json['booking_date'] as String),
      communication: json['communication'] as String,
      counterpartyAccount: json['counterparty_account'] as String,
      counterpartyName: json['counterparty_name'] as String,
      id: json['id'] as String,
      linked: json['linked'] as bool,
      seq: (json['seq'] as num).toInt(),
      statementId: json['statement_id'] as String,
      structuredReference: json['structured_reference'] as String,
      entryId: json['entry_id'] as String?,
      entryNumber: json['entry_number'] as String?,
      valueDate: json['value_date'] == null
          ? null
          : DateTime.parse(json['value_date'] as String),
    );

Map<String, dynamic> _$StatementLineToJson(StatementLine instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'bank_reference': instance.bankReference,
      'batch_reference': instance.batchReference,
      'booking_date': instance.bookingDate.toIso8601String(),
      'communication': instance.communication,
      'counterparty_account': instance.counterpartyAccount,
      'counterparty_name': instance.counterpartyName,
      'entry_id': ?instance.entryId,
      'entry_number': ?instance.entryNumber,
      'id': instance.id,
      'linked': instance.linked,
      'seq': instance.seq,
      'statement_id': instance.statementId,
      'structured_reference': instance.structuredReference,
      'value_date': ?instance.valueDate?.toIso8601String(),
    };
