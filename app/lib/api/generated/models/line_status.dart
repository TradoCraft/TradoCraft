// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

/// Outcome for one invoice line.
@JsonEnum()
enum LineStatus {
  @JsonValue('ok')
  ok('ok'),
  @JsonValue('not_received')
  notReceived('not_received'),
  @JsonValue('over_invoiced')
  overInvoiced('over_invoiced'),
  @JsonValue('price_variance')
  priceVariance('price_variance'),
  @JsonValue('no_po_line')
  noPoLine('no_po_line'),
  @JsonValue('over_credited')
  overCredited('over_credited'),
  /// Default value for all unparsed values, allows backward compatibility when adding new values on the backend.
  $unknown(null);

  const LineStatus(this.json);

  factory LineStatus.fromJson(String json) => values.firstWhere(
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
  static List<LineStatus> get $valuesDefined => values.where((value) => value != $unknown).toList();
}
