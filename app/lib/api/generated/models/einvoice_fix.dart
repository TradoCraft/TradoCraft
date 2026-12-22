// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

/// Where a problem is solved.
@JsonEnum()
enum EinvoiceFix {
  @JsonValue('customer')
  customer('customer'),
  @JsonValue('company')
  company('company'),
  @JsonValue('settings')
  settings('settings'),
  @JsonValue('unit')
  unit('unit'),
  @JsonValue('exchange_rate')
  exchangeRate('exchange_rate'),
  @JsonValue('document')
  document('document'),
  /// Default value for all unparsed values, allows backward compatibility when adding new values on the backend.
  $unknown(null);

  const EinvoiceFix(this.json);

  factory EinvoiceFix.fromJson(String json) => values.firstWhere(
        (e) => e.json == json,
        orElse: () => $unknown,
      );

  final String? json;
  String toJson() {
    final value = json;
    if (value == null) {
      throw StateError('Cannot convert enum value with null JSON representation to String. '
          'This usually happens for \$unknown or @JsonValue(null) entries.');
    }
    return value as String;
  }

  @override
  String toString() => json?.toString() ?? super.toString();
  /// Returns all defined enum values excluding the $unknown value.
  static List<EinvoiceFix> get $valuesDefined => values.where((value) => value != $unknown).toList();
}
