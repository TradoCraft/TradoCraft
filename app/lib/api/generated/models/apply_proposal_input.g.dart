// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'apply_proposal_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ApplyProposalInput _$ApplyProposalInputFromJson(Map<String, dynamic> json) =>
    ApplyProposalInput(
      includeIndicative: json['include_indicative'] as bool?,
      productIds: (json['product_ids'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      validFrom: json['valid_from'] == null
          ? null
          : DateTime.parse(json['valid_from'] as String),
    );

Map<String, dynamic> _$ApplyProposalInputToJson(ApplyProposalInput instance) =>
    <String, dynamic>{
      'include_indicative': ?instance.includeIndicative,
      'product_ids': ?instance.productIds,
      'valid_from': ?instance.validFrom?.toIso8601String(),
    };
