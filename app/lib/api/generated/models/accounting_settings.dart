// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'accounting_settings.g.dart';

@JsonSerializable()
class AccountingSettings {
  const AccountingSettings({
    required this.automaticDepreciation,
    required this.automaticPosting,
    required this.countryCode,
    required this.mode,
    this.lockDate,
  });
  
  factory AccountingSettings.fromJson(Map<String, Object?> json) => _$AccountingSettingsFromJson(json);
  
  /// Whether the worker posts the depreciation of each month that has ended, in the name of.
  /// who switched this on.
  @JsonKey(name: 'automatic_depreciation')
  final bool automaticDepreciation;

  /// Whether documents post to the ledger when they are posted, approved or moved (L2). It can.
  /// only be switched on when every posting role has an account for the company.
  @JsonKey(name: 'automatic_posting')
  final bool automaticPosting;

  /// The company's country, which decides the statutory reports it has.
  @JsonKey(name: 'country_code')
  final String countryCode;

  /// Nothing can be posted on or before this date.
  @JsonKey(includeIfNull: false,name: 'lock_date')
  final DateTime? lockDate;

  /// export: the ledger is kept and exported to the external accounting package;.
  /// book_of_record: TradoCraft is the statutory ledger.
  final String mode;

  Map<String, Object?> toJson() => _$AccountingSettingsToJson(this);
}
