// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'intra_eu_listing.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

IntraEuListing _$IntraEuListingFromJson(Map<String, dynamic> json) =>
    IntraEuListing(
      currency: json['currency'] as String,
      fromDate: DateTime.parse(json['from_date'] as String),
      lines: (json['lines'] as List<dynamic>)
          .map((e) => IntraEuListingLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      problems: (json['problems'] as List<dynamic>)
          .map((e) => ListingProblem.fromJson(e as Map<String, dynamic>))
          .toList(),
      toDate: DateTime.parse(json['to_date'] as String),
      total: json['total'] as String,
    );

Map<String, dynamic> _$IntraEuListingToJson(IntraEuListing instance) =>
    <String, dynamic>{
      'currency': instance.currency,
      'from_date': instance.fromDate.toIso8601String(),
      'lines': instance.lines,
      'problems': instance.problems,
      'to_date': instance.toDate.toIso8601String(),
      'total': instance.total,
    };
