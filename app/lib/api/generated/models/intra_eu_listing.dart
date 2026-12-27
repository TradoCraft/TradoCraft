// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'intra_eu_listing_line.dart';
import 'listing_problem.dart';

part 'intra_eu_listing.g.dart';

@JsonSerializable()
class IntraEuListing {
  const IntraEuListing({
    required this.currency,
    required this.fromDate,
    required this.lines,
    required this.problems,
    required this.toDate,
    required this.total,
  });
  
  factory IntraEuListing.fromJson(Map<String, Object?> json) => _$IntraEuListingFromJson(json);
  
  final String currency;
  @JsonKey(name: 'from_date')
  final DateTime fromDate;

  /// By VAT number and code.
  final List<IntraEuListingLine> lines;
  final List<ListingProblem> problems;
  @JsonKey(name: 'to_date')
  final DateTime toDate;

  /// Grids 44 and 46 less 48 of the VAT return of the same periods, as far as customers are known.
  final String total;

  Map<String, Object?> toJson() => _$IntraEuListingToJson(this);
}
