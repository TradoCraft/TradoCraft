// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'ledger_integrity.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LedgerIntegrity _$LedgerIntegrityFromJson(Map<String, dynamic> json) =>
    LedgerIntegrity(
      accountDifferences: (json['account_differences'] as List<dynamic>)
          .map((e) => BalanceDifference.fromJson(e as Map<String, dynamic>))
          .toList(),
      analyticDifferences: (json['analytic_differences'] as List<dynamic>)
          .map((e) => BalanceDifference.fromJson(e as Map<String, dynamic>))
          .toList(),
      ok: json['ok'] as bool,
      unbalancedEntries: (json['unbalanced_entries'] as List<dynamic>)
          .map((e) => UnbalancedEntry.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$LedgerIntegrityToJson(LedgerIntegrity instance) =>
    <String, dynamic>{
      'account_differences': instance.accountDifferences,
      'analytic_differences': instance.analyticDifferences,
      'ok': instance.ok,
      'unbalanced_entries': instance.unbalancedEntries,
    };
