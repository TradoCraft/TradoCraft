// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'apply_proposal_input.g.dart';

/// Which proposed prices to store.
@JsonSerializable()
class ApplyProposalInput {
  const ApplyProposalInput({
    this.includeIndicative,
    this.productIds,
    this.validFrom,
  });
  
  factory ApplyProposalInput.fromJson(Map<String, Object?> json) => _$ApplyProposalInputFromJson(json);
  
  /// Also store prices derived from indicative supplier prices. Default: false.
  @JsonKey(includeIfNull: false,name: 'include_indicative')
  final bool? includeIndicative;

  /// Only these products; none: every product of the proposal.
  @JsonKey(includeIfNull: false,name: 'product_ids')
  final List<String>? productIds;

  /// Default: today. Not before today.
  @JsonKey(includeIfNull: false,name: 'valid_from')
  final DateTime? validFrom;

  Map<String, Object?> toJson() => _$ApplyProposalInputToJson(this);
}
