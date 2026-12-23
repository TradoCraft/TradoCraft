// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'proposed_part.g.dart';

@JsonSerializable()
class ProposedPart {
  const ProposedPart({
    required this.amount,
    required this.documents,
    required this.lineIds,
    required this.partnerId,
    required this.partnerName,
    required this.partnerType,
    this.amountCurrency,
    this.currency,
  });
  
  factory ProposedPart.fromJson(Map<String, Object?> json) => _$ProposedPartFromJson(json);
  
  /// In the currency of the account, signed as the movement.
  final String amount;
  @JsonKey(includeIfNull: false,name: 'amount_currency')
  final String? amountCurrency;

  /// What it settles of items in another currency.
  @JsonKey(includeIfNull: false)
  final String? currency;

  /// The documents those lines are of.
  final List<String> documents;
  @JsonKey(name: 'line_ids')
  final List<String> lineIds;
  @JsonKey(name: 'partner_id')
  final String partnerId;
  @JsonKey(name: 'partner_name')
  final String partnerName;

  /// customer | supplier
  @JsonKey(name: 'partner_type')
  final String partnerType;

  Map<String, Object?> toJson() => _$ProposedPartToJson(this);
}
