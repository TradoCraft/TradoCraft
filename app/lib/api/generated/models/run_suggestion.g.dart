// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'run_suggestion.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RunSuggestion _$RunSuggestionFromJson(Map<String, dynamic> json) =>
    RunSuggestion(
      bankAccountId: json['bank_account_id'] as String,
      bankIban: json['bank_iban'] as String,
      createdAt: DateTime.parse(json['created_at'] as String),
      createdBy: json['created_by'] as String,
      dueBy: DateTime.parse(json['due_by'] as String),
      executionDate: DateTime.parse(json['execution_date'] as String),
      id: json['id'] as String,
      journalCode: json['journal_code'] as String,
      journalId: json['journal_id'] as String,
      number: json['number'] as String,
      paymentCount: (json['payment_count'] as num).toInt(),
      status: json['status'] as String,
      total: json['total'] as String,
      certain: json['certain'] as bool,
      approvedAt: json['approved_at'] == null
          ? null
          : DateTime.parse(json['approved_at'] as String),
      approvedBy: json['approved_by'] as String?,
      entryId: json['entry_id'] as String?,
      entryNumber: json['entry_number'] as String?,
      executedAt: json['executed_at'] == null
          ? null
          : DateTime.parse(json['executed_at'] as String),
      exportedAt: json['exported_at'] == null
          ? null
          : DateTime.parse(json['exported_at'] as String),
    );

Map<String, dynamic> _$RunSuggestionToJson(RunSuggestion instance) =>
    <String, dynamic>{
      'approved_at': ?instance.approvedAt?.toIso8601String(),
      'approved_by': ?instance.approvedBy,
      'bank_account_id': instance.bankAccountId,
      'bank_iban': instance.bankIban,
      'created_at': instance.createdAt.toIso8601String(),
      'created_by': instance.createdBy,
      'due_by': instance.dueBy.toIso8601String(),
      'entry_id': ?instance.entryId,
      'entry_number': ?instance.entryNumber,
      'executed_at': ?instance.executedAt?.toIso8601String(),
      'execution_date': instance.executionDate.toIso8601String(),
      'exported_at': ?instance.exportedAt?.toIso8601String(),
      'id': instance.id,
      'journal_code': instance.journalCode,
      'journal_id': instance.journalId,
      'number': instance.number,
      'payment_count': instance.paymentCount,
      'status': instance.status,
      'total': instance.total,
      'certain': instance.certain,
    };
