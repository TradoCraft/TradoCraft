// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'client_listing_line.dart';
import 'listing_problem.dart';

part 'client_listing.g.dart';

@JsonSerializable()
class ClientListing {
  const ClientListing({
    required this.currency,
    required this.lines,
    required this.problems,
    required this.turnover,
    required this.vat,
    required this.year,
  });
  
  factory ClientListing.fromJson(Map<String, Object?> json) => _$ClientListingFromJson(json);
  
  final String currency;

  /// By VAT number.
  final List<ClientListingLine> lines;
  final List<ListingProblem> problems;
  final String turnover;
  final String vat;
  final int year;

  Map<String, Object?> toJson() => _$ClientListingToJson(this);
}
