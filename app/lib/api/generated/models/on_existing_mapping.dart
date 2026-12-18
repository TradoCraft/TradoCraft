// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

/// What happens to existing mappings of the same entity and name that differ from the profile's.
@JsonEnum()
enum OnExistingMapping {
  @JsonValue('replace')
  replace('replace'),
  @JsonValue('skip')
  skip('skip'),
  @JsonValue('error')
  error('error'),
  /// Default value for all unparsed values, allows backward compatibility when adding new values on the backend.
  $unknown(null);

  const OnExistingMapping(this.json);

  factory OnExistingMapping.fromJson(String json) => values.firstWhere(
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
  static List<OnExistingMapping> get $valuesDefined => values.where((value) => value != $unknown).toList();
}
