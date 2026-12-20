// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'account.g.dart';

@JsonSerializable()
class Account {
  const Account({
    required this.active,
    required this.code,
    required this.id,
    required this.kind,
    required this.name,
    required this.nameTranslations,
    required this.reconcilable,
    required this.subkind,
    required this.updatedAt,
    required this.used,
    required this.version,
    this.parentId,
  });
  
  factory Account.fromJson(Map<String, Object?> json) => _$AccountFromJson(json);
  
  final bool active;
  final String code;
  final String id;

  /// asset | liability | equity | income | expense
  final String kind;
  final String name;

  /// The name in other languages, by language code.
  @JsonKey(name: 'name_translations')
  final dynamic nameTranslations;
  @JsonKey(includeIfNull: false,name: 'parent_id')
  final String? parentId;

  /// Its lines are matched with each other (receivables, payables, bank).
  final bool reconcilable;

  /// receivable, payable, bank, cash, stock, vat, fixed_asset, ... or empty.
  final String subkind;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  /// True when posted lines use the account: its code and kind can no longer change.
  final bool used;
  final int version;

  Map<String, Object?> toJson() => _$AccountToJson(this);
}
