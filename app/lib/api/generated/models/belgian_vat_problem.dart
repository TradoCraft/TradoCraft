// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'belgian_vat_problem.g.dart';

/// Something to look at before the return is filed.
@JsonSerializable()
class BelgianVatProblem {
  const BelgianVatProblem({
    required this.code,
    required this.message,
  });
  
  factory BelgianVatProblem.fromJson(Map<String, Object?> json) => _$BelgianVatProblemFromJson(json);
  
  /// period | vat_number | drafts | unknown_rate | without_figures | negative
  final String code;
  final String message;

  Map<String, Object?> toJson() => _$BelgianVatProblemToJson(this);
}
