// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'dart:convert';
import 'dart:typed_data';
import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/einvoice_settings.dart';
import '../models/einvoice_state.dart';
import '../models/einvoice_unit_input.dart';
import '../models/uom.dart';
import '../models/update_einvoice_settings_input.dart';

part 'einvoicing_client.g.dart';

@RestApi()
abstract class EinvoicingClient {
  factory EinvoicingClient(Dio dio, {String? baseUrl}) = _EinvoicingClient;

  /// Whether a customer document gets an electronic invoice, and everything that is wrong with it.
  /// Works on a draft, so that it can be fixed before posting.
  @GET('/api/v1/customer-invoices/{id}/einvoice')
  Future<EinvoiceState> getEinvoice({
    @Path('id') required String id,
  });

  /// The electronic invoice of a posted document (Peppol BIS Billing 3.0, UBL). A 422 names every.
  /// problem when it cannot be made.
  @GET('/api/v1/customer-invoices/{id}/einvoice/xml')
  @DioResponseType(ResponseType.stream)
  Stream<String> downloadEinvoice({
    @Path('id') required String id,
  });

  @GET('/api/v1/finance/einvoice-settings')
  Future<EinvoiceSettings> getEinvoiceSettings();

  @PUT('/api/v1/finance/einvoice-settings')
  Future<EinvoiceSettings> updateEinvoiceSettings({
    @Body() required UpdateEinvoiceSettingsInput body,
  });

  /// The units of measure with their UN/ECE codes. They are shared by all companies.
  @GET('/api/v1/finance/einvoice-settings/units')
  Future<List<Uom>> listEinvoiceUnits();

  @PUT('/api/v1/finance/einvoice-settings/units')
  Future<Uom> setEinvoiceUnit({
    @Body() required EinvoiceUnitInput body,
  });
}
