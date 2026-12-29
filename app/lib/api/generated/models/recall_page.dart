// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'recall.dart';

part 'recall_page.g.dart';

@JsonSerializable()
class RecallPage {
  const RecallPage({
    required this.items,
    required this.total,
  });
  
  factory RecallPage.fromJson(Map<String, Object?> json) => _$RecallPageFromJson(json);
  
  final List<Recall> items;
  final int total;

  Map<String, Object?> toJson() => _$RecallPageToJson(this);
}
