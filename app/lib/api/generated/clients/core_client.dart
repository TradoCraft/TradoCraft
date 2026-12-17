// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/access_key_created.dart';
import '../models/access_key_input.dart';
import '../models/admin_user.dart';
import '../models/admin_user_create.dart';
import '../models/admin_user_update.dart';
import '../models/bootstrap_request.dart';
import '../models/bootstrap_result.dart';
import '../models/catalogue_detail.dart';
import '../models/catalogue_info.dart';
import '../models/catalogue_input.dart';
import '../models/company.dart';
import '../models/company_languages_input.dart';
import '../models/company_logo_info.dart';
import '../models/company_settings_input.dart';
import '../models/company_user.dart';
import '../models/country_vat_rate.dart';
import '../models/country_vat_rate_input.dart';
import '../models/editor_draft.dart';
import '../models/environment_info.dart';
import '../models/language_info.dart';
import '../models/me.dart';
import '../models/module_info.dart';
import '../models/modules_input.dart';
import '../models/public_provider.dart';
import '../models/role_info.dart';
import '../models/save_editor_draft.dart';
import '../models/service_account.dart';
import '../models/service_account_input.dart';
import '../models/setup_status.dart';
import '../models/user_preferences.dart';
import '../models/worker_status.dart';

part 'core_client.g.dart';

@RestApi()
abstract class CoreClient {
  factory CoreClient(Dio dio, {String? baseUrl}) = _CoreClient;

  /// Replaces the company's content languages and default language (administrators).
  @PUT('/api/v1/admin/company/languages')
  Future<Company> putCompanyLanguages({
    @Body() required CompanyLanguagesInput body,
  });

  /// The company logo image. 404 when none was uploaded.
  @GET('/api/v1/admin/company/logo')
  Future<String> getLogo();

  /// Sets or replaces the company logo: the request body is the image file (PNG, JPEG or SVG, at.
  /// most 512 KB). The type is taken from the file's content, not from the request headers.
  @PUT('/api/v1/admin/company/logo')
  Future<CompanyLogoInfo> putLogo({
    @Body() required String body,
  });

  /// Removes the company logo. 404 when there is none.
  @DELETE('/api/v1/admin/company/logo')
  Future<void> deleteLogo();

  /// Updates company-wide presentation settings and returns the updated company.
  @PUT('/api/v1/admin/company/settings')
  Future<Company> setCompanySettings({
    @Body() required CompanySettingsInput body,
  });

  /// The module catalogue with the company's switches.
  @GET('/api/v1/admin/modules')
  Future<List<ModuleInfo>> getModules();

  /// Switches modules off (or on again) for the whole company. A module cannot stay on when one.
  /// it requires is switched off.
  @PUT('/api/v1/admin/modules')
  Future<List<ModuleInfo>> setModules({
    @Body() required ModulesInput body,
  });

  /// The service accounts of the active company with their keys.
  @GET('/api/v1/admin/service-accounts')
  Future<List<ServiceAccount>> listServiceAccounts();

  /// Creates a service account: an identity for an external tool, with roles in this company and.
  /// no way to sign in until it gets a key.
  @POST('/api/v1/admin/service-accounts')
  Future<ServiceAccount> createServiceAccount({
    @Body() required ServiceAccountInput body,
  });

  /// Changes the name, roles and state of a service account. New roles count from the next.
  /// request of its keys; a deactivated account no longer signs in.
  @PUT('/api/v1/admin/service-accounts/{id}')
  Future<ServiceAccount> updateServiceAccount({
    @Path('id') required String id,
    @Body() required ServiceAccountInput body,
  });

  /// Creates a key for a service account. The answer is the only time the key is shown; store.
  /// it in the secret store of the tool. An account can have several valid keys, so a key is.
  /// replaced by creating the next one, switching the tool over and revoking the old one.
  @POST('/api/v1/admin/service-accounts/{id}/keys')
  Future<AccessKeyCreated> createAccessKey({
    @Path('id') required String id,
    @Body() required AccessKeyInput body,
  });

  /// Revokes a key: it stops signing in at once. Revoking twice is not an error.
  @DELETE('/api/v1/admin/service-accounts/{id}/keys/{key_id}')
  Future<void> revokeAccessKey({
    @Path('id') required String id,
    @Path('key_id') required String keyId,
  });

  /// Replaces the company's texts of one domain and language (administrators).
  ///
  /// [domain] - documents | mail | app | web.
  ///
  /// [language] - ISO 639-1 code.
  @PUT('/api/v1/admin/translations/{domain}/{language}')
  Future<CatalogueDetail> putCatalogue({
    @Path('domain') required String domain,
    @Path('language') required String language,
    @Body() required CatalogueInput body,
  });

  /// Removes the company's texts of one domain and language (administrators); shipped texts stay.
  ///
  /// [domain] - documents | mail | app | web.
  ///
  /// [language] - ISO 639-1 code.
  @DELETE('/api/v1/admin/translations/{domain}/{language}')
  Future<void> deleteCatalogue({
    @Path('domain') required String domain,
    @Path('language') required String language,
  });

  /// All members of the active company, deactivated ones included.
  @GET('/api/v1/admin/users')
  Future<List<AdminUser>> listAdminUsers();

  /// Gives a person access to the company and queues an invitation e-mail. A new e-mail address.
  /// creates the user; an address that already exists (in another company) only gets the.
  /// membership and keeps its name.
  @POST('/api/v1/admin/users')
  Future<AdminUser> createAdminUser({
    @Body() required AdminUserCreate body,
  });

  /// Changes a member's name, roles, module switches and whether the membership is active.
  /// Deactivating only affects this company. You cannot deactivate yourself or drop your own.
  /// admin role, and the company always keeps an active admin.
  @PUT('/api/v1/admin/users/{id}')
  Future<AdminUser> updateAdminUser({
    @Path('id') required String id,
    @Body() required AdminUserUpdate body,
  });

  /// Sends the invitation e-mail again. Refused (409) once the person has signed in, because.
  /// there is nothing left to invite them to, and for deactivated members.
  @POST('/api/v1/admin/users/{id}/invite')
  Future<void> inviteAdminUser({
    @Path('id') required String id,
  });

  @POST('/api/v1/admin/vat-rates')
  Future<CountryVatRate> createVatRate({
    @Body() required CountryVatRateInput body,
  });

  /// [id] - VAT rate rule id
  @PUT('/api/v1/admin/vat-rates/{id}')
  Future<CountryVatRate> updateVatRate({
    @Path('id') required String id,
    @Body() required CountryVatRateInput body,
  });

  /// [id] - VAT rate rule id
  @DELETE('/api/v1/admin/vat-rates/{id}')
  Future<void> deleteVatRate({
    @Path('id') required String id,
  });

  /// The background worker's heartbeat: whether it is running, and its last outage.
  @GET('/api/v1/admin/worker')
  Future<WorkerStatus> getWorker();

  /// The enabled identity providers, for the sign-in page. No sign-in needed; only these six.
  /// fields are exposed. Empty in dev mode.
  @GET('/api/v1/auth/providers')
  Future<List<PublicProvider>> publicProviders();

  /// [entityType] - `customer` | `quotation` | `order` | `opportunity` | `ticket` | `supplier` | `product` | `contact`
  @GET('/api/v1/events/records')
  Future<void> streamRecordEvents({
    @Query('entity_type') required String entityType,
    @Query('record_id') required String recordId,
  });

  /// Every ISO 639-1 language with its names: what an administrator chooses company languages from.
  @GET('/api/v1/languages')
  Future<List<LanguageInfo>> listLanguages();

  @GET('/api/v1/me')
  Future<Me> me();

  @GET('/api/v1/me/editor-drafts/{kind}/{id}')
  Future<EditorDraft?> getDraft({
    @Path('kind') required String kind,
    @Path('id') required String id,
  });

  @PUT('/api/v1/me/editor-drafts/{kind}/{id}')
  Future<void> putDraft({
    @Path('kind') required String kind,
    @Path('id') required String id,
    @Body() required SaveEditorDraft body,
  });

  @DELETE('/api/v1/me/editor-drafts/{kind}/{id}/{revision}')
  Future<void> deleteDraft({
    @Path('kind') required String kind,
    @Path('id') required String id,
    @Path('revision') required String revision,
  });

  /// Returns the authenticated user's preferences.
  @GET('/api/v1/me/preferences')
  Future<UserPreferences> getPreferences();

  /// Replaces the authenticated user's preferences.
  @PUT('/api/v1/me/preferences')
  Future<UserPreferences> putPreferences({
    @Body() required UserPreferences body,
  });

  /// Signs out: this bearer token stops working at once, also where a copy of it is still kept.
  /// Other tokens of the same person, on other devices, are not affected.
  /// It works whatever the company memberships and roles: signing out needs only a valid token.
  /// With development sign-in there is no token, so there is nothing to revoke.
  @DELETE('/api/v1/me/session')
  Future<void> signOut();

  /// Signs out everywhere: every token of this person issued until now stops working, on every.
  /// device, this one included. Tokens issued afterwards work. Like signing out, it needs only a.
  /// valid token, whatever the company memberships and roles. It does not end the person's session.
  /// at the identity provider: a device still signed in there can get a new token.
  /// With development sign-in there are no tokens, so there is nothing to end.
  @DELETE('/api/v1/me/sessions')
  Future<void> signOutEverywhere();

  /// Describes this instance: the configured name and kind, plus the database it is connected to.
  @GET('/api/v1/meta/environment')
  Future<EnvironmentInfo> getEnvironment();

  /// The roles that exist, with what each grants. Drives the role pickers of the user admin.
  @GET('/api/v1/roles')
  Future<List<RoleInfo>> listRoles();

  /// `POST /setup/bootstrap`: creates the first company of an empty database.
  @POST('/api/v1/setup/bootstrap')
  Future<BootstrapResult> bootstrap({
    @Body() required BootstrapRequest body,
  });

  /// `GET /setup/status`: no sign-in needed.
  @GET('/api/v1/setup/status')
  Future<SetupStatus> setupStatus();

  /// The languages that have shipped or company texts in a domain.
  ///
  /// [domain] - documents | mail | app | web.
  @GET('/api/v1/translations/{domain}')
  Future<List<CatalogueInfo>> listCatalogues({
    @Path('domain') required String domain,
  });

  /// The texts of one domain and language.
  ///
  /// [domain] - documents | mail | app | web.
  ///
  /// [language] - ISO 639-1 code.
  @GET('/api/v1/translations/{domain}/{language}')
  Future<CatalogueDetail> getCatalogue({
    @Path('domain') required String domain,
    @Path('language') required String language,
  });

  @GET('/api/v1/users')
  Future<List<CompanyUser>> listUsers();

  @GET('/api/v1/vat-rates')
  Future<List<CountryVatRate>> listVatRates({
    @Query('country_code') String? countryCode,
    @Query('category') String? category,
    @Query('as_of') DateTime? asOf,
  });
}
