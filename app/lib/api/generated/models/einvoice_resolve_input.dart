// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'einvoice_outcome.dart';

part 'einvoice_resolve_input.g.dart';

@JsonSerializable()
class EinvoiceResolveInput {
  const EinvoiceResolveInput({
    required this.outcome,
  });
  
  factory EinvoiceResolveInput.fromJson(Map<String, Object?> json) => _$EinvoiceResolveInputFromJson(json);
  
  final EinvoiceOutcome outcome;

  Map<String, Object?> toJson() => _$EinvoiceResolveInputToJson(this);
}
