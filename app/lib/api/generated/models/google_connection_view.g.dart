// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'google_connection_view.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

GoogleConnectionView _$GoogleConnectionViewFromJson(
  Map<String, dynamic> json,
) => GoogleConnectionView(
  connection: json['connection'] == null
      ? null
      : GoogleConnection.fromJson(json['connection'] as Map<String, dynamic>),
);

Map<String, dynamic> _$GoogleConnectionViewToJson(
  GoogleConnectionView instance,
) => <String, dynamic>{'connection': ?instance.connection};
