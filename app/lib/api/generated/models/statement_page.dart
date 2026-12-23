// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'statement_summary.dart';

part 'statement_page.g.dart';

@JsonSerializable()
class StatementPage {
  const StatementPage({
    required this.items,
    required this.total,
  });
  
  factory StatementPage.fromJson(Map<String, Object?> json) => _$StatementPageFromJson(json);
  
  final List<StatementSummary> items;
  final int total;

  Map<String, Object?> toJson() => _$StatementPageToJson(this);
}
