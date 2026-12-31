//! WASM-safe typed HTTP client and DTOs for the TradoCraft REST API.
//!
//! Designed to compile for both native targets and `wasm32-unknown-unknown`
//! without `sqlx`, `tokio`, or `axum`.

pub mod admin;
pub mod attributes;
pub mod audit;
pub mod auth;
pub mod calendar;
pub mod chatter;
pub mod client;
pub mod configurator;
pub mod custom_fields;
pub mod customer_billing;
pub mod customer_details;
pub mod customers;
pub mod delivery;
pub mod editor_drafts;
pub mod engineering;
pub mod error;
pub mod favorites;
pub mod field;
pub mod finance;
pub mod helpdesk;
pub mod helpdesk_admin;
pub mod identity;
pub mod imports;
pub mod inventory;
pub mod kb;
pub mod kb_admin;
pub mod mrp;
pub mod opportunities;
pub mod picking;
pub mod planning;
pub mod portal;
pub mod portal_extras;
pub mod price_lists;
pub mod price_zones;
pub mod production;
pub mod products;
pub mod repairs;
pub mod reports;
pub mod sales;
pub mod setup;
pub mod suppliers;
pub mod todo;
pub mod transfers;
pub mod translations;
pub mod vat;

pub use admin::{
    AccessKeyCreated, AccessKeyInfo, AccessKeyInput, AdminUser, AdminUserCreate, AdminUserUpdate,
    CompanyLanguagesInput, CompanyLogoInfo, CompanySettingsInput, LanguageInfo, ModuleInfo,
    ModulesInput, OidcSubjectInput, Outage, RoleInfo, ServiceAccount, ServiceAccountInput,
    WorkerState, WorkerStatus,
};
pub use attributes::{
    AttributeDefinition, AttributeDefinitionInput, BaselineItemType, DefinitionKind, SelectOption,
};
pub use audit::{AuditEvent, AuditFacets, AuditPage, ListAuditEventsParams};
pub use auth::{
    Auth, Company, EnvKind, EnvironmentInfo, Me, MeModule, Membership, PublicProvider, Session,
    ShortcutBinding, UserPreferences,
};
pub use calendar::{
    Agenda, AgendaItem, AgendaKind, AgendaParams, AgendaUser, Attendee, AttendeeInput,
    AttendeeResponse, AttendeeRole, BusyBlock, CalendarDirectory, CalendarEvent, CalendarResource,
    CalendarSettings, CalendarSettingsInput, CompanyTimeZoneInput, DirectoryTeam, DirectoryUser,
    EventInput, EventPatch, EventResource, EventStatus, FeedTokenCreated, FeedTokenStatus,
    FreeBusy, FreeBusyParams, FreeBusyResource, FreeBusyUser, GoogleConnection,
    GoogleConnectionInput, GoogleConnectionView, MeetingRecordKind, MeetingVisibility,
    MicrosoftConnection, MicrosoftConnectionInput, MicrosoftConnectionView, RecurrenceScope,
    ResourceInput, ResourceKind, ResourcePatch, RespondInput, ScopeParams, SuggestionParams,
    Suggestions,
};
pub use chatter::{
    Activity, ActivityDoneInput, ActivityInput, ActivityKind, ActivityPatch, ChatterNoteEdit,
    ChatterNoteInput, Follower, FollowerInput, Followers, Inbox, InboxActivity, InboxRecord,
    ListThreadParams, RecordKind, ThreadItem, ThreadPage,
};
pub use client::Client;
pub use custom_fields::{
    ChoiceOption, CustomFieldDefinition, CustomFieldDefinitionInput, CustomFieldEntity,
    CustomFieldKind, CustomFieldValues, CustomFieldValuesInput,
};
pub use customer_billing::{
    BillingDocument, BillingLine, BillingParty, BillingSummary, CreditDraftInput,
    CreditDraftLineInput, InvoiceDraftInput, InvoiceDraftLineInput, LegacyInvoiceInput,
    LegacyInvoiceLineInput, ListCustomerInvoicesParams, RebateAssignment, RebateAssignmentInput,
    RebateHistoricalInput, RebateHistoricalTotal, RebateProgress, RebateRateApprovalInput,
    RebateRateReview, RebateSchedule, RebateScheduleInput, RebateSettings, RebateTier,
    RebateWording,
};
pub use customer_details::{
    ClosureInput, Contact, ContactEmail, ContactInput, ContactPhone, CustomerCounts,
    CustomerExportParams, CustomerGroupsParams, CustomerMatch, CustomerRebate, DeliveryCheck,
    GroupCount, GroupPage, ListClosuresParams, ListContactsParams, LookupContactsParams,
    LookupResult, MailMergeDraft, MailMergePreview, MailMergeRecipient, MailingDelivery,
    MailingOptOut, MailingOptOutInput, PhoneInput, RebateInput,
};
pub use customers::{
    CreateCustomerRequest, Customer, CustomerInput, CustomerPage, ListCustomersParams,
    UpdateCustomerRequest,
};
pub use delivery::{
    CancelDeliveryInput, Closure, ClosureWarning, CreateDeliveryInput, DeliveryLineInput,
    DeliveryNote, DeliveryNoteLine, DeliveryPage, DeliveryPdfParams, DeliverySettings,
    DeliveryShipTo, DeliveryShipToInput, DeliverySummary, ListDeliveriesParams, SerialChoice,
    SerialUnitParams, ShipDeliveryInput, ShipmentConversion, ShipmentConversionInput,
    UpdateDeliveryInput,
};
pub use error::{ApiError, ErrorBody};
pub use favorites::{
    Favorite, FavoriteInput, FavoriteItem, FavoriteItemInput, FavoriteRemark, FavoriteRemarkInput,
    FavoriteSummary, ListFavoritesParams,
};
pub use field::{
    CompleteInput, ContractDetail, ContractInput, ContractSummary, CustomerEquipment,
    DeclinedInput, DoneInput, EquipmentInput, EquipmentJob, FieldTechnician, Job, JobDetail,
    JobEquipment, JobInput, JobPart, JobPhoto, JobPhotoUploadParams, JobReportParams, JobSignature,
    JobTask, ListContractsParams, ListFieldJobsParams, PartInput, ReasonInput,
    SignatureUploadParams, SitePhone, TaskInput, TemplateInput, UpcomingVisit,
    UpcomingVisitsParams, VisitTemplate, WorkLog, WorkLogInput,
};
pub use finance::{
    ApproveInvoiceInput, DisputeInvoiceInput, FinanceSettings, InvoiceDetail, InvoiceLine,
    InvoiceLineInput, InvoicePage, InvoiceSummary, LineMatch, LineStatus,
    ListSupplierInvoicesParams, MatchReport, NewInvoiceInput, UpdateFinanceSettingsInput,
    UpdateInvoiceInput,
};
pub use helpdesk::{
    AnswerText, CreateTicketInput, EscalateInput, LibraryPdf, ListPreparedAnswersParams,
    ListTicketsParams, NoteInput, PreparedAnswer, ReplyInput, TagInput, TargetState, TicketArticle,
    TicketDetail, TicketPage, TicketReader, TicketSla, TicketStatusInput, TicketSummary,
    TicketTimeEntries, TicketTimeEntry, TicketWatcher, TimeEntryInput, UpdateTicketInput,
};
pub use helpdesk_admin::{
    AddChecklistItemInput, ApplyTemplateInput, AutomationDryRun, AutomationRule,
    AutomationRuleInput, BusinessCalendar, CalendarInput, CallInput, ChecklistItem,
    ChecklistTemplate, ChecklistTemplateInput, ChecklistTemplateItem, ChecklistTemplateItemInput,
    CsatStats, DelegateInput, DryRunInput, DurationStats, HelpdeskCountRow, HelpdeskReport,
    HelpdeskReportParams, HelpdeskSettings, HelpdeskWorkingHours, Holiday, HolidayInput, LeadInput,
    LinkInput, LinkedTicket, Mailbox, MailboxInput, MassUpdateInput, MassUpdateItem,
    MassUpdateResult, MergeInput, PresenceEntry, PresenceInput, RenderedKbEntry, RuleAction,
    RuleConditions, RuleOrder, RuleOutcome, SlaNoticeRule, SlaNoticeSettings, SlaPoliciesInput,
    SlaPolicy, SlaStats, SplitInput, SuggestedAnswer, TagCount, TeamBreaches, TicketLinks, TimeRow,
    TimelineItem, UpdateChecklistItemInput, VolumePoint, WatcherInput,
};
pub use identity::{
    BindingResult, IdentityProviderInfo, IdentityProviderInput, IdentityProviderTest,
    IdentityProviderTestResult, TokenTestResult,
};
pub use imports::{
    ColumnKind, ColumnPair, CreateJob, DocumentTemplate, DocumentTemplateInfo,
    DocumentTemplateInput, ExternalRef, ExternalSource, FilterOp, ImportColumn, ImportDescription,
    ImportFile, ImportJob, ImportJobPage, ImportMapping, ImportPreview, ListImportJobsParams,
    LoadedPack, Lookup, MappingInput, MatchOn, OnDuplicate, OnExistingMapping, Otherwise, PackInfo,
    PackItem, PackItemKind, PackOutcome, PackReport, ProfileExportRequest, ProfileFieldAction,
    ProfileFieldReport, ProfileImportReport, ProfileImportRequest, ProfileMappingAction,
    ProfileMappingReport, RowFilter, StoredError, Translate, TranslateEntry,
};
pub use inventory::{
    AdjustmentInput, Allocation, BalanceDifference, Count, CountDetail, CountEntries, CountEntry,
    CountInput, CountLine, CountPage, Integrity, IssueInput, LineAvailability, LineReservation,
    ListCountsParams, ListLotsParams, ListMovesParams, ListProductStockParams,
    ListReservationsParams, ListStockParams, Location, LocationInput, Lot, LotInput, MovePage,
    OrderAvailability, ProductStock, ProductStockPage, ProductUom, ProductUomsInput, Rebuilt,
    ReceiptInput, ReservationRow, ReserveInput, ReverseInput, StockMove, StockRow, StockRowPage,
    TransferInput, Uom, UomInput, Warehouse, WarehouseInput,
};
pub use planning::{
    Absence, AbsenceInput, AbsenceParams, Board, BoardJob, BoardParams, BoardTechnician, Conflict,
    ConflictKind, HoursParams, HoursSlotInput, JobSkillsInput, PlanningSettings, ScheduleInput,
    ScheduleParams, ScheduleResult, Severity, Skill, SkillInput, SuggestParams, SuggestionOut,
    TechnicianHours, UserSkill, UserSkillInput, UserSkillsInput, WorkingHoursInput,
};
pub use portal::{
    ConfirmPortalOrder, FileInfo, KbLanguageParams, ListPublicKbEntriesParams, LoginLinkInput,
    MessageInput, NewTicket, PortalMessage, PortalOrder, PortalOrderDetail, PortalOrderLine,
    PortalProfile, PortalSession, PortalTicket, PortalTicketDetail, ReaderCategory, ReaderEntry,
    ReaderImage, ReaderLink, ReaderSummary, SessionInput,
};
pub use portal_extras::{
    AnnounceRepair, CsatInfo, CsatInput, KbVote, NewPriorityRequest, PortalPhoto, PortalRepair,
    PortalRepairDetail, ProfileInput, UnsubscribeInfo,
};
pub use price_lists::{
    ExportPlanEntry, ExportPlanParams, ImportShortPosition, ImportTitleConflict, PerChapterParams,
    PriceList, PriceListExport, PriceListExportInput, PriceListGroup, PriceListGroupInput,
    PriceListInput, PriceListItem, PriceListItemInput, PriceListItemUpdate, PriceListSettings,
    PriceListZone, PriceListZoneInput, RenderFormat, RenderPriceListParams,
};
pub use price_zones::{
    AppliedProposal, ApplyProposalInput, FamilyMarkup, PriceProposal, PriceZone, PriceZoneInput,
    ProposalStatus, SupplierMarkup, ZoneMarkups, ZoneMarkupsInput, ZonePriceProposal,
};
pub use products::{
    CreateProductRequest, ListProductsParams, Product, ProductInput, ProductPage,
    UpdateProductRequest,
};
pub use repairs::{
    Department, DepartmentInput, DepartmentMember, FindingsInput, ListPackagesParams,
    ListRepairsParams, NewRepairInput, Package, PackageCloseInput, PackageDetail, PackageEvent,
    PackageInput, PackageNewRepairInput, PackageOpenInput, PackagePage, PackageRepairLinkInput,
    PackageRepairRef, PackageRepairSuggestions, PhotoUploadParams, Repair, RepairDetail,
    RepairEvent, RepairInput, RepairNoteInput, RepairPage, RepairPhoto, RepairRouteInput,
    RepairStatusInput, RepairSuggestion, RepairSuggestionsParams, RepairWarranty, SerialUnitInput,
    SerialUnitRef, WarrantyOverrideInput,
};
pub use sales::{
    CancelOrderInput, ConfiguredImportResult, ConfiguredLineInput, ConfiguredQuotationInput,
    ConfirmOrderInput, ConfirmOrderRequest, ConvertInput, ConvertQuotationRequest,
    CreateQuotationRequest, DismissRequestInput, ListOrdersParams, ListQuotationsParams,
    ListShippingRequestsParams, MarkShippingRequestedInput, Order, OrderEditInput, OrderLine,
    OrderLineEdit, OrderPage, OrderRevisionInfo, OrderSummary, PercentBase, PricingPreview,
    PricingPreviewInput, PriorityChange, PriorityInput, PriorityRequest, Quotation,
    QuotationGroupsParams, QuotationInput, QuotationLine, QuotationLineInput, QuotationPage,
    QuotationStatus, QuotationSummary, RepricingComparison, RepricingLine, ReviseInput,
    RevisionPricing, SalesSuggestion, SalesWarning, ShippingQuoteInput, ShippingRequest,
    UpdateQuotationRequest, VatGroup,
};
pub use setup::{AdminSummary, BootstrapRequest, BootstrapResult, ProvisionSpec, SetupStatus};
pub use suppliers::{
    AnalyticTag, CreateSupplierRequest, GoodsReceiptDetail, GoodsReceiptLine, GoodsReceiptSummary,
    ListPurchaseOrdersParams, ListSuppliersParams, NewPoLineInput, NewPurchaseOrderInput,
    PurchaseOrderDetail, PurchaseOrderLine, PurchaseOrderSummary, ReceiveGoodsInput,
    ReceiveGoodsLineInput, SetSupplierProductInput, Supplier, SupplierClosure,
    SupplierClosureInput, SupplierInput, SupplierProduct, SupplierProductInput,
    UpdatePurchaseOrderInput, UpdateSupplierInput, UpdateSupplierRequest, VatCheck, VatCheckParams,
    VatDuplicate, VatStatus, ViesLookup, ViesState,
};
pub use todo::{ListTodosParams, TodoCounts, TodoCreate, TodoItem, TodoPatch, TodoScope};
pub use vat::{CountryVatRate, CountryVatRateInput};
