// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

/// Which occurrences of a repeating meeting a change or a cancellation is for.
@JsonEnum()
enum RecurrenceScope {
  /// The name has been replaced because it contains a keyword. Original name: `this`.
  @JsonValue('this')
  valueThis('this'),
  @JsonValue('following')
  following('following'),
  @JsonValue('all')
  all('all'),
  /// Default value for all unparsed values, allows backward compatibility when adding new values on the backend.
  $unknown(null);

  const RecurrenceScope(this.json);

  factory RecurrenceScope.fromJson(String json) => values.firstWhere(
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
  static List<RecurrenceScope> get $valuesDefined => values.where((value) => value != $unknown).toList();
}
