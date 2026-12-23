// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'aged_partner.g.dart';

/// One row of the report: a partner, or what has none.
@JsonSerializable()
class AgedPartner {
  const AgedPartner({
    required this.notDue,
    required this.overdue,
    required this.total,
    this.partnerId,
    this.partnerName,
    this.partnerType,
  });
  
  factory AgedPartner.fromJson(Map<String, Object?> json) => _$AgedPartnerFromJson(json);
  
  @JsonKey(name: 'not_due')
  final String notDue;

  /// Overdue, one amount per column.
  final List<String> overdue;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;
  @JsonKey(includeIfNull: false,name: 'partner_name')
  final String? partnerName;
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;
  final String total;

  Map<String, Object?> toJson() => _$AgedPartnerToJson(this);
}
