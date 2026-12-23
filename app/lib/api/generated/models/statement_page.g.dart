// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'statement_page.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StatementPage _$StatementPageFromJson(Map<String, dynamic> json) =>
    StatementPage(
      items: (json['items'] as List<dynamic>)
          .map((e) => StatementSummary.fromJson(e as Map<String, dynamic>))
          .toList(),
      total: (json['total'] as num).toInt(),
    );

Map<String, dynamic> _$StatementPageToJson(StatementPage instance) =>
    <String, dynamic>{'items': instance.items, 'total': instance.total};
