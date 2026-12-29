// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/mrp_conversion.dart';
import '../models/mrp_convert_input.dart';
import '../models/mrp_forecast.dart';
import '../models/mrp_forecast_input.dart';
import '../models/mrp_forecast_update.dart';
import '../models/mrp_proposal.dart';
import '../models/mrp_run.dart';
import '../models/mrp_run_input.dart';
import '../models/mrp_schedule.dart';
import '../models/mrp_schedule_input.dart';

part 'mrp_client.g.dart';

@RestApi()
abstract class MrpClient {
  factory MrpClient(Dio dio, {String? baseUrl}) = _MrpClient;

  /// The demand forecasts, by product code and period, a page at a time (`limit`, and `after` with the.
  /// id of the last one of the page before).
  ///
  /// [past] - Also the periods that are over; left out by default.
  ///
  /// [limit] - How many to return: 1 to 500, default 100.
  ///
  /// [after] - Continue after this forecast (the last of the previous page).
  @GET('/api/v1/mrp/forecasts')
  Future<List<MrpForecast>> listForecasts({
    @Query('product_id') String? productId,
    @Query('past') bool? past,
    @Query('limit') int? limit,
    @Query('after') String? after,
  });

  /// Enters what is expected to be sold of a product, for one or more periods; all or none. The next.
  /// planning run counts with it.
  @POST('/api/v1/mrp/forecasts')
  Future<List<MrpForecast>> createForecasts({
    @Body() required MrpForecastInput body,
  });

  /// Changes the period, the quantity or the notes of a forecast.
  @PUT('/api/v1/mrp/forecasts/{id}')
  Future<MrpForecast> updateForecast({
    @Path('id') required String id,
    @Body() required MrpForecastUpdate body,
  });

  /// Removes a forecast: the next planning run no longer counts with it.
  @DELETE('/api/v1/mrp/forecasts/{id}')
  Future<void> deleteForecast({
    @Path('id') required String id,
  });

  /// The proposals, by the day to order, a page at a time (`limit`, and `after` with the id of the.
  /// last one of the page before). What the user may not read (production or purchasing) is left out.
  ///
  /// [status] - `open` (default), `converted`, `dismissed`, `superseded` or `all`.
  ///
  /// [kind] - `purchase` or `production`.
  ///
  /// [limit] - How many to return: 1 to 500, default 100.
  ///
  /// [after] - Continue after this proposal (the last of the previous page): the list is ordered by the day.
  /// to order, the need date, the product code and the id, so the next page starts right after it.
  @GET('/api/v1/mrp/proposals')
  Future<List<MrpProposal>> listProposals({
    @Query('status') String? status,
    @Query('kind') String? kind,
    @Query('product_id') String? productId,
    @Query('run_id') String? runId,
    @Query('limit') int? limit,
    @Query('after') String? after,
  });

  /// Turns an open proposal into a draft purchase order (for the supplier of the proposal, at the.
  /// price of its supplier product, or the standard cost) or a released production order (for stock,.
  /// ready on the need date). Nothing is approved or sent.
  @POST('/api/v1/mrp/proposals/{id}/convert')
  Future<MrpConversion> convertProposal({
    @Path('id') required String id,
    @Body() required MrpConvertInput body,
  });

  /// Dismisses an open proposal: it stays in the list of dismissed ones and is not proposed again.
  /// by itself (a later run looks at the requirements afresh).
  @POST('/api/v1/mrp/proposals/{id}/dismiss')
  Future<MrpProposal> dismissProposal({
    @Path('id') required String id,
  });

  /// The latest runs, newest first (at most 20).
  @GET('/api/v1/mrp/runs')
  Future<List<MrpRun>> listRuns();

  /// Plans the requirements of the company: what customers wait for and what production uses, against.
  /// stock and what is on order, and proposes what to buy or build. The open proposals of earlier runs.
  /// are replaced within the scope of the run. Nothing is ordered until a proposal is converted.
  @POST('/api/v1/mrp/runs')
  Future<MrpRun> startRun({
    @Body() required MrpRunInput body,
  });

  /// When the worker plans the requirements by itself, and how the last time went.
  @GET('/api/v1/mrp/schedule')
  Future<MrpSchedule> getMrpSchedule();

  /// Sets when the worker plans the requirements by itself, or switches that off.
  @PUT('/api/v1/mrp/schedule')
  Future<MrpSchedule> setMrpSchedule({
    @Body() required MrpScheduleInput body,
  });
}
