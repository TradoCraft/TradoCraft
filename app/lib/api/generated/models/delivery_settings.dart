// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'delivery_settings.g.dart';

@JsonSerializable()
class DeliverySettings {
  const DeliverySettings({
    required this.closurePolicy,
    this.gs1CompanyPrefix,
  });
  
  factory DeliverySettings.fromJson(Map<String, Object?> json) => _$DeliverySettingsFromJson(json);
  
  /// warn: the date is saved and the closure is shown as a warning (default) |.
  /// override: needs `delivery.override_closure` and a reason | block: always refused.
  @JsonKey(name: 'closure_policy')
  final String closurePolicy;

  /// The GS1 company prefix (4 to 12 digits) that the SSCCs generated for packages start with;.
  /// none when the company has no prefix. When saving: omitted keeps it, blank clears it.
  @JsonKey(includeIfNull: false,name: 'gs1_company_prefix')
  final String? gs1CompanyPrefix;

  Map<String, Object?> toJson() => _$DeliverySettingsToJson(this);
}
