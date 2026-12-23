// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'bank_line_detail.g.dart';

/// A movement of a batch.
@JsonSerializable()
class BankLineDetail {
  const BankLineDetail({
    required this.account,
    required this.amount,
    required this.communication,
    required this.name,
    required this.reference,
  });
  
  factory BankLineDetail.fromJson(Map<String, Object?> json) => _$BankLineDetailFromJson(json);
  
  final String account;
  final String amount;
  final String communication;
  final String name;
  final String reference;

  Map<String, Object?> toJson() => _$BankLineDetailToJson(this);
}
