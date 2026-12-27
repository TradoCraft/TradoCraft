// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'put_away_proposal.g.dart';

/// A part of the goods and the place it goes to.
@JsonSerializable()
class PutAwayProposal {
  const PutAwayProposal({
    required this.location,
    required this.locationId,
    required this.quantity,
  });
  
  factory PutAwayProposal.fromJson(Map<String, Object?> json) => _$PutAwayProposalFromJson(json);
  
  /// `WAREHOUSE/LOCATION`
  final String location;
  @JsonKey(name: 'location_id')
  final String locationId;
  final String quantity;

  Map<String, Object?> toJson() => _$PutAwayProposalToJson(this);
}
