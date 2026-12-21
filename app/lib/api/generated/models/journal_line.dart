// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'line_analytic.dart';

part 'journal_line.g.dart';

@JsonSerializable()
class JournalLine {
  const JournalLine({
    required this.accountCode,
    required this.accountId,
    required this.accountName,
    required this.analytics,
    required this.credit,
    required this.debit,
    required this.id,
    required this.label,
    required this.lineNo,
    required this.taxTags,
    this.amountCurrency,
    this.currency,
    this.dueDate,
    this.partnerId,
    this.partnerType,
    this.rate,
    this.taxCode,
  });
  
  factory JournalLine.fromJson(Map<String, Object?> json) => _$JournalLineFromJson(json);
  
  @JsonKey(name: 'account_code')
  final String accountCode;
  @JsonKey(name: 'account_id')
  final String accountId;
  @JsonKey(name: 'account_name')
  final String accountName;
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;
  final List<LineAnalytic> analytics;
  final String credit;
  @JsonKey(includeIfNull: false)
  final String? currency;
  final String debit;
  @JsonKey(includeIfNull: false,name: 'due_date')
  final DateTime? dueDate;
  final String id;
  final String label;
  @JsonKey(name: 'line_no')
  final int lineNo;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;
  @JsonKey(includeIfNull: false)
  final String? rate;
  @JsonKey(includeIfNull: false,name: 'tax_code')
  final String? taxCode;
  @JsonKey(name: 'tax_tags')
  final List<String> taxTags;

  Map<String, Object?> toJson() => _$JournalLineToJson(this);
}
