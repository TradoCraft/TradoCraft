// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'statement_item.g.dart';

@JsonSerializable()
class StatementItem {
  const StatementItem({
    required this.amount,
    required this.date,
    required this.daysOverdue,
    required this.document,
    required this.kind,
    required this.open,
    this.dueDate,
    this.paymentReference,
  });
  
  factory StatementItem.fromJson(Map<String, Object?> json) => _$StatementItemFromJson(json);
  
  final String amount;
  final DateTime date;

  /// 0 when it is not overdue.
  @JsonKey(name: 'days_overdue')
  final int daysOverdue;

  /// The number of the document, or what was written with a payment.
  final String document;

  /// None for a payment or a credit.
  @JsonKey(includeIfNull: false,name: 'due_date')
  final DateTime? dueDate;

  /// invoice | credit_note | payment | other
  final String kind;
  final String open;

  /// What to mention when paying it.
  @JsonKey(includeIfNull: false,name: 'payment_reference')
  final String? paymentReference;

  Map<String, Object?> toJson() => _$StatementItemToJson(this);
}
