// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'gs1_element.g.dart';

/// One element of an element string: an AI and its data.
@JsonSerializable()
class Gs1Element {
  const Gs1Element({
    required this.ai,
    required this.value,
  });
  
  factory Gs1Element.fromJson(Map<String, Object?> json) => _$Gs1ElementFromJson(json);
  
  final String ai;
  final String value;

  Map<String, Object?> toJson() => _$Gs1ElementToJson(this);
}
