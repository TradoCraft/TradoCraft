// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'line_suggestion.dart';
import 'registered_payment.dart';
import 'run_suggestion.dart';

part 'line_suggestions.g.dart';

@JsonSerializable()
class LineSuggestions {
  const LineSuggestions({
    required this.items,
    required this.payments,
    required this.runs,
  });
  
  factory LineSuggestions.fromJson(Map<String, Object?> json) => _$LineSuggestionsFromJson(json);
  
  /// Open items, best first.
  final List<LineSuggestion> items;

  /// Payments registered by hand that may be this movement, nearest date first.
  final List<RegisteredPayment> payments;

  /// Exported payment runs of the account with the movement's total.
  final List<RunSuggestion> runs;

  Map<String, Object?> toJson() => _$LineSuggestionsToJson(this);
}
