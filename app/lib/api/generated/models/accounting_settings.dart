// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'accounting_settings.g.dart';

@JsonSerializable()
class AccountingSettings {
  const AccountingSettings({
    required this.mode,
    this.lockDate,
  });
  
  factory AccountingSettings.fromJson(Map<String, Object?> json) => _$AccountingSettingsFromJson(json);
  
  /// Nothing can be posted on or before this date.
  @JsonKey(includeIfNull: false,name: 'lock_date')
  final DateTime? lockDate;

  /// export: the ledger is kept and exported to the external accounting package;.
  /// book_of_record: TradoCraft is the statutory ledger.
  final String mode;

  Map<String, Object?> toJson() => _$AccountingSettingsToJson(this);
}
