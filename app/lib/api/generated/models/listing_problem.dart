// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'listing_problem.g.dart';

/// Something to look at before a listing is filed.
@JsonSerializable()
class ListingProblem {
  const ListingProblem({
    required this.code,
    required this.message,
  });
  
  factory ListingProblem.fromJson(Map<String, Object?> json) => _$ListingProblemFromJson(json);
  
  /// period | unfinished | vat_number | not_booked | by_hand | no_number | invalid_number |.
  /// not_counted | no_eu_number.
  final String code;
  final String message;

  Map<String, Object?> toJson() => _$ListingProblemToJson(this);
}
