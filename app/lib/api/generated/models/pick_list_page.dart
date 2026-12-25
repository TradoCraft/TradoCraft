// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'pick_list_summary.dart';

part 'pick_list_page.g.dart';

@JsonSerializable()
class PickListPage {
  const PickListPage({
    required this.items,
    required this.total,
  });
  
  factory PickListPage.fromJson(Map<String, Object?> json) => _$PickListPageFromJson(json);
  
  final List<PickListSummary> items;
  final int total;

  Map<String, Object?> toJson() => _$PickListPageToJson(this);
}
