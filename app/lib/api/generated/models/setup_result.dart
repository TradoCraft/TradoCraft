// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'setup_result.g.dart';

@JsonSerializable()
class SetupResult {
  const SetupResult({
    required this.accountsCreated,
    required this.dimensionsCreated,
    required this.journalsCreated,
    required this.mappingsCreated,
    required this.taxMappingsCreated,
    this.fiscalYearId,
  });
  
  factory SetupResult.fromJson(Map<String, Object?> json) => _$SetupResultFromJson(json);
  
  @JsonKey(name: 'accounts_created')
  final int accountsCreated;
  @JsonKey(name: 'dimensions_created')
  final int dimensionsCreated;

  /// The fiscal year created for today, if there was none.
  @JsonKey(includeIfNull: false,name: 'fiscal_year_id')
  final String? fiscalYearId;
  @JsonKey(name: 'journals_created')
  final int journalsCreated;

  /// Posting roles that got the account of the generic chart.
  @JsonKey(name: 'mappings_created')
  final int mappingsCreated;

  /// VAT mappings added for the rates of the company's country.
  @JsonKey(name: 'tax_mappings_created')
  final int taxMappingsCreated;

  Map<String, Object?> toJson() => _$SetupResultToJson(this);
}
