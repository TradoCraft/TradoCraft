// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'asset_disposal.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AssetDisposal _$AssetDisposalFromJson(Map<String, dynamic> json) =>
    AssetDisposal(
      bookValue: json['book_value'] as String,
      disposedOn: DateTime.parse(json['disposed_on'] as String),
      entryId: json['entry_id'] as String,
      id: json['id'] as String,
      proceeds: json['proceeds'] as String,
      result: json['result'] as String,
      entryNumber: json['entry_number'] as String?,
    );

Map<String, dynamic> _$AssetDisposalToJson(AssetDisposal instance) =>
    <String, dynamic>{
      'book_value': instance.bookValue,
      'disposed_on': instance.disposedOn.toIso8601String(),
      'entry_id': instance.entryId,
      'entry_number': ?instance.entryNumber,
      'id': instance.id,
      'proceeds': instance.proceeds,
      'result': instance.result,
    };
