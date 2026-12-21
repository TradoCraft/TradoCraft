// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'einvoice_fix.dart';

part 'einvoice_problem.g.dart';

/// Something that keeps a document from being an electronic invoice.
@JsonSerializable()
class EinvoiceProblem {
  const EinvoiceProblem({
    required this.code,
    required this.fix,
    required this.message,
    this.line,
    this.value,
  });
  
  factory EinvoiceProblem.fromJson(Map<String, Object?> json) => _$EinvoiceProblemFromJson(json);
  
  /// Stable name, for example `buyer_vat_number_missing`.
  final String code;
  final EinvoiceFix fix;

  /// The line it is about, counted from 1.
  @JsonKey(includeIfNull: false)
  final int? line;

  /// The problem in English.
  final String message;

  /// The value it is about: the unit without a code, the number that is wrong.
  @JsonKey(includeIfNull: false)
  final String? value;

  Map<String, Object?> toJson() => _$EinvoiceProblemToJson(this);
}
