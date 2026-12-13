// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'applied_proposal.g.dart';

/// What applying a proposal did.
@JsonSerializable()
class AppliedProposal {
  const AppliedProposal({
    required this.skipped,
    required this.validFrom,
    required this.written,
  });
  
  factory AppliedProposal.fromJson(Map<String, Object?> json) => _$AppliedProposalFromJson(json);
  
  /// Products of the proposal that kept their price.
  final int skipped;
  @JsonKey(name: 'valid_from')
  final DateTime validFrom;

  /// Zone prices added or, for a price that had not started yet, corrected.
  final int written;

  Map<String, Object?> toJson() => _$AppliedProposalToJson(this);
}
