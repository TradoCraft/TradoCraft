// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'account_selector.g.dart';

/// Accounts by code, kind and subkind; everything that is given has to match.
@JsonSerializable()
class AccountSelector {
  const AccountSelector({
    this.from,
    this.kind,
    this.rest,
    this.subkind,
    this.to,
  });
  
  factory AccountSelector.fromJson(Map<String, Object?> json) => _$AccountSelectorFromJson(json);
  
  /// The first code. `60` starts at 60, 600, 6000.
  @JsonKey(includeIfNull: false)
  final String? from;

  /// asset | liability | equity | income | expense
  @JsonKey(includeIfNull: false)
  final String? kind;

  /// Only the accounts that no other line of the layout takes, wherever that line is.
  @JsonKey(includeIfNull: false)
  final bool? rest;

  /// receivable, payable, bank, cash, stock, vat, fixed_asset, ...
  @JsonKey(includeIfNull: false)
  final String? subkind;

  /// The last code, with everything that starts with it: `64` includes 6499.
  @JsonKey(includeIfNull: false)
  final String? to;

  Map<String, Object?> toJson() => _$AccountSelectorToJson(this);
}
