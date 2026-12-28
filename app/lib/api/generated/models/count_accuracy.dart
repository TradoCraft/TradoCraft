// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'accuracy_figures.dart';
import 'accuracy_group.dart';
import 'accuracy_product.dart';

part 'count_accuracy.g.dart';

@JsonSerializable()
class CountAccuracy {
  const CountAccuracy({
    required this.classes,
    required this.from,
    required this.months,
    required this.products,
    required this.to,
    required this.total,
  });
  
  factory CountAccuracy.fromJson(Map<String, Object?> json) => _$CountAccuracyFromJson(json);
  
  /// By the class the products have now. Products of a warehouse without a count plan have none.
  final List<AccuracyGroup> classes;
  final DateTime from;
  final List<AccuracyGroup> months;

  /// The products with the most value of differences, or without `inventory.cost` with the most.
  /// wrong lines; at most 20.
  final List<AccuracyProduct> products;
  final DateTime to;
  final AccuracyFigures total;

  Map<String, Object?> toJson() => _$CountAccuracyToJson(this);
}
