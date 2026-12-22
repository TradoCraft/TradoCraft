// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'dart:convert';
import 'dart:typed_data';
import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/einvoice_connection.dart';
import '../models/einvoice_connection_input.dart';
import '../models/einvoice_other_delivery_input.dart';
import '../models/einvoice_resolve_input.dart';
import '../models/einvoice_send_input.dart';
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

  /// Records that the customer got the document in another way than over Peppol.
  @POST('/api/v1/customer-invoices/{id}/einvoice/record-delivery')
  Future<EinvoiceState> recordEinvoiceDelivery({
    @Path('id') required String id,
    @Body() required EinvoiceOtherDeliveryInput body,
  });

  /// Settles an electronic invoice whose fate is unknown with what a person found out, or withdraws.
  /// one that was not sent yet.
  @POST('/api/v1/customer-invoices/{id}/einvoice/resolve')
  Future<EinvoiceState> resolveEinvoice({
    @Path('id') required String id,
    @Body() required EinvoiceResolveInput body,
  });

  /// Has the worker try again, or ask again how far it is, without waiting until it is due.
  @POST('/api/v1/customer-invoices/{id}/einvoice/retry')
  Future<EinvoiceState> retryEinvoice({
    @Path('id') required String id,
  });

  /// Sends the electronic invoice of a posted document: the worker does it within a minute or so.
  /// Also sends it again after it was refused or rejected.
  @POST('/api/v1/customer-invoices/{id}/einvoice/send')
  Future<EinvoiceState> sendEinvoice({
    @Path('id') required String id,
    @Body() required EinvoiceSendInput body,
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

  /// The company's account at the Peppol access point.
  @GET('/api/v1/finance/einvoice-settings/connection')
  Future<EinvoiceConnection> getEinvoiceConnection();

  /// Saves the account. The worker checks it on its next pass.
  @PUT('/api/v1/finance/einvoice-settings/connection')
  Future<EinvoiceConnection> updateEinvoiceConnection({
    @Body() required EinvoiceConnectionInput body,
  });

  /// The units of measure with their UN/ECE codes. They are shared by all companies.
  @GET('/api/v1/finance/einvoice-settings/units')
  Future<List<Uom>> listEinvoiceUnits();

  @PUT('/api/v1/finance/einvoice-settings/units')
  Future<Uom> setEinvoiceUnit({
    @Body() required EinvoiceUnitInput body,
  });
}
