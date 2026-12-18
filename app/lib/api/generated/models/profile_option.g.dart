// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'profile_option.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProfileOption _$ProfileOptionFromJson(Map<String, dynamic> json) =>
    ProfileOption(
      value: json['value'] as String,
      labels: (json['labels'] as Map<String, dynamic>?)?.map(
        (k, e) => MapEntry(k, e as String),
      ),
    );

Map<String, dynamic> _$ProfileOptionToJson(ProfileOption instance) =>
    <String, dynamic>{'labels': ?instance.labels, 'value': instance.value};
