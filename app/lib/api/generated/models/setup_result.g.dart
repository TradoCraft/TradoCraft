// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'setup_result.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SetupResult _$SetupResultFromJson(Map<String, dynamic> json) => SetupResult(
  accountsCreated: (json['accounts_created'] as num).toInt(),
  dimensionsCreated: (json['dimensions_created'] as num).toInt(),
  journalsCreated: (json['journals_created'] as num).toInt(),
  mappingsCreated: (json['mappings_created'] as num).toInt(),
  taxMappingsCreated: (json['tax_mappings_created'] as num).toInt(),
  fiscalYearId: json['fiscal_year_id'] as String?,
);

Map<String, dynamic> _$SetupResultToJson(SetupResult instance) =>
    <String, dynamic>{
      'accounts_created': instance.accountsCreated,
      'dimensions_created': instance.dimensionsCreated,
      'fiscal_year_id': ?instance.fiscalYearId,
      'journals_created': instance.journalsCreated,
      'mappings_created': instance.mappingsCreated,
      'tax_mappings_created': instance.taxMappingsCreated,
    };
