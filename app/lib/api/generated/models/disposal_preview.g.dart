// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'disposal_preview.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DisposalPreview _$DisposalPreviewFromJson(Map<String, dynamic> json) =>
    DisposalPreview(
      bookValue: json['book_value'] as String,
      depreciation: json['depreciation'] as String,
      result: json['result'] as String,
    );

Map<String, dynamic> _$DisposalPreviewToJson(DisposalPreview instance) =>
    <String, dynamic>{
      'book_value': instance.bookValue,
      'depreciation': instance.depreciation,
      'result': instance.result,
    };
