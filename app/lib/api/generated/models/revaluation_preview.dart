// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'revalued_balance.dart';

part 'revaluation_preview.g.dart';

@JsonSerializable()
class RevaluationPreview {
  const RevaluationPreview({
    required this.balances,
    required this.currency,
    required this.day,
    required this.gain,
    required this.loss,
    this.bookedId,
  });
  
  factory RevaluationPreview.fromJson(Map<String, Object?> json) => _$RevaluationPreviewFromJson(json);
  
  final List<RevaluedBalance> balances;

  /// The revaluation of that day that is booked already; undo it to book another.
  @JsonKey(includeIfNull: false,name: 'booked_id')
  final String? bookedId;

  /// The company currency, of every amount but `open`.
  final String currency;
  final DateTime day;
  final String gain;
  final String loss;

  Map<String, Object?> toJson() => _$RevaluationPreviewToJson(this);
}
