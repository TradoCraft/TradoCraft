// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'reconciliation.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Reconciliation _$ReconciliationFromJson(Map<String, dynamic> json) =>
    Reconciliation(
      createdAt: DateTime.parse(json['created_at'] as String),
      id: json['id'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => ReconciledLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      exchangeEntryId: json['exchange_entry_id'] as String?,
    );

Map<String, dynamic> _$ReconciliationToJson(Reconciliation instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'exchange_entry_id': ?instance.exchangeEntryId,
      'id': instance.id,
      'lines': instance.lines,
    };
