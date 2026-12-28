// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'count_plan_class.g.dart';

/// What a class holds and how far its counting is.
@JsonSerializable()
class CountPlanClass {
  const CountPlanClass({
    required this.classValue,
    required this.due,
    required this.perDay,
    required this.places,
    required this.products,
    this.value,
  });
  
  factory CountPlanClass.fromJson(Map<String, Object?> json) => _$CountPlanClassFromJson(json);
  
  /// A | B | C.
  /// The name has been replaced because it contains a keyword. Original name: `class`.
  @JsonKey(name: 'class')
  final String classValue;

  /// Of those, never counted or too long ago, and not in an open count.
  final int due;

  /// How many are put in a count each working day.
  @JsonKey(name: 'per_day')
  final int perDay;

  /// Products at a location with stock, as far as they are counted.
  final int places;
  final int products;

  /// Value of what was used, in the company currency. Only with `inventory.cost`.
  @JsonKey(includeIfNull: false)
  final String? value;

  Map<String, Object?> toJson() => _$CountPlanClassToJson(this);
}
