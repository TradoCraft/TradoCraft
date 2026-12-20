// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'company_time_zone_input.g.dart';

@JsonSerializable()
class CompanyTimeZoneInput {
  const CompanyTimeZoneInput({
    required this.timeZone,
  });
  
  factory CompanyTimeZoneInput.fromJson(Map<String, Object?> json) => _$CompanyTimeZoneInputFromJson(json);
  
  @JsonKey(name: 'time_zone')
  final String timeZone;

  Map<String, Object?> toJson() => _$CompanyTimeZoneInputToJson(this);
}
