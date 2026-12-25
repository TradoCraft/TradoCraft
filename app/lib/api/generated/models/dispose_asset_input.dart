// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'dispose_asset_input.g.dart';

@JsonSerializable()
class DisposeAssetInput {
  const DisposeAssetInput({
    required this.disposedOn,
    this.entryDate,
    this.proceeds,
    this.proceedsAccountId,
    this.version,
  });
  
  factory DisposeAssetInput.fromJson(Map<String, Object?> json) => _$DisposeAssetInputFromJson(json);
  
  /// The day it was sold or thrown away, today at the latest.
  @JsonKey(name: 'disposed_on')
  final DateTime disposedOn;

  /// The date of the entry when the day itself is in a closed period.
  @JsonKey(includeIfNull: false,name: 'entry_date')
  final DateTime? entryDate;

  /// The price without VAT, in the company currency; nothing when it was thrown away.
  @JsonKey(includeIfNull: false)
  final String? proceeds;

  /// The account the sale was booked on, such as the revenue account of its invoice; needed with.
  /// `proceeds`.
  @JsonKey(includeIfNull: false,name: 'proceeds_account_id')
  final String? proceedsAccountId;
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$DisposeAssetInputToJson(this);
}
