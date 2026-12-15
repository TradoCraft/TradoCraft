// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'proposal_status.dart';

part 'price_proposal.g.dart';

/// The proposed zone price of one product.
@JsonSerializable()
class PriceProposal {
  const PriceProposal({
    required this.markupPercent,
    required this.priceIsIndicative,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.status,
    required this.supplierId,
    required this.supplierName,
    this.currentPrice,
    this.netPrice,
    this.proposedPrice,
  });
  
  factory PriceProposal.fromJson(Map<String, Object?> json) => _$PriceProposalFromJson(json);
  
  /// The zone price in effect on the start date.
  @JsonKey(includeIfNull: false,name: 'current_price')
  final String? currentPrice;
  @JsonKey(name: 'markup_percent')
  final String markupPercent;

  /// The supplier's price after its discount; none when the status says why.
  @JsonKey(includeIfNull: false,name: 'net_price')
  final String? netPrice;

  /// The supplier's list price is a guide only.
  @JsonKey(name: 'price_is_indicative')
  final bool priceIsIndicative;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;
  @JsonKey(includeIfNull: false,name: 'proposed_price')
  final String? proposedPrice;
  final ProposalStatus status;

  /// The preferred supplier of the product.
  @JsonKey(name: 'supplier_id')
  final String supplierId;
  @JsonKey(name: 'supplier_name')
  final String supplierName;

  Map<String, Object?> toJson() => _$PriceProposalToJson(this);
}
