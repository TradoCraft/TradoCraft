// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_state.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceState _$EinvoiceStateFromJson(Map<String, dynamic> json) =>
    EinvoiceState(
      blocksPosting: json['blocks_posting'] as bool,
      problems: (json['problems'] as List<dynamic>)
          .map((e) => EinvoiceProblem.fromJson(e as Map<String, dynamic>))
          .toList(),
      scope: EinvoiceScope.fromJson(json['scope'] as String),
      recipientId: json['recipient_id'] as String?,
      writtenAt: json['written_at'] == null
          ? null
          : DateTime.parse(json['written_at'] as String),
    );

Map<String, dynamic> _$EinvoiceStateToJson(EinvoiceState instance) =>
    <String, dynamic>{
      'blocks_posting': instance.blocksPosting,
      'problems': instance.problems,
      'recipient_id': ?instance.recipientId,
      'scope': instance.scope,
      'written_at': ?instance.writtenAt?.toIso8601String(),
    };
