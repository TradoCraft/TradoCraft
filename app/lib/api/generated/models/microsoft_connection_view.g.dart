// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'microsoft_connection_view.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MicrosoftConnectionView _$MicrosoftConnectionViewFromJson(
  Map<String, dynamic> json,
) => MicrosoftConnectionView(
  connection: json['connection'] == null
      ? null
      : MicrosoftConnection.fromJson(
          json['connection'] as Map<String, dynamic>,
        ),
);

Map<String, dynamic> _$MicrosoftConnectionViewToJson(
  MicrosoftConnectionView instance,
) => <String, dynamic>{'connection': ?instance.connection};
