// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'zone_price_proposal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ZonePriceProposal _$ZonePriceProposalFromJson(Map<String, dynamic> json) =>
    ZonePriceProposal(
      lines: (json['lines'] as List<dynamic>)
          .map((e) => PriceProposal.fromJson(e as Map<String, dynamic>))
          .toList(),
      rounding: json['rounding'] as String,
      validFrom: DateTime.parse(json['valid_from'] as String),
    );

Map<String, dynamic> _$ZonePriceProposalToJson(ZonePriceProposal instance) =>
    <String, dynamic>{
      'lines': instance.lines,
      'rounding': instance.rounding,
      'valid_from': instance.validFrom.toIso8601String(),
    };
