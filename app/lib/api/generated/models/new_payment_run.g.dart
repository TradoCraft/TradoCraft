// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'new_payment_run.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

NewPaymentRun _$NewPaymentRunFromJson(Map<String, dynamic> json) =>
    NewPaymentRun(
      bankAccountId: json['bank_account_id'] as String,
      dueBy: DateTime.parse(json['due_by'] as String),
      executionDate: DateTime.parse(json['execution_date'] as String),
    );

Map<String, dynamic> _$NewPaymentRunToJson(NewPaymentRun instance) =>
    <String, dynamic>{
      'bank_account_id': instance.bankAccountId,
      'due_by': instance.dueBy.toIso8601String(),
      'execution_date': instance.executionDate.toIso8601String(),
    };
