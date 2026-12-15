// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'applied_proposal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AppliedProposal _$AppliedProposalFromJson(Map<String, dynamic> json) =>
    AppliedProposal(
      skipped: (json['skipped'] as num).toInt(),
      validFrom: DateTime.parse(json['valid_from'] as String),
      written: (json['written'] as num).toInt(),
    );

Map<String, dynamic> _$AppliedProposalToJson(AppliedProposal instance) =>
    <String, dynamic>{
      'skipped': instance.skipped,
      'valid_from': instance.validFrom.toIso8601String(),
      'written': instance.written,
    };
