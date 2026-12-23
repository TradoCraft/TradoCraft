// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'line_suggestions.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LineSuggestions _$LineSuggestionsFromJson(Map<String, dynamic> json) =>
    LineSuggestions(
      items: (json['items'] as List<dynamic>)
          .map((e) => LineSuggestion.fromJson(e as Map<String, dynamic>))
          .toList(),
      payments: (json['payments'] as List<dynamic>)
          .map((e) => RegisteredPayment.fromJson(e as Map<String, dynamic>))
          .toList(),
      runs: (json['runs'] as List<dynamic>)
          .map((e) => RunSuggestion.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$LineSuggestionsToJson(LineSuggestions instance) =>
    <String, dynamic>{
      'items': instance.items,
      'payments': instance.payments,
      'runs': instance.runs,
    };
