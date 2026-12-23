// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'payment_run_created.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PaymentRunCreated _$PaymentRunCreatedFromJson(Map<String, dynamic> json) =>
    PaymentRunCreated(
      run: PaymentRun.fromJson(json['run'] as Map<String, dynamic>),
      skipped: (json['skipped'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
    );

Map<String, dynamic> _$PaymentRunCreatedToJson(PaymentRunCreated instance) =>
    <String, dynamic>{'run': instance.run, 'skipped': instance.skipped};
