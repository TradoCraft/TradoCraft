// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'price_proposal.dart';

part 'zone_price_proposal.g.dart';

/// The proposal for a zone and a start date.
@JsonSerializable()
class ZonePriceProposal {
  const ZonePriceProposal({
    required this.lines,
    required this.rounding,
    required this.validFrom,
  });
  
  factory ZonePriceProposal.fromJson(Map<String, Object?> json) => _$ZonePriceProposalFromJson(json);
  
  final List<PriceProposal> lines;

  /// The rounding step used: the zone's, or 0.01.
  final String rounding;
  @JsonKey(name: 'valid_from')
  final DateTime validFrom;

  Map<String, Object?> toJson() => _$ZonePriceProposalToJson(this);
}
