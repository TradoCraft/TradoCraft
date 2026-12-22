// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_state.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceState _$EinvoiceStateFromJson(Map<String, dynamic> json) =>
    EinvoiceState(
      blocksPosting: json['blocks_posting'] as bool,
      canSend: json['can_send'] as bool,
      connected: json['connected'] as bool,
      history: (json['history'] as List<dynamic>)
          .map((e) => EinvoiceEvent.fromJson(e as Map<String, dynamic>))
          .toList(),
      problems: (json['problems'] as List<dynamic>)
          .map((e) => EinvoiceProblem.fromJson(e as Map<String, dynamic>))
          .toList(),
      scope: EinvoiceScope.fromJson(json['scope'] as String),
      otherDelivery: json['other_delivery'] == null
          ? null
          : EinvoiceOtherDelivery.fromJson(
              json['other_delivery'] as Map<String, dynamic>,
            ),
      recipientId: json['recipient_id'] as String?,
      transmission: json['transmission'] == null
          ? null
          : EinvoiceTransmission.fromJson(
              json['transmission'] as Map<String, dynamic>,
            ),
      writtenAt: json['written_at'] == null
          ? null
          : DateTime.parse(json['written_at'] as String),
    );

Map<String, dynamic> _$EinvoiceStateToJson(EinvoiceState instance) =>
    <String, dynamic>{
      'blocks_posting': instance.blocksPosting,
      'can_send': instance.canSend,
      'connected': instance.connected,
      'history': instance.history,
      'other_delivery': ?instance.otherDelivery,
      'problems': instance.problems,
      'recipient_id': ?instance.recipientId,
      'scope': instance.scope,
      'transmission': ?instance.transmission,
      'written_at': ?instance.writtenAt?.toIso8601String(),
    };
