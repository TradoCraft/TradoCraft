// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'ledger_rebuilt.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LedgerRebuilt _$LedgerRebuiltFromJson(Map<String, dynamic> json) =>
    LedgerRebuilt(
      accountRows: (json['account_rows'] as num).toInt(),
      analyticRows: (json['analytic_rows'] as num).toInt(),
    );

Map<String, dynamic> _$LedgerRebuiltToJson(LedgerRebuilt instance) =>
    <String, dynamic>{
      'account_rows': instance.accountRows,
      'analytic_rows': instance.analyticRows,
    };
