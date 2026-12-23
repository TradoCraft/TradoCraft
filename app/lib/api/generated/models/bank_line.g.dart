// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankLine _$BankLineFromJson(Map<String, dynamic> json) => BankLine(
  amount: json['amount'] as String,
  bankReference: json['bank_reference'] as String,
  bookingDate: DateTime.parse(json['booking_date'] as String),
  communication: json['communication'] as String,
  counterpartyAccount: json['counterparty_account'] as String,
  counterpartyName: json['counterparty_name'] as String,
  details: (json['details'] as List<dynamic>)
      .map((e) => BankLineDetail.fromJson(e as Map<String, dynamic>))
      .toList(),
  id: json['id'] as String,
  position: (json['position'] as num).toInt(),
  reference: json['reference'] as String,
  status: json['status'] as String,
  duplicateDate: json['duplicate_date'] == null
      ? null
      : DateTime.parse(json['duplicate_date'] as String),
  entryId: json['entry_id'] as String?,
  entryNumber: json['entry_number'] as String?,
  possibleDuplicateDate: json['possible_duplicate_date'] == null
      ? null
      : DateTime.parse(json['possible_duplicate_date'] as String),
  possibleDuplicateOf: json['possible_duplicate_of'] as String?,
  proposal: json['proposal'] == null
      ? null
      : BankLineProposal.fromJson(json['proposal'] as Map<String, dynamic>),
  valueDate: json['value_date'] == null
      ? null
      : DateTime.parse(json['value_date'] as String),
);

Map<String, dynamic> _$BankLineToJson(BankLine instance) => <String, dynamic>{
  'amount': instance.amount,
  'bank_reference': instance.bankReference,
  'booking_date': instance.bookingDate.toIso8601String(),
  'communication': instance.communication,
  'counterparty_account': instance.counterpartyAccount,
  'counterparty_name': instance.counterpartyName,
  'details': instance.details,
  'duplicate_date': ?instance.duplicateDate?.toIso8601String(),
  'entry_id': ?instance.entryId,
  'entry_number': ?instance.entryNumber,
  'id': instance.id,
  'position': instance.position,
  'possible_duplicate_date': ?instance.possibleDuplicateDate?.toIso8601String(),
  'possible_duplicate_of': ?instance.possibleDuplicateOf,
  'proposal': ?instance.proposal,
  'reference': instance.reference,
  'status': instance.status,
  'value_date': ?instance.valueDate?.toIso8601String(),
};
