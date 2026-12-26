// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'belgian_vat_lines.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BelgianVatLines _$BelgianVatLinesFromJson(Map<String, dynamic> json) =>
    BelgianVatLines(
      lines: (json['lines'] as List<dynamic>)
          .map((e) => BelgianVatLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      truncated: json['truncated'] as bool,
    );

Map<String, dynamic> _$BelgianVatLinesToJson(BelgianVatLines instance) =>
    <String, dynamic>{'lines': instance.lines, 'truncated': instance.truncated};
