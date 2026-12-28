// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'count_class.dart';

part 'count_class_page.g.dart';

@JsonSerializable()
class CountClassPage {
  const CountClassPage({
    required this.items,
    required this.total,
  });
  
  factory CountClassPage.fromJson(Map<String, Object?> json) => _$CountClassPageFromJson(json);
  
  final List<CountClass> items;
  final int total;

  Map<String, Object?> toJson() => _$CountClassPageToJson(this);
}
