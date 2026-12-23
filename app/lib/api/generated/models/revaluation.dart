// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'revaluation.g.dart';

@JsonSerializable()
class Revaluation {
  const Revaluation({
    required this.createdAt,
    required this.day,
    required this.entryId,
    required this.gain,
    required this.id,
    required this.loss,
    required this.rates,
    required this.reversalId,
    this.entryNumber,
    this.undoneAt,
  });
  
  factory Revaluation.fromJson(Map<String, Object?> json) => _$RevaluationFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  final DateTime day;
  @JsonKey(name: 'entry_id')
  final String entryId;
  @JsonKey(includeIfNull: false,name: 'entry_number')
  final String? entryNumber;
  final String gain;
  final String id;
  final String loss;

  /// The rate of each currency.
  final Map<String, String> rates;

  /// The entry of the day after, which takes it back.
  @JsonKey(name: 'reversal_id')
  final String reversalId;
  @JsonKey(includeIfNull: false,name: 'undone_at')
  final DateTime? undoneAt;

  Map<String, Object?> toJson() => _$RevaluationToJson(this);
}
