// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'price_proposal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PriceProposal _$PriceProposalFromJson(Map<String, dynamic> json) =>
    PriceProposal(
      markupPercent: json['markup_percent'] as String,
      priceIsIndicative: json['price_is_indicative'] as bool,
      productCode: json['product_code'] as String,
      productId: json['product_id'] as String,
      productName: json['product_name'] as String,
      status: ProposalStatus.fromJson(json['status'] as String),
      supplierId: json['supplier_id'] as String,
      supplierName: json['supplier_name'] as String,
      currentPrice: json['current_price'] as String?,
      netPrice: json['net_price'] as String?,
      proposedPrice: json['proposed_price'] as String?,
    );

Map<String, dynamic> _$PriceProposalToJson(PriceProposal instance) =>
    <String, dynamic>{
      'current_price': ?instance.currentPrice,
      'markup_percent': instance.markupPercent,
      'net_price': ?instance.netPrice,
      'price_is_indicative': instance.priceIsIndicative,
      'product_code': instance.productCode,
      'product_id': instance.productId,
      'product_name': instance.productName,
      'proposed_price': ?instance.proposedPrice,
      'status': instance.status,
      'supplier_id': instance.supplierId,
      'supplier_name': instance.supplierName,
    };
