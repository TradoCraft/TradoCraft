// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'accounting_settings_input.g.dart';

@JsonSerializable()
class AccountingSettingsInput {
  const AccountingSettingsInput({
    this.automaticDepreciation,
    this.automaticPosting,
    this.lockDate,
    this.mode,
  });
  
  factory AccountingSettingsInput.fromJson(Map<String, Object?> json) => _$AccountingSettingsInputFromJson(json);
  
  /// Left as it is when not given.
  @JsonKey(includeIfNull: false,name: 'automatic_depreciation')
  final bool? automaticDepreciation;

  /// Left as it is when not given.
  @JsonKey(includeIfNull: false,name: 'automatic_posting')
  final bool? automaticPosting;

  /// Left as it is when not given; `null` clears it.
  @JsonKey(includeIfNull: false,name: 'lock_date')
  final DateTime? lockDate;

  /// export | book_of_record. Left as it is when not given.
  @JsonKey(includeIfNull: false)
  final String? mode;

  Map<String, Object?> toJson() => _$AccountingSettingsInputToJson(this);
}
