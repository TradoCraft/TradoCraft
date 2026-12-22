// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'link_bank_line.g.dart';

@JsonSerializable()
class LinkBankLine {
  const LinkBankLine({
    required this.ledgerLineId,
  });
  
  factory LinkBankLine.fromJson(Map<String, Object?> json) => _$LinkBankLineFromJson(json);
  
  /// A line with the same amount on the ledger account of the bank.
  @JsonKey(name: 'ledger_line_id')
  final String ledgerLineId;

  Map<String, Object?> toJson() => _$LinkBankLineToJson(this);
}
