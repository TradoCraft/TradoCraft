// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'ledger_rebuilt.g.dart';

@JsonSerializable()
class LedgerRebuilt {
  const LedgerRebuilt({
    required this.accountRows,
    required this.analyticRows,
  });
  
  factory LedgerRebuilt.fromJson(Map<String, Object?> json) => _$LedgerRebuiltFromJson(json);
  
  @JsonKey(name: 'account_rows')
  final int accountRows;
  @JsonKey(name: 'analytic_rows')
  final int analyticRows;

  Map<String, Object?> toJson() => _$LedgerRebuiltToJson(this);
}
