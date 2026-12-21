// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'unbalanced_entry.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

UnbalancedEntry _$UnbalancedEntryFromJson(Map<String, dynamic> json) =>
    UnbalancedEntry(
      credit: json['credit'] as String,
      debit: json['debit'] as String,
      id: json['id'] as String,
      number: json['number'] as String?,
    );

Map<String, dynamic> _$UnbalancedEntryToJson(UnbalancedEntry instance) =>
    <String, dynamic>{
      'credit': instance.credit,
      'debit': instance.debit,
      'id': instance.id,
      'number': ?instance.number,
    };
