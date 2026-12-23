// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'statement_item.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StatementItem _$StatementItemFromJson(Map<String, dynamic> json) =>
    StatementItem(
      amount: json['amount'] as String,
      date: DateTime.parse(json['date'] as String),
      daysOverdue: (json['days_overdue'] as num).toInt(),
      document: json['document'] as String,
      kind: json['kind'] as String,
      open: json['open'] as String,
      dueDate: json['due_date'] == null
          ? null
          : DateTime.parse(json['due_date'] as String),
      paymentReference: json['payment_reference'] as String?,
    );

Map<String, dynamic> _$StatementItemToJson(StatementItem instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'date': instance.date.toIso8601String(),
      'days_overdue': instance.daysOverdue,
      'document': instance.document,
      'due_date': ?instance.dueDate?.toIso8601String(),
      'kind': instance.kind,
      'open': instance.open,
      'payment_reference': ?instance.paymentReference,
    };
