// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'accuracy_figures.dart';

part 'accuracy_group.g.dart';

@JsonSerializable()
class AccuracyGroup {
  const AccuracyGroup({
    required this.figures,
    required this.name,
  });
  
  factory AccuracyGroup.fromJson(Map<String, Object?> json) => _$AccuracyGroupFromJson(json);
  
  final AccuracyFigures figures;

  /// A class (A, B or C) or a month (2027-03).
  final String name;

  Map<String, Object?> toJson() => _$AccuracyGroupToJson(this);
}
