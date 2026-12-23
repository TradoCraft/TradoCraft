// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'book_line_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BookLineInput _$BookLineInputFromJson(Map<String, dynamic> json) =>
    BookLineInput(
      accountId: json['account_id'] as String?,
      entryId: json['entry_id'] as String?,
      label: json['label'] as String?,
      lineIds: (json['line_ids'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      partnerId: json['partner_id'] as String?,
      partnerType: json['partner_type'] as String?,
      paymentRunId: json['payment_run_id'] as String?,
    );

Map<String, dynamic> _$BookLineInputToJson(BookLineInput instance) =>
    <String, dynamic>{
      'account_id': ?instance.accountId,
      'entry_id': ?instance.entryId,
      'label': ?instance.label,
      'line_ids': ?instance.lineIds,
      'partner_id': ?instance.partnerId,
      'partner_type': ?instance.partnerType,
      'payment_run_id': ?instance.paymentRunId,
    };
