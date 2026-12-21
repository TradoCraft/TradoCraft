// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'customer_input.g.dart';

@JsonSerializable()
class CustomerInput {
  const CustomerInput({
    required this.code,
    required this.name,
    required this.priceZoneId,
    this.active,
    this.blocked,
    this.blockedReason,
    this.city,
    this.countryCode,
    this.deliveryCity,
    this.deliveryCountryCode,
    this.deliveryPostalCode,
    this.deliveryStreet,
    this.discountPercent,
    this.email,
    this.expectedVersion,
    this.fax,
    this.invoiceReference,
    this.language,
    this.mobile,
    this.paymentTermsDays,
    this.peppolId,
    this.phone,
    this.postalCode,
    this.street,
    this.vatNumber,
    this.vatRegime,
    this.website,
  });
  
  factory CustomerInput.fromJson(Map<String, Object?> json) => _$CustomerInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;

  /// Blocks new quotations and orders. Left out: the stored value is kept (on create: false).
  @JsonKey(includeIfNull: false)
  final bool? blocked;

  /// Why the customer is blocked (at most 500 characters). Cleared when the customer is not.
  /// blocked. Left out: the stored value is kept.
  @JsonKey(includeIfNull: false,name: 'blocked_reason')
  final String? blockedReason;
  @JsonKey(includeIfNull: false)
  final String? city;
  final String code;
  @JsonKey(includeIfNull: false,name: 'country_code')
  final String? countryCode;
  @JsonKey(includeIfNull: false,name: 'delivery_city')
  final String? deliveryCity;

  /// Two-letter country code, or an empty string to clear. Left out: the stored value is kept.
  @JsonKey(includeIfNull: false,name: 'delivery_country_code')
  final String? deliveryCountryCode;
  @JsonKey(includeIfNull: false,name: 'delivery_postal_code')
  final String? deliveryPostalCode;

  /// Delivery address when it differs from the main address (all empty: same as the main one).
  /// Left out, the stored value is kept (on create: empty). Setting any of the four needs.
  /// `delivery_country_code`. An empty string clears.
  @JsonKey(includeIfNull: false,name: 'delivery_street')
  final String? deliveryStreet;
  @JsonKey(includeIfNull: false,name: 'discount_percent')
  final String? discountPercent;
  @JsonKey(includeIfNull: false)
  final String? email;

  /// The `version` the form was loaded with. On an update, a customer that has changed since is.
  /// refused (409 `record_changed`); left out, the save always goes through. Ignored on create.
  @JsonKey(includeIfNull: false,name: 'expected_version')
  final int? expectedVersion;

  /// At most 50 characters. Left out: the stored value is kept.
  @JsonKey(includeIfNull: false)
  final String? fax;

  /// At most 100 characters. Left out: the stored value is kept.
  @JsonKey(includeIfNull: false,name: 'invoice_reference')
  final String? invoiceReference;
  @JsonKey(includeIfNull: false)
  final String? language;

  /// At most 50 characters. Left out: the stored value is kept.
  @JsonKey(includeIfNull: false)
  final String? mobile;
  final String name;
  @JsonKey(includeIfNull: false,name: 'payment_terms_days')
  final int? paymentTermsDays;

  /// The Peppol address as `scheme:value`, for example `0208:0403170701`. Empty clears it. Left.
  /// out: the stored value is kept.
  @JsonKey(includeIfNull: false,name: 'peppol_id')
  final String? peppolId;
  @JsonKey(includeIfNull: false)
  final String? phone;
  @JsonKey(includeIfNull: false,name: 'postal_code')
  final String? postalCode;
  @JsonKey(name: 'price_zone_id')
  final String priceZoneId;
  @JsonKey(includeIfNull: false)
  final String? street;
  @JsonKey(includeIfNull: false,name: 'vat_number')
  final String? vatNumber;

  /// `domestic`, `domestic_reverse_charge`, `intra_eu` or `outside_eu`. When omitted on create,.
  /// derived automatically from the active company's country, the customer's country, and `vat_number`.
  @JsonKey(includeIfNull: false,name: 'vat_regime')
  final String? vatRegime;

  /// At most 200 characters, no scheme required. Left out: the stored value is kept.
  @JsonKey(includeIfNull: false)
  final String? website;

  Map<String, Object?> toJson() => _$CustomerInputToJson(this);
}
