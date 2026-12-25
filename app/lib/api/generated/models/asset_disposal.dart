// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'asset_disposal.g.dart';

/// How an asset left the company.
@JsonSerializable()
class AssetDisposal {
  const AssetDisposal({
    required this.bookValue,
    required this.disposedOn,
    required this.entryId,
    required this.id,
    required this.proceeds,
    required this.result,
    this.entryNumber,
  });
  
  factory AssetDisposal.fromJson(Map<String, Object?> json) => _$AssetDisposalFromJson(json);
  
  /// The book value on that day.
  @JsonKey(name: 'book_value')
  final String bookValue;
  @JsonKey(name: 'disposed_on')
  final DateTime disposedOn;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String id;

  /// What it brought in, without VAT; 0 when it was thrown away.
  final String proceeds;

  /// The proceeds less the book value: a profit, or a loss when it is negative.
  final String result;

  Map<String, Object?> toJson() => _$AssetDisposalToJson(this);
}
