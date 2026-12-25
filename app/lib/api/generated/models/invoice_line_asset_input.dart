// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'invoice_line_asset_input.g.dart';

/// Which asset to make of an invoice line.
@JsonSerializable()
class InvoiceLineAssetInput {
  const InvoiceLineAssetInput({
    required this.categoryId,
    this.perUnit,
  });
  
  factory InvoiceLineAssetInput.fromJson(Map<String, Object?> json) => _$InvoiceLineAssetInputFromJson(json);
  
  /// Gives the asset its accounts, method and useful life.
  @JsonKey(name: 'category_id')
  final String categoryId;

  /// One asset per unit in place of one for the whole line; needs a whole quantity of at most.
  /// 100.
  @JsonKey(includeIfNull: false,name: 'per_unit')
  final bool? perUnit;

  Map<String, Object?> toJson() => _$InvoiceLineAssetInputToJson(this);
}
