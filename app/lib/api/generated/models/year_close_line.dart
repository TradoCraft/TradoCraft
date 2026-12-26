// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'year_close_line.g.dart';

@JsonSerializable()
class YearCloseLine {
  const YearCloseLine({
    required this.accountId,
    required this.balance,
    required this.code,
    required this.kind,
    required this.name,
  });
  
  factory YearCloseLine.fromJson(Map<String, Object?> json) => _$YearCloseLineFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// The balance that is moved, positive for a debit.
  final String balance;
  final String code;

  /// income | expense
  final String kind;
  final String name;

  Map<String, Object?> toJson() => _$YearCloseLineToJson(this);
}
