// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'recall.dart';
import 'recall_customer.dart';

part 'recall_detail.g.dart';

@JsonSerializable()
class RecallDetail {
  const RecallDetail({
    required this.customers,
    required this.issuesWithoutCustomer,
    required this.newCustomers,
    required this.openEnds,
    required this.recall,
    required this.truncated,
  });
  
  factory RecallDetail.fromJson(Map<String, Object?> json) => _$RecallDetailFromJson(json);
  
  final List<RecallCustomer> customers;

  /// How often the goods went out without a customer being named.
  @JsonKey(name: 'issues_without_customer')
  final int issuesWithoutCustomer;

  /// Customers the trace finds now who are not on the list: `refresh` adds them.
  @JsonKey(name: 'new_customers')
  final int newCustomers;

  /// Goods went into products without lots or serial numbers, so somebody may be missing.
  @JsonKey(name: 'open_ends')
  final bool openEnds;
  final Recall recall;

  /// There were more lots and units than can be followed.
  final bool truncated;

  Map<String, Object?> toJson() => _$RecallDetailToJson(this);
}
