// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'accuracy_group.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccuracyGroup _$AccuracyGroupFromJson(Map<String, dynamic> json) =>
    AccuracyGroup(
      figures: AccuracyFigures.fromJson(
        json['figures'] as Map<String, dynamic>,
      ),
      name: json['name'] as String,
    );

Map<String, dynamic> _$AccuracyGroupToJson(AccuracyGroup instance) =>
    <String, dynamic>{'figures': instance.figures, 'name': instance.name};
