// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'put_away_proposal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PutAwayProposal _$PutAwayProposalFromJson(Map<String, dynamic> json) =>
    PutAwayProposal(
      location: json['location'] as String,
      locationId: json['location_id'] as String,
      quantity: json['quantity'] as String,
    );

Map<String, dynamic> _$PutAwayProposalToJson(PutAwayProposal instance) =>
    <String, dynamic>{
      'location': instance.location,
      'location_id': instance.locationId,
      'quantity': instance.quantity,
    };
