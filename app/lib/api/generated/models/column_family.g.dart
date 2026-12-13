// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'column_family.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ColumnFamily _$ColumnFamilyFromJson(Map<String, dynamic> json) => ColumnFamily(
  members: (json['members'] as List<dynamic>)
      .map((e) => FamilyMember.fromJson(e as Map<String, dynamic>))
      .toList(),
  prefix: json['prefix'] as String,
);

Map<String, dynamic> _$ColumnFamilyToJson(ColumnFamily instance) =>
    <String, dynamic>{'members': instance.members, 'prefix': instance.prefix};
