// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'vat_untagged.g.dart';

/// What is on a VAT account without a grid tag.
@JsonSerializable()
class VatUntagged {
  const VatUntagged({
    required this.accountId,
    required this.balance,
    required this.code,
    required this.credit,
    required this.debit,
    required this.lineCount,
    required this.name,
  });
  
  factory VatUntagged.fromJson(Map<String, Object?> json) => _$VatUntaggedFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// debit - credit
  final String balance;
  final String code;
  final String credit;
  final String debit;
  @JsonKey(name: 'line_count')
  final int lineCount;
  final String name;

  Map<String, Object?> toJson() => _$VatUntaggedToJson(this);
}
