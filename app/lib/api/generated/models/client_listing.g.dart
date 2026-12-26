// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'client_listing.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ClientListing _$ClientListingFromJson(Map<String, dynamic> json) =>
    ClientListing(
      currency: json['currency'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => ClientListingLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      problems: (json['problems'] as List<dynamic>)
          .map((e) => ListingProblem.fromJson(e as Map<String, dynamic>))
          .toList(),
      turnover: json['turnover'] as String,
      vat: json['vat'] as String,
      year: (json['year'] as num).toInt(),
    );

Map<String, dynamic> _$ClientListingToJson(ClientListing instance) =>
    <String, dynamic>{
      'currency': instance.currency,
      'lines': instance.lines,
      'problems': instance.problems,
      'turnover': instance.turnover,
      'vat': instance.vat,
      'year': instance.year,
    };
