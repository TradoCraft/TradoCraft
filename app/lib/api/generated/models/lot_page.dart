// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'lot.dart';

part 'lot_page.g.dart';

@JsonSerializable()
class LotPage {
  const LotPage({
    required this.items,
    required this.total,
  });
  
  factory LotPage.fromJson(Map<String, Object?> json) => _$LotPageFromJson(json);
  
  final List<Lot> items;
  final int total;

  Map<String, Object?> toJson() => _$LotPageToJson(this);
}
