// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'recall_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RecallDetail _$RecallDetailFromJson(Map<String, dynamic> json) => RecallDetail(
  customers: (json['customers'] as List<dynamic>)
      .map((e) => RecallCustomer.fromJson(e as Map<String, dynamic>))
      .toList(),
  issuesWithoutCustomer: (json['issues_without_customer'] as num).toInt(),
  newCustomers: (json['new_customers'] as num).toInt(),
  openEnds: json['open_ends'] as bool,
  recall: Recall.fromJson(json['recall'] as Map<String, dynamic>),
  truncated: json['truncated'] as bool,
);

Map<String, dynamic> _$RecallDetailToJson(RecallDetail instance) =>
    <String, dynamic>{
      'customers': instance.customers,
      'issues_without_customer': instance.issuesWithoutCustomer,
      'new_customers': instance.newCustomers,
      'open_ends': instance.openEnds,
      'recall': instance.recall,
      'truncated': instance.truncated,
    };
