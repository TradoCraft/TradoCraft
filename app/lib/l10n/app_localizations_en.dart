// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class AppLocalizationsEn extends AppLocalizations {
  AppLocalizationsEn([String locale = 'en']) : super(locale);

  @override
  String get accepted => 'Accepted';

  @override
  String get accessToken => 'Access token';

  @override
  String get account => 'Account';

  @override
  String get action => 'Action';

  @override
  String get actionAddTag => 'Add tag';

  @override
  String get actionSetCategory => 'Set category';

  @override
  String get actionSetInternal => 'Mark as internal';

  @override
  String get actionSetOwner => 'Set owner';

  @override
  String get actionSetPriority => 'Set priority';

  @override
  String get actionSetTeam => 'Set team';

  @override
  String get actions => 'Actions';

  @override
  String get activate => 'Activate';

  @override
  String get active => 'Active';

  @override
  String activeSince(String date) {
    return 'Active since $date. Changes go through a new revision.';
  }

  @override
  String get add => 'Add';

  @override
  String get addAction => 'Add action';

  @override
  String get addClosure => 'Add closure';

  @override
  String get addComponent => 'Add component';

  @override
  String get addComponentBySerial =>
      'Add component by serial number (in stock)';

  @override
  String get addEquipment => 'Add equipment';

  @override
  String get addMember => 'Add member';

  @override
  String get addNote => 'Add note';

  @override
  String get addNoteHint => 'Add an internal note';

  @override
  String get addPart => 'Add part';

  @override
  String get addPhone => 'Add phone number';

  @override
  String get addPhoto => 'Add photo';

  @override
  String get addProduct => 'Add product';

  @override
  String get addRebate => 'Add rebate';

  @override
  String get addTag => 'Add tag';

  @override
  String get addTask => 'Add task';

  @override
  String addedBy(String date, String name) {
    return 'added $date by $name';
  }

  @override
  String get addressForm => 'Form of address';

  @override
  String get addressFormal => 'Formal (Dear Mr. Smith)';

  @override
  String get addressInformal => 'Informal (Hi Sam)';

  @override
  String get addVisit => 'Add visit';

  @override
  String get agreed => 'Agreed';

  @override
  String get all => 'All';

  @override
  String get allCategories => 'All categories';

  @override
  String get allOwners => 'All owners';

  @override
  String get allProducts => 'All products';

  @override
  String get allStatuses => 'All statuses';

  @override
  String get allTags => 'All tags';

  @override
  String get allTeams => 'All teams';

  @override
  String get always => 'always';

  @override
  String andMore(int count) {
    return '… and $count more';
  }

  @override
  String get announceRepair => 'Announce a repair';

  @override
  String get announcedNotReceived => 'Announced, not received yet';

  @override
  String answerFallback(String ticketLanguage, String usedLanguage) {
    return 'No $ticketLanguage text yet: the $usedLanguage text was used. Translate it before sending.';
  }

  @override
  String get anyValue => 'Any';

  @override
  String get appLanguage => 'Language';

  @override
  String get appTitle => 'TradoCraft';

  @override
  String get apply => 'Apply';

  @override
  String get assignTo => 'Assign to';

  @override
  String get attachFile => 'Attach file';

  @override
  String get attachments => 'Attachments';

  @override
  String get attachmentsHelp => 'Images (JPEG, PNG, WebP) and PDF, up to 12 MB';

  @override
  String get automatic => 'Automatic';

  @override
  String get automationHelp =>
      'Rules run in this order when a ticket is created, changed or answered by the customer. A rule applies when all its conditions match. Rules can change tickets and send e-mail.';

  @override
  String get automationRules => 'Automation rules';

  @override
  String get autoRenew => 'Renew automatically';

  @override
  String get backIntoWork => 'Back into work';

  @override
  String get backToCurrentRevision => 'Back to current revision';

  @override
  String get backlogByOwner => 'Open tickets by owner';

  @override
  String get backlogByPriority => 'Open tickets by priority';

  @override
  String get backlogByStatus => 'Open tickets by status';

  @override
  String get backlogByTeam => 'Open tickets by team';

  @override
  String get basisBusiness => 'business hours';

  @override
  String get basisElapsed => 'elapsed time';

  @override
  String get billOfMaterials => 'Bill of materials';

  @override
  String get billable => 'Billable';

  @override
  String get bomActive => 'active';

  @override
  String get bomObsolete => 'obsolete';

  @override
  String get bomRev => 'BOM rev.';

  @override
  String get bomRevision => 'BOM revision';

  @override
  String get breached => 'Breached';

  @override
  String get breachesByTeam => 'SLA breaches by team';

  @override
  String get builtInto => 'Built into';

  @override
  String get bulkKeepsQuotes =>
      'Quotations before this date keep using the current prices';

  @override
  String get bulkPriceChange => 'Bulk price change';

  @override
  String get businessHours => 'Business hours';

  @override
  String get businessHoursEnabled => 'Count business hours only';

  @override
  String get businessHoursHelp =>
      'Service level times count only the hours below, on days that are not holidays. Switched off, they run around the clock.';

  @override
  String get businessHoursInvalidTime => 'Enter times as HH:MM.';

  @override
  String get businessHoursRecompute =>
      'Saving recalculates the due times of all open tickets.';

  @override
  String get businessHoursSaved => 'Saved. Open tickets were recalculated.';

  @override
  String get byStage => 'by stage';

  @override
  String get callIncoming => 'Incoming call';

  @override
  String get callLogged => 'Call logged';

  @override
  String get callMinutes => 'Duration (minutes)';

  @override
  String get callOutgoing => 'Outgoing call';

  @override
  String get callSummary => 'What was discussed';

  @override
  String callWith(String name) {
    return 'Call with $name';
  }

  @override
  String get canStillKeep => 'You can still keep the agreed prices.';

  @override
  String get cancel => 'Cancel';

  @override
  String get cancelJob => 'Cancel job';

  @override
  String get cancelOrder => 'Cancel order';

  @override
  String get cancelReasonLabel => 'Reason for cancelling';

  @override
  String get cancelRepair => 'Cancel repair';

  @override
  String get cancelled => 'cancelled';

  @override
  String cancelledReason(String reason) {
    return 'Cancelled: $reason';
  }

  @override
  String get cannotConfirmNewer =>
      'A newer revision of this order is being prepared. You can confirm it once it has been sent to you.';

  @override
  String get cannotConfirmOther => 'This order cannot be confirmed.';

  @override
  String get captureSignature => 'Capture signature';

  @override
  String get category => 'Category';

  @override
  String get categoryComplaint => 'complaint';

  @override
  String get categoryLead => 'lead (new business)';

  @override
  String get categoryOrderConfirmation => 'order confirmation';

  @override
  String get categoryOther => 'other';

  @override
  String get categoryProductionQuestion => 'production question';

  @override
  String get categoryQuestion => 'question';

  @override
  String get categoryQuoteChange => 'quote change';

  @override
  String get categoryService => 'service / repair';

  @override
  String get cc => 'Cc';

  @override
  String get change => 'Change';

  @override
  String get changePriority => 'Change priority';

  @override
  String get channel => 'Channel';

  @override
  String get channelEmail => 'E-mail';

  @override
  String get channelInternal => 'Internal question';

  @override
  String get channelManual => 'Entered by hand';

  @override
  String get channelPhone => 'Phone';

  @override
  String get channelPortal => 'Portal';

  @override
  String get checklistOnePerLine => 'Checklist (one task per line)';

  @override
  String get chooseCustomerAndLine =>
      'Choose a customer and add at least one valid line.';

  @override
  String get choosePhoto => 'Choose from gallery';

  @override
  String get chooseRebateTarget =>
      'Choose a product or family and enter a percentage.';

  @override
  String get chooseZonePrice => 'Choose a zone and enter a price.';

  @override
  String get city => 'City';

  @override
  String get clear => 'Clear';

  @override
  String get close => 'Close';

  @override
  String get closedLabel => 'closed';

  @override
  String get closes => 'Closes';

  @override
  String get closureKindCollectiveLeave => 'Collective leave';

  @override
  String get closureKindHoliday => 'Holiday';

  @override
  String get closureKindInventory => 'Inventory';

  @override
  String get closureKindLabel => 'Reason';

  @override
  String get closureKindOther => 'Other';

  @override
  String get closureKindWorks => 'Works';

  @override
  String get closurePolicyBlock => 'Not allowed';

  @override
  String get closurePolicyBlockHelp =>
      'A delivery cannot be planned on a closed day; another date has to be chosen.';

  @override
  String get closurePolicyOverride =>
      'Needs a reason and the right to override';

  @override
  String get closurePolicyOverrideHelp =>
      'Only users who may override can plan on a closed day, and they must give a reason.';

  @override
  String get closurePolicyTitle =>
      'When a delivery is planned on a day the customer is closed';

  @override
  String get closurePolicyWarn => 'Warn only';

  @override
  String get closurePolicyWarnHelp =>
      'The date is saved and the closure is shown as a warning.';

  @override
  String get closures => 'Closed days';

  @override
  String get closuresShowPast => 'Show past closures';

  @override
  String get code => 'Code';

  @override
  String get codeNameRequired => 'Code and name are required.';

  @override
  String get incomingCallNoOpenTickets => 'No open tickets for this person.';

  @override
  String get incomingCallNoneOfThese => 'None of these';

  @override
  String get incomingCallOpenTickets => 'Open tickets';

  @override
  String get incomingCallShared =>
      'Several people share this number. Who is calling?';

  @override
  String incomingCallStatusLine(String status, String date) {
    return '$status · updated $date';
  }

  @override
  String get incomingCallSwitchAccount => 'Switch account';

  @override
  String get poLineVatInvalid => 'VAT rate must be between 0 and 100.';

  @override
  String get codeNameVatRequired => 'Code, name and VAT rate are required.';

  @override
  String get completeJob => 'Complete job';

  @override
  String get completionNotes => 'What was done (and anything left open)';

  @override
  String get component => 'Component';

  @override
  String get componentHistory => 'Component history';

  @override
  String componentSince(String product, String date) {
    return '$product · since $date';
  }

  @override
  String get componentsAsBuilt => 'Components (as built)';

  @override
  String get confirm => 'confirm';

  @override
  String get confirmOnBehalf => 'Confirm on behalf of customer';

  @override
  String get confirmOnBehalfHelp =>
      'Record that the customer has confirmed this revision, for example by phone or e-mail.';

  @override
  String get confirmOrder => 'Confirm order';

  @override
  String get confirmOrderHelp =>
      'By confirming you accept this order as shown.';

  @override
  String get confirmation => 'Confirmation';

  @override
  String get confirmationDate => 'Confirmed on';

  @override
  String get confirmed => 'confirmed';

  @override
  String get confirmedRevision => 'Confirmed revision';

  @override
  String get confirmedVia => 'Confirmed via';

  @override
  String get confirmedViaPortal => 'customer portal';

  @override
  String get confirmedViaStaff => 'staff, on behalf of the customer';

  @override
  String conflictsOnDate(int count) {
    return '$count already have a price on this date';
  }

  @override
  String get contactName => 'Contact name';

  @override
  String get contactPerson => 'Contact person';

  @override
  String get contacts => 'Contacts';

  @override
  String get contractEnded => 'Ended';

  @override
  String get contractJobs => 'Jobs of this contract';

  @override
  String contractLabel(String number) {
    return 'Contract $number';
  }

  @override
  String contractOpenJobs(String count) {
    return '$count open jobs';
  }

  @override
  String get contracts => 'Contracts';

  @override
  String get contractSuspended => 'Suspended';

  @override
  String get convertHelp =>
      'Does the customer want changes? Make a new revision of the quotation first, link it here, then convert.';

  @override
  String get convertToOrder => 'Convert to order';

  @override
  String get countAddLine => 'Add stock not listed';

  @override
  String get countCancel => 'Cancel count';

  @override
  String get countCounted => 'Counted';

  @override
  String get countDifference => 'Difference';

  @override
  String get countExpected => 'Expected';

  @override
  String get countInvalidQuantity => 'A counted quantity is not a number.';

  @override
  String countMovedDuring(int count) {
    return '$count line(s) had stock movements during the count.';
  }

  @override
  String get countNew => 'New count';

  @override
  String countOf(int count, int total) {
    return '$count of $total';
  }

  @override
  String get countOneProduct => 'Only one product (optional)';

  @override
  String get countOverwriteWarning =>
      'Save what you count at a place before goods are moved there. What moves after you saved it is kept.';

  @override
  String get countPost => 'Post count';

  @override
  String get countPostConfirm =>
      'The differences are posted as stock adjustments. Lines without a counted quantity are left alone.';

  @override
  String get countProgress => 'Counted';

  @override
  String get countStart => 'Start count';

  @override
  String get countStatusCounting => 'Counting';

  @override
  String get countStatusPosted => 'Posted';

  @override
  String countStockAtPost(String quantity) {
    return 'Stock when posted: $quantity';
  }

  @override
  String get countWarehouseRequired => 'Choose a warehouse.';

  @override
  String get countWholeWarehouse => 'Whole warehouse';

  @override
  String get countedBy => 'Started by';

  @override
  String get country => 'Country';

  @override
  String get create => 'Create';

  @override
  String get createLead => 'Create lead';

  @override
  String get createRepair => 'Create repair';

  @override
  String get created => 'created';

  @override
  String get csatAlready => 'This survey was already answered.';

  @override
  String get csatAverage => 'Customer satisfaction';

  @override
  String get csatBad => 'Not satisfied';

  @override
  String get csatComment => 'Comment (optional)';

  @override
  String get csatEnabled =>
      'Send a satisfaction survey when a ticket is closed';

  @override
  String get csatExpired => 'This survey link has expired.';

  @override
  String get csatGood => 'Satisfied';

  @override
  String get csatNone => 'No rating yet';

  @override
  String csatQuestion(String number) {
    return 'How satisfied are you with the handling of ticket $number?';
  }

  @override
  String csatResponses(int count) {
    return '$count responses';
  }

  @override
  String get csatThanks => 'Thank you for your feedback!';

  @override
  String get csatTitle => 'Customer satisfaction';

  @override
  String get csvCopied => 'CSV copied to the clipboard';

  @override
  String get current => 'Current';

  @override
  String get customer => 'Customer';

  @override
  String get customerDeclinedToSign => 'The customer declined to sign';

  @override
  String get customerEquipment => 'Customer equipment';

  @override
  String get customerLanguage => 'Customer language';

  @override
  String customerMainNumber(String name) {
    return 'Main number of $name';
  }

  @override
  String customerNamed(String name) {
    return 'Customer: $name';
  }

  @override
  String get customerOptional => 'Customer (optional)';

  @override
  String get customerReference => 'Customer reference';

  @override
  String get customers => 'Customers';

  @override
  String get customerSignature => 'Customer signature';

  @override
  String get date => 'Date';

  @override
  String declinedToSignWithReason(String reason) {
    return 'Declined to sign: $reason';
  }

  @override
  String get defaultTeam => 'Default team for new tickets';

  @override
  String get deleteRuleConfirm =>
      'Delete this rule? Tickets that it changed keep their changes.';

  @override
  String get deliveries => 'Deliveries';

  @override
  String get deliveryBlocked =>
      'Deliveries on a closed day are not allowed. Choose another date.';

  @override
  String get deliveryCancel => 'Cancel delivery';

  @override
  String get deliveryCancelReason => 'Reason for cancelling';

  @override
  String get deliveryChooseSerial => 'Choose serial number';

  @override
  String deliveryClosedWarning(String from, String to, String next) {
    return 'The customer is closed from $from to $to. Next open day: $next.';
  }

  @override
  String get deliveryFailed => 'not sent';

  @override
  String get deliveryLocation => 'Location';

  @override
  String get deliveryLot => 'Lot';

  @override
  String get deliveryNew => 'New delivery';

  @override
  String get deliveryNoDate => 'no date';

  @override
  String get deliveryNoLines =>
      'Nothing to deliver yet: reserve stock for the order first.';

  @override
  String get deliveryOnClosure => 'on a closure';

  @override
  String get deliveryOverrideNeedsRight =>
      'Delivering on a closed day needs a reason and the right to override.';

  @override
  String get deliveryOverrideReason => 'Reason for delivering on a closed day';

  @override
  String get deliveryPicking => 'Picking list';

  @override
  String get deliveryPlannedDate => 'Planned date';

  @override
  String get deliveryQueued => 'waiting to send';

  @override
  String get deliverySent => 'sent';

  @override
  String get deliverySerial => 'Serial number';

  @override
  String get deliverySettingsTitle => 'Delivery settings';

  @override
  String get deliveryShip => 'Ship';

  @override
  String get deliveryShipTo => 'Deliver to';

  @override
  String get deliveryShippedSnack => 'Delivery shipped';

  @override
  String get deliveryStatusPlanned => 'planned';

  @override
  String get deliveryStatusShipped => 'shipped';

  @override
  String deliveryUseDay(String date) {
    return 'Use $date';
  }

  @override
  String get department => 'Department';

  @override
  String get departmentCode => 'Code';

  @override
  String get departmentMembers => 'Colleagues in this department';

  @override
  String get departments => 'Departments';

  @override
  String get departmentsHelp =>
      'Repairs are routed to these departments. Only colleagues who belong to a department can work on its repairs.';

  @override
  String get description => 'Description';

  @override
  String get devModeHelp => 'Server must run with AUTH_MODE=dev';

  @override
  String get developmentUser => 'Development user';

  @override
  String get deviceLanguage => 'Device language';

  @override
  String get difference => 'Difference';

  @override
  String get dismiss => 'Dismiss';

  @override
  String get dismissRequest => 'Dismiss request';

  @override
  String get draftSaved => 'Draft saved';

  @override
  String get dryRun => 'Try on a ticket';

  @override
  String get dryRunHelp =>
      'Shows which rules would apply to a ticket and what they would change. Nothing is changed.';

  @override
  String get dryRunRun => 'Run test';

  @override
  String get drawSignatureFirst => 'Draw a signature first';

  @override
  String dueOnDate(String date) {
    return 'Due $date';
  }

  @override
  String get edit => 'Edit';

  @override
  String get editClosure => 'Edit closure';

  @override
  String get editContact => 'Edit contact';

  @override
  String get editDepartment => 'Edit department';

  @override
  String get editJob => 'Edit job';

  @override
  String get email => 'E-mail';

  @override
  String get emailAddresses => 'E-mail addresses (the first is primary)';

  @override
  String get endContract => 'End contract';

  @override
  String get endDate => 'End date';

  @override
  String get enterChange => 'Enter the change, e.g. 4.5 for +4.5 %.';

  @override
  String enterValidNumbersLine(int line) {
    return 'Line $line: enter valid numbers.';
  }

  @override
  String get equipment => 'Equipment';

  @override
  String get estimatedMinutes => 'Estimated minutes';

  @override
  String get expectedClose => 'Expected close';

  @override
  String expectedCloseDate(String date) {
    return 'Expected close $date';
  }

  @override
  String get expectedValue => 'Expected value';

  @override
  String get expectedValueEur => 'Expected value (€)';

  @override
  String get expectedValueOptional => 'Expected value (optional)';

  @override
  String get explode => 'Explode';

  @override
  String get exportCsv => 'Copy as CSV';

  @override
  String get families => 'Families';

  @override
  String get family => 'Family';

  @override
  String familyNamed(String code) {
    return 'Family $code';
  }

  @override
  String get faultDescription => 'What is wrong';

  @override
  String get firstDueDate => 'First due date';

  @override
  String get firstName => 'First name';

  @override
  String get firstResponseMinutes => 'First response (min)';

  @override
  String get firstResponseTime => 'First response';

  @override
  String get from => 'From';

  @override
  String get fromYou => 'You';

  @override
  String generalRebateInfo(String percent) {
    return 'General rebate on all products: $percent % (net-priced products are never discounted).';
  }

  @override
  String get generalRebatePercent => 'General rebate %';

  @override
  String greetingPreview(String greeting) {
    return 'Greeting: $greeting';
  }

  @override
  String get helpdesk => 'Helpdesk';

  @override
  String get helpdeskReports => 'Reports';

  @override
  String get helpdeskSettings => 'Helpdesk settings';

  @override
  String get history => 'History';

  @override
  String get holidayDate => 'Date';

  @override
  String get holidayInvalid => 'Enter a date (YYYY-MM-DD) and a name.';

  @override
  String get holidays => 'Holidays';

  @override
  String get holidaysHelp => 'Days on which the helpdesk is closed.';

  @override
  String get calendarFor => 'Calendar for';

  @override
  String get calendarCompanyWide => 'Whole company';

  @override
  String get calendarInherited =>
      'This team has no calendar of its own and uses the company calendar. Saving creates one for the team.';

  @override
  String get calendarHolidaysInherited =>
      'The company holidays apply to this team as well. Holidays added here are the team\'s own.';

  @override
  String get calendarUseCompany => 'Use the company calendar';

  @override
  String get calendarRemoved => 'The team uses the company calendar again.';

  @override
  String get basisMixed => 'business hours or elapsed time, per team';

  @override
  String get inactive => 'inactive';

  @override
  String get inactiveContact => 'No longer active (left the company)';

  @override
  String priceOnRequestLine(String description) {
    return '$description (price on request, to enter)';
  }

  @override
  String priceOnRequestToEnter(int count) {
    return '$count price-on-request line(s) without a price: enter the agreed price in the list price field before the quotation can be sent.';
  }

  @override
  String get insertPreparedAnswer => 'Insert prepared answer';

  @override
  String get instructions => 'Instructions';

  @override
  String get internalNote => 'Internal note';

  @override
  String internalQuestionHelp(String language) {
    return 'Internal question. Ask the customer in $language with a reply, then post the answer for your colleague as an internal note.';
  }

  @override
  String get internalTicket => 'Internal ticket';

  @override
  String get internalTicketHelp =>
      'A question between colleagues; nothing is sent to the customer.';

  @override
  String get interval => 'Interval';

  @override
  String get jobCancelled => 'Cancelled';

  @override
  String get jobCompleted => 'Completed';

  @override
  String jobCount(String count) {
    return '$count jobs';
  }

  @override
  String jobCreatedOnDate(String date) {
    return 'job created on $date';
  }

  @override
  String get jobInProgress => 'In progress';

  @override
  String get jobKindInspection => 'Inspection';

  @override
  String get jobKindInstallation => 'Installation';

  @override
  String get jobKindMaintenance => 'Maintenance';

  @override
  String get jobKindOther => 'Other';

  @override
  String get jobKindRepair => 'Repair';

  @override
  String get jobName => 'Title';

  @override
  String get jobPlanned => 'Planned';

  @override
  String get jobTitle => 'Job title';

  @override
  String get jobs => 'Jobs';

  @override
  String get keepAgreedPrices => 'Keep agreed prices';

  @override
  String get language => 'Language';

  @override
  String languageSameAsCustomer(String language) {
    return 'Same as company ($language)';
  }

  @override
  String lastDays(int days) {
    return 'Last $days days';
  }

  @override
  String get lastName => 'Last name';

  @override
  String get leadCreated => 'Lead created';

  @override
  String get leadDays => 'Create the job (days before)';

  @override
  String get lineDiscount => 'Extra disc. ±';

  @override
  String get listPrice => 'List price';

  @override
  String get loadMore => 'Load more';

  @override
  String get logCall => 'Log call';

  @override
  String get logTime => 'Log time';

  @override
  String get logWork => 'Log work';

  @override
  String get loginLinkInvalid =>
      'This login link has expired or was already used. Request a new one.';

  @override
  String get loginLinkSent =>
      'If this address may use the portal, a login link is on its way. Check your inbox.';

  @override
  String get lookUp => 'Look up';

  @override
  String get lost => 'Lost';

  @override
  String get lostReason => 'Lost reason';

  @override
  String get markAsLost => 'Mark as lost';

  @override
  String get markAsSent => 'Mark as sent';

  @override
  String get markCompleted => 'Mark as completed';

  @override
  String get markReceived => 'Mark as received';

  @override
  String get markShipped => 'Mark as shipped back';

  @override
  String get markWaitingCustomer => 'Waiting for customer';

  @override
  String get markWaitingParts => 'Waiting for parts';

  @override
  String get materialRequirements => 'Material requirements (active revision)';

  @override
  String get mergeAction => 'Merge';

  @override
  String get mergeHelp =>
      'All messages, files, tags and time entries move to the chosen ticket of the same customer. This ticket is closed. This cannot be undone.';

  @override
  String get mergeNoCandidates => 'No other open ticket of this customer.';

  @override
  String get mergeTicket => 'Merge into another ticket…';

  @override
  String mergedInto(String number) {
    return 'Merged into $number';
  }

  @override
  String get message => 'Message';

  @override
  String get messageSent => 'Message sent';

  @override
  String get minutes => 'Minutes';

  @override
  String minutesShort(String minutes) {
    return '$minutes min';
  }

  @override
  String get moduleDelivery => 'Delivery';

  @override
  String get moduleProduction => 'Production';

  @override
  String get moveDown => 'Move down';

  @override
  String get moveUp => 'Move up';

  @override
  String get months => 'Months';

  @override
  String get myJobs => 'My jobs';

  @override
  String get myOrders => 'My orders';

  @override
  String get myProfile => 'My details';

  @override
  String get myRepairs => 'My repairs';

  @override
  String get myTickets => 'My tickets';

  @override
  String get name => 'Name';

  @override
  String get navigate => 'Navigate';

  @override
  String get netPrice => 'Net price';

  @override
  String get newAnswer => 'New answer';

  @override
  String get newContact => 'New contact';

  @override
  String get newContract => 'New contract';

  @override
  String get newCustomer => 'New customer';

  @override
  String get newDepartment => 'New department';

  @override
  String get newFamily => 'New family';

  @override
  String get newItem => 'New';

  @override
  String get newJob => 'New job';

  @override
  String get newLabel => 'New';

  @override
  String get newOpportunity => 'New opportunity';

  @override
  String get correctPrice => 'Correct planned price';

  @override
  String get newPrice => 'New price';

  @override
  String newPricesValidFrom(String date) {
    return 'New prices valid from $date';
  }

  @override
  String get newPriority => 'New priority';

  @override
  String get newProduct => 'New product';

  @override
  String get newQuotation => 'New quotation';

  @override
  String get newRepair => 'New repair';

  @override
  String get newRevision => 'New revision';

  @override
  String newRevisionOf(String number) {
    return 'New revision of $number';
  }

  @override
  String get newRule => 'New rule';

  @override
  String get newTeam => 'New team';

  @override
  String get newTicket => 'New ticket';

  @override
  String get no => 'No';

  @override
  String get noAccess =>
      'Your account has no access to any section yet. Ask an administrator.';

  @override
  String get noActiveBom => 'No active bill of materials.';

  @override
  String get noBom => 'No bill of materials yet.';

  @override
  String get noClosures => 'No closures recorded.';

  @override
  String get noContactLinked => 'No contact person linked';

  @override
  String get noContacts => 'No contacts yet.';

  @override
  String get noContracts => 'No contracts';

  @override
  String get noCustomerEquipment => 'This customer has no installed units';

  @override
  String get noCustomerLinked => 'No customer linked';

  @override
  String get noEquipment => 'No equipment linked';

  @override
  String get noExpectedClose => 'No expected close date';

  @override
  String get noJobsAssigned => 'No jobs assigned to you.';

  @override
  String get noLines => 'No lines yet.';

  @override
  String get noOrdersYet => 'You have no orders yet.';

  @override
  String get noParts => 'No parts recorded';

  @override
  String get noPermission =>
      'You do not have permission to change these settings.';

  @override
  String get noPhotos => 'No photos yet.';

  @override
  String get noPrices => 'No prices yet.';

  @override
  String get noPriorityChanges => 'No priority changes yet.';

  @override
  String get noPriorityRequests => 'No requests.';

  @override
  String get noQuotations => 'No quotations yet.';

  @override
  String get noRebates => 'No product or family rebates.';

  @override
  String get noRepairs => 'No repairs.';

  @override
  String get noRepairsYet => 'You have no repairs yet.';

  @override
  String get noRules => 'No rules yet.';

  @override
  String get noSerialComponents => 'No serialised components.';

  @override
  String get noSignature => 'Not signed yet';

  @override
  String get noTeam => 'No team';

  @override
  String get noTechnicians => 'Nobody assigned';

  @override
  String get noTicketsYet => 'You have no tickets yet.';

  @override
  String get noTimeEntries => 'No time logged yet.';

  @override
  String get nobodyFound => 'Nobody found with this number.';

  @override
  String get nonBillable => 'Not billable';

  @override
  String get none => 'None';

  @override
  String get notClosed => 'Not closed';

  @override
  String get notRouted => 'Not routed yet';

  @override
  String get notScheduled => 'Not scheduled';

  @override
  String get noteAdded => 'Note added';

  @override
  String get noteOptional => 'Note (optional)';

  @override
  String get notes => 'Notes';

  @override
  String get noUpcomingVisits => 'No visits due';

  @override
  String get number => 'Number';

  @override
  String get numberRequired => 'Number';

  @override
  String get obsoleteRevision => 'Obsolete revision (read-only).';

  @override
  String get oidcAccessToken => 'OIDC access token';

  @override
  String get ok => 'OK';

  @override
  String get onSiteContact => 'Person on site';

  @override
  String get openEnded => 'open';

  @override
  String get openJobsOnly => 'Active only';

  @override
  String get openOnly => 'Open only';

  @override
  String get openOpportunity => 'Open opportunity';

  @override
  String openPriorityRequests(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count open priority requests',
      one: '1 open priority request',
    );
    return '$_temp0';
  }

  @override
  String openRepairsCount(String count) {
    return '$count open';
  }

  @override
  String get opens => 'Opens';

  @override
  String get opportunities => 'Opportunities';

  @override
  String get opportunity => 'Opportunity';

  @override
  String get opportunityOptional => 'Opportunity (optional)';

  @override
  String get order => 'Order';

  @override
  String orderAlreadyConfirmed(String date) {
    return 'This order was confirmed on $date.';
  }

  @override
  String get orderAwaitingConfirmation => 'awaiting your confirmation';

  @override
  String get orderConfirmationQueued =>
      'Order confirmation queued for sending.';

  @override
  String get orderConfirmedSnack => 'Order confirmed.';

  @override
  String get orderConfirmedThanks => 'Thank you, your order is confirmed.';

  @override
  String get orderCreated => 'Order created';

  @override
  String get orderSaved => 'Order saved.';

  @override
  String get orderStatusInPlanning => 'in planning';

  @override
  String get orderStatusInProduction => 'in production';

  @override
  String get orderStatusPartiallyShipped => 'partially shipped';

  @override
  String get orderStatusPlanned => 'planned';

  @override
  String get orderStatusReadyForShipping => 'ready for shipping';

  @override
  String get orderStatusShipped => 'shipped';

  @override
  String get orderStockRelease => 'Release';

  @override
  String get orderStockReserve => 'Reserve';

  @override
  String get orderStockReserveHint =>
      'Stock can be reserved once the customer has confirmed the order.';

  @override
  String orderStockThisLine(String quantity) {
    return '$quantity reserved for this line';
  }

  @override
  String get orderStockTitle => 'Stock availability';

  @override
  String get orders => 'Orders';

  @override
  String get owner => 'Owner';

  @override
  String get ownerEmpty => 'Nobody';

  @override
  String get ownerSet => 'Somebody';

  @override
  String get p90 => '90% within';

  @override
  String get partFreeTextHint => 'Pick a product or type a description';

  @override
  String get partsUsed => 'Parts used';

  @override
  String get paymentDays => 'Payment days';

  @override
  String get pdf => 'PDF';

  @override
  String get perDay => 'Per day';

  @override
  String get perWeek => 'Per week';

  @override
  String get personTitle => 'Title';

  @override
  String get phone => 'Phone';

  @override
  String get phoneCall => 'Phone call';

  @override
  String get phoneDirect => 'Direct';

  @override
  String get phoneHint => 'With country code, e.g. +32 475 12 34 56';

  @override
  String get phoneMobile => 'Mobile';

  @override
  String get phoneNumber => 'Phone number';

  @override
  String get phoneNumbers => 'Phone numbers';

  @override
  String get phoneOther => 'Other';

  @override
  String get phoneWork => 'Work';

  @override
  String photoBy(String name) {
    return 'by $name';
  }

  @override
  String get photos => 'Photos';

  @override
  String get photosAdded => 'Photos added';

  @override
  String get placeholdersHelp =>
      'Placeholders (click to insert in the current language):';

  @override
  String get portalAccess => 'Customer portal access';

  @override
  String get portalScope => 'Sees in the portal';

  @override
  String get portalScopeCustomer => 'All tickets of the company';

  @override
  String get portalScopeOwn => 'Own tickets only';

  @override
  String get portalSignInIntro =>
      'Enter your e-mail address. We will send you a link to sign in, no password needed.';

  @override
  String get portalTitle => 'Customer portal';

  @override
  String get postalCode => 'Postal code';

  @override
  String get preparedAnswers => 'Prepared answers';

  @override
  String get preparedAnswersHelp =>
      'Reusable answers to recurring questions, one text per language. Placeholders such as «quotation.number» are filled in for the ticket; the text can still be edited before sending.';

  @override
  String get answerKind => 'Kind';

  @override
  String answerKindName(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'reply': 'Reply',
      'internal_note': 'Internal note',
      'handover': 'Hand-over',
      'notice': 'Notice',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get answerTeam => 'Team';

  @override
  String get answerAllTeams => 'All teams';

  @override
  String get answerKeywords => 'Keywords (comma separated)';

  @override
  String get answerKeywordsHelp =>
      'Tickets whose subject contains a keyword get this answer suggested first.';

  @override
  String get answerShortcutHint => 'Type /code to insert an answer';

  @override
  String ticketLanguageSource(String source) {
    String _temp0 = intl.Intl.selectLogic(source, {
      'record': 'Taken from the contact or customer',
      'detected': 'Detected from the message',
      'agent': 'Set by an agent',
      'other': '$source',
    });
    return '$_temp0';
  }

  @override
  String get ticketLanguage => 'Ticket language';

  @override
  String get mailTemplate => 'Template (optional)';

  @override
  String get mailTemplateNone => 'Write the text here';

  @override
  String get ticketLanguageCondition => 'Ticket language';

  @override
  String get preview => 'Preview';

  @override
  String priceListOf(String date) {
    return 'Price list of $date';
  }

  @override
  String get priceListValidOn => 'Price list valid on';

  @override
  String get priceZone => 'Price zone';

  @override
  String pricedOnPriceListOf(String date) {
    return 'Priced on the price list of $date';
  }

  @override
  String get prices => 'Prices';

  @override
  String pricesCreated(int count, String date) {
    return '$count prices created, valid from $date';
  }

  @override
  String pricesWillChange(int count) {
    return '$count prices will change';
  }

  @override
  String get pricing => 'Pricing';

  @override
  String get pricingIndicative => 'indicative';

  @override
  String get productIncludedInTurnover => 'Counts toward rebate turnover';

  @override
  String get productTurnoverUnclassified => 'Unclassified';

  @override
  String get pricingIndicativeHelp =>
      'Indicative price (printed as indicative; rebates apply)';

  @override
  String get pricingNet => 'net';

  @override
  String get pricingNetHelp => 'Not discountable (no rebate, no line discount)';

  @override
  String get pricingOnRequestHelp =>
      'Price on request (enter the price on each quotation)';

  @override
  String get pricingOnRequest => 'price on request';

  @override
  String get priority => 'Priority';

  @override
  String priorityChangeLine(String date, String from, String to, String name) {
    return '$date: $from → $to by $name';
  }

  @override
  String get priorityChangedSnack => 'Priority changed.';

  @override
  String get priorityExpedite => 'expedite';

  @override
  String get priorityHigh => 'high';

  @override
  String get priorityHistory => 'Priority history';

  @override
  String get priorityLow => 'low';

  @override
  String get priorityNormal => 'normal';

  @override
  String get priorityRequestHelp =>
      'Our team decides whether and how the priority is changed.';

  @override
  String priorityRequestLine(String name, String priority) {
    return '$name asks for priority: $priority';
  }

  @override
  String get priorityRequestSent => 'Your request has been sent.';

  @override
  String get priorityRequests => 'Customer priority requests';

  @override
  String get priorityUrgent => 'urgent';

  @override
  String get probability => 'Probability';

  @override
  String get probabilityPercent => 'Probability %';

  @override
  String get probabilityShort => 'Prob.';

  @override
  String get product => 'Product';

  @override
  String productCount(int count) {
    return '$count products';
  }

  @override
  String get productDescription => 'Product';

  @override
  String get productFamilies => 'Product families';

  @override
  String get productFamily => 'Product family';

  @override
  String get productRebates => 'Product rebates';

  @override
  String get productTypeConfigurable => 'configurable';

  @override
  String get productTypeManufactured => 'manufactured';

  @override
  String get productTypePurchased => 'purchased';

  @override
  String get productTypeService => 'service';

  @override
  String get production => 'Production';

  @override
  String productionBomRevision(String revision) {
    return 'BOM revision $revision';
  }

  @override
  String get productionBuildComponent => 'Build it';

  @override
  String get productionBuildForStock => 'Build for stock';

  @override
  String get productionCancel => 'Cancel production order';

  @override
  String get productionCancelReason => 'Reason for cancelling';

  @override
  String get productionChooseSerials => 'Choose serial numbers';

  @override
  String get productionComplete => 'Complete';

  @override
  String get productionCompleted => 'Production order completed';

  @override
  String get productionComponents => 'Components';

  @override
  String get productionConsumed => 'Consumed';

  @override
  String get productionDivision => 'Division';

  @override
  String get productionDivisionAdd => 'Add division';

  @override
  String get productionDivisionEdit => 'Edit division';

  @override
  String get productionDivisions => 'Divisions';

  @override
  String get productionExpiry => 'Expiry date';

  @override
  String get productionExtraFrom => 'Extra stock taken from';

  @override
  String get productionLocation => 'Put into';

  @override
  String get productionLot => 'Lot number';

  @override
  String get productionNoDivision => 'no division';

  @override
  String get productionNothingToRelease =>
      'Nothing to release: every manufactured line is covered by production orders.';

  @override
  String get productionOrderCancelled =>
      'The sales order was cancelled. Cancel this production order to free its components.';

  @override
  String get productionOrdersOfOrder => 'Production orders';

  @override
  String get productionOutput => 'Output';

  @override
  String get productionPlannedReady => 'Planned ready';

  @override
  String get productionPromised => 'Promised';

  @override
  String get productionQuantityBuilt => 'Quantity built';

  @override
  String get productionRelease => 'Release to production';

  @override
  String get productionReleased => 'Released to production';

  @override
  String get productionRequired => 'Required';

  @override
  String get productionReserveAgain => 'Reserve again';

  @override
  String get productionReserved => 'Reserved';

  @override
  String get productionScrap => 'Scrap';

  @override
  String get productionSerials => 'Serial numbers, one per line';

  @override
  String productionSerialsNeeded(String count) {
    return 'Choose $count serial numbers';
  }

  @override
  String get productionShort => 'short of stock';

  @override
  String get productionStart => 'Start';

  @override
  String get productionStatusCompleted => 'completed';

  @override
  String get productionStatusInProgress => 'in progress';

  @override
  String get productionStatusReleased => 'released';

  @override
  String get productionToRelease => 'To release';

  @override
  String get products => 'Products';

  @override
  String get profileHelp =>
      'Choose the language and the way we address you in our e-mails and in this portal.';

  @override
  String get quantity => 'Quantity';

  @override
  String get question => 'Question';

  @override
  String get questionToSales => 'Question to sales';

  @override
  String questionToSalesHelp(String salesperson) {
    return '$salesperson gets this question and asks the customer in their language.';
  }

  @override
  String get quotation => 'Quotation';

  @override
  String get quotations => 'Quotations';

  @override
  String raisedBy(String name) {
    return 'Raised by $name';
  }

  @override
  String get reason => 'Reason';

  @override
  String get reasonRequired => 'A reason is required.';

  @override
  String get rebate => 'Std. rebate';

  @override
  String rebateFor(String target, String percent) {
    return '$target: $percent %';
  }

  @override
  String get rebatePercent => 'Rebate %';

  @override
  String get rebateSourceFamily => 'family';

  @override
  String get rebateSourceGeneral => 'general';

  @override
  String get rebateSourceProduct => 'product';

  @override
  String rebatesOf(String customer) {
    return 'Rebates · $customer';
  }

  @override
  String get recurrenceMonthList => 'In chosen months';

  @override
  String get recurrenceMonths => 'Every N months';

  @override
  String get recurrenceWeeks => 'Every N weeks';

  @override
  String registerProduct(String product) {
    return 'Register $product';
  }

  @override
  String get registerUnit => 'Register unit';

  @override
  String get registered => 'Registered';

  @override
  String get rejected => 'Rejected';

  @override
  String get remove => 'Remove';

  @override
  String get removeAndScrap => 'Remove and scrap';

  @override
  String get removeBackToStock => 'Remove, back to stock';

  @override
  String get removeLine => 'Remove line';

  @override
  String removedBy(String date, String name) {
    return 'removed $date by $name';
  }

  @override
  String get reopenJob => 'Reopen job';

  @override
  String get repairAnnouncedByTicket =>
      'The customer announced it (the product has not arrived yet)';

  @override
  String get repairAnnouncedOk =>
      'Repair announced. Write the number on the parcel and send the product to us.';

  @override
  String get repairPhotosHelp =>
      'Photos of the product and the fault help us a lot.';

  @override
  String get repairPortalAnnounced => 'Announced, not received yet';

  @override
  String get repairPortalInRepair => 'In repair';

  @override
  String get repairPortalReady => 'Repaired, ready to ship';

  @override
  String get repairPortalWaitingCustomer => 'Waiting for your answer';

  @override
  String get repairStatusAnnounced => 'Announced';

  @override
  String get repairStatusCancelled => 'Cancelled';

  @override
  String get repairStatusCompleted => 'Completed';

  @override
  String get repairStatusInProgress => 'In progress';

  @override
  String get repairStatusReceived => 'Received';

  @override
  String get repairStatusRouted => 'In department queue';

  @override
  String get repairStatusShipped => 'Shipped back';

  @override
  String get repairStatusWaitingCustomer => 'Waiting for customer';

  @override
  String get repairStatusWaitingParts => 'Waiting for parts';

  @override
  String get repairs => 'Repairs';

  @override
  String get replaceSignature => 'Replace signature';

  @override
  String get replyQueued => 'Reply queued for sending';

  @override
  String get replyToCustomer => 'Reply to customer';

  @override
  String get reportQueued => 'The report will be sent';

  @override
  String get reportSend => 'Send report by e-mail';

  @override
  String reportSentTo(String to, String date) {
    return 'Sent to $to on $date';
  }

  @override
  String get reportView => 'View report (PDF)';

  @override
  String repricingFailed(String error) {
    return 'Today\'s prices could not be calculated: $error';
  }

  @override
  String get requestDismissedSnack => 'Request dismissed.';

  @override
  String get requestLessUrgent => 'Less urgent';

  @override
  String get requestMoreUrgent => 'More urgent (expedite)';

  @override
  String get requestPriorityChange => 'Request priority change';

  @override
  String get requestStatusApplied => 'applied';

  @override
  String get requestStatusDismissed => 'dismissed';

  @override
  String get requestStatusOpen => 'open';

  @override
  String get required => 'Required';

  @override
  String get resolutionHours => 'Resolution within (hours)';

  @override
  String get resolutionMinutes => 'Resolution (min)';

  @override
  String get resolutionTime => 'Resolution';

  @override
  String get responseTimes => 'Response and resolution times';

  @override
  String get responseHours => 'Response within (hours)';

  @override
  String get retry => 'Retry';

  @override
  String get revisionActivated => 'Revision activated';

  @override
  String revisionItem(int revision, String status, int lines) {
    return 'Revision $revision · $status · $lines lines';
  }

  @override
  String get revisionNotes => 'Revision notes';

  @override
  String revisionNumber(int revision) {
    return 'Revision $revision';
  }

  @override
  String revisionPriceLists(String agreed, String current) {
    return 'Agreed prices: price list of $agreed. Current prices: price list of $current.';
  }

  @override
  String revisionViewNotice(int revision, int current) {
    return 'You are viewing revision $revision (read-only). The current revision is $current.';
  }

  @override
  String get revisions => 'Revisions';

  @override
  String get roleInvoicing => 'Invoicing';

  @override
  String get roleManagement => 'Management';

  @override
  String get roleOther => 'Other';

  @override
  String get rolePurchasing => 'Purchasing';

  @override
  String get roleQuality => 'Quality';

  @override
  String get roleSalesContact => 'Sales contact';

  @override
  String get roleTechnical => 'Technician';

  @override
  String get roles => 'Roles';

  @override
  String get roundTo => 'Round to';

  @override
  String get routeNote => 'Note for the department';

  @override
  String get routeRepair => 'Route to department';

  @override
  String get ruleActions => 'Actions';

  @override
  String get ruleConditions => 'Conditions (all must match)';

  @override
  String get ruleConditionsHelp =>
      'Pick any number of values per line; a ticket needs one of them. Empty lines are ignored.';

  @override
  String get ruleNameRequired => 'A rule needs a name.';

  @override
  String get ruleResultAfterStop => 'skipped (stopped)';

  @override
  String get ruleResultInactive => 'off';

  @override
  String get ruleResultMatched => 'applies';

  @override
  String get ruleResultNoMatch => 'no match';

  @override
  String get ruleResultOtherTrigger => 'other event';

  @override
  String get ruleTrigger => 'When';

  @override
  String get ruleTriggerCreated => 'A ticket is created';

  @override
  String get ruleTriggerCustomerReplied => 'The customer replies';

  @override
  String get ruleTriggerUpdated => 'A ticket is updated by staff';

  @override
  String get ruleTriggerLinked => 'A ticket is linked';

  @override
  String get ruleLinkRelations => 'Link relation';

  @override
  String get ruleLinkChild => 'Has child in bundle';

  @override
  String get ruleLinkParent => 'Belongs to a bundle';

  @override
  String get ruleLinkRelated => 'Related';

  @override
  String get ruleLinkDuplicateOf => 'Duplicate of';

  @override
  String get ruleLinkDuplicatedBy => 'Has duplicate';

  @override
  String get salesperson => 'Salesperson';

  @override
  String get save => 'Save';

  @override
  String get saveChanges => 'Save changes';

  @override
  String get saveDraft => 'Save draft';

  @override
  String get saved => 'Saved';

  @override
  String savedNumber(String number) {
    return 'Saved $number';
  }

  @override
  String get scheduledEnd => 'End';

  @override
  String get scheduledStart => 'Start';

  @override
  String get scrapPercent => 'Scrap %';

  @override
  String get search => 'Search';

  @override
  String get send => 'Send';

  @override
  String get sendBackToTriage => 'Send back to triage';

  @override
  String get sendLoginLink => 'Send login link';

  @override
  String get sendOrderConfirmation => 'Send order confirmation';

  @override
  String get sendOrderConfirmationHelp =>
      'The order confirmation is e-mailed to the customer as a PDF. The revision can no longer be edited afterwards.';

  @override
  String get senderDomain => 'Sender domain';

  @override
  String get serial => 'serial';

  @override
  String get serialBuiltIn => 'built in';

  @override
  String get serialDelivered => 'delivered';

  @override
  String get serialInStock => 'in stock';

  @override
  String get serialInstalled => 'installed';

  @override
  String get serialNumber => 'Serial number';

  @override
  String get serialNumbers => 'Serial numbers';

  @override
  String get serialNumbersHelp =>
      'Every unit gets its own serial number and history';

  @override
  String get serialScrapped => 'scrapped';

  @override
  String get server => 'Server';

  @override
  String get serviceReport => 'Service report';

  @override
  String get setWarranty => 'Set warranty';

  @override
  String get showInactive => 'Show inactive';

  @override
  String signedByOn(String name, String date) {
    return 'Signed by $name on $date';
  }

  @override
  String get signerName => 'Name of the signer';

  @override
  String get signHere => 'Sign here';

  @override
  String get signIn => 'Sign in';

  @override
  String get signOut => 'Sign out';

  @override
  String signedInAs(String name) {
    return 'Signed in as $name';
  }

  @override
  String get signingIn => 'Signing in…';

  @override
  String get singleProduct => 'Single product';

  @override
  String get siteAddress => 'Where to go';

  @override
  String get siteName => 'Site name';

  @override
  String skippedWithoutPrice(int count) {
    return '$count product/zone combinations have no price and are skipped';
  }

  @override
  String get sla => 'SLA';

  @override
  String get slaAndSatisfaction => 'SLA and satisfaction';

  @override
  String get slaAtRisk => 'At risk';

  @override
  String get slaBreached => 'Breached';

  @override
  String get slaCompliance => 'SLA compliance';

  @override
  String slaComplianceDetail(int breached, int total) {
    return '$breached of $total breached';
  }

  @override
  String slaDue(String date) {
    return 'Due $date';
  }

  @override
  String get slaFilterAny => 'Any SLA state';

  @override
  String get slaFirstResponse => 'First response';

  @override
  String slaLeft(String time) {
    return '$time left';
  }

  @override
  String get slaMet => 'Met';

  @override
  String get slaNone => 'No SLA';

  @override
  String get slaOnTime => 'On time';

  @override
  String slaOverdue(String time) {
    return '$time overdue';
  }

  @override
  String get slaPaused => 'Clock stopped: waiting for the customer';

  @override
  String get slaPolicies => 'Service levels (SLA)';

  @override
  String get slaPoliciesHelp =>
      'Plain elapsed time, business hours are not taken into account. The clock stops while a ticket waits for the customer.';

  @override
  String get slaResolution => 'Resolution';

  @override
  String get splitAction => 'Split';

  @override
  String splitFiles(int count) {
    return '$count file(s)';
  }

  @override
  String get splitHelp =>
      'Choose the messages that move to a new ticket for the same customer. Their files move with them. This cannot be undone (tickets can be merged again).';

  @override
  String get splitKeepOne => 'At least one message must stay in this ticket.';

  @override
  String get splitSubjectOptional => 'Subject of the new ticket (optional)';

  @override
  String get splitTicket => 'Split ticket…';

  @override
  String get stage => 'Stage';

  @override
  String get stageLead => 'lead';

  @override
  String get stageLost => 'lost';

  @override
  String get stageNegotiation => 'negotiation';

  @override
  String get stageProposal => 'proposal';

  @override
  String get stageQualified => 'qualified';

  @override
  String get stageWon => 'won';

  @override
  String get startDate => 'Start date';

  @override
  String get startJob => 'Start job';

  @override
  String get startWork => 'Start work';

  @override
  String get status => 'Status';

  @override
  String get statusAccepted => 'accepted';

  @override
  String get statusAfterwards => 'Status afterwards';

  @override
  String get statusDraft => 'draft';

  @override
  String get statusRejected => 'rejected';

  @override
  String get statusSent => 'sent';

  @override
  String get statusSuperseded => 'superseded';

  @override
  String get stopOnMatch => 'Stop after this rule';

  @override
  String get stopOnMatchHelp =>
      'When it matches, the rules after it are skipped.';

  @override
  String get stockAdjust => 'Adjust';

  @override
  String get stockAdjustReason => 'Why is the stock corrected?';

  @override
  String get stockAdjustRequired =>
      'Choose a location, enter a quantity and give a reason.';

  @override
  String get stockAllWarehouses => 'All warehouses';

  @override
  String get stockAssignedTo => 'Assigned to';

  @override
  String get stockAvailable => 'Available';

  @override
  String get stockBarcode => 'Barcode';

  @override
  String get stockBelowReorder => 'Below reorder level';

  @override
  String get stockChangeBy => 'Change by (+/−)';

  @override
  String get stockCounts => 'Stock counts';

  @override
  String stockQuarantinedQty(String quantity) {
    return '$quantity in quarantine or blocked';
  }

  @override
  String stockExpiredQty(String quantity) {
    return '$quantity expired';
  }

  @override
  String get stockExpiry => 'Expiry date';

  @override
  String get stockFrom => 'From';

  @override
  String get stockInVans => 'In vans';

  @override
  String get stockInvalidNumbers =>
      'Cost, reorder levels and lead time must be numbers.';

  @override
  String get stockIssue => 'Issue';

  @override
  String get stockKindVan => 'Service van';

  @override
  String get stockKindWarehouse => 'Warehouse';

  @override
  String get stockLeadTime => 'Lead time (days)';

  @override
  String get stockLocation => 'Location';

  @override
  String get stockLocations => 'Stock by location';

  @override
  String get stockLot => 'Lot';

  @override
  String get stockLotNumber => 'Lot number';

  @override
  String get stockLotTrackingHelp => 'Lots / batches';

  @override
  String get stockMoves => 'Movements';

  @override
  String get stockNewLocation => 'New location';

  @override
  String get stockNewLot => 'New lot';

  @override
  String get stockNewQuantity => 'New quantity';

  @override
  String get stockNewVan => 'New service van';

  @override
  String get stockNewWarehouse => 'New warehouse';

  @override
  String get stockNoMoves => 'No movements yet';

  @override
  String get stockNoLocationsHint =>
      'No locations yet. An administrator creates a warehouse and a location under Stock > Warehouses.';

  @override
  String get stockNoWarehouses =>
      'No warehouses yet. An administrator creates them here.';

  @override
  String get stockNote => 'Note';

  @override
  String get stockNothingInStock => 'Nothing in stock';

  @override
  String get stockOnHand => 'On hand';

  @override
  String get stockOnlyInStock => 'Only in stock';

  @override
  String get stockProductQuantityRequired =>
      'Choose a product and enter a quantity.';

  @override
  String get stockReasonConsumption => 'Consumption';

  @override
  String get stockReasonCorrection => 'Correction';

  @override
  String get stockReasonCount => 'Count';

  @override
  String get stockReasonManualReceipt => 'Manual receipt';

  @override
  String get stockReasonProductionOutput => 'Production output';

  @override
  String get stockReasonPurchaseReceipt => 'Purchase receipt';

  @override
  String get stockReasonRepairUse => 'Used in repair';

  @override
  String get stockReasonReturn => 'Customer return';

  @override
  String get stockReasonReversal => 'Reversal';

  @override
  String get stockReasonScrap => 'Scrap';

  @override
  String get stockReasonShipment => 'Shipment';

  @override
  String get stockReasonVanReplenishment => 'Van replenishment';

  @override
  String get stockReceive => 'Receive';

  @override
  String get stockReorderMax => 'Reorder maximum';

  @override
  String get stockReorderMin => 'Reorder minimum';

  @override
  String get stockReservations => 'Reserved for orders';

  @override
  String get stockReserved => 'Reserved';

  @override
  String get stockReverse => 'Reverse';

  @override
  String get stockReverseAnyway => 'Reverse anyway';

  @override
  String get stockReverseTitle => 'Reverse this movement';

  @override
  String get stockReversed => 'reversed';

  @override
  String stockShortBy(String quantity) {
    return 'Short by $quantity';
  }

  @override
  String get stockStandardCost => 'Standard cost';

  @override
  String get stockStateAvailable => 'In stock';

  @override
  String get stockStateNotStocked => 'Not stocked';

  @override
  String get stockStatePartial => 'Partly in stock';

  @override
  String get stockStateReserved => 'Reserved';

  @override
  String get stockStateShort => 'Not in stock';

  @override
  String get stockTitle => 'Stock';

  @override
  String get stockTo => 'To';

  @override
  String get stockTrackingLot => 'lot';

  @override
  String get stockTransfer => 'Transfer';

  @override
  String get stockWarehouse => 'Warehouse';

  @override
  String get stockWarehouses => 'Warehouses';

  @override
  String get street => 'Street';

  @override
  String get streetAddress => 'Street and number';

  @override
  String structureRevision(int revision) {
    return 'Structure (revision $revision)';
  }

  @override
  String get subassembly => 'subassembly';

  @override
  String get subject => 'Subject';

  @override
  String get subjectContains => 'Subject contains';

  @override
  String get subjectOptional => 'Subject (optional)';

  @override
  String suggested(String value) {
    return 'Suggested: $value';
  }

  @override
  String get tag => 'Tag';

  @override
  String get suspendContract => 'Suspend';

  @override
  String get tags => 'Tags';

  @override
  String get takePhoto => 'Take a photo';

  @override
  String get tasks => 'Tasks';

  @override
  String tasksProgress(String done, String total) {
    return '$done of $total done';
  }

  @override
  String get team => 'Team';

  @override
  String get teamLead => 'Lead';

  @override
  String get teamMembers => 'Members';

  @override
  String get teamName => 'Team name';

  @override
  String get teams => 'Teams';

  @override
  String get technicians => 'Technicians';

  @override
  String get text => 'Text';

  @override
  String get ticket => 'Ticket';

  @override
  String get ticketClosed => 'Closed';

  @override
  String get ticketDetails => 'Ticket details';

  @override
  String get ticketInProgress => 'In progress';

  @override
  String get ticketMerged => 'Tickets merged';

  @override
  String get ticketOpened => 'Ticket opened';

  @override
  String ticketSplit(String number) {
    return 'Created ticket $number';
  }

  @override
  String get ticketStatusClosed => 'closed';

  @override
  String get ticketStatusNew => 'new';

  @override
  String get ticketStatusOpen => 'open';

  @override
  String get ticketStatusPendingCustomer => 'waiting for customer';

  @override
  String get ticketStatusPendingInternal => 'waiting for colleague';

  @override
  String get ticketVolume => 'Tickets created and closed';

  @override
  String get ticketWaitingForYou => 'Waiting for your reply';

  @override
  String get tickets => 'Tickets';

  @override
  String get timeLogged => 'Time logged';

  @override
  String get timeNote => 'Note';

  @override
  String timeTotal(String total, String billable) {
    return 'Total $total, billable $billable';
  }

  @override
  String timeTotals(String work, String travel) {
    return 'Work $work · Travel $travel';
  }

  @override
  String get timeTracking => 'Time tracking';

  @override
  String get timeZone => 'Time zone';

  @override
  String get title => 'Title';

  @override
  String get titleCustomerValueRequired =>
      'Title, customer and a valid value are required.';

  @override
  String get titleMr => 'Mr.';

  @override
  String get titleMs => 'Ms.';

  @override
  String get titleNone => 'Not specified';

  @override
  String get to => 'To';

  @override
  String get topCategories => 'Top categories';

  @override
  String get topTags => 'Top tags';

  @override
  String get total => 'Total';

  @override
  String productsTotalChange(String from, String to, String difference) {
    return 'Products excl. shipping and VAT: $from → $to ($difference)';
  }

  @override
  String get totalExclVat => 'Total excl. VAT';

  @override
  String get totalInclVat => 'Total incl. VAT';

  @override
  String get totalsToBuyOrMake => 'Totals to buy or make';

  @override
  String get tracking => 'Tracking';

  @override
  String get twoLetters => '2 letters';

  @override
  String get type => 'Type';

  @override
  String get unassigned => 'Unassigned';

  @override
  String get unchanged => 'Unchanged';

  @override
  String get unit => 'Unit';

  @override
  String get unitPrice => 'Unit price';

  @override
  String get unitPriceExclVat => 'Unit price (excl. VAT)';

  @override
  String get unknownCaller => 'Unknown caller';

  @override
  String get until => 'Until';

  @override
  String get upcomingVisits => 'Upcoming visits';

  @override
  String get updateToCurrentPrices => 'Update to current prices';

  @override
  String get updated => 'Updated';

  @override
  String get uploadingFile => 'Uploading…';

  @override
  String get uploadingPhotos => 'Uploading…';

  @override
  String get useAnotherPriceListDate => 'Use another price list date';

  @override
  String get validFrom => 'Valid from';

  @override
  String validFromDate(String date) {
    return 'Valid from $date';
  }

  @override
  String validUntil(String date) {
    return 'valid until $date';
  }

  @override
  String get value => 'Value';

  @override
  String get vat => 'VAT';

  @override
  String get vatNumber => 'VAT number';

  @override
  String vatOn(String rate, String base) {
    return 'VAT $rate % on $base';
  }

  @override
  String get vatPercent => 'VAT %';

  @override
  String get viaPortal => 'Via the customer portal';

  @override
  String get visitTemplates => 'Visits';

  @override
  String get visitTitleRequired => 'Every visit needs a title';

  @override
  String get warranty => 'Warranty';

  @override
  String get warrantyExpired => 'Warranty expired';

  @override
  String get warrantyIn => 'In warranty';

  @override
  String get warrantyOut => 'Out of warranty';

  @override
  String get warrantyUnknown => 'Unknown';

  @override
  String get weekdayFriday => 'Friday';

  @override
  String get weekdayMonday => 'Monday';

  @override
  String get weekdaySaturday => 'Saturday';

  @override
  String get weekdaySunday => 'Sunday';

  @override
  String get weekdayThursday => 'Thursday';

  @override
  String get weekdayTuesday => 'Tuesday';

  @override
  String get weekdayWednesday => 'Wednesday';

  @override
  String warrantyUntilDate(String date) {
    return 'until $date';
  }

  @override
  String get warrantyUntilLabel => 'Warranty until';

  @override
  String weighted(String amount) {
    return 'weighted $amount';
  }

  @override
  String get whatWasAsked => 'What was asked?';

  @override
  String get whoIsCalling => 'Who is calling?';

  @override
  String get won => 'Won';

  @override
  String get workFrom => 'From';

  @override
  String get workKindTravel => 'Travel';

  @override
  String get workKindWork => 'Work';

  @override
  String get workLogs => 'Time registered';

  @override
  String get workUntil => 'Until';

  @override
  String writeIn(String language) {
    return 'Write in $language';
  }

  @override
  String get yes => 'Yes';

  @override
  String get yourMessage => 'Your message';

  @override
  String get yourReference => 'Your reference (RMA or order)';

  @override
  String get zone => 'Zone';

  @override
  String zoneAndRebate(String zone, String percent) {
    return 'Zone $zone · general rebate $percent %';
  }

  @override
  String get zonesNoneAll => 'Zones (none selected = all)';

  @override
  String get kbTitle => 'Knowledge base';

  @override
  String get kbNewArticle => 'New article';

  @override
  String get kbSearchHint => 'Search articles';

  @override
  String get kbAllCategories => 'All categories';

  @override
  String get kbAllStatuses => 'All statuses';

  @override
  String get kbAllAudiences => 'All audiences';

  @override
  String get kbManageCategories => 'Categories';

  @override
  String get kbStatusPublished => 'Published';

  @override
  String get kbStatusArchived => 'Archived';

  @override
  String get kbAudience => 'Audience';

  @override
  String get kbAudienceInternal => 'Internal (staff only)';

  @override
  String get kbAudiencePortal => 'Customer portal';

  @override
  String get kbAudiencePublic => 'Public';

  @override
  String get kbArticleTitle => 'Title';

  @override
  String get kbSummary => 'Summary';

  @override
  String get kbBody => 'Text (Markdown)';

  @override
  String get kbPreview => 'Preview';

  @override
  String get kbWriteTab => 'Write';

  @override
  String get kbMarkdownHelp =>
      'Use # for headings, **bold**, *italic*, - for lists, [text](https://…) for links and ![description](image:ID) for pictures.';

  @override
  String get kbTagsLabel => 'Tags (comma separated)';

  @override
  String get kbRelated => 'Related articles';

  @override
  String get kbAddRelated => 'Add related article';

  @override
  String get kbImages => 'Images';

  @override
  String get kbUploadImage => 'Upload image';

  @override
  String get kbInsertImage => 'Insert in text';

  @override
  String get kbPublish => 'Publish';

  @override
  String get kbUnpublish => 'Unpublish';

  @override
  String get kbArchive => 'Archive';

  @override
  String get kbHistory => 'Version history';

  @override
  String kbVersionLine(int version, String name, String date) {
    return 'Version $version · $name · $date';
  }

  @override
  String get kbRestore => 'Restore this version';

  @override
  String kbRestoredFrom(int version) {
    return 'restored from version $version';
  }

  @override
  String kbFeedback(int yes, int no) {
    return '$yes found this helpful, $no did not';
  }

  @override
  String kbViews(int count) {
    return '$count views';
  }

  @override
  String get kbNoArticles => 'No articles found.';

  @override
  String kbAppLanguage(String language) {
    return '$language (app language)';
  }

  @override
  String get kbNoCategory => 'No category';

  @override
  String get kbMainCategory => 'Main category';

  @override
  String get kbSortOrder => 'Sort order';

  @override
  String get kbNewCategory => 'New category';

  @override
  String get kbCategoryNames => 'Name per language';

  @override
  String get kbDelete => 'Delete';

  @override
  String get kbSuggestedArticles => 'Suggested articles';

  @override
  String get kbNoSuggestions => 'No matching articles.';

  @override
  String get kbInsertText => 'Insert text';

  @override
  String get kbInsertLink => 'Insert link';

  @override
  String get kbInsertArticle => 'Insert article';

  @override
  String get kbNoPortalLink =>
      'This article is internal: only its text can be inserted.';

  @override
  String get kbHelp => 'Help';

  @override
  String get kbHelpHeading => 'How can we help?';

  @override
  String get kbHelpSearch => 'Search the help articles';

  @override
  String get kbHelpEmpty => 'No articles found. You can open a ticket instead.';

  @override
  String get kbWasHelpful => 'Was this article helpful?';

  @override
  String get kbYes => 'Yes';

  @override
  String get kbNo => 'No';

  @override
  String get kbThanks => 'Thank you for your feedback.';

  @override
  String get kbStillNeedHelp => 'Still need help? Open a ticket.';

  @override
  String get kbRelatedReading => 'Related articles';

  @override
  String get kbDeflectionTitle =>
      'These articles may already answer your question';

  @override
  String kbShownIn(String language) {
    return 'Not available in your language; shown in $language.';
  }

  @override
  String kbUpdatedOn(String date) {
    return 'Updated $date';
  }

  @override
  String offlineWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count changes waiting to sync',
      one: '1 change waiting to sync',
    );
    return '$_temp0';
  }

  @override
  String offlineFailedCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count need your attention',
      one: '1 needs your attention',
    );
    return '$_temp0';
  }

  @override
  String get offlineQueueTitle => 'Changes waiting to sync';

  @override
  String get offlineSyncNow => 'Sync now';

  @override
  String get offlineRetry => 'Try again';

  @override
  String get offlineDiscard => 'Discard';

  @override
  String get offlineDiscardQuestion =>
      'Discard this change? It will not be sent to the server.';

  @override
  String get offlineAllSynced => 'Everything is synced.';

  @override
  String offlineAttempts(int count) {
    return 'Attempts: $count';
  }

  @override
  String offlineLastError(String message) {
    return 'Last error: $message';
  }

  @override
  String get offlineRejected =>
      'The server refused this change. The job may have been reassigned, cancelled or changed in the meantime.';

  @override
  String offlineDataFrom(String time) {
    return 'Offline: data from $time';
  }

  @override
  String get offlinePendingSync => 'Waiting to sync';

  @override
  String get offlineQueuedMessage =>
      'No connection: saved on this device, it will be sent when you are back online.';

  @override
  String offlinePhotosWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count photos waiting to upload',
      one: '1 photo waiting to upload',
    );
    return '$_temp0';
  }

  @override
  String get offlineTooLarge =>
      'Too large to keep offline. Connect to send it.';

  @override
  String get offlineReload => 'Reload';

  @override
  String get offlineOpStart => 'Start job';

  @override
  String get offlineOpTaskDone => 'Task ticked';

  @override
  String get offlineOpTaskUndone => 'Task unticked';

  @override
  String get offlineOpTaskAdd => 'New task';

  @override
  String get offlineOpWorkLog => 'Time entry';

  @override
  String get offlineOpPart => 'Part used';

  @override
  String get offlineOpComplete => 'Complete job';

  @override
  String get offlineOpDecline => 'Customer declined to sign';

  @override
  String get offlineOpSignature => 'Customer signature';

  @override
  String get offlineOpPhoto => 'Photo';

  @override
  String get collabEscalate => 'Escalate';

  @override
  String get collabEscalateTitle => 'Escalate ticket';

  @override
  String get collabDelegate => 'Hand over';

  @override
  String get collabDelegateTitle => 'Hand over ticket';

  @override
  String get collabEscalateTo => 'Escalate to';

  @override
  String get collabNoTarget => 'Leads of the ticket\'s team';

  @override
  String get collabPerson => 'Colleague';

  @override
  String get collabTeam => 'Team';

  @override
  String get collabHandOverTo => 'New owner';

  @override
  String get collabReasonRequired => 'Reason (required)';

  @override
  String get collabRaisePriority => 'Raise priority one step';

  @override
  String get collabCommentOptional => 'Comment for the new owner (optional)';

  @override
  String get collabInternalHint => 'Internal: never sent to the customer.';

  @override
  String get collabEscalated => 'Ticket escalated';

  @override
  String get collabHandedOver => 'Ticket handed over';

  @override
  String get collabEscalatedBadge => 'Escalated';

  @override
  String collabEscalatedBy(String name) {
    return 'Escalated by $name';
  }

  @override
  String get collabWatch => 'Watch';

  @override
  String get collabUnwatch => 'Stop watching';

  @override
  String get collabWatchers => 'Watchers';

  @override
  String get collabNoWatchers => 'Nobody follows this ticket';

  @override
  String get collabAddWatcher => 'Add watcher';

  @override
  String get collabActivity => 'Activity';

  @override
  String get collabNoActivity => 'No activity yet';

  @override
  String collabSeenBy(String readers) {
    return 'Seen by $readers';
  }

  @override
  String get collabFilterUnread => 'Unread';

  @override
  String get collabFilterWatching => 'Watching';

  @override
  String get collabFilterEscalated => 'Escalated';

  @override
  String get collabUnreadTooltip => 'Unread';

  @override
  String collabReplying(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names are replying',
      one: '$names is replying',
    );
    return '$_temp0 — coordinate before sending';
  }

  @override
  String collabViewing(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names are viewing this ticket',
      one: '$names is viewing this ticket',
    );
    return '$_temp0';
  }

  @override
  String collabConfirmSend(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names are replying to this ticket right now.',
      one: '$names is replying to this ticket right now.',
    );
    return '$_temp0 Send anyway?';
  }

  @override
  String get collabSendAnyway => 'Send anyway';

  @override
  String get collabSystem => 'System';

  @override
  String collabEventCreated(String actor) {
    return '$actor created the ticket';
  }

  @override
  String collabEventAssignedOwner(String actor, String owner) {
    return '$actor assigned the ticket to $owner';
  }

  @override
  String collabEventOwnerCleared(String actor) {
    return '$actor removed the owner';
  }

  @override
  String collabEventTeam(String actor, String team) {
    return '$actor moved the ticket to team $team';
  }

  @override
  String collabEventTeamCleared(String actor) {
    return '$actor removed the team';
  }

  @override
  String collabEventDelegated(String actor, String owner) {
    return '$actor handed the ticket over to $owner';
  }

  @override
  String collabEventEscalated(String actor) {
    return '$actor escalated the ticket';
  }

  @override
  String collabEventStatus(String actor, String before, String after) {
    return '$actor changed the status from $before to $after';
  }

  @override
  String collabEventPriority(String actor, String before, String after) {
    return '$actor changed the priority from $before to $after';
  }

  @override
  String collabEventMergedInto(String actor, String number) {
    return '$actor merged this ticket into $number';
  }

  @override
  String collabEventMergedFrom(String actor, String number) {
    return '$actor merged $number into this ticket';
  }

  @override
  String collabEventTagAdded(String actor, String tag) {
    return '$actor added the tag $tag';
  }

  @override
  String collabEventTagRemoved(String actor, String tag) {
    return '$actor removed the tag $tag';
  }

  @override
  String collabMsgCustomer(String actor) {
    return '$actor (customer) wrote';
  }

  @override
  String collabMsgReply(String actor) {
    return '$actor replied to the customer';
  }

  @override
  String collabMsgNote(String actor) {
    return '$actor added an internal note';
  }

  @override
  String collabMsgCall(String actor) {
    return '$actor logged a call';
  }

  @override
  String get planningTitle => 'Planning';

  @override
  String get planningDay => 'Day';

  @override
  String get planningWeek => 'Week';

  @override
  String get planningToday => 'Today';

  @override
  String get planningPrevious => 'Previous';

  @override
  String get planningNext => 'Next';

  @override
  String get planningBacklog => 'To plan';

  @override
  String get planningBacklogEmpty => 'Nothing left to plan.';

  @override
  String get planningSkillFilter => 'Skill';

  @override
  String get planningAllSkills => 'All skills';

  @override
  String get planningNoTechnicians =>
      'No technicians to show. Give users the technician role.';

  @override
  String get planningPlan => 'Plan';

  @override
  String planningScheduleJob(String number) {
    return 'Schedule $number';
  }

  @override
  String get planningSuggestions => 'Suggestions';

  @override
  String get planningShowSuggestions => 'Show suggestions';

  @override
  String get planningNoSuggestions =>
      'No free slot found in the next two weeks.';

  @override
  String planningMissingSkills(int count) {
    return '$count skill(s) missing';
  }

  @override
  String get planningRequiredSkills => 'Required skills';

  @override
  String get planningChecking => 'Checking…';

  @override
  String get planningNoConflicts => 'No conflicts.';

  @override
  String get planningConfirmTitle => 'Schedule with conflicts?';

  @override
  String get planningConfirmBody => 'This placement has errors:';

  @override
  String get planningScheduleAnyway => 'Schedule anyway';

  @override
  String get planningScheduled => 'Job scheduled.';

  @override
  String planningConflictDoubleBooked(String name) {
    return '$name has another job at that time (travel time included).';
  }

  @override
  String planningConflictOutsideHours(String name) {
    return '$name is outside working hours.';
  }

  @override
  String planningConflictOnAbsence(String name) {
    return '$name is absent.';
  }

  @override
  String planningConflictMissingSkill(String name, String skill) {
    return '$name lacks the skill $skill.';
  }

  @override
  String get planningConflictCrossesDays => 'The job runs past midnight.';

  @override
  String get planningAbsenceVacation => 'Vacation';

  @override
  String get planningAbsenceSick => 'Sick';

  @override
  String get planningAbsenceTraining => 'Training';

  @override
  String get planningAbsenceOther => 'Other absence';

  @override
  String get planningAgendaEmpty => 'Nothing planned.';

  @override
  String get planningSettingsTitle => 'Planning settings';

  @override
  String get planningAbsences => 'Absences';

  @override
  String get planningHours => 'Working hours';

  @override
  String get planningSkills => 'Skills';

  @override
  String get planningGeneral => 'General';

  @override
  String get planningAddAbsence => 'Add absence';

  @override
  String get planningNoAbsences => 'No absences recorded.';

  @override
  String get planningTechnician => 'Technician';

  @override
  String get planningKind => 'Kind';

  @override
  String get planningDefaultHours => 'Company default';

  @override
  String get planningUsesDefault =>
      'No hours of their own: the company default applies.';

  @override
  String get planningAddBlock => 'Add block';

  @override
  String get planningAddSkill => 'Add skill';

  @override
  String get planningTechnicianSkills => 'Skills per technician';

  @override
  String planningSkillLevel(int n) {
    return 'Level $n';
  }

  @override
  String get planningTravelBuffer => 'Travel time between jobs (minutes)';

  @override
  String get planningTravelBufferHelp =>
      'Kept free between two jobs of a technician on the same day.';

  @override
  String get planningDefaultJobMinutes => 'Default job length (minutes)';

  @override
  String get planningTimezone => 'Time zone';

  @override
  String get adminTitle => 'Administration';

  @override
  String get adminUsers => 'Users';

  @override
  String get adminModules => 'Modules';

  @override
  String get newUser => 'New user';

  @override
  String get editUser => 'Edit user';

  @override
  String get userDisabledModules => 'Disabled modules';

  @override
  String get userNotSignedIn => 'Not signed in yet';

  @override
  String get userResendInvitation => 'Send invitation again';

  @override
  String get userInvitationSent => 'Invitation sent';

  @override
  String get userCreated => 'User added';

  @override
  String get userFilterAll => 'All members';

  @override
  String get userFilterActive => 'Active members';

  @override
  String get userFilterInactive => 'Deactivated members';

  @override
  String get userActiveHelp =>
      'A deactivated member can no longer sign in to this company.';

  @override
  String get userCannotDeactivateSelf => 'You cannot deactivate yourself.';

  @override
  String get userCannotDropOwnAdmin => 'You cannot remove your own admin role.';

  @override
  String userRolePermissions(int count) {
    return '$count permissions';
  }

  @override
  String get userModulesHelp =>
      'Switch modules off for this person. Modules the company has switched off cannot be turned back on here.';

  @override
  String get userModuleCompanyOff => 'Switched off for the whole company';

  @override
  String moduleRequires(String modules) {
    return 'Needs $modules';
  }

  @override
  String get modulesIntro =>
      'Switch off the modules this company does not use. People no longer see them and the server refuses their requests.';

  @override
  String get modulesSaved => 'Modules saved';

  @override
  String moduleAlsoRequires(String modules) {
    return 'Also needs $modules';
  }

  @override
  String moduleAlsoSwitchedOff(String modules) {
    return 'Also switches off: $modules';
  }

  @override
  String moduleAlsoSwitchedOn(String modules) {
    return 'Also switches on: $modules';
  }

  @override
  String moduleExpand(String module) {
    return 'Expand $module';
  }

  @override
  String moduleCollapse(String module) {
    return 'Collapse $module';
  }

  @override
  String get moduleOn => 'On';

  @override
  String get moduleOff => 'Off';

  @override
  String moduleLevel(int level) {
    return 'Level $level';
  }

  @override
  String get userRoleAdmin => 'Administrator';

  @override
  String get userRoleSalesManager => 'Sales manager';

  @override
  String get userRoleSales => 'Sales';

  @override
  String get userRoleSupport => 'Support';

  @override
  String get userRoleProduction => 'Production';

  @override
  String get userRoleWarehouse => 'Warehouse';

  @override
  String get userRoleProductManager => 'Product manager';

  @override
  String get userRoleWorkshop => 'Workshop';

  @override
  String get userRoleTechnician => 'Technician';

  @override
  String get userRoleDispatcher => 'Dispatcher';

  @override
  String get userRoleLogistics => 'Logistics';

  @override
  String get userRoleViewer => 'Viewer';

  @override
  String get moduleCustomers => 'Customers';

  @override
  String get moduleProducts => 'Products';

  @override
  String get moduleSales => 'Sales';

  @override
  String get moduleEngineering => 'Engineering';

  @override
  String get moduleInventory => 'Inventory';

  @override
  String get moduleHelpdesk => 'Helpdesk';

  @override
  String get moduleKb => 'Knowledge base';

  @override
  String get moduleRepairs => 'Repairs';

  @override
  String get moduleField => 'Field service';

  @override
  String get purpose => 'Purpose';

  @override
  String get purposeInstallation => 'Installation';

  @override
  String get purposeStock => 'Stock';

  @override
  String get deliveryCountry => 'Delivery country';

  @override
  String deliveryCountryDefault(String country) {
    return 'Default: $country';
  }

  @override
  String get deliveryCountryInvalid =>
      'Enter a two-letter country code, for example BE.';

  @override
  String get shippingNotRequired => 'not required';

  @override
  String get shippingPending => 'pending';

  @override
  String get shippingQuoted => 'quoted';

  @override
  String get shippingRequested => 'requested';

  @override
  String get shippingPendingBanner =>
      'Waiting for a shipping quote from logistics. The quotation cannot be sent until the cost has been entered.';

  @override
  String get shippingQuotedBanner =>
      'The shipping cost has been quoted and is on the quotation as a shipping line.';

  @override
  String get shippingLineNote => 'Added by logistics';

  @override
  String get sendAnyway => 'Send anyway';

  @override
  String sendAnywayHelp(String message) {
    return '$message\n\nAs logistics you may send the quotation without the shipping cost. Send it anyway?';
  }

  @override
  String get shippingRequests => 'Shipping requests';

  @override
  String get shippingQueue => 'Open and requested';

  @override
  String get markAsRequested => 'Mark as requested';

  @override
  String get enterQuote => 'Enter quote';

  @override
  String get carrier => 'Carrier';

  @override
  String get amount => 'Amount';

  @override
  String get currency => 'Currency';

  @override
  String get quotedAmount => 'Quoted amount';

  @override
  String get requestedAt => 'Requested';

  @override
  String get amountRequired => 'Enter a valid amount.';

  @override
  String get carrierRequired => 'Enter the carrier.';

  @override
  String get packagingCategory => 'Packaging category';

  @override
  String get packagingCategories => 'Packaging categories';

  @override
  String get newPackagingCategory => 'New packaging category';

  @override
  String get requiresShippingQuote => 'Requires a shipping quote';

  @override
  String get lengthMm => 'Length (mm)';

  @override
  String get widthMm => 'Width (mm)';

  @override
  String get heightMm => 'Height (mm)';

  @override
  String get weightG => 'Weight (g)';

  @override
  String get dimensions => 'Dimensions';

  @override
  String dimensionsValue(int length, int width, int height) {
    return '$length x $width x $height mm';
  }

  @override
  String get weight => 'Weight';

  @override
  String weightValue(int grams) {
    return '$grams g';
  }

  @override
  String get positiveWholeNumbers =>
      'Dimensions and weight must be positive whole numbers, or empty.';

  @override
  String get powerTab => 'Power';

  @override
  String get powerNotElectrical =>
      'No supplies are listed, so this is not an electrical product and is never checked against a power grid.';

  @override
  String get powerAddSupply => 'Add supply';

  @override
  String get currentType => 'Current';

  @override
  String get currentAc => 'AC';

  @override
  String get currentDc => 'DC';

  @override
  String get voltageV => 'Voltage (V)';

  @override
  String get phases => 'Phases';

  @override
  String get frequencyHz => 'Frequency (Hz)';

  @override
  String get frequencyBoth => '50 and 60 Hz';

  @override
  String get tolerancePct => 'Tolerance (%)';

  @override
  String get powerVoltageInvalid =>
      'Enter the voltage as a positive whole number.';

  @override
  String get powerToleranceInvalid =>
      'The tolerance must be a whole number from 0 to 50.';

  @override
  String get powerSupplyDuplicate => 'The same supply is listed twice.';

  @override
  String get powerCheckTitle => 'Grid compatibility check';

  @override
  String get powerCheckHelp =>
      'Checks the saved supplies against the power grids of a country.';

  @override
  String get powerGrid => 'Power grid';

  @override
  String get powerAnyGrid => 'Any grid in this country';

  @override
  String get powerCheck => 'Check';

  @override
  String powerResultCompatible(String country) {
    return 'Compatible with the power grid of $country.';
  }

  @override
  String powerResultIncompatible(
    String country,
    String supported,
    String available,
  ) {
    return 'Does not fit the grid of $country. Supported: $supported. Available there: $available.';
  }

  @override
  String get powerResultExternal =>
      'Runs on DC only and needs an external power supply; it is not checked against the grid.';

  @override
  String get powerResultNotApplicable =>
      'Not an electrical product; there is nothing to check.';

  @override
  String powerResultUnknown(String country) {
    return 'There is no grid data for $country, so compatibility cannot be checked.';
  }

  @override
  String get powerStatusCompatible => 'Compatible';

  @override
  String get powerStatusIncompatible => 'Incompatible';

  @override
  String get powerStatusExternal => 'Needs external supply';

  @override
  String get powerStatusNotApplicable => 'Not applicable';

  @override
  String get powerStatusUnknown => 'Unknown grid';

  @override
  String get relatedTab => 'Related';

  @override
  String get relationRules => 'Rules';

  @override
  String get relationSuggestions => 'Suggestions';

  @override
  String get relationNoRules => 'No rules apply to this product.';

  @override
  String get relationNoSuggestions => 'No suggestions yet.';

  @override
  String get relationKindCompatible => 'Compatible';

  @override
  String get relationKindIncompatible => 'Incompatible';

  @override
  String get relationKindSuggested => 'Suggested';

  @override
  String get relationAddRule => 'Add rule';

  @override
  String get relationEdit => 'Edit relation';

  @override
  String get relationsTitle => 'Product relations';

  @override
  String get newRelation => 'New relation';

  @override
  String get relationKindLabel => 'Kind';

  @override
  String get relationSideA => 'First side';

  @override
  String get relationSideB => 'Second side';

  @override
  String get relationBidirectional => 'Applies in both directions';

  @override
  String get relationStrength => 'Strength (1-100)';

  @override
  String get relationStrengthHelp => 'Only used by suggested rules.';

  @override
  String get relationNeedSides => 'Choose a product or a family on both sides.';

  @override
  String get relationStrengthInvalid =>
      'The strength must be a whole number from 1 to 100.';

  @override
  String get relationsEmpty => 'No relations.';

  @override
  String relationFamilyValue(String code) {
    return 'Family $code';
  }

  @override
  String get suggestionReasonRule => 'Rule';

  @override
  String get suggestionReasonOften => 'Often bought together';

  @override
  String suggestionStrength(int n) {
    return 'Strength $n';
  }

  @override
  String suggestionConfidence(int pct) {
    return 'Confidence $pct %';
  }

  @override
  String suggestionBecause(String code) {
    return 'Because of $code';
  }

  @override
  String get powerGridsTitle => 'Power grids';

  @override
  String get newPowerGrid => 'New power grid';

  @override
  String get powerGridInvalid =>
      'Enter a two-letter country code, a voltage, 1 or 3 phases and 50 or 60 Hz.';

  @override
  String get warningKindPowerGrid => 'Power grid';

  @override
  String get warningKindIncompatible => 'Incompatible products';

  @override
  String hintsPowerIncompatible(String code) {
    return '$code does not fit the power grid at the delivery site.';
  }

  @override
  String hintsSupported(String value) {
    return 'Supported: $value';
  }

  @override
  String hintsAvailable(String value) {
    return 'Available: $value';
  }

  @override
  String hintsPowerExternal(String code) {
    return '$code runs on DC and needs an external power supply.';
  }

  @override
  String hintsPowerUnknown(String country, String code) {
    return 'No grid data for $country, so $code could not be checked. Add the country\'s grid under Power grids on the Products page.';
  }

  @override
  String hintsIncompatibleProducts(String a, String b) {
    return '$a and $b are not compatible.';
  }

  @override
  String get suggestionsTitle => 'Suggested additions';

  @override
  String get hintsTitle => 'Warnings and suggestions';

  @override
  String revisionShippingExisting(String amount) {
    return 'Existing shipping charge: $amount';
  }

  @override
  String get revisionShippingReset =>
      'With current prices, this shipping charge will be reset. A new shipping quote from logistics is needed before the revised quotation can be sent.';

  @override
  String revisionShippingKept(String amount) {
    return 'With agreed prices, the quoted shipping is carried over to the revised quotation (current charge: $amount).';
  }

  @override
  String get packagesReceiving => 'Receiving';

  @override
  String get packagesIntake => 'Repair intake';

  @override
  String get registerParcel => 'Register parcel';

  @override
  String get registeredParcels => 'Registered parcels';

  @override
  String get noParcels => 'No parcels.';

  @override
  String get sender => 'Sender';

  @override
  String get trackingNumber => 'Tracking number';

  @override
  String get parcelCount => 'Number of parcels';

  @override
  String get packageCondition => 'Condition of the box';

  @override
  String get conditionIntact => 'Intact';

  @override
  String get conditionDamaged => 'Damaged';

  @override
  String get conditionOpened => 'Opened';

  @override
  String get conditionWet => 'Wet';

  @override
  String get conditionNote => 'Note on the condition';

  @override
  String get removePhoto => 'Remove photo';

  @override
  String parcelRegistered(String number) {
    return 'Parcel $number registered';
  }

  @override
  String get pkgStatusRegistered => 'Registered';

  @override
  String get pkgStatusOpened => 'Opened';

  @override
  String get pkgStatusLinked => 'Linked to a repair';

  @override
  String get pkgStatusClosed => 'Closed';

  @override
  String get packageKindRepair => 'Repair';

  @override
  String get packageKindOther => 'Other (no repair)';

  @override
  String get packageKindReturn => 'Return to sender';

  @override
  String get toOpen => 'To open';

  @override
  String get toProcess => 'To process';

  @override
  String get toRoute => 'To route';

  @override
  String get nothingHere => 'Nothing to do here.';

  @override
  String get openParcel => 'Open parcel';

  @override
  String get parcelContents => 'What is in the parcel?';

  @override
  String get closeParcel => 'Close parcel';

  @override
  String get noteRequired => 'A note is required.';

  @override
  String get linkToRepair => 'Match with a repair';

  @override
  String get repairSuggestions => 'Suggested repairs';

  @override
  String get noSuggestions => 'No announced repair matches.';

  @override
  String suggestedCustomer(String name) {
    return 'Suggested customer: $name';
  }

  @override
  String suggestionScore(String score) {
    return 'Score $score';
  }

  @override
  String get reasonSerial => 'Same serial number';

  @override
  String get reasonCustomer => 'Same customer';

  @override
  String get reasonReference => 'Same reference';

  @override
  String get reasonTicket => 'Same ticket';

  @override
  String get reasonProduct => 'Similar product';

  @override
  String get reasonRecent => 'Announced recently';

  @override
  String get confirmLinkTitle => 'Confirm match';

  @override
  String confirmLinkBody(String parcel, String repair) {
    return 'Parcel $parcel contains repair $repair. An announced repair will be marked as received.';
  }

  @override
  String get customerMismatchWarning =>
      'The customer of the parcel is not the customer of the repair.';

  @override
  String get confirmCustomerMismatch =>
      'Yes, it was sent by someone else (for example a colleague)';

  @override
  String get confirmLink => 'Confirm and link';

  @override
  String get linkConflict =>
      'The repair has changed in the meantime. The list was refreshed; check it and try again.';

  @override
  String get createNewRepair => 'Create new repair';

  @override
  String get parcelsSection => 'Parcels';

  @override
  String get noParcelsLinked => 'No parcel linked.';

  @override
  String get unlinkParcel => 'Unlink parcel';

  @override
  String get parcelsToLink => 'Parcels waiting for this repair';

  @override
  String get linkParcel => 'Link parcel';

  @override
  String get parcelLinked => 'Parcel linked';

  @override
  String get parcelUnlinked => 'Parcel unlinked';

  @override
  String get customerUnknown => 'Customer not known';

  @override
  String get findingsSection => 'Findings';

  @override
  String get findingsLabel => 'What was found';

  @override
  String get diagnosisLabel => 'Diagnosis';

  @override
  String get saveFindings => 'Save findings';

  @override
  String get warrantySection => 'Warranty';

  @override
  String get warrantyVoid => 'Void (misuse)';

  @override
  String get warrantyAutomatic => 'Automatic result';

  @override
  String warrantyComparedWith(String date) {
    return 'Compared with the arrival date $date';
  }

  @override
  String get warrantyProvisional =>
      'Not received yet: compared with today, so provisional.';

  @override
  String serialUnitLabel(String unit) {
    return 'Serial unit: $unit';
  }

  @override
  String get noSerialUnit => 'No serial unit linked';

  @override
  String get linkSerialUnit => 'Link serial unit';

  @override
  String get unlinkSerialUnit => 'Unlink serial unit';

  @override
  String get serialUnitSeveral =>
      'Several serial units match. Pick the right one.';

  @override
  String get serialUnitNoResults => 'No serial units found';

  @override
  String get recheckWarranty => 'Check warranty again';

  @override
  String get markWarrantyVoid => 'Mark warranty void (misuse)';

  @override
  String get removeWarrantyOverride => 'Remove override';

  @override
  String get warrantyVoidTitle => 'Mark warranty void';

  @override
  String get warrantyRemoveTitle => 'Remove the void override';

  @override
  String get warrantyReasonLabel => 'Reason (required)';

  @override
  String warrantyOverriddenBy(String name, String date, String reason) {
    return 'Overridden to void by $name on $date: $reason';
  }

  @override
  String get eventFindings => 'Findings updated';

  @override
  String get eventSerialUnit => 'Serial unit';

  @override
  String get eventWarrantyAuto => 'Automatic warranty';

  @override
  String get eventWarrantyManual => 'Warranty set by hand';

  @override
  String get eventWarrantyVoid => 'Warranty void';

  @override
  String get eventWarrantyVoidRemoved => 'Warranty override removed';

  @override
  String get csvMenu => 'Import and export';

  @override
  String get csvImport => 'Import from file';

  @override
  String get csvImportWizard => 'Import…';

  @override
  String get csvImportWizardHint => 'Any file: you match its columns to fields';

  @override
  String get csvReimport => 'Re-import an exported file…';

  @override
  String get csvReimportHint =>
      'Only a file exported from here, columns unchanged';

  @override
  String get csvHeaderMismatch =>
      'The columns of this file are not those of a file exported from here.';

  @override
  String csvUnknownColumns(String columns) {
    return 'Unknown columns: $columns.';
  }

  @override
  String get csvUseWizard =>
      'To match your own columns to fields, use the import with column mapping.';

  @override
  String get csvAskWizard =>
      'To match your own columns, ask an administrator to use Administration → Import.';

  @override
  String get csvOpenWizard => 'Open import with column mapping';

  @override
  String csvExported(String name) {
    return 'Saved $name';
  }

  @override
  String csvExportFailed(String error) {
    return 'Export failed: $error';
  }

  @override
  String csvImportTitle(String entity) {
    return 'Import: $entity';
  }

  @override
  String get csvImportHelp =>
      'Choose a CSV, Excel (XLSX) or OpenDocument (ODS) file. Rows are matched on the code: an existing code is updated, a new code is created. Columns that are missing from the file are left untouched, and nothing is ever deleted. It is all or nothing: if any row has an error, nothing is imported. CSV: semicolon or comma separated, UTF-8. Spreadsheets: the first sheet is read; to pick another sheet or map differently named columns, use Administration, Import.';

  @override
  String get csvChooseFile => 'Choose file';

  @override
  String get csvChooseOther => 'Choose another file';

  @override
  String get csvChecking => 'Checking the file...';

  @override
  String get csvImporting => 'Importing...';

  @override
  String get csvPreview => 'Preview: nothing has been imported yet';

  @override
  String get csvDone => 'Import complete';

  @override
  String get csvToCreate => 'To create';

  @override
  String get csvToUpdate => 'To update';

  @override
  String get csvUnchanged => 'Unchanged';

  @override
  String get csvCreated => 'Created';

  @override
  String get csvUpdated => 'Updated';

  @override
  String get csvImportAction => 'Import';

  @override
  String get csvEmptyFile => 'The file is empty.';

  @override
  String get csvReadFailed => 'The file could not be read.';

  @override
  String csvErrorsFound(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problems found',
      one: '1 problem found',
    );
    return '$_temp0. Nothing has been imported.';
  }

  @override
  String csvErrorRow(int row) {
    return 'Row $row';
  }

  @override
  String csvErrorRowColumn(int row, String column) {
    return 'Row $row, column $column';
  }

  @override
  String csvAndMore(int count) {
    return 'and $count more';
  }

  @override
  String profileTooltip(String name) {
    return 'Profile: $name';
  }

  @override
  String get tabTicket => 'Ticket';

  @override
  String get tabQuotation => 'Quotation';

  @override
  String get tabNewQuotation => 'New quotation';

  @override
  String get tabOrder => 'Order';

  @override
  String get tabRepair => 'Repair';

  @override
  String get tabJob => 'Job';

  @override
  String get tabProduct => 'Product';

  @override
  String get tabOpportunity => 'Opportunity';

  @override
  String get tabStock => 'Stock';

  @override
  String get tabArticle => 'Article';

  @override
  String get tabContract => 'Contract';

  @override
  String get tabCount => 'Count';

  @override
  String get workspaceOverview => 'Overview';

  @override
  String get openTabs => 'Open tabs';

  @override
  String get closeTab => 'Close tab';

  @override
  String get openInNewTab => 'Open in new tab';

  @override
  String get unsavedChangesTitle => 'Unsaved changes';

  @override
  String get unsavedChangesBody =>
      'This tab has unsaved changes. Close it and discard them?';

  @override
  String get discardChanges => 'Discard changes';

  @override
  String get remarkProduction => 'Production remark';

  @override
  String get remarkProductionHelp => 'Internal, never shown to the customer';

  @override
  String get remarkCustomer => 'Customer remark';

  @override
  String get remarkCustomerHelp =>
      'Printed on the quotation and the order confirmation';

  @override
  String get remarkHistory => 'Earlier remarks';

  @override
  String get remarkHistoryThisCustomer => 'This customer';

  @override
  String get remarkHistoryThisLanguage => 'This language';

  @override
  String get remarkHistoryAll => 'All';

  @override
  String get remarkHistoryEmpty => 'No earlier remarks for this product.';

  @override
  String remarkHistoryUsed(int count, String quotation) {
    return 'Used $count times, last on $quotation';
  }

  @override
  String get defaultProductionRemark => 'Default production remark';

  @override
  String get optionsTab => 'Options';

  @override
  String get optionsIntro =>
      'Products offered together with this one on a quotation. A required option is added automatically.';

  @override
  String get optionsNone => 'This product has no options.';

  @override
  String get optionAdd => 'Add option';

  @override
  String get optionRequired => 'Required';

  @override
  String get optionQuantity => 'Quantity per unit';

  @override
  String get optionRemove => 'Remove option';

  @override
  String get optionsSaved => 'Options saved.';

  @override
  String get optionsInvalidQuantity =>
      'Enter a quantity greater than 0 for every option.';

  @override
  String optionsChooseTitle(String product) {
    return 'Options for $product';
  }

  @override
  String get optionsChooseHelp =>
      'Required options are added automatically. Tick the optional ones to add.';

  @override
  String get optionsAddSelected => 'Add';

  @override
  String get optionsSkip => 'Without optional options';

  @override
  String get optionLine => 'Option of the line above';

  @override
  String get configurator => 'Configurator';

  @override
  String get configurators => 'Configurators';

  @override
  String get configure => 'Configure';

  @override
  String get newConfiguration => 'New configuration';

  @override
  String get savedConfigurations => 'Saved configurations';

  @override
  String cfgAddRow(String item) {
    return 'Add $item';
  }

  @override
  String cfgAddRowToGroup(String group) {
    return 'Add a row to $group';
  }

  @override
  String get cfgCalculated => 'Calculated';

  @override
  String get cfgChangeCustomer => 'Other customer';

  @override
  String get cfgCreateQuotation => 'Create quotation';

  @override
  String get cfgUpdateQuotation => 'Update quotation';

  @override
  String get cfgDeleteConfirm =>
      'Delete this configuration? Quotations made from it stay.';

  @override
  String get cfgDeleteRow => 'Delete row';

  @override
  String get cfgDuplicateRow => 'Duplicate row';

  @override
  String get cfgDiscard => 'Discard';

  @override
  String get cfgDiscardChanges => 'Discard the unsaved changes?';

  @override
  String cfgEach(String value) {
    return 'For each: $value';
  }

  @override
  String get cfgErrors => 'Errors';

  @override
  String get cfgWarnings => 'Warnings';

  @override
  String get cfgInfo => 'Information';

  @override
  String cfgEvalFailed(String message) {
    return 'Could not recalculate: $message';
  }

  @override
  String get cfgInput => 'Input';

  @override
  String get cfgIssues => 'Issues';

  @override
  String get cfgSolutions => 'Solutions';

  @override
  String get cfgRecommended => 'recommended';

  @override
  String get cfgSolutionNotApplicable => 'Does not fit these inputs.';

  @override
  String cfgSolutionErrors(int count) {
    return '$count error(s) in this solution.';
  }

  @override
  String cfgSolutionLines(int count) {
    return '$count line(s)';
  }

  @override
  String get cfgLines => 'Lines';

  @override
  String get cfgWhy => 'Why?';

  @override
  String get cfgInvalidNumber => 'Not a valid number';

  @override
  String get cfgNewerRevision =>
      'A newer revision of this configurator is available.';

  @override
  String get cfgUpgrade => 'Upgrade';

  @override
  String get cfgNoConfigurations => 'No saved configurations yet.';

  @override
  String get cfgNoModels => 'No configurator is active yet.';

  @override
  String get cfgNoCustomer => 'No customer';

  @override
  String get cfgNoIssues => 'No issues.';

  @override
  String get cfgNoLines => 'The configuration produces no lines yet.';

  @override
  String get cfgNotInCatalogue => 'Not in the product catalogue';

  @override
  String get cfgPinned => 'Your own value (pinned)';

  @override
  String get cfgPricesNeedCustomer => 'Choose a customer to see prices.';

  @override
  String get cfgQuoteBlocked => 'Fix the errors before making a quotation.';

  @override
  String get cfgQuoteNeedsCustomer =>
      'Choose a customer before making a quotation.';

  @override
  String cfgQuoteCreated(String number) {
    return 'Quotation $number created.';
  }

  @override
  String cfgQuoteUpdated(String number) {
    return 'Quotation $number updated.';
  }

  @override
  String cfgQuoteRevised(String number) {
    return 'Quotation $number: a new revision was created.';
  }

  @override
  String cfgResetToCalculated(String value) {
    return 'Reset to calculated ($value)';
  }

  @override
  String cfgStale(String value) {
    return 'The calculation now gives $value';
  }

  @override
  String cfgRevision(int revision) {
    return 'revision $revision';
  }

  @override
  String cfgRule(String rule) {
    return 'Rule: $rule';
  }

  @override
  String get cfgSaved => 'Saved.';

  @override
  String get cfgSelectLine => 'Select a line to see where it comes from.';

  @override
  String get cfgSetForAll => 'Set for all rows…';

  @override
  String cfgSetForAllTitle(String column) {
    return '$column for all rows';
  }

  @override
  String get cfgStart => 'Start';

  @override
  String get cfgUnsaved => 'Unsaved changes';

  @override
  String cfgNewerRevisionAvailable(int revision) {
    return 'revision $revision available';
  }

  @override
  String get cfgbActivate => 'Activate';

  @override
  String get cfgbActivateConfirm =>
      'Activate this draft? Sales will use it for new configurations; the current active revision becomes obsolete.';

  @override
  String get cfgbActivated => 'Activated.';

  @override
  String cfgbActivatedOn(String date) {
    return 'activated $date';
  }

  @override
  String get cfgbActivateModel => 'Make available';

  @override
  String cfgbActivateRefused(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problems',
      one: '1 problem',
    );
    return 'Not activated: $_temp0 to solve.';
  }

  @override
  String cfgbActiveRevision(int revision) {
    return 'active: revision $revision';
  }

  @override
  String get cfgbAddChild => 'Add option line';

  @override
  String get cfgbAddColumn => 'Add column';

  @override
  String get cfgbAddComputed => 'Add computed value';

  @override
  String get cfgbAddField => 'Add field';

  @override
  String get cfgbAddItemTable => 'Add item table';

  @override
  String get cfgbAddOption => 'Add option';

  @override
  String get cfgbAddRow => 'Add row';

  @override
  String get cfgbAddRule => 'Add output rule';

  @override
  String get cfgbSolutions => 'Alternative solutions';

  @override
  String get cfgbSolutionsHelp =>
      'Each solution is a full evaluation of the same inputs. Formulas tell them apart by the name solution, for example solution == \'premium\' in the condition of an output rule. Among the applicable solutions, those without errors come first, then the highest score, then solutions without a score; the first in the list decides a tie. The user may choose another.';

  @override
  String get cfgbSolutionId => 'Id';

  @override
  String get cfgbSolutionWhenHelp =>
      'Whether the solution can be offered with these inputs. Empty: always.';

  @override
  String get cfgbSolutionScore => 'Score';

  @override
  String get cfgbSolutionScoreHelp =>
      'A number; higher is better. Empty: ranked after every solution with a score.';

  @override
  String get cfgbAddSolution => 'Add solution';

  @override
  String get cfgbAddSection => 'Add section';

  @override
  String get cfgbAddTable => 'Add table';

  @override
  String get cfgbAddValidation => 'Add check';

  @override
  String get cfgbApply => 'Apply';

  @override
  String cfgbChildRuleTitle(String id) {
    return 'Option line $id';
  }

  @override
  String get cfgbCode => 'Product code (formula)';

  @override
  String get cfgbCodeExpr => 'Formula';

  @override
  String get cfgbCodeHelp => 'e.g. \'BELT-M\' or motor_code';

  @override
  String get cfgbCodeTemplate => 'Product code (template)';

  @override
  String get cfgbCodeTemplateHelp =>
      'Text with formulas in curly brackets, e.g. DRV- then motor_size in brackets';

  @override
  String get cfgbColumn => 'Column';

  @override
  String get cfgbColumnName => 'Column';

  @override
  String get cfgbCommentTemplate => 'Comment (template)';

  @override
  String cfgbComputedOf(String scope) {
    return 'Computed values: $scope';
  }

  @override
  String cfgbComputedTitle(String name) {
    return 'Computed value $name';
  }

  @override
  String get cfgbConditions => 'Conditions';

  @override
  String get cfgbCreate => 'Create';

  @override
  String get cfgbCsvExport => 'Export CSV';

  @override
  String get cfgbCsvImport => 'Import CSV';

  @override
  String cfgbCsvImported(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count rows imported.',
      one: '1 row imported.',
    );
    return '$_temp0';
  }

  @override
  String get cfgbCsvProblems => 'The CSV file was not imported';

  @override
  String get cfgbDeactivateModel => 'Withdraw';

  @override
  String get cfgbDefault => 'Default';

  @override
  String get cfgbDefaultExpr => 'Default (formula)';

  @override
  String get cfgbDefaultExprHelp => 'Instead of a fixed default';

  @override
  String get cfgbDescriptionTemplate => 'Description (template)';

  @override
  String get cfgbDesignTitle => 'Design configurators';

  @override
  String get cfgbDimCurrent => 'Current';

  @override
  String get cfgbDimension => 'Dimension';

  @override
  String get cfgbDimLength => 'Length';

  @override
  String get cfgbDimMass => 'Mass';

  @override
  String get cfgbDimPower => 'Power';

  @override
  String get cfgbDimSpeed => 'Speed';

  @override
  String get cfgbDimVoltage => 'Voltage';

  @override
  String get cfgbDiscard => 'Discard';

  @override
  String get cfgbDisplayUnits => 'Display units:';

  @override
  String cfgbDraftRevision(int revision) {
    return 'draft: revision $revision';
  }

  @override
  String get cfgbEditDraft => 'Edit draft';

  @override
  String get cfgbEnabledIf => 'Enabled when';

  @override
  String cfgbExported(String name) {
    return 'Saved $name.';
  }

  @override
  String get cfgbExportJson => 'Export JSON';

  @override
  String get cfgbExpr => 'Formula';

  @override
  String get cfgbFamily => 'Product family (code)';

  @override
  String cfgbFieldsOf(String scope) {
    return 'Fields: $scope';
  }

  @override
  String cfgbFieldTitle(String name) {
    return 'Field $name';
  }

  @override
  String get cfgbForEach => 'For each';

  @override
  String get cfgbForEachHelp =>
      'A list: one line per element, with each and each_index';

  @override
  String cfgbFormulaType(String type) {
    return 'Result: $type';
  }

  @override
  String get cfgbGroupField => 'Group by field';

  @override
  String get cfgbGroupHelp =>
      'A group is one section of rows (e.g. a hall): one per distinct value of an item table\'s group field. Group fields with the name of a project field override it within the group.';

  @override
  String get cfgbGroupLabel => 'Name of a group';

  @override
  String get cfgbHelp => 'Help text';

  @override
  String get cfgbId => 'Id';

  @override
  String get cfgbImported => 'Imported into the editor; save to keep it.';

  @override
  String cfgbImportFailed(String message) {
    return 'Not imported: $message';
  }

  @override
  String get cfgbImportJson => 'Import JSON';

  @override
  String get cfgbImportNotExport => 'This file is not a configurator export.';

  @override
  String cfgbImportReplace(String name) {
    return 'Replace the whole definition of this draft by $name?';
  }

  @override
  String get cfgbInactive => 'not available to sales';

  @override
  String get cfgbItemLabel => 'Item label (template)';

  @override
  String get cfgbItemLabelHelp =>
      'Names one row in comments and messages; formulas in curly brackets, e.g. group_name and index';

  @override
  String get cfgbItemTable => 'Item table';

  @override
  String get cfgbKeys => 'Key columns:';

  @override
  String get cfgbKindExact => 'Exact';

  @override
  String get cfgbKindRange => 'Range';

  @override
  String get cfgbLabel => 'Label';

  @override
  String get cfgbLayout => 'Layout';

  @override
  String get cfgbLayoutSections => 'Form sections';

  @override
  String get cfgbLayoutSectionsHelp =>
      'Fields name a section in their layout; the form shows them under its heading.';

  @override
  String get cfgbMax => 'Maximum';

  @override
  String get cfgbMaxLength => 'Maximum length';

  @override
  String get cfgbMaxRows => 'Maximum rows';

  @override
  String get cfgbMergeIdentical => 'Merge identical lines';

  @override
  String get cfgbMergeIdenticalHelp =>
      'Lines with the same code become one; the comment lists the items';

  @override
  String get cfgbMessage => 'Message (template)';

  @override
  String get cfgbMin => 'Minimum';

  @override
  String get cfgbMinRows => 'Minimum rows';

  @override
  String get cfgbMoveDown => 'Move down';

  @override
  String get cfgbMoveUp => 'Move up';

  @override
  String get cfgbNewDraft => 'New draft from the active revision';

  @override
  String get cfgbNewDraftFromThis => 'New draft from this revision';

  @override
  String get cfgbNewModel => 'New configurator';

  @override
  String get cfgbNoProblems => 'No problems';

  @override
  String get cfgbOnMissing => 'When no row fits';

  @override
  String get cfgbOnMissingClamp => 'Next higher row';

  @override
  String get cfgbOnMissingHelp =>
      'Next higher row: a value below or between the ranges takes the row with the next higher range, a value above all ranges the last row; an offset past either end stops at the first or last row.';

  @override
  String get cfgbOnMissingError => 'Error';

  @override
  String get cfgbOnMissingNull => 'No value';

  @override
  String get cfgbOptionsFamily => 'Product family';

  @override
  String get cfgbOptionsFrom => 'Allowed alternatives (formula)';

  @override
  String get cfgbOptionsFromHelp =>
      'A list the user may choose from instead of the calculated value';

  @override
  String get cfgbOptionsStatic => 'Fixed list';

  @override
  String get cfgbOptionsTable => 'Table column';

  @override
  String get cfgbOrder => 'Order';

  @override
  String get cfgbOutputRules => 'Output rules';

  @override
  String get cfgbOverridable => 'The user may override it';

  @override
  String get cfgbOverridableHelp =>
      'Shown as calculated, pinned or pinned but stale';

  @override
  String get cfgbPattern => 'Pattern (regular expression)';

  @override
  String get cfgbPercentBase => 'Percentage of';

  @override
  String get cfgbPercentBaseList => 'the parent\'s list price';

  @override
  String get cfgbPercentBaseNet => 'the parent\'s net price';

  @override
  String get cfgbPercentOfParent => 'Percent of parent (formula)';

  @override
  String get cfgbPercentOfParentHelp =>
      'Prices the line as this percentage of the parent line, e.g. 20';

  @override
  String cfgbProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problems',
      one: '1 problem',
    );
    return '$_temp0';
  }

  @override
  String get cfgbProductFilter => 'Product filter (formula on p)';

  @override
  String get cfgbProductFilterHelp => 'e.g. p.attr(\'kw\') >= 1';

  @override
  String get cfgbQuantity => 'Quantity (formula)';

  @override
  String get cfgbQuantityHelp =>
      'Defaults to 1; zero or less leaves the line out';

  @override
  String get cfgbRangeKey => 'Range key';

  @override
  String get cfgbRangeKeyHelp => 'The lookup key carrying the value';

  @override
  String get cfgbRangeMax => 'Maximum column';

  @override
  String get cfgbRangeMin => 'Minimum column';

  @override
  String get cfgbPurchasePrices => 'Read purchase prices';

  @override
  String get cfgbPurchasePricesHelp =>
      'Formulas can read list_price, net_price and currency of a product\'s supply record. Everyone who uses this configurator then sees values computed from purchase prices; saving and activating needs the right to read purchasing.';

  @override
  String get cfgbRawJson => 'Definition as JSON';

  @override
  String get cfgbRemoveColumn => 'Remove column';

  @override
  String get cfgbRemoveItemTable => 'Remove item table';

  @override
  String get cfgbRemoveRow => 'Remove row';

  @override
  String get cfgbReplace => 'Replace';

  @override
  String get cfgbRequired => 'Required';

  @override
  String get cfgbRevisions => 'Revisions';

  @override
  String cfgbRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count rows',
      one: '1 row',
    );
    return '$_temp0';
  }

  @override
  String cfgbRuleTitle(String id) {
    return 'Output rule $id';
  }

  @override
  String get cfgbSavedValid => 'Saved. The draft can be activated.';

  @override
  String cfgbSavedWithProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problems',
      one: '1 problem',
    );
    return 'Saved with $_temp0.';
  }

  @override
  String get cfgbScope => 'Scope';

  @override
  String get cfgbScopeGroup => 'Group';

  @override
  String get cfgbScopeItem => 'Item (row)';

  @override
  String cfgbScopeItems(String table) {
    return 'Items: $table';
  }

  @override
  String get cfgbScopeProject => 'Project';

  @override
  String get cfgbScopes => 'Scopes';

  @override
  String get cfgbSection => 'Section';

  @override
  String get cfgbSectionTemplate => 'Section (template)';

  @override
  String get cfgbSectionTemplateHelp =>
      'Defaults to the group name for group and item rules';

  @override
  String get cfgbSelectComputed => 'Choose a computed value or add one.';

  @override
  String get cfgbSelectField => 'Choose a field or add one.';

  @override
  String get cfgbSelectRule => 'Choose an output rule or add one.';

  @override
  String get cfgbSelectTable => 'Choose a table or add one.';

  @override
  String get cfgbSelectValidation => 'Choose a check or add one.';

  @override
  String get cfgbSeverity => 'Severity';

  @override
  String get cfgbSeverityError => 'Error';

  @override
  String get cfgbSeverityInfo => 'Information';

  @override
  String get cfgbSeverityWarning => 'Warning';

  @override
  String get cfgbShow => 'Shown to the user';

  @override
  String get cfgbShownAt => 'Shown at field';

  @override
  String get cfgbStatusActive => 'active';

  @override
  String get cfgbStatusDraft => 'draft';

  @override
  String get cfgbStatusObsolete => 'obsolete';

  @override
  String get cfgbStep => 'Step';

  @override
  String get cfgbTabComputed => 'Computed values';

  @override
  String get cfgbTabFields => 'Fields & layout';

  @override
  String get cfgbTabGeneral => 'General';

  @override
  String get cfgbTable => 'Table';

  @override
  String get cfgbTableKind => 'Kind';

  @override
  String get cfgbTables => 'Lookup tables';

  @override
  String cfgbTableTitle(String name) {
    return 'Table $name';
  }

  @override
  String get cfgbTabOutputs => 'Output rules';

  @override
  String get cfgbTabTables => 'Tables';

  @override
  String get cfgbTabTest => 'Test';

  @override
  String get cfgbTabTransfer => 'Import/export';

  @override
  String get cfgbTabValidations => 'Checks';

  @override
  String get cfgbTestHelp =>
      'Try the saved draft as sales will see it. Nothing is saved; select a line to see why it is there.';

  @override
  String get cfgbTestNeedsValid =>
      'The saved draft has problems; the test may fail until they are solved.';

  @override
  String get cfgbTestReset => 'Start again';

  @override
  String get cfgbTestUnsaved =>
      'The test uses the saved draft; save to include your latest changes.';

  @override
  String get cfgbTranslations => 'Translations';

  @override
  String get cfgbTypeBoolean => 'Yes/no';

  @override
  String get cfgbTypeChoice => 'Choice';

  @override
  String get cfgbTypeInteger => 'Whole number';

  @override
  String get cfgbTypeNumber => 'Number';

  @override
  String get cfgbTypeProduct => 'Product';

  @override
  String get cfgbTypeText => 'Text';

  @override
  String get cfgbUnsavedText => 'The draft has changes that are not saved.';

  @override
  String get cfgbUnsavedTitle => 'Unsaved changes';

  @override
  String get cfgbValidations => 'Checks';

  @override
  String cfgbValidationTitle(String id) {
    return 'Check $id';
  }

  @override
  String get cfgbValidationWhenHelp => 'When true, the message is shown';

  @override
  String get cfgbValue => 'Value';

  @override
  String get cfgbVisibleIf => 'Visible when';

  @override
  String get cfgbWhen => 'When';

  @override
  String get cfgbWhenHelp => 'Lines are only made when this is true';

  @override
  String get cfgbWidth => 'Width';

  @override
  String get tabProductionOrder => 'Production order';

  @override
  String get tabDeliveryNote => 'Delivery note';

  @override
  String get vatRegime => 'VAT regime';

  @override
  String get vatRegimeDomestic => 'EU customer, VAT charged';

  @override
  String get vatRegimeIntraEu => 'EU business, VAT reverse-charged';

  @override
  String get vatRegimeOutsideEu => 'Outside the EU, no VAT';

  @override
  String get addSubItem => 'Add sub-item';

  @override
  String subItemsOptions(String product) {
    return 'Options of $product';
  }

  @override
  String get subItemsNoOptions => 'This product has no options defined.';

  @override
  String get subItemsOtherProducts => 'Other products';

  @override
  String get crTitle => 'Reports';

  @override
  String get crNew => 'New report';

  @override
  String get crEmpty =>
      'No reports yet. Build one to see your data grouped and summed.';

  @override
  String get crShared => 'Shared';

  @override
  String get crPrivate => 'Private';

  @override
  String get crShare => 'Share with everyone in the company';

  @override
  String crOwnedBy(String name) {
    return 'By $name';
  }

  @override
  String get crObject => 'Report on';

  @override
  String get crJoin => 'Add related data';

  @override
  String get crGroupBy => 'Group by';

  @override
  String get crAddGrouping => 'Add grouping';

  @override
  String get crColumns => 'Columns';

  @override
  String get crAddColumn => 'Add column';

  @override
  String get crField => 'Field';

  @override
  String get crSummary => 'Summary';

  @override
  String get crSummaryNone => 'Show value';

  @override
  String get crSumCount => 'Count';

  @override
  String get crSumSum => 'Sum';

  @override
  String get crSumAvg => 'Average';

  @override
  String get crSumMin => 'Minimum';

  @override
  String get crSumMax => 'Maximum';

  @override
  String get crFilters => 'Filters';

  @override
  String get crAddFilter => 'Add filter';

  @override
  String get crMatchAll => 'All filters must match';

  @override
  String get crMatchAny => 'At least one filter must match';

  @override
  String get crOpEq => 'equals';

  @override
  String get crOpNe => 'does not equal';

  @override
  String get crOpGt => 'greater than';

  @override
  String get crOpGte => 'at least';

  @override
  String get crOpLt => 'less than';

  @override
  String get crOpLte => 'at most';

  @override
  String get crOpContains => 'contains';

  @override
  String get crOpStartsWith => 'starts with';

  @override
  String get crOpIn => 'is one of';

  @override
  String get crOpIsNull => 'is empty';

  @override
  String get crOpNotNull => 'is not empty';

  @override
  String get crValue => 'Value';

  @override
  String get crValueListHint => 'Separate values with commas';

  @override
  String get crBucketNone => 'Exact value';

  @override
  String get crBucketDay => 'By day';

  @override
  String get crBucketMonth => 'By month';

  @override
  String get crBucketYear => 'By year';

  @override
  String get crSort => 'Sort';

  @override
  String get crAddSort => 'Add sort';

  @override
  String get crDescending => 'Descending';

  @override
  String get crChart => 'Chart';

  @override
  String get crChartNone => 'No chart';

  @override
  String get crChartBar => 'Bar';

  @override
  String get crChartLine => 'Line';

  @override
  String get crChartPie => 'Pie';

  @override
  String get crChartX => 'Categories';

  @override
  String get crChartY => 'Values';

  @override
  String crRows(int count) {
    return '$count rows';
  }

  @override
  String crRowsShown(int shown, int total) {
    return '$shown of $total rows shown';
  }

  @override
  String crChartShareShown(int count) {
    return 'Shares are of the $count groups shown.';
  }

  @override
  String get crSaved => 'Report saved';

  @override
  String get crDeleted => 'Report deleted';

  @override
  String get crDelete => 'Delete';

  @override
  String get crDeleteConfirm => 'Delete this report?';

  @override
  String get crExportCsv => 'Export CSV';

  @override
  String get crExportPdf => 'Export PDF';

  @override
  String get crNeedName => 'Give the report a name.';

  @override
  String get crNeedColumn => 'Add at least one column.';

  @override
  String get crLoadMore => 'Show more rows';

  @override
  String get crNoRows => 'No rows match this report.';

  @override
  String get crRun => 'Run';

  @override
  String get crDateMode => 'Date';

  @override
  String get crDateFixed => 'Fixed date';

  @override
  String get crDateRelative => 'Relative to today';

  @override
  String get crRelativePeriod => 'Period';

  @override
  String get crRelativeDays => 'Number of days';

  @override
  String get crRelativeDaysInvalid =>
      'Enter a whole number of days from 1 to 3660.';

  @override
  String get crRelToday => 'Today';

  @override
  String get crRelYesterday => 'Yesterday';

  @override
  String get crRelThisWeek => 'This week';

  @override
  String get crRelLastWeek => 'Last week';

  @override
  String get crRelThisMonth => 'This month';

  @override
  String get crRelLastMonth => 'Last month';

  @override
  String get crRelThisQuarter => 'This quarter';

  @override
  String get crRelLastQuarter => 'Last quarter';

  @override
  String get crRelThisYear => 'This year';

  @override
  String get crRelLastYear => 'Last year';

  @override
  String get crRelLastNDays => 'Last N days';

  @override
  String get crRelNextNDays => 'Next N days';

  @override
  String get envLive => 'Live';

  @override
  String get envTest => 'Test';

  @override
  String get envTutorial => 'Tutorial';

  @override
  String envBannerSemantics(String name, String kind) {
    return 'Environment $name, $kind';
  }

  @override
  String get envSwitcherTitle => 'Environments';

  @override
  String envSwitchMenu(String name) {
    return 'Environment: $name';
  }

  @override
  String get envSwitchTooltip => 'Switch environment';

  @override
  String get envActive => 'Active';

  @override
  String get envAdd => 'Add environment';

  @override
  String get envName => 'Name';

  @override
  String get envServerUrl => 'Server address';

  @override
  String get envCheck => 'Check server';

  @override
  String envDetected(String kind, String db) {
    return 'Server says: $kind environment, database $db';
  }

  @override
  String get envInvalidUrl =>
      'Enter a full address such as https://erp.example.com';

  @override
  String get envAlreadyListed => 'This server is already in the list.';

  @override
  String envUnreachable(String error) {
    return 'Could not read the environment from this server: $error';
  }

  @override
  String get envRemove => 'Remove';

  @override
  String get envRemoveTitle => 'Remove environment?';

  @override
  String envRemoveBody(String name) {
    return '$name is removed from this device, with its saved sign-in. Nothing changes on the server.';
  }

  @override
  String get envCannotRemoveActive => 'Switch to another environment first';

  @override
  String envUnsavedBody(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count open tabs have unsaved changes',
      one: '1 open tab has unsaved changes',
    );
    return '$_temp0. Switching environment closes all tabs and discards them.';
  }

  @override
  String get envDiscardAndSwitch => 'Discard and switch';

  @override
  String get adminPriceZones => 'Price zones';

  @override
  String get newPriceZone => 'New price zone';

  @override
  String get editPriceZone => 'Edit price zone';

  @override
  String get sortOrder => 'Sort order';

  @override
  String get noPriceZones => 'No price zones yet.';

  @override
  String get priceZoneDeleted => 'Price zone deleted';

  @override
  String get delete => 'Delete';

  @override
  String deletePriceZoneConfirm(String code) {
    return 'Delete price zone $code? This is refused when prices or customers use it.';
  }

  @override
  String get sortOrderInvalid => 'Sort order must be a whole number.';

  @override
  String get envNotSaved =>
      'Done, but the list of environments could not be saved on this device.';

  @override
  String get tutTitle => 'Tutorial';

  @override
  String get tutBack => 'Back';

  @override
  String get tutNext => 'Next';

  @override
  String get tutAssist => 'Do this step for me';

  @override
  String tutAssistFailed(String reason) {
    return 'Could not finish this step: $reason. Try again.';
  }

  @override
  String get tutSkipStep => 'Skip step';

  @override
  String get tutPause => 'Pause';

  @override
  String get tutResume => 'Resume';

  @override
  String get tutPaused => 'Tutorial paused';

  @override
  String tutMenuPath(String path) {
    return 'Menu path · $path';
  }

  @override
  String tutShortcut(String path) {
    return 'Tutorial shortcut · $path';
  }

  @override
  String get tutAssistManual => 'How to do this step';

  @override
  String get tutAssistConfirm =>
      'The tutorial will apply these changes for you and verify the result.';

  @override
  String get tutAssistRun => 'Run this step';

  @override
  String get tutAssistRunning => 'Applying and checking this step…';

  @override
  String get tutShowControl => 'Show control';

  @override
  String get tutShowInstructions => 'Show instructions';

  @override
  String get tutControlUnavailable =>
      'The control is unavailable on this screen. Open the relevant section and try again.';

  @override
  String tutShortcutHelp(String keys) {
    return 'Press $keys to see the keyboard shortcuts available on the current screen.';
  }

  @override
  String get tutTakeMe => 'Take me there';

  @override
  String tutStepOf(int current, int total) {
    return 'Step $current of $total';
  }

  @override
  String get tutOfferTitle => 'Welcome to TradoCraft';

  @override
  String get tutOfferBody =>
      'This is a tutorial environment. Want a guided tour that teaches you the app step by step, on practice data?';

  @override
  String get tutOfferStart => 'Start the tutorial';

  @override
  String get tutOfferLater => 'Not now';

  @override
  String get tutLiveTitle => 'The tutorial does not run on live data';

  @override
  String get tutLiveBody =>
      'The tutorial creates records, so it only runs in a test or tutorial environment. Switch to one, or add one.';

  @override
  String get tutSwitchEnv => 'Switch environment';

  @override
  String get tutAddEnv => 'Add an environment';

  @override
  String get tutMapIntro =>
      'Work through the chapters in order. You can pause, replay or skip a chapter at any time.';

  @override
  String get tutStatusDone => 'Done';

  @override
  String get tutStatusCurrent => 'Up next';

  @override
  String get tutStatusLocked => 'Locked';

  @override
  String get tutStatusSkipped => 'Skipped';

  @override
  String get tutStatusPaused => 'In progress';

  @override
  String get tutStart => 'Start';

  @override
  String get tutReplay => 'Replay';

  @override
  String tutFinishedTitle(String name) {
    return 'Chapter $name complete';
  }

  @override
  String tutFinishedNext(String name) {
    return 'Well done. Next up: $name. Start it now, or pick it later from the chapter map.';
  }

  @override
  String get tutFinishedLast =>
      'That was the last chapter. Well done. You can replay any chapter from the chapter map.';

  @override
  String get tutStartNext => 'Start next chapter';

  @override
  String get tutBackToMap => 'Back to chapter map';

  @override
  String get tutSkipChapter => 'Skip chapter';

  @override
  String get tutWelcomeTitle => 'Welcome';

  @override
  String get tutWelcomeSummary =>
      'Find your way around: the environment banner, the tabs and the tutorial controls.';

  @override
  String get tutWelcomeBannerTitle => 'The strip at the top';

  @override
  String get tutWelcomeBannerBody =>
      'This strip always shows which environment you are in: its name and its kind. Yellow means test and green means tutorial. A live environment, with real data, has no strip; it is blue in the Environments list. The tutorial only runs in test and tutorial environments, so nothing you do here touches real data.';

  @override
  String get tutWelcomeTabsTitle => 'Tabs and sections';

  @override
  String get tutWelcomeTabsBody =>
      'Use Switch application to pick a category. Its modules appear on the left, or in the bottom bar on a phone. Opening a record, such as a product or quotation, adds a workspace tab so you can keep several records open.';

  @override
  String get tutWelcomeControlsTitle => 'This card';

  @override
  String get tutWelcomeControlsBody =>
      'I am your narrator. Next moves on when a step is only an explanation. Steps that ask you to do something finish by themselves as soon as you have done it. Back and Skip step let you move around, and Pause hides me until you press Resume.';

  @override
  String get tutWelcomeMenuTitle => 'Where to find me';

  @override
  String get tutWelcomeMenuBody =>
      'Open the account menu to find the Tutorial entry. It opens the chapter map, where you can resume, replay or skip a chapter at any time.';

  @override
  String get tutWelcomeProductsTitle => 'Let\'s start';

  @override
  String get tutWelcomeProductsBody =>
      'Open the Products section. The next chapter starts there.';

  @override
  String get purchasing => 'Purchasing';

  @override
  String get tabSupplier => 'Supplier';

  @override
  String get purchSuppliers => 'Suppliers';

  @override
  String get purchNewSupplier => 'New supplier';

  @override
  String get purchPaymentTerms => 'Payment terms';

  @override
  String purchDays(int count) {
    return '$count days';
  }

  @override
  String get purchActiveOnly => 'Active only';

  @override
  String get purchNameRequired => 'The name is required.';

  @override
  String get purchCountryInvalid => 'The country must be a 2-letter code.';

  @override
  String get purchCurrencyInvalid => 'The currency must be a 3-letter code.';

  @override
  String get purchTermsInvalid =>
      'Payment terms must be a whole number of days.';

  @override
  String get purchInactive => 'Inactive';

  @override
  String get purchPriceList => 'Price list';

  @override
  String get purchAddProduct => 'Add product';

  @override
  String get purchEditPrice => 'Edit price';

  @override
  String get purchNoPrices => 'No products on this price list yet.';

  @override
  String get purchPickProduct => 'Choose a product.';

  @override
  String get purchPriceInvalid => 'Enter a valid unit price.';

  @override
  String get purchMoqInvalid => 'Enter a valid minimum order quantity.';

  @override
  String get purchLeadInvalid => 'Lead time must be a whole number of days.';

  @override
  String get purchSupplierArticleCode => 'Supplier article code';

  @override
  String get purchSupplierArticleName => 'Supplier article name';

  @override
  String get purchMoq => 'Min. order qty';

  @override
  String get purchLeadTimeDays => 'Lead time (days)';

  @override
  String get purchPreferred => 'Preferred supplier';

  @override
  String get purchOrderMultiple => 'Order multiple';

  @override
  String get purchSupplierLink => 'Link to the supplier\'s page';

  @override
  String get purchLinkInvalid => 'The link must start with https://';

  @override
  String get purchPriceOnRequest => 'Price on request';

  @override
  String get purchPriceIndicative => 'Indicative price';

  @override
  String get purchNonDiscountable => 'Supplier discount does not apply';

  @override
  String get purchListPriceHint =>
      'Starts today when changed; empty keeps the prices';

  @override
  String get purchPriceSets => 'Prices by date';

  @override
  String purchPriceSetsTitle(String code) {
    return 'Prices of $code';
  }

  @override
  String get purchPriceSetsHelp =>
      'The prices that start on a date replace the earlier ones entirely. Prices in effect cannot be changed; add new prices from today or later.';

  @override
  String get purchNoPriceSets => 'No list prices yet.';

  @override
  String get zmOpen => 'Supplier markups';

  @override
  String zmTitle(String zone) {
    return 'Prices from supplier catalogues: $zone';
  }

  @override
  String get zmHelp =>
      'The percentage added to the net price of each product\'s preferred supplier. The most specific markup counts: a product family at a supplier, a product family, a supplier, then the markup for every supplier. Prices change only when a proposal is stored.';

  @override
  String get zmDefault => 'Markup for every supplier (%)';

  @override
  String get zmDefaultHelp => 'Empty: only the suppliers below are used.';

  @override
  String get zmMarkup => 'Markup (%)';

  @override
  String get zmAddSupplier => 'Add a supplier';

  @override
  String get zmSave => 'Save markups';

  @override
  String get zmSaved =>
      'Markups saved. No price changes until a proposal is stored.';

  @override
  String get zmPickSupplier => 'Choose a supplier for every markup.';

  @override
  String get zmPercentInvalid =>
      'A markup is a percentage above -100 and at most 10000.';

  @override
  String get zmDuplicateSupplier => 'A supplier can have only one markup.';

  @override
  String get zmShowProposal => 'Show proposal';

  @override
  String zmProposalHeader(String date, String step) {
    return 'From $date, rounded to $step';
  }

  @override
  String get zmNoLines =>
      'No product with a preferred supplier has a markup in this zone.';

  @override
  String get zmNetPrice => 'Net price';

  @override
  String get zmCurrent => 'Current';

  @override
  String get zmProposed => 'Proposed';

  @override
  String get zmIndicative => 'indicative';

  @override
  String get zmIncludeIndicative => 'Also use indicative supplier prices';

  @override
  String zmStore(int count) {
    return 'Store $count zone prices';
  }

  @override
  String zmStored(int written, String date, int skipped) {
    return '$written zone prices stored from $date; $skipped left as they are.';
  }

  @override
  String get zmStatusNew => 'New';

  @override
  String get zmStatusChange => 'Change';

  @override
  String get zmStatusUnchanged => 'Unchanged';

  @override
  String get zmStatusFixed => 'A price already started on this date';

  @override
  String get zmStatusPriceOnRequest => 'Price on request';

  @override
  String get zmStatusNoPrice => 'No supplier price';

  @override
  String get zmStatusCurrency => 'Other currency';

  @override
  String get zmFamily => 'Product family';

  @override
  String get zmEverySupplier => 'Every supplier';

  @override
  String get zmAddFamily => 'Add a product family';

  @override
  String get zmPickFamily => 'Choose a product family for every family markup.';

  @override
  String get zmDuplicateFamily =>
      'A product family can have only one markup per supplier.';

  @override
  String purchPriceSetFrom(String date) {
    return 'From $date';
  }

  @override
  String get purchPriceInEffect => 'In effect';

  @override
  String get purchPricePlanned => 'Planned';

  @override
  String get purchPriceEarlier => 'Earlier';

  @override
  String get purchNewPriceSet => 'New prices from a date';

  @override
  String get purchPricesStartOn => 'Prices start on';

  @override
  String get purchFromQuantity => 'From quantity';

  @override
  String get purchAddBreak => 'Add a quantity break';

  @override
  String get purchPickStartDate => 'Choose the date the prices start.';

  @override
  String get purchBreakInvalid =>
      'Enter a quantity above zero and a price in each row.';

  @override
  String get purchBreakDuplicate => 'A quantity is listed twice.';

  @override
  String purchDeletePriceSetConfirm(String date) {
    return 'Delete the planned prices from $date?';
  }

  @override
  String purchRemoveProductConfirm(String code) {
    return 'Remove $code from this price list?';
  }

  @override
  String purchMoqValue(String qty) {
    return 'MOQ $qty';
  }

  @override
  String purchLeadValue(int days) {
    return 'lead time $days d';
  }

  @override
  String get purchNoSuppliers => 'No suppliers found.';

  @override
  String get purchOrders => 'Purchase orders';

  @override
  String get purchNewOrder => 'New purchase order';

  @override
  String get purchNoOrders => 'No purchase orders found.';

  @override
  String get purchOrderNumber => 'Number';

  @override
  String get purchSupplier => 'Supplier';

  @override
  String get purchAllSuppliers => 'All suppliers';

  @override
  String get purchOrderDate => 'Order date';

  @override
  String get purchExpectedDate => 'Expected delivery';

  @override
  String get purchStatusDraft => 'draft';

  @override
  String get purchStatusApproved => 'approved';

  @override
  String get purchStatusSent => 'sent';

  @override
  String get purchStatusPartial => 'partially received';

  @override
  String get purchStatusReceived => 'received';

  @override
  String get purchStatusCancelled => 'cancelled';

  @override
  String get purchLines => 'Lines';

  @override
  String get purchAddLine => 'Add line';

  @override
  String get purchGoodsPickSupplier =>
      'Choose a supplier to see the goods it offers.';

  @override
  String get purchGoodsEmpty =>
      'This supplier has no products on its price list yet. Use \"Other products\" below to add products to this order, or add them to the price list later.';

  @override
  String get purchGoodsNoMatch => 'No goods match the filter.';

  @override
  String get purchGoodsFilter => 'Filter goods';

  @override
  String get purchGoodsHeader =>
      'Goods of this supplier: tick what you want to order';

  @override
  String purchGoodsBelowMoq(String qty) {
    return 'Below the minimum order quantity ($qty)';
  }

  @override
  String get purchGoodsCleared =>
      'The selected goods were cleared because the supplier changed.';

  @override
  String get purchGoodsOther => 'Other products (not on the price list)';

  @override
  String purchGoodsSummary(int count, String total) {
    return '$count lines, total $total';
  }

  @override
  String get purchGoodsLoadFailed =>
      'The supplier\'s goods could not be loaded. You can still add products under \"Other products\", or retry.';

  @override
  String purchGoodsMixedCurrencies(int count, String currencies) {
    return '$count lines in mixed currencies ($currencies): no single total';
  }

  @override
  String get purchPickSupplier => 'Choose a supplier.';

  @override
  String get purchLineQtyInvalid =>
      'Quantity must be greater than zero, with at most 4 decimals.';

  @override
  String get purchLinePriceInvalid =>
      'Unit price must be zero or more, with at most 4 decimals.';

  @override
  String get purchNeedLine => 'Add at least one line.';

  @override
  String get purchApprove => 'Approve';

  @override
  String get purchCancelOrder => 'Cancel order';

  @override
  String purchCancelOrderConfirm(String number) {
    return 'Cancel purchase order $number? This cannot be undone.';
  }

  @override
  String get purchKeepOrder => 'Keep order';

  @override
  String get purchQtyReceived => 'Received';

  @override
  String get purchLineTotal => 'Line total';

  @override
  String get purchSubtotal => 'Subtotal';

  @override
  String get purchTax => 'Tax';

  @override
  String get tabPurchaseOrder => 'Purchase order';

  @override
  String get purchReceiveGoods => 'Receive goods';

  @override
  String purchReceiveTitle(String number) {
    return 'Receive goods for $number';
  }

  @override
  String get purchReceiveDestination => 'Destination location';

  @override
  String get purchReceiveQty => 'Quantity to receive';

  @override
  String purchReceiveRemaining(String qty) {
    return 'Remaining: $qty';
  }

  @override
  String get purchReceiveSerialsHelp => 'One serial number per line';

  @override
  String get purchDeliveryNote => 'Supplier delivery note';

  @override
  String purchReceiveQtyInvalid(String product, String max) {
    return '$product: enter a quantity between 0 and $max.';
  }

  @override
  String purchReceiveLotNeeded(String product) {
    return '$product: enter a lot number.';
  }

  @override
  String purchReceiveSerialWhole(String product) {
    return '$product: the quantity must be a whole number.';
  }

  @override
  String purchReceiveSerialCount(String product, int count) {
    return '$product: enter exactly $count different serial numbers.';
  }

  @override
  String get purchReceiveNothing => 'Enter a quantity for at least one line.';

  @override
  String get purchReceiveLocationNeeded => 'Choose a destination location.';

  @override
  String get purchReceiveUnsettled =>
      'The receipt may have been booked. Book again to send the same receipt; it is not booked twice.';

  @override
  String purchReceiptBooked(String number) {
    return 'Goods receipt $number booked.';
  }

  @override
  String purchReceiptBookedAsFirstSent(String number) {
    return 'Goods receipt $number was booked as first sent; the changes made since were not booked.';
  }

  @override
  String get purchOpenReceipt => 'Open receipt';

  @override
  String get purchReceipts => 'Goods receipts';

  @override
  String get purchReceivedDate => 'Received';

  @override
  String get purchOpenOrder => 'Purchase order';

  @override
  String get tabGoodsReceipt => 'Goods receipt';

  @override
  String get setupTitle => 'Set up a new company';

  @override
  String get setupOffer => 'Set up a new company';

  @override
  String get setupOfferHint => 'This server has no company yet.';

  @override
  String setupServer(String url) {
    return 'Server: $url';
  }

  @override
  String setupStepOf(int n, int total) {
    return 'Step $n of $total';
  }

  @override
  String get setupStepCompany => 'Company';

  @override
  String get setupStepRegion => 'Country, currency and language';

  @override
  String get setupStepAdmin => 'Administrator';

  @override
  String get setupStepToken => 'Setup token';

  @override
  String get setupStepReview => 'Review';

  @override
  String get setupCompanyName => 'Company name';

  @override
  String get setupLegalName => 'Legal name (optional)';

  @override
  String get setupVatNumber => 'VAT number (optional)';

  @override
  String get setupCountry => 'Country code (2 letters, e.g. BE)';

  @override
  String get setupCurrency => 'Currency (3 letters, e.g. EUR)';

  @override
  String get setupLanguage => 'Default language';

  @override
  String get setupAdminEmail => 'Administrator e-mail';

  @override
  String get setupAdminName => 'Administrator name';

  @override
  String get setupToken => 'Setup token';

  @override
  String get setupTokenHelp => 'The value of BOOTSTRAP_TOKEN on the server.';

  @override
  String get setupErrName => 'Enter the company name.';

  @override
  String get setupErrVat => 'A VAT number has 4 to 20 letters and digits.';

  @override
  String get setupErrCountry => 'Enter a two-letter country code.';

  @override
  String get setupErrCurrency => 'Enter a three-letter currency code.';

  @override
  String get setupErrEmail => 'Enter a valid e-mail address.';

  @override
  String get setupErrAdminName => 'Enter the administrator\'s name.';

  @override
  String get setupErrToken => 'Enter the setup token.';

  @override
  String get setupNext => 'Next';

  @override
  String get setupBack => 'Back';

  @override
  String get setupCreate => 'Create company';

  @override
  String get setupReviewHint =>
      'Check the details. A company can be created only once on this server.';

  @override
  String get setupErr403 => 'The setup token is missing or wrong.';

  @override
  String get setupErr404 =>
      'Setting up is disabled on this server. Set BOOTSTRAP_TOKEN on the server and restart it.';

  @override
  String get setupErr409 => 'This server already has a company.';

  @override
  String setupDone(String name) {
    return 'Company $name created.';
  }

  @override
  String setupDoneDev(String email) {
    return 'Signing in as $email.';
  }

  @override
  String setupDoneOidc(String email) {
    return 'Sign in through your identity provider with $email: that account is the administrator.';
  }

  @override
  String get setupToLogin => 'Go to sign in';

  @override
  String get setupAddOfferTitle => 'Set up this server?';

  @override
  String get setupAddOfferBody =>
      'This server has no company yet. Set one up now?';

  @override
  String get setupLater => 'Later';

  @override
  String get finMatchColumn => 'Match';

  @override
  String get finance => 'Finance';

  @override
  String get finSupplierInvoices => 'Supplier invoices';

  @override
  String get finSettings => 'Settings';

  @override
  String get tabSupplierInvoice => 'Supplier invoice';

  @override
  String get finNewInvoice => 'New supplier invoice';

  @override
  String get finNoInvoices => 'No supplier invoices found.';

  @override
  String get finInvoiceNumber => 'Invoice number';

  @override
  String get finInternalNumber => 'Internal number';

  @override
  String get finInvoiceDate => 'Invoice date';

  @override
  String get finDueDate => 'Due date';

  @override
  String get finStatusDraft => 'draft';

  @override
  String get finStatusMatched => 'matched';

  @override
  String get finStatusDisputed => 'disputed';

  @override
  String get finStatusApproved => 'approved';

  @override
  String get finPaymentPaid => 'paid';

  @override
  String get finMatchOk => 'ok';

  @override
  String get finMatchNotReceived => 'not received';

  @override
  String get finMatchOverInvoiced => 'over invoiced';

  @override
  String get finMatchPriceVariance => 'price variance';

  @override
  String get finMatchNoPoLine => 'no order line';

  @override
  String get finOrderOptional => 'Purchase order (optional)';

  @override
  String get finNoOrder => 'No purchase order';

  @override
  String get finOrderPrefillHint =>
      'The lines are filled from the goods received and not yet invoiced.';

  @override
  String get finNumberRequired =>
      'The invoice number is required (at most 64 characters).';

  @override
  String get finLineDescriptionRequired =>
      'A free-text line needs a description.';

  @override
  String get finVatInvalid =>
      'VAT rate must be between 0 and 100 with at most 2 decimals.';

  @override
  String get finOrdered => 'Ordered';

  @override
  String get finInvoiced => 'Invoiced';

  @override
  String get finOrderPrice => 'Order price';

  @override
  String get finInvoicePrice => 'Invoice price';

  @override
  String get finVariance => 'Variance';

  @override
  String get finMatches => 'The invoice matches the order and the receipts.';

  @override
  String get finNotMatches =>
      'The invoice does not match the order and the receipts.';

  @override
  String finTolerances(String qty, String price) {
    return 'Tolerances: quantity $qty %, price $price %';
  }

  @override
  String get finSubmitMatch => 'Check match';

  @override
  String get finApprove => 'Approve';

  @override
  String get finOverrideTitle => 'Approve despite mismatch';

  @override
  String get finOverrideHelp =>
      'The invoice does not match. Give the reason for approving it anyway; it is stored with the approval.';

  @override
  String get finOverrideReason => 'Override reason';

  @override
  String get finReasonRequired => 'A reason is required.';

  @override
  String get finDispute => 'Dispute';

  @override
  String get finDisputeReason => 'Dispute reason';

  @override
  String get finReopen => 'Reopen';

  @override
  String get finPaymentNotPaid => 'not paid';

  @override
  String get finPaymentPartial => 'partly paid';

  @override
  String get finDeleteDraft => 'Delete draft';

  @override
  String finDeleteConfirm(String number) {
    return 'Delete invoice $number? This cannot be undone.';
  }

  @override
  String get finNetTotal => 'Net';

  @override
  String get finGrossTotal => 'Total incl. VAT';

  @override
  String get finDisputeReasonShown => 'Dispute reason';

  @override
  String get finOverrideShown => 'Override reason';

  @override
  String get finAmountDue => 'Amount due';

  @override
  String get finPurchaseOrder => 'Purchase order';

  @override
  String get finQuantityTolerance => 'Quantity tolerance (%)';

  @override
  String get finPriceTolerance => 'Price tolerance (%)';

  @override
  String get finToleranceInvalid => 'Enter a percentage between 0 and 100.';

  @override
  String get finSettingsSaved => 'Settings saved.';

  @override
  String get finSettingsHelp =>
      'Largest accepted difference between the order and the invoice before a line counts as a mismatch.';

  @override
  String get custPeppolId => 'Peppol address';

  @override
  String get custPeppolHelp =>
      'For example 0208:0403170701. Leave empty for a Belgian business: it follows from the VAT number.';

  @override
  String get custPeppolInvalid =>
      'Four digits, a colon and a number, such as 0208:0403170701.';

  @override
  String get custInvoiceReference => 'Reference on electronic invoices';

  @override
  String get eiTitle => 'Electronic invoice';

  @override
  String get eiSettings => 'E-invoicing';

  @override
  String eiReady(String recipient) {
    return 'Complete. Recipient on Peppol: $recipient.';
  }

  @override
  String get eiNotApplicable =>
      'Not needed: a private customer, or a customer without a Peppol address.';

  @override
  String get eiFixFirst => 'Fix this before posting:';

  @override
  String get eiIncomplete => 'The electronic invoice cannot be made yet:';

  @override
  String get eiRefresh =>
      'Take over the current details of customer and company';

  @override
  String get eiOpenCustomer => 'Open customer';

  @override
  String get eiOpenSettings => 'Open e-invoicing settings';

  @override
  String get eiRequiredToPost =>
      'Refuse to post an invoice that cannot become an electronic invoice';

  @override
  String get eiRequiredHelp =>
      'For invoices and credit notes between two Belgian businesses.';

  @override
  String get eiIban => 'Bank account customers pay to (IBAN)';

  @override
  String get eiIbanHelp =>
      'Printed on invoices and written in electronic ones. Posted invoices keep the account they had.';

  @override
  String get cbPaymentReference => 'Payment reference';

  @override
  String get cbPayTo => 'Pay to IBAN';

  @override
  String get cbPostedWithoutIban =>
      'This invoice was posted without an IBAN: it does not say where to pay.';

  @override
  String get cbNoIban =>
      'No valid IBAN is set for the company: the invoice does not say where to pay.';

  @override
  String get eiOwnAddress => 'Peppol address of the company';

  @override
  String eiAddressInUse(String address) {
    return 'In use: $address';
  }

  @override
  String get eiAddressNone =>
      'None yet. It follows from a Belgian VAT number, or type it here.';

  @override
  String get eiZeroVat => 'Domestic lines at 0 % VAT';

  @override
  String get eiZeroUndecided => 'Not decided';

  @override
  String get eiZeroRated => 'Taxed at a zero rate';

  @override
  String get eiZeroExempt => 'Exempt from VAT';

  @override
  String get eiZeroReason =>
      'Reason for the exemption, as the customer reads it';

  @override
  String get eiUnits => 'Unit codes';

  @override
  String get eiUnitsHelp =>
      'Every unit on an electronic invoice needs its UN/ECE code, for example H87 (piece), KGM (kilogram), MTR (metre), HUR (hour) or XBX (box). Shared by all companies.';

  @override
  String eiProblemUnit(String value) {
    return 'The unit \"$value\" has no UN/ECE code.';
  }

  @override
  String get eiProblemZeroVat =>
      'The settings do not say whether domestic lines at 0 % are zero-rated or exempt.';

  @override
  String get eiProblemExemption =>
      'The reason for the VAT exemption is missing.';

  @override
  String eiProblemRate(String value) {
    return 'There is no exchange rate for $value on the invoice date.';
  }

  @override
  String get eiProblemSellerVat =>
      'The company\'s VAT number is missing or not valid.';

  @override
  String get eiProblemSellerAddress =>
      'The company\'s Peppol address is missing or not valid.';

  @override
  String eiProblemIban(String value) {
    return 'The company\'s bank account \"$value\" is not a valid IBAN.';
  }

  @override
  String get eiProblemBuyerVat =>
      'The customer\'s VAT number is missing on this document or not valid.';

  @override
  String get eiProblemBuyerAddress =>
      'The customer\'s Peppol address is missing or not valid.';

  @override
  String get eiProblemCountry =>
      'The country of the customer or the company is not valid.';

  @override
  String get eiProblemDelivery =>
      'The delivery date or address is missing, which a delivery to another EU country needs.';

  @override
  String get eiAttention => 'Needs attention';

  @override
  String get eiStatusNotSent => 'Not sent';

  @override
  String get eiStatusQueued => 'Waiting to be sent';

  @override
  String get eiStatusSending => 'Being sent';

  @override
  String get eiStatusAccepted => 'On its way';

  @override
  String get eiStatusDelivered => 'Delivered';

  @override
  String get eiStatusRejected => 'Did not arrive';

  @override
  String get eiStatusFailed => 'Sending failed';

  @override
  String get eiStatusUnknown => 'Not known whether it was sent';

  @override
  String get eiStatusOther => 'Delivered in another way';

  @override
  String get eiStatusWithdrawn => 'Not sent, withdrawn';

  @override
  String get eiSend => 'Send over Peppol';

  @override
  String get eiSendAgain => 'Send again';

  @override
  String get eiRetry => 'Check now';

  @override
  String get eiWithdraw => 'Do not send';

  @override
  String get eiArrived => 'It arrived';

  @override
  String get eiNotArrived => 'It was not sent';

  @override
  String get eiUnknownHelp =>
      'The access point gave no clear answer. TradoCraft looks for the invoice by itself for a day. After that, look for it at the provider or ask the customer. Choose “It arrived” only if the provider shows it as delivered or the customer has it. If the provider has it but it is not delivered yet, click “Check now”. If you say it was not sent while it was, the customer can get it twice.';

  @override
  String get eiNotOnPeppol =>
      'The customer cannot receive this over Peppol. Check the Peppol address, or deliver the invoice in another way and record that.';

  @override
  String get eiNotConnected =>
      'There is no connection to a Peppol access point, so nothing is sent.';

  @override
  String eiNextTry(String time) {
    return 'Next attempt: $time';
  }

  @override
  String get eiHistory => 'History';

  @override
  String get eiRecordOther => 'Record another delivery';

  @override
  String get eiMethodEmail => 'By e-mail';

  @override
  String get eiMethodPost => 'By post';

  @override
  String get eiMethodPortal => 'In the customer\'s portal';

  @override
  String get eiMethodOther => 'In another way';

  @override
  String get eiMethod => 'How';

  @override
  String get eiDeliveredOn => 'Date';

  @override
  String get eiNote => 'Note';

  @override
  String get eiConnection => 'Connection to Peppol';

  @override
  String get eiConnectionHelp =>
      'Invoices go through Recommand. The key is not entered here: an administrator of the server gives it to the worker.';

  @override
  String get eiProviderCompany => 'Company id at Recommand';

  @override
  String get eiSecretRef => 'Name of the key in the worker';

  @override
  String eiSecretHelp(String ref) {
    return 'The worker needs EINVOICE_SECRET_$ref and EINVOICE_BIND_$ref.';
  }

  @override
  String get eiConnectionActive => 'Connection is on';

  @override
  String get eiTestAccount => 'This is a test account';

  @override
  String get eiTestOnly =>
      'This environment only sends to a test account of the provider.';

  @override
  String get eiAutoSend => 'Send an invoice as soon as it is posted';

  @override
  String get eiAutoSendHelp =>
      'First stop sending these invoices from your accounting program, or customers get them twice.';

  @override
  String get eiChecking => 'The worker has not checked this account yet.';

  @override
  String eiWorks(String time) {
    return 'The account works. Last checked: $time';
  }

  @override
  String get eiConnectionSave => 'Save connection';

  @override
  String get finCreateInvoice => 'Create supplier invoice';

  @override
  String get userRoleFinance => 'Finance';

  @override
  String get userRoleAccountant => 'Accountant';

  @override
  String get userRoleDeployer => 'Deployer';

  @override
  String get moduleFinance => 'Finance';

  @override
  String get productionDivisionMembers => 'Members';

  @override
  String get productionDivisionNoMembers => 'No members';

  @override
  String get productionScopeMine => 'My divisions';

  @override
  String get productionScopeAll => 'All divisions';

  @override
  String get productionScopeEmpty =>
      'No orders in your divisions. Orders without a division are included.';

  @override
  String get productionShowAllDivisions => 'Show all divisions';

  @override
  String get productionYourDivisions => 'Your divisions';

  @override
  String get setupErrInsecure =>
      'The setup token is not sent over an unencrypted connection to another computer. Use an https:// address (plain http is only allowed for localhost).';

  @override
  String get setupUnavailable =>
      'Setting up is not available on this server: it already has a company, or setting up is disabled.';

  @override
  String get setupErrRedirect =>
      'The server redirected the request, so the setup token was not sent on. Check the server address (use the final https:// address).';

  @override
  String get tutSuppliersTitle => 'Suppliers';

  @override
  String get tutSuppliersSummary =>
      'Hat: purchaser. Create two suppliers and give them a price list for your components.';

  @override
  String get tutSuppliersNeedsTitle => 'Chapter 1 first';

  @override
  String get tutSuppliersNeedsBody =>
      'This chapter needs the four core products from Chapter 1 (Conveyor belts & motors: MOT-3P-055, VFD-3P-055, CONV-BELT-1M) and Chapter 2 (PLCs, parallel licensing & network: PLC-BASE), and could not find them. Go back to the chapter map and finish those chapters first, then come back here.';

  @override
  String get tutSuppliersOpenTitle => 'Put on the purchaser hat';

  @override
  String get tutSuppliersOpenBody =>
      'Your components have to come from somewhere. Open Purchasing in the menu: the Suppliers list is the first segment.';

  @override
  String get tutSuppliersSupplierATitle => 'The first supplier';

  @override
  String get tutSuppliersSupplierABody =>
      'Create a supplier with code TUT-SUP-A and name Voltaic Drives Ltd. Code and name are the only required fields; payment terms, tax id and contact details can follow later.';

  @override
  String get tutSuppliersSupplierBTitle => 'A second supplier';

  @override
  String get tutSuppliersSupplierBBody =>
      'A purchaser likes to compare. Create a second supplier with code TUT-SUP-B and name Ironbridge Frames.';

  @override
  String get tutSuppliersOpenATitle => 'Open the first supplier';

  @override
  String get tutSuppliersOpenABody =>
      'Open Voltaic Drives Ltd from the list. Its price list is at the bottom of the supplier screen.';

  @override
  String get tutSuppliersPriceMotorTitle => 'A price for the motor';

  @override
  String get tutSuppliersPriceMotorBody =>
      'Add MOT-3P-055 to the price list: unit price 120, lead time 14 days, minimum order quantity 5. Purchase orders use these values to pre-fill their lines.';

  @override
  String get tutSuppliersPriceMotorHint =>
      'Pick the product with the search box in the dialog; type MOT-3P-055.';

  @override
  String get tutSuppliersPriceFrameTitle => 'A price for the VFD';

  @override
  String get tutSuppliersPriceFrameBody =>
      'Same again for VFD-3P-055: unit price 45, lead time 10 days, minimum order quantity 5.';

  @override
  String get tutSuppliersPriceControllerTitle => 'A price for the controller';

  @override
  String get tutSuppliersPriceControllerBody =>
      'And PLC-BASE: unit price 30, lead time 7 days, minimum order quantity 5. This supplier now covers all three components.';

  @override
  String get tutSuppliersOpenBTitle => 'Open the second supplier';

  @override
  String get tutSuppliersOpenBBody =>
      'Go back to the list and open Ironbridge Frames.';

  @override
  String get tutSuppliersPriceMotorBTitle => 'A competing price';

  @override
  String get tutSuppliersPriceMotorBBody =>
      'Give this supplier a price for MOT-3P-055 too: unit price 135, lead time 5 days, minimum order quantity 1. It is dearer but faster; that is the kind of choice a price list helps with.';

  @override
  String get tutSuppliersDoneTitle => 'What you learned';

  @override
  String get tutSuppliersDoneBody =>
      'A supplier is a record with payment terms and contacts, and its price list links it to products with a price, a lead time and a minimum order quantity. Next: ordering the goods.';

  @override
  String get tutBuyingTitle => 'Buying and receiving';

  @override
  String get tutBuyingSummary =>
      'Hats: purchaser and goods-in. Order the components, send the order and receive the goods in two deliveries.';

  @override
  String get tutBuyingNeedsTitle => 'Chapters 1 and 5 first';

  @override
  String get tutBuyingNeedsBody =>
      'This chapter needs the products of Chapter 1 (Conveyor belts & motors) and the supplier Voltaic Drives Ltd with its price list from chapter 5, and could not find the products. Finish those chapters first.';

  @override
  String get tutBuyingOpenTitle => 'The orders list';

  @override
  String get tutBuyingOpenBody =>
      'Open Purchasing. Next to Suppliers there is a segment for purchase orders; open it.';

  @override
  String get tutBuyingOrderTitle => 'Order the components';

  @override
  String get tutBuyingOrderBody =>
      'Create a purchase order for Voltaic Drives Ltd. After choosing the supplier its goods are listed: tick MOT-3P-055, VFD-3P-055 and PLC-BASE and set the quantity to 30 for each, then save. The prices come from the price list.';

  @override
  String get tutBuyingOrderHint =>
      'Choose the supplier first. Ticking a box fills in the minimum order quantity (or 1); type 30 in the quantity box instead. Use the filter box to find a product quickly.';

  @override
  String get tutBuyingOpenOrderTitle => 'The order screen';

  @override
  String get tutBuyingOpenOrderBody =>
      'Open the order you just made. A purchase order is a draft first; the buttons at the top follow its life: approve, send, receive.';

  @override
  String get tutBuyingApproveTitle => 'Approve the order';

  @override
  String get tutBuyingApproveBody =>
      'Approving is a separate permission, so a purchaser can prepare orders that a manager releases. As admin you wear both hats: press Approve.';

  @override
  String get tutBuyingSendTitle => 'Send it to the supplier';

  @override
  String get tutBuyingSendBody =>
      'Press Send. The order is marked as sent and the supplier gets it. In test and tutorial environments outgoing mail is only written to files on the server, nothing leaves the building.';

  @override
  String get tutBuyingOpenWarehousesTitle => 'Where do the goods go?';

  @override
  String get tutBuyingOpenWarehousesBody =>
      'Goods need a place before they can be received. Open Stock and press Warehouses: this is where warehouses and their locations are kept.';

  @override
  String get tutBuyingWarehouseTitle => 'Create the warehouse';

  @override
  String get tutBuyingWarehouseBody =>
      'Press New warehouse, give it the code MAIN and the name Main warehouse, and save. A new warehouse comes with its location MAIN, which is where you receive the goods next. If saving is refused because the code MAIN is taken, an inactive warehouse holds it: switch it (and its location) back on in Stock > Warehouses, or give it another code with its edit button, then press Next.';

  @override
  String get tutBuyingWarehouseHint =>
      'Code and name are both required. If a warehouse with a location exists already, this step is skipped.';

  @override
  String get tutBuyingReceivePartTitle => 'The first delivery arrives';

  @override
  String get tutBuyingReceivePartBody =>
      'Put on the goods-in hat. Press Receive goods, choose the warehouse location MAIN and book 10 pieces of each component, fewer than ordered. The order becomes partially received.';

  @override
  String get tutBuyingReceivePartHint =>
      'Change the quantity of each line in the dialog; the remaining quantity is shown next to it. A delivery note number is optional.';

  @override
  String get tutBuyingReceiveRestTitle => 'The rest arrives';

  @override
  String get tutBuyingReceiveRestBody =>
      'Receive the remaining 20 pieces of each component the same way. When everything is in, the order is fully received; each delivery keeps its own goods receipt.';

  @override
  String get tutBuyingStockTitle => 'Look at the stock';

  @override
  String get tutBuyingStockBody =>
      'Open Stock. The 30 motors, VFDs and PLCs are on hand in warehouse MAIN. Every receipt created a stock movement, so the quantity can always be traced back.';

  @override
  String get tutBuyingDoneTitle => 'What you learned';

  @override
  String get tutBuyingDoneBody =>
      'A purchase order goes draft, approved, sent, received. Goods can arrive in several deliveries and every delivery adds to stock. The supplier\'s invoice comes next.';

  @override
  String get tutInvoicesTitle => 'Checking the invoices';

  @override
  String get tutInvoicesSummary =>
      'Hat: accountant. Register supplier invoices, read the three-way match, approve and dispute.';

  @override
  String get tutInvoicesNeedsTitle => 'Chapter 6 first';

  @override
  String get tutInvoicesNeedsBody =>
      'This chapter needs the purchase order from chapter 6, fully received, and it is not (yet). Finish chapter 6 first.';

  @override
  String get tutInvoicesOpenOrderTitle => 'Back to the order';

  @override
  String get tutInvoicesOpenOrderBody =>
      'The supplier\'s invoice arrives. Open the purchase order from chapter 6 again: once goods are received it offers a shortcut to register the invoice.';

  @override
  String get tutInvoicesCreateTitle => 'Register the invoice';

  @override
  String get tutInvoicesCreateBody =>
      'Press Create supplier invoice. Type the supplier\'s own invoice number, for example TUT-INV-001, and save. The lines are filled in from what was ordered and received, so there is nothing to type.';

  @override
  String get tutInvoicesCreateHint =>
      'The invoice date and due date default to today and to the payment terms of the supplier.';

  @override
  String get tutInvoicesMatchTitle => 'The three-way match';

  @override
  String get tutInvoicesMatchBody =>
      'The banner compares three documents: what was ordered, what was received and what is invoiced, line by line. Green means they agree within the tolerances; the tolerances are shown in the banner. Press Next when you have looked.';

  @override
  String get tutInvoicesApproveTitle => 'Approve the invoice';

  @override
  String get tutInvoicesApproveBody =>
      'The match is green, so press Approve. An approved invoice is ready for payment.';

  @override
  String get tutInvoicesSecondTitle => 'A suspicious invoice';

  @override
  String get tutInvoicesSecondBody =>
      'Now a second invoice arrives from Voltaic Drives Ltd, this time without a purchase order: in Finance, create a supplier invoice for that supplier, number TUT-INV-002, leave the order empty and add one line with description Motors, quantity 10, unit price 150.';

  @override
  String get tutInvoicesSecondHint =>
      'The real motor price is 120 and this line has no order line to compare with. The app cannot change prices of an order-based invoice, so a free-text invoice is how a mismatch shows up here.';

  @override
  String get tutInvoicesMismatchTitle => 'The match fails';

  @override
  String get tutInvoicesMismatchBody =>
      'The banner is orange: a free-text line has nothing it can be matched against, so it cannot be checked against an order or a receipt. The line shows why. Press Next when you have looked.';

  @override
  String get tutInvoicesDisputeTitle => 'Dispute the invoice';

  @override
  String get tutInvoicesDisputeBody =>
      'Press Dispute and give a reason, for example price does not match the agreement. A disputed invoice cannot be paid until it is reopened. (An approver can also approve a failed match with an override reason, which is kept on the invoice.)';

  @override
  String get tutInvoicesTolerancesTitle => 'The tolerances';

  @override
  String get tutInvoicesTolerancesBody =>
      'How far an invoice may differ is a setting: open the Settings segment of Finance to see the quantity and price tolerances in percent. Look, then press Next; changing them is up to you.';

  @override
  String get tutInvoicesDoneTitle => 'What you learned';

  @override
  String get tutInvoicesDoneBody =>
      'The three-way match compares order, receipt and invoice before money moves. Matching invoices are approved, and paid once payments matched with them in Accounting cover them in full; doubtful ones are disputed. Next: building the conveyors yourself.';

  @override
  String get tutManufacturingTitle => 'Manufacturing';

  @override
  String get tutManufacturingSummary =>
      'Hats: production manager and production worker. Set up a division, then build five conveyors from the components.';

  @override
  String get tutManufacturingNeedsTitle => 'Chapters 1 to 6 first';

  @override
  String get tutManufacturingNeedsBody =>
      'This chapter needs the conveyor with its bill of materials (Chapter 1 (Conveyor belts & motors)) and components in stock (chapter 6), and could not find the products. Finish those chapters first.';

  @override
  String get tutManufacturingOpenDivisionsTitle => 'Divisions';

  @override
  String get tutManufacturingOpenDivisionsBody =>
      'Production work is organised in divisions, for example an assembly line. Only an administrator defines them. Open Production and use the gear button at the top right to reach the divisions.';

  @override
  String get tutManufacturingDivisionTitle => 'Create a division';

  @override
  String get tutManufacturingDivisionBody =>
      'Add a division with code TUT-ASM and name Tutorial assembly, and tick yourself in the member list: members are the workers of the division.';

  @override
  String get tutManufacturingDivisionHint =>
      'The dialog lists the users of the company; tick the chip with your own name.';

  @override
  String get tutManufacturingQueueTitle => 'The production queue';

  @override
  String get tutManufacturingQueueBody =>
      'Go back to Production. In the queue header choose My divisions: it shows the orders of your divisions plus orders without a division, so nothing unassigned is hidden. You are a member of a division, so this is the default for you; choose All divisions to see everything.';

  @override
  String get tutManufacturingReleaseTitle => 'Release a production order';

  @override
  String get tutManufacturingReleaseBody =>
      'Press Build for stock, choose CONV-BELT-1M and quantity 5, and release. The bill of materials is frozen and the components are reserved. Normally production starts from a sales order line; you will see that in chapter 12.';

  @override
  String get tutManufacturingReleaseHint =>
      'Only manufactured products with an active bill of materials can be released.';

  @override
  String get tutManufacturingAssignTitle => 'Give it to the division';

  @override
  String get tutManufacturingAssignBody =>
      'The new order is open. Choose the division Tutorial assembly in the Division field and press Save, so that the order shows up in the queue of that division.';

  @override
  String get tutManufacturingStartTitle => 'Start the work';

  @override
  String get tutManufacturingStartBody =>
      'Put on the worker hat and press Start. The order moves from released to in progress.';

  @override
  String get tutManufacturingWarehouseTitle => 'A place for the conveyors';

  @override
  String get tutManufacturingWarehouseBody =>
      'The finished conveyors need a location to go into, and there is no warehouse yet (chapter 6 creates it). Open Stock, press Warehouses and create the warehouse MAIN with the name Main warehouse, then go back to the production order. If saving is refused because the code MAIN is taken, an inactive warehouse holds it: switch it (and its location) back on in Stock > Warehouses, or give it another code with its edit button, then press Next.';

  @override
  String get tutManufacturingWarehouseHint =>
      'The location MAIN is created together with the warehouse. If a warehouse with a location exists already, this step is skipped.';

  @override
  String get tutManufacturingCompleteTitle => 'Complete the order';

  @override
  String get tutManufacturingCompleteBody =>
      'Press Complete. The dialog shows the output quantity (5) and the components consumed. Choose the warehouse location MAIN in Put into, so the finished conveyors have a place to go, and confirm: the components leave the stock and five finished conveyors enter it.';

  @override
  String get tutManufacturingCompleteHint =>
      'Leave the planned values as they are; the dialog lets you record scrap or extra consumption when reality differs.';

  @override
  String get tutManufacturingStockTitle => 'Check the stock';

  @override
  String get tutManufacturingStockBody =>
      'Open Stock: CONV-BELT-1M now has 5 on hand, its BOM components (MOT-3P-055 and VFD-3P-055) are down by 5 (25 left of each), and PLC-BASE remains at 30. Production is what links purchasing to selling.';

  @override
  String get tutManufacturingDoneTitle => 'What you learned';

  @override
  String get tutManufacturingDoneBody =>
      'Divisions group production workers; a production order freezes the bill of materials, reserves components, is started and completed, and turns components into finished goods. Next: prices.';

  @override
  String get tutPricesTitle => 'Prices and zones';

  @override
  String get tutPricesSummary =>
      'Hat: sales manager. Create a price zone and give the conveyor a price in two zones.';

  @override
  String get tutPricesNeedsTitle => 'Chapter 1 first';

  @override
  String get tutPricesNeedsBody =>
      'This chapter needs the conveyor from Chapter 1 (Conveyor belts & motors) and could not find it. Finish Chapter 1 (Conveyor belts & motors) first.';

  @override
  String get tutPricesOpenAdminTitle => 'Open the admin area';

  @override
  String get tutPricesOpenAdminBody =>
      'A price depends on the customer\'s zone: a country or market with its own price list. Zones are managed under Admin. Open Admin and choose the Price zones segment; the company already has a few zones, starting with Z1.';

  @override
  String get tutPricesZoneTitle => 'Create a zone';

  @override
  String get tutPricesZoneBody =>
      'Add a price zone with code TUT-EXPORT and name Export zone. Customers are placed in a zone later, when you create one.';

  @override
  String get tutPricesZoneHint =>
      'Choose the Price zones segment at the top of the Admin page first.';

  @override
  String get tutPricesOpenCartTitle => 'Open the conveyor';

  @override
  String get tutPricesOpenCartBody =>
      'Open the product CONV-BELT-1M from the Products list. Its first tab, Prices, holds the prices per zone.';

  @override
  String get tutPricesPriceExportTitle => 'A price in the new zone';

  @override
  String get tutPricesPriceExportBody =>
      'Press New price, choose zone TUT-EXPORT, enter unit price 1450 (excluding VAT) and save.';

  @override
  String get tutPricesPriceExportHint =>
      'The valid-from date defaults to today; a later date schedules a price change.';

  @override
  String get tutPricesPriceHomeTitle => 'A price in another zone';

  @override
  String get tutPricesPriceHomeBody =>
      'Add a second price for the conveyor in one of the existing zones, for example Z1 at 1200. The same product can now cost different amounts depending on the customer\'s zone.';

  @override
  String get tutPricesDoneTitle => 'What you learned';

  @override
  String get tutPricesDoneBody =>
      'A price zone groups customers that get the same price list, and a product has one price per zone and date. Quotations pick the price of the customer\'s zone. Next: a new customer writes in.';

  @override
  String get tutCustomerTitle => 'A new customer writes in';

  @override
  String get tutCustomerSummary =>
      'Hats: sales and helpdesk. A customer e-mail becomes a ticket; the sender is new, so you ask for company details and create the customer.';

  @override
  String get tutCustomerNeedsTitle => 'Chapter 9 first';

  @override
  String get tutCustomerNeedsBody =>
      'This chapter needs the price zone TUT-EXPORT from chapter 9 (the new customer gets it) and could not find it. Finish the earlier chapters first.';

  @override
  String get tutCustomerMail1Title => 'An e-mail arrives';

  @override
  String get tutCustomerMail1Body =>
      'Someone you do not know asks for a quotation for your conveyor. A real mailbox would deliver the message by itself; here the button below plays the customer and hands a ready-made e-mail (from Maya Okafor, example.test) to the helpdesk, exactly as the mail importer does.';

  @override
  String get tutCustomerMail1Action => 'Simulate customer e-mail';

  @override
  String get tutCustomerOpenHelpdeskTitle => 'The ticket';

  @override
  String get tutCustomerOpenHelpdeskBody =>
      'Every incoming message becomes a ticket. Open Helpdesk: the ticket from Maya Okafor is in the list.';

  @override
  String get tutCustomerOpenTicketTitle => 'Open the ticket';

  @override
  String get tutCustomerOpenTicketBody =>
      'Open the ticket. The conversation is on the left; on the right are its properties. No customer is linked yet, because nobody with this address exists in the system.';

  @override
  String get tutCustomerReplyTitle => 'Ask for company details';

  @override
  String get tutCustomerReplyBody =>
      'Reply to Maya: thank her and ask for the company name, VAT number and address, then press Send. The reply is queued for the mail worker. In test and tutorial environments outgoing mail is only written to files on the server, so Maya never receives it.';

  @override
  String get tutCustomerReplyHint =>
      'Make sure the Reply tab (not Internal note) is selected above the message box.';

  @override
  String get tutCustomerMail2Title => 'The customer answers';

  @override
  String get tutCustomerMail2Body =>
      'Use the button to play Maya\'s answer. It is a reply to her first message, so it lands in the same ticket as a new message, with her company name, VAT number and address.';

  @override
  String get tutCustomerMail2Action => 'Simulate customer e-mail';

  @override
  String get tutCustomerReadDetailsTitle => 'Read the details';

  @override
  String get tutCustomerReadDetailsBody =>
      'Go back to the ticket (reopen it if it does not show the new message yet) and read Maya\'s answer: company Brightwheel Logistics BV, VAT number BE0123456749, Voorbeeldlaan 12, 9000 Gent, Belgium. Press Next when you have it.';

  @override
  String get tutCustomerCreateCustomerTitle => 'Create the customer';

  @override
  String get tutCustomerCreateCustomerBody =>
      'In the ticket properties press New customer. Fill in name Brightwheel Logistics BV, a code such as TUT-CUST, VAT number, the address, and choose the price zone TUT-EXPORT. The ticket is linked to the new customer when you save.';

  @override
  String get tutCustomerCreateCustomerHint =>
      'Street Voorbeeldlaan 12, postal code 9000, city Gent, country BE. Language and payment terms can stay as they are.';

  @override
  String get tutCustomerLinkedTitle => 'Link the customer';

  @override
  String get tutCustomerLinkedBody =>
      'The ticket should link the new customer automatically. If it does not, select Brightwheel Logistics BV in the Customer field and press Save changes. The tutorial continues when the link is saved.';

  @override
  String get tutCustomerDoneTitle => 'What you learned';

  @override
  String get tutCustomerDoneBody =>
      'Incoming mail becomes tickets, a reply asks the customer for what is missing, and a customer can be created from the ticket so that everything stays linked. Next: the quotation.';

  @override
  String get tutQuotationTitle => 'The quotation';

  @override
  String get tutQuotationSummary =>
      'Hat: salesperson. Quote 8 conveyors to the new customer, get an answer from production on timing and send it.';

  @override
  String get tutQuotationNeedsTitle => 'Chapter 10 first';

  @override
  String get tutQuotationNeedsBody =>
      'This chapter needs the customer Brightwheel Logistics BV from chapter 10 and could not find it. Finish chapter 10 first.';

  @override
  String get tutQuotationOpenQuotationsTitle => 'Quotations';

  @override
  String get tutQuotationOpenQuotationsBody =>
      'Open Quotations in the menu. This list holds every quotation with its number, customer and status.';

  @override
  String get tutQuotationCreateTitle => 'Write the quotation';

  @override
  String get tutQuotationCreateBody =>
      'Press New quotation, choose Brightwheel Logistics BV, add CONV-BELT-1M with quantity 8 and save the draft. The unit price comes from the customer\'s price zone, TUT-EXPORT, so it is the 1450 you entered in chapter 9.';

  @override
  String get tutQuotationCreateHint =>
      'Use the product search in the lines section; type CONV-BELT-1M. If the customer is not preselected, search for Brightwheel.';

  @override
  String get tutQuotationLeadTitle => 'How long will it take?';

  @override
  String get tutQuotationLeadBody =>
      'The customer asked for a delivery time. Honestly: the app does not calculate lead times automatically yet, and a quotation has no delivery date field. So ask production (put on that hat, look at the production queue and the components in stock) and write the answer into the quotation\'s notes, for example: Delivery about 3 weeks after order. Save the draft.';

  @override
  String get tutQuotationLeadHint =>
      'On an order you can send production a question as a ticket (you will see that in chapter 12); quotations do not have that button yet.';

  @override
  String get tutQuotationSendTitle => 'Send the quotation';

  @override
  String get tutQuotationSendBody =>
      'Press Mark as sent. From now on the quotation is frozen: it can only be accepted, rejected or revised. (Mail is not sent from this button; you would send the PDF yourself or reply in the ticket.)';

  @override
  String get tutQuotationPdfTitle => 'The PDF';

  @override
  String get tutQuotationPdfBody =>
      'The PDF button shows the quotation as the customer would see it. It is made on the server with a typesetting tool; on a server without it you get an error message, which does not affect anything else. Look if you like, then press Next.';

  @override
  String get tutQuotationPdfHint =>
      'Nothing breaks if the PDF fails: the quotation is already sent.';

  @override
  String get tutQuotationDoneTitle => 'What you learned';

  @override
  String get tutQuotationDoneBody =>
      'A quotation takes the price of the customer\'s zone, carries notes and freezes when it is sent. Delivery times are still your judgement call, together with production. Next: the customer wants a change.';

  @override
  String get tutChangeTitle => 'Change, order, production';

  @override
  String get tutChangeSummary =>
      'Hats: sales and production. Revise the quotation, turn it into an order, build the conveyors and a few extra for stock.';

  @override
  String get tutChangeNeedsTitle => 'Chapter 11 first';

  @override
  String get tutChangeNeedsBody =>
      'This chapter needs the sent quotation from chapter 11 and could not find it. Finish chapter 11 first.';

  @override
  String get tutChangeMail3Title => 'The customer answers again';

  @override
  String get tutChangeMail3Body =>
      'Maya is happy with the quotation but wants 10 conveyors instead of 8. Use the button to play her e-mail; it joins the same ticket.';

  @override
  String get tutChangeMail3Action => 'Simulate customer e-mail';

  @override
  String get tutChangeOpenQuoteTitle => 'Open the sent quotation';

  @override
  String get tutChangeOpenQuoteBody =>
      'A sent quotation is frozen, so a change means a new revision. Open the quotation from chapter 11.';

  @override
  String get tutChangeReviseTitle => 'Make a revision';

  @override
  String get tutChangeReviseBody =>
      'Press New revision and choose Keep agreed prices. The old revision is marked superseded and a new draft with the same number opens.';

  @override
  String get tutChangeReviseHint =>
      'Update to current prices would reprice at today\'s price list; here the customer keeps the agreed price.';

  @override
  String get tutChangeEditTitle => 'Change the quantity';

  @override
  String get tutChangeEditBody =>
      'Set the quantity of CONV-BELT-1M to 10 and save the draft.';

  @override
  String get tutChangeEditHint =>
      'The notes of the first revision were copied; adjust them if the delivery time changes.';

  @override
  String get tutChangeSendTitle => 'Send the revision';

  @override
  String get tutChangeSendBody => 'Mark the new revision as sent, as before.';

  @override
  String get tutChangeAcceptTitle => 'The customer accepts';

  @override
  String get tutChangeAcceptBody =>
      'Maya agrees with the new revision: press Accepted to record it.';

  @override
  String get tutChangeConvertTitle => 'Turn it into a sales order';

  @override
  String get tutChangeConvertBody =>
      'Press Convert to order. A draft sales order is created from the accepted revision and opens.';

  @override
  String get tutChangeConvertHint =>
      'The dialog asks for the customer\'s own reference; type for instance TUT-PO-1 or leave it empty.';

  @override
  String get tutChangeOpenOrderTitle => 'The sales order';

  @override
  String get tutChangeOpenOrderBody =>
      'If the order did not open by itself, open it from Orders. It has the 10 conveyors, the price and the customer reference. Orders go from draft to sent to confirmed.';

  @override
  String get tutChangeSendOrderTitle => 'Send the order confirmation';

  @override
  String get tutChangeSendOrderBody =>
      'Press Send order confirmation. The order becomes sent: the customer can now confirm it.';

  @override
  String get tutChangeSendOrderHint =>
      'Making the confirmation document needs the server\'s typesetting tool; if it is missing the server refuses this step and a server with the tool is needed to continue.';

  @override
  String get tutChangeConfirmTitle => 'Confirm on the customer\'s behalf';

  @override
  String get tutChangeConfirmBody =>
      'Maya already said yes by e-mail, so press Confirm on behalf and add a note such as confirmed by e-mail. The order is now confirmed and can go to production.';

  @override
  String get tutChangeReleaseTitle => 'To release';

  @override
  String get tutChangeReleaseBody =>
      'Put on the production hat. Open Production > To release: the confirmed order line with 10 conveyors is waiting. Press Release to production to create the production order for exactly that line.';

  @override
  String get tutChangeStartTitle => 'Start production';

  @override
  String get tutChangeStartBody => 'Press Start on the new production order.';

  @override
  String get tutChangeWarehouseTitle => 'A place for the conveyors';

  @override
  String get tutChangeWarehouseBody =>
      'The finished conveyors need a location to go into, and there is no warehouse yet (chapter 6 creates it). Open Stock, press Warehouses and create the warehouse MAIN with the name Main warehouse, then go back to the production order. If saving is refused because the code MAIN is taken, an inactive warehouse holds it: switch it (and its location) back on in Stock > Warehouses, or give it another code with its edit button, then press Next.';

  @override
  String get tutChangeWarehouseHint =>
      'The location MAIN is created together with the warehouse. If a warehouse with a location exists already, this step is skipped.';

  @override
  String get tutChangeCompleteTitle => 'Complete production';

  @override
  String get tutChangeCompleteBody =>
      'Press Complete, choose the warehouse location MAIN in Put into and confirm the 10 conveyors. The components are consumed and the conveyors go to the order.';

  @override
  String get tutChangeReadyTitle => 'Ready for shipping';

  @override
  String get tutChangeReadyBody =>
      'Open the order again: with all its lines produced it is ready for shipping. Delivery and the invoice to the customer follow in chapter 15. Press Next.';

  @override
  String get tutChangeStockTitle => 'A few extra for stock';

  @override
  String get tutChangeStockBody =>
      'Production is often ahead of orders. Open Production, press Build for stock and release 4 more conveyors of CONV-BELT-1M. Without an order they simply land in stock when completed.';

  @override
  String get tutChangeStockHint =>
      'You can start and complete that order as in chapter 8, or leave it released.';

  @override
  String get tutChangeDoneTitle => 'Well done: the whole story';

  @override
  String get tutChangeDoneBody =>
      'You went from suppliers to purchasing, invoices, production, prices, a ticket, a new customer, a revised quotation, an order and production for the order and for stock. Where next: chapter 15 delivers this order and invoices it; repairs, field service and the reports each have their own menu entry. Any chapter can be replayed from the chapter map; steps that are already done are skipped.';

  @override
  String get tutHelpdeskTitle => 'Working a ticket';

  @override
  String get tutHelpdeskSummary =>
      'Hat: helpdesk agent. On the ticket from chapter 10: an internal note, a tag, time spent and an escalation.';

  @override
  String get tutHelpdeskNeedsTitle => 'Chapter 10 first';

  @override
  String get tutHelpdeskNeedsBody =>
      'This chapter works on the ticket Maya\'s e-mail created in chapter 10 and could not find it. Finish chapter 10 first.';

  @override
  String get tutHelpdeskNoteTitle => 'Leave an internal note';

  @override
  String get tutHelpdeskNoteBody =>
      'Open the ticket, switch to Internal note and write what a colleague needs to know, for example that the customer wants a quotation for 8 conveyors. Press Add note. The customer never sees a note.';

  @override
  String get tutHelpdeskNoteHint =>
      'Choose Internal note above the message box; with Reply selected the text would go to the customer.';

  @override
  String get tutHelpdeskTagTitle => 'Add a tag';

  @override
  String get tutHelpdeskTagBody =>
      'Tags group tickets for lists and reports. Add the tag \"quotation\" to this ticket in the details panel.';

  @override
  String get tutHelpdeskTimeTitle => 'Log the time you spent';

  @override
  String get tutHelpdeskTimeBody =>
      'Add a time entry of 15 minutes with a short note. Mark it billable if the customer would be charged for it.';

  @override
  String get tutHelpdeskEscalateTitle => 'Escalate the ticket';

  @override
  String get tutHelpdeskEscalateBody =>
      'Some tickets need more attention than you can give. Escalate this one: give a reason, choose a person or a team and, if you like, raise the priority one step. They are told at once.';

  @override
  String get tutHelpdeskEscalateHint =>
      'In the ticket details, scroll to Actions and choose Escalate. On a narrow screen, open Ticket details first. A reason is required.';

  @override
  String get tutHelpdeskTourTitle => 'Prepared answers';

  @override
  String get tutHelpdeskTourBody =>
      'This is where the team keeps prepared answers: reusable replies per team and language that the ticket suggests while you write. Reports, automation rules and settings (business hours, SLA, mailboxes) sit next to it. Look around, then press Next.';

  @override
  String get tutHelpdeskDoneTitle => 'What you learned';

  @override
  String get tutHelpdeskDoneBody =>
      'Internal notes stay inside, tags and time entries make the work visible in lists and reports, and an escalation puts the ticket in front of the right person.';

  @override
  String get tutInvoicesOpenSecondTitle => 'Open the suspicious invoice';

  @override
  String get tutInvoicesOpenSecondBody =>
      'Open invoice TUT-INV-002, the one you just registered, from the list in Finance.';

  @override
  String get adminIdentityProviders => 'Identity providers';

  @override
  String get idpIntro =>
      'Identity providers decide who can sign in to TradoCraft. People are still created in the ERP; the provider only proves who someone is.';

  @override
  String idpPrimaryCompany(String name) {
    return 'Primary company: $name';
  }

  @override
  String get idpPrimaryNote =>
      'Only administrators of the installation\'s primary company can change these settings.';

  @override
  String get idpReadOnlyNotice =>
      'You are not an administrator of the installation\'s primary company, so these settings are not available to you. Ask an administrator of that company.';

  @override
  String get idpAdd => 'Add provider';

  @override
  String get idpNone => 'No identity providers configured yet.';

  @override
  String get idpEnabled => 'Enabled';

  @override
  String get idpDisabled => 'Disabled';

  @override
  String get idpSourceEnv => 'Server environment';

  @override
  String get idpSourceDatabase => 'Saved in the app';

  @override
  String get idpEnvExplain =>
      'Set by the server\'s OIDC_ISSUER / OIDC_AUDIENCE. It cannot be changed here; it stays available as an emergency fallback.';

  @override
  String idpRuleVerified(String claim) {
    return 'Links people by e-mail when the claim $claim is true';
  }

  @override
  String get idpRuleTrust =>
      'Links people by e-mail and trusts the provider\'s address';

  @override
  String get idpRuleSubject => 'Only existing subjects: no linking by e-mail';

  @override
  String idpRuleDomains(String domains) {
    return 'only for $domains';
  }

  @override
  String get idpAddTitle => 'Add identity provider';

  @override
  String get idpEditTitle => 'Edit identity provider';

  @override
  String get idpPreset => 'Start from';

  @override
  String get idpPresetEntra => 'Microsoft Entra ID';

  @override
  String get idpPresetGoogle => 'Google';

  @override
  String get idpPresetGeneric => 'Generic OpenID Connect';

  @override
  String get idpTenantId => 'Tenant id (directory id)';

  @override
  String get idpAudienceEntraHint =>
      'The application (client) id of your Entra app registration';

  @override
  String get idpFieldName => 'Name';

  @override
  String get idpFieldIssuer => 'Issuer URL';

  @override
  String get idpFieldAudience => 'Audience';

  @override
  String get idpFieldClientId => 'Client id (public client, no secret)';

  @override
  String get idpFieldScopes => 'Scopes';

  @override
  String get idpFieldTokenUse => 'Token to send (not used for sign-in yet)';

  @override
  String get idpTokenUseIdTitle => 'ID token';

  @override
  String get idpTokenUseIdBody =>
      'Default. Works with Keycloak and most OpenID Connect providers: the audience is the client id.';

  @override
  String get idpTokenUseAccessTitle => 'Access token';

  @override
  String get idpTokenUseAccessBody =>
      'For Microsoft Entra ID: the access token of your own API (scope api://<client-id>/access_as_user).';

  @override
  String get idpFieldEmailClaim => 'E-mail claim';

  @override
  String get idpFieldVerifiedClaim => 'Verified claim';

  @override
  String get idpFieldDomains => 'Allowed e-mail domains';

  @override
  String get idpDomainsHint =>
      'Type a domain and press Enter, for example example.com';

  @override
  String get idpAdvanced => 'Advanced';

  @override
  String get idpAlgorithms => 'Accepted signature algorithms';

  @override
  String get idpEmailRuleTitle =>
      'How may an e-mail address be used to link a person?';

  @override
  String get idpRuleVerifiedTitle => 'Require a verified claim (recommended)';

  @override
  String get idpRuleVerifiedBody =>
      'The first sign-in is linked to the ERP user with the same e-mail address only when the token carries a claim, such as email_verified, saying the provider checked that address. Risk: if the provider does not really check addresses, the claim is worthless and a stranger could take over a user.';

  @override
  String get idpRuleTrustTitle => 'Trust the provider\'s e-mail address';

  @override
  String get idpRuleTrustBody =>
      'The address in the token is accepted without any verification claim. Only use this for a directory where your company controls every address, such as a single Entra tenant, and add allowed domains. Risk: if people can set their own address at the provider, they can sign in as any user.';

  @override
  String get idpRuleSubjectTitle => 'Only existing subjects';

  @override
  String get idpRuleSubjectBody =>
      'Nobody is linked by e-mail. An administrator links each user to an identity at the provider (Users, Link identity). Safest, but more work.';

  @override
  String get idpEntraAdvice =>
      'Entra ID: either trust the provider\'s e-mail and list your allowed domains (a tenant only holds your own people), or require the claim xms_edov, which Entra only sends when you add it as an optional claim in the app registration.';

  @override
  String get idpErrName => 'A name is required.';

  @override
  String get idpErrIssuer => 'The issuer must be an https:// URL.';

  @override
  String get idpErrAudience => 'The audience is required.';

  @override
  String idpErrDomain(String domain) {
    return '$domain does not look like a domain.';
  }

  @override
  String get idpErrAlgorithms => 'Select at least one algorithm.';

  @override
  String idpSaveRefused(String reason) {
    return 'The server refused these settings: $reason';
  }

  @override
  String get idpSaved => 'Identity provider saved';

  @override
  String get idpDeleted => 'Identity provider deleted';

  @override
  String idpDeleteConfirm(String name) {
    return 'Delete identity provider $name? People who sign in through it can no longer do so.';
  }

  @override
  String get idpLockoutTitle => 'This can lock people out';

  @override
  String get idpLockoutLast =>
      'This is the last enabled identity provider and the server has no OIDC_ISSUER fallback. If you continue, nobody can sign in until the server\'s configuration is fixed.';

  @override
  String get idpLockoutOwn =>
      'You are signed in through this provider. If you continue, you will be signed out and cannot sign in again unless another provider accepts you.';

  @override
  String get idpLockoutContinue => 'Continue anyway';

  @override
  String get idpTest => 'Test';

  @override
  String get idpTestSampleToken => 'Sample token (optional)';

  @override
  String get idpTestSampleHint =>
      'Paste an access token of a person from this provider to see how it would be handled.';

  @override
  String get idpTestNothing =>
      'Testing reads the provider and checks the token only. Nothing is linked or stored.';

  @override
  String idpTestFailed(String error) {
    return 'Could not read the provider: $error';
  }

  @override
  String get idpTestDiscovery => 'Discovery document reachable';

  @override
  String get idpTestIssuerMatch => 'Issuer matches the discovery document';

  @override
  String idpTestKeys(int count, String algorithms) {
    return '$count signing keys, algorithms: $algorithms';
  }

  @override
  String idpTestClaims(String claims) {
    return 'Claims the provider says it supports: $claims';
  }

  @override
  String get idpTestToken => 'Sample token';

  @override
  String get idpTestSignature => 'Signature';

  @override
  String get idpTestAudience => 'Audience';

  @override
  String get idpTestExpiry => 'Not expired';

  @override
  String get idpTestOk => 'OK';

  @override
  String get idpTestNotOk => 'Failed';

  @override
  String idpTestEmail(String email) {
    return 'E-mail found: $email';
  }

  @override
  String get idpTestNoEmail => 'No e-mail address found in the token';

  @override
  String get idpTestVerified => 'The provider marks the address as verified';

  @override
  String get idpTestNotVerified => 'The address is not marked as verified';

  @override
  String idpBindWould(String email) {
    return 'Would sign in as $email';
  }

  @override
  String idpBindExisting(String email) {
    return 'Already linked to $email';
  }

  @override
  String idpBindRefused(String reason) {
    return 'Would be refused: $reason';
  }

  @override
  String get idpLinkIdentity => 'Link identity';

  @override
  String idpLinkTitle(String name) {
    return 'Link identity of $name';
  }

  @override
  String get idpLinkExplain =>
      'Only needed for providers that use the rule \'Only existing subjects\'. Choose the provider and enter the subject (the sub claim) this person has there. Leave it empty to remove the link.';

  @override
  String get idpLinkProvider => 'Provider';

  @override
  String get idpLinkSubject => 'Subject (sub)';

  @override
  String get idpLinkNoProviders =>
      'No identity providers are saved in the app yet.';

  @override
  String get idpLinkSaved => 'Identity link saved';

  @override
  String get idpLinkCleared => 'Identity link removed';

  @override
  String tutActionFailed(String reason) {
    return 'Could not send the simulated e-mail: $reason. Try again.';
  }

  @override
  String get tutActionForbidden =>
      'You are not allowed to import e-mail into the helpdesk (it needs the helpdesk write permission). Ask an administrator, or sign in as one, and try again.';

  @override
  String workerDownBanner(String since) {
    return 'The background worker has not run since $since: e-mail is not sent or fetched and SLA breaches are not escalated.';
  }

  @override
  String get workerNeverSeenBanner =>
      'No background worker has run yet: e-mail is not sent or fetched and SLA breaches are not escalated.';

  @override
  String get workerBannerSemantics => 'Background worker';

  @override
  String get vatLookup => 'Look up in VIES';

  @override
  String get vatValid =>
      'The format and check digits are right. This does not show that the number is registered.';

  @override
  String get vatFormatOk =>
      'The format is right. This country\'s check digits are not verified here.';

  @override
  String get vatBadFormat =>
      'This is not shaped like a VAT number of this country.';

  @override
  String get vatBadChecksum =>
      'The check digits do not match: please check for a typo.';

  @override
  String get vatNotChecked => 'Not an EU VAT number, so it is not checked.';

  @override
  String vatDuplicates(String records) {
    return 'Also used by: $records';
  }

  @override
  String vatInactive(String record) {
    return '$record (inactive)';
  }

  @override
  String get viesValid => 'Registered and active in VIES.';

  @override
  String get viesInvalid => 'VIES does not know this number.';

  @override
  String viesUnavailable(String reason) {
    return 'VIES could not answer ($reason). Fill in the details by hand.';
  }

  @override
  String get viesDisabled => 'The VIES lookup is switched off on this server.';

  @override
  String get viesFilled => 'Empty fields filled in from VIES.';

  @override
  String get viesNoDetails =>
      'The member state does not disclose a name or address.';

  @override
  String get adminAuditTrail => 'Audit trail';

  @override
  String get auditRecordType => 'Record type';

  @override
  String get auditAllRecords => 'All';

  @override
  String get auditAction => 'Action';

  @override
  String get auditFrom => 'From';

  @override
  String get auditTo => 'Until';

  @override
  String get auditClearDates => 'Clear dates';

  @override
  String get auditSystem => 'System';

  @override
  String get auditNoEvents => 'No events found.';

  @override
  String get auditLoadMore => 'Load older events';

  @override
  String get auditHistory => 'History';

  @override
  String auditHistoryTitle(String name) {
    return 'History of $name';
  }

  @override
  String get auditNoDetails => 'No details were recorded.';

  @override
  String get mailboxes => 'Mailboxes';

  @override
  String get newMailbox => 'New mailbox';

  @override
  String get mailboxesEmpty =>
      'No mailboxes yet. E-mail is fetched and sent with the settings of the background worker.';

  @override
  String get mailboxRefresh => 'Refresh the status';

  @override
  String get mailboxAddress => 'E-mail address';

  @override
  String get mailboxKind => 'Connection';

  @override
  String get mailboxKindGraph => 'Microsoft 365 (Exchange Online)';

  @override
  String get mailboxKindImap => 'IMAP and SMTP';

  @override
  String get mailboxTenantId => 'Tenant ID';

  @override
  String get mailboxClientId => 'Application (client) ID';

  @override
  String get mailboxUsername => 'User name';

  @override
  String get mailboxImapHost => 'IMAP server';

  @override
  String get mailboxImapPort => 'IMAP port';

  @override
  String get mailboxImapFolder => 'Folder';

  @override
  String get mailboxImapTls => 'Encrypted IMAP connection (TLS)';

  @override
  String get mailboxSmtpHost => 'SMTP server';

  @override
  String get mailboxSmtpPort => 'SMTP port';

  @override
  String get mailboxSmtpSecurity => 'SMTP encryption';

  @override
  String get mailboxSmtpNone => 'None';

  @override
  String get mailboxSecretRef => 'Name of the secret';

  @override
  String mailboxSecretHelp(String variable) {
    return 'The password or client secret is not stored here. Set it on the server as the worker variable $variable.';
  }

  @override
  String get mailboxTeam => 'Team for new tickets';

  @override
  String get mailboxTeamDefault => 'The default team';

  @override
  String get mailboxInbound => 'Fetch incoming e-mail';

  @override
  String get mailboxDefault =>
      'Default mailbox: for system e-mail and tickets without a mailbox';

  @override
  String get mailboxDefaultBadge => 'default';

  @override
  String get mailboxSendOnly => 'Sends only';

  @override
  String get mailboxNeverPolled => 'No e-mail fetched yet';

  @override
  String mailboxLastOk(String when) {
    return 'E-mail last fetched on $when';
  }

  @override
  String mailboxError(String error) {
    return 'Problem fetching e-mail: $error';
  }

  @override
  String mailboxDeleteConfirm(String name) {
    return 'Remove the mailbox $name? Its tickets stay. Replies on them then leave through the default mailbox.';
  }

  @override
  String get productionWorkCentres => 'Work centres';

  @override
  String get productionWorkCentreAdd => 'Add work centre';

  @override
  String get productionWorkCentreEdit => 'Edit work centre';

  @override
  String get productionWorkCentreCapacity => 'Capacity (units working at once)';

  @override
  String get productionWorkCentreCost => 'Cost per hour';

  @override
  String productionWorkCentreOpenOps(String count) {
    return '$count open operations';
  }

  @override
  String get productionWorkCentreEmpty =>
      'No work centres yet. Add the machines and benches your operations run on.';

  @override
  String get productionWorkingHours => 'Working hours';

  @override
  String get productionHoursDefault =>
      'No hours of its own: Monday to Friday 08:00–12:00 and 13:00–17:00.';

  @override
  String get productionHoursAddBlock => 'Add block';

  @override
  String get productionClosures => 'Closures';

  @override
  String get productionClosureAdd => 'Add closure';

  @override
  String get productionClosureWholePlant => 'Whole plant';

  @override
  String get productionClosureKind => 'Kind';

  @override
  String get productionClosureMaintenance => 'Maintenance';

  @override
  String get productionClosureHoliday => 'Holiday';

  @override
  String get productionClosureOther => 'Other';

  @override
  String get productionClosureEmpty => 'No closures.';

  @override
  String get productionCapacity => 'Capacity';

  @override
  String get productionCapacityLegend =>
      'Load of the open operations against what each work centre can work. Red: overloaded.';

  @override
  String get productionCapacityOverloaded => 'Overloaded';

  @override
  String get productionCapacityEmpty => 'No work centres to show.';

  @override
  String get mrpTitle => 'Planning proposals';

  @override
  String get mrpRun => 'Run planning';

  @override
  String mrpRunDone(String count) {
    return 'Planning done: $count proposals.';
  }

  @override
  String mrpHorizon(String days) {
    return '$days days';
  }

  @override
  String get mrpEmpty => 'Nothing to buy or build.';

  @override
  String get mrpKindPurchase => 'Buy';

  @override
  String get mrpKindProduction => 'Build';

  @override
  String get mrpReasonDemand => 'Needed';

  @override
  String get mrpReasonSafety => 'Safety stock';

  @override
  String mrpOrderBy(String date) {
    return 'Order by $date';
  }

  @override
  String mrpNeededOn(String date) {
    return 'Needed $date';
  }

  @override
  String get mrpLate => 'Late';

  @override
  String get mrpConvert => 'Create order';

  @override
  String get mrpReschedule => 'Reschedule';

  @override
  String get mrpDismiss => 'Dismiss';

  @override
  String mrpConverted(String number) {
    return 'Order $number created.';
  }

  @override
  String mrpRescheduled(String number) {
    return 'Order $number rescheduled.';
  }

  @override
  String get mrpDismissed => 'Proposal dismissed.';

  @override
  String get mrpChooseSupplier => 'Choose a supplier';

  @override
  String get mrpNoSupplier => 'This product has no preferred supplier.';

  @override
  String get mrpStatusOpen => 'Open';

  @override
  String get mrpStatusConverted => 'Converted';

  @override
  String get mrpStatusDismissed => 'Dismissed';

  @override
  String get mrpStatusAll => 'All';

  @override
  String get mrpStatusSuperseded => 'Replaced';

  @override
  String get mrpLoadMore => 'Show more';

  @override
  String mrpPegSales(String number) {
    return 'Order $number';
  }

  @override
  String mrpPegProduction(String number) {
    return 'Production order $number';
  }

  @override
  String mrpPegPlanned(String number) {
    return 'For building $number';
  }

  @override
  String mrpPegPurchase(String number) {
    return 'Purchase order $number';
  }

  @override
  String get productSafetyStock => 'Safety stock';

  @override
  String get productOrderMultiple => 'Order multiple';

  @override
  String mrpLastRun(String number) {
    return 'Last run: $number';
  }

  @override
  String get mrpForecasts => 'Demand forecasts';

  @override
  String get mrpForecastsHelp =>
      'How many of a product you expect to sell in a period. Confirmed orders due in the period are taken off; the planning counts with the rest, needed on the first day of the period. Components follow by themselves.';

  @override
  String get mrpForecastNew => 'New forecast';

  @override
  String get mrpForecastEmpty => 'No forecasts yet.';

  @override
  String get mrpForecastPast => 'Also past periods';

  @override
  String get mrpForecastMonths => 'Per month';

  @override
  String get mrpForecastWeeks => 'Per week';

  @override
  String get mrpForecastFirst => 'First period';

  @override
  String get mrpForecastCount => 'Number of periods';

  @override
  String get mrpForecastQuantity => 'Expected per period';

  @override
  String mrpForecastSold(String quantity) {
    return 'Ordered: $quantity';
  }

  @override
  String mrpForecastRemaining(String quantity) {
    return 'Still expected: $quantity';
  }

  @override
  String mrpForecastInvalid(int max) {
    return 'Choose a product, a quantity above 0 and 1 to $max periods.';
  }

  @override
  String get mrpForecastInvalidQuantity => 'Enter a quantity above 0.';

  @override
  String mrpPegForecast(String period) {
    return 'Forecast $period';
  }

  @override
  String get mrpAutomatic => 'Automatic planning';

  @override
  String get mrpAutomaticHelp =>
      'The planning is then run by itself at these times. Open proposals for products where something changed are replaced; the first run of a day replaces all of them. Nothing is ordered.';

  @override
  String get mrpAutomaticActive => 'Plan automatically';

  @override
  String get mrpAutomaticDays => 'Days';

  @override
  String mrpAutomaticTimes(String zone) {
    return 'Times ($zone)';
  }

  @override
  String get mrpAutomaticAddTime => 'Add a time';

  @override
  String get mrpAutomaticAhead => 'How far ahead';

  @override
  String get mrpAutomaticInvalid => 'Choose at least one day and one time.';

  @override
  String mrpAutomaticNext(String when) {
    return 'Next automatic run: $when';
  }

  @override
  String mrpAutomaticFailed(String when, String error) {
    return 'The automatic run of $when failed: $error';
  }

  @override
  String mrpLastRunAutomatic(String number, String when) {
    return 'Last run: $number (automatic, $when)';
  }

  @override
  String get mrpNoRun => 'No planning has been run yet.';

  @override
  String get productionBoardTitle => 'Work-centre board';

  @override
  String get productionBoardLate => 'Late operations';

  @override
  String get productionBoardNoLate => 'Nothing is late.';

  @override
  String productionBoardUtilisation(String percent) {
    return '$percent% loaded';
  }

  @override
  String get productionBoardMoved => 'Operation moved.';

  @override
  String get productionBoardConfirmTitle => 'Move with conflicts?';

  @override
  String get productionBoardConfirmBody => 'This move has errors:';

  @override
  String get productionBoardMoveAnyway => 'Move anyway';

  @override
  String get productionBoardRefusedTitle => 'This operation cannot be moved';

  @override
  String get productionSlotFind => 'Find a free slot';

  @override
  String productionSlotNotBefore(String day) {
    return 'Not before $day';
  }

  @override
  String get productionSlotHelp =>
      'The first free days on the work centres of the same division, around the work that is planned there.';

  @override
  String get productionSlotMove => 'Move here';

  @override
  String get productionSlotCurrent => 'Planned here now';

  @override
  String get productionSlotNone =>
      'No slot was found on these work centres within two years.';

  @override
  String get productionQueue => 'Order of work';

  @override
  String get productionQueueHelp =>
      'Drag the work that starts on this day into the order in which it is to be done.';

  @override
  String get productionQueueEmpty => 'Nothing is planned here in this week.';

  @override
  String productionQueueSince(String day) {
    return 'since $day';
  }

  @override
  String get productionConflictInactiveWorkCentre =>
      'The work centre is not active.';

  @override
  String get productionConflictOperationStarted =>
      'The operation has started and cannot be moved.';

  @override
  String productionConflictOnClosure(String day) {
    return 'The work centre does not work on $day.';
  }

  @override
  String productionConflictOverload(String day) {
    return '$day would be overloaded.';
  }

  @override
  String productionConflictBeforePredecessor(String day) {
    return 'It would start before the previous operation ends ($day).';
  }

  @override
  String productionConflictAfterSuccessor(String day) {
    return 'It would end after the next operation starts ($day).';
  }

  @override
  String productionConflictLaterThanReady(String day) {
    return 'It would end after the planned-ready date ($day).';
  }

  @override
  String get productionCapacityEarlier => 'Earlier';

  @override
  String get productionCapacityLater => 'Later';

  @override
  String get productionCapacityToday => 'Today';

  @override
  String productionWorkCentreUnits(String count) {
    return '$count units';
  }

  @override
  String get productionOperations => 'Operations';

  @override
  String get productionOperationPending => 'Not started';

  @override
  String get productionOperationDone => 'Done';

  @override
  String get productionOperationSkipped => 'Skipped';

  @override
  String get productionOperationStart => 'Start operation';

  @override
  String get productionOperationFinish => 'Finish operation';

  @override
  String get productionOperationReopen => 'Reopen operation';

  @override
  String get productionOperationMove => 'Move operation';

  @override
  String get productionOperationMinutes => 'Minutes worked';

  @override
  String get productionOperationPlanned => 'Planned';

  @override
  String get productionOperationWorked => 'Worked';

  @override
  String productionOperationBy(String name) {
    return 'by $name';
  }

  @override
  String get productionScheduleAgain => 'Schedule again';

  @override
  String get productionStartFrom => 'Start from';

  @override
  String productionBehindSchedule(String date) {
    return 'Behind schedule: the last operation is planned for $date, after the planned-ready date.';
  }

  @override
  String get productionBehindScheduleShort => 'Behind schedule';

  @override
  String productionUseScheduledEnd(String date) {
    return 'Use $date as planned-ready date';
  }

  @override
  String get productionRemark => 'Production remark (internal)';

  @override
  String get productionSubOrders => 'Subassembly orders';

  @override
  String productionSubassemblyOf(String number) {
    return 'Subassembly of $number';
  }

  @override
  String get productionCost => 'Cost';

  @override
  String get productionCostPlanned => 'Planned';

  @override
  String get productionCostActual => 'Actual';

  @override
  String get productionCostMaterial => 'Material';

  @override
  String get productionCostLabour => 'Labour';

  @override
  String get productionCostIncomplete => 'Some costs are missing and left out.';

  @override
  String productionOperationsOpenWarning(String count) {
    return '$count operations are still open. Fill in the minutes worked to finish them; leave the field empty to skip one.';
  }

  @override
  String get productionAutoRelease =>
      'Also release the subassemblies that stock does not cover';

  @override
  String get productionRouting => 'Routing';

  @override
  String get productionRoutingNone =>
      'No routing: production orders for this product have no operations.';

  @override
  String get productionRoutingAddOperation => 'Add operation';

  @override
  String get productionRoutingOperation => 'Operation';

  @override
  String get productionRoutingSetup => 'Setup (min)';

  @override
  String get productionRoutingRun => 'Run per unit (min)';

  @override
  String get productionRoutingNoWorkCentres =>
      'Add work centres first (Production, work centres).';

  @override
  String get productionCostRollup => 'Cost roll-up';

  @override
  String get productionCostRollupHint =>
      'Material at standard cost and labour at the work centres\' cost per hour, through every level.';

  @override
  String get productionCostPerUnit => 'Cost per unit';

  @override
  String productionCostGapProduct(String code) {
    return 'No standard cost: $code';
  }

  @override
  String productionCostGapWorkCentre(String code) {
    return 'No cost per hour: $code';
  }

  @override
  String get productionCostCalculate => 'Calculate';

  @override
  String get productionOperationMinutesInvalid =>
      'Enter the minutes as a whole number.';

  @override
  String get productionRoutingLoadFailed =>
      'The routing could not be loaded, so it cannot be changed now.';

  @override
  String get productionRoutingChangedWhileSaving =>
      'The routing changed while it was being saved. Save again to include the latest changes.';

  @override
  String get shortcutBack => 'Back';

  @override
  String get shortcutCreate => 'Create';

  @override
  String get shortcutHome => 'Home';

  @override
  String get shortcutDiscard => 'Discard changes';

  @override
  String get shortcutSave => 'Save';

  @override
  String get shortcutNextPage => 'Load more';

  @override
  String get shortcutSearch => 'Search';

  @override
  String get shortcutNewTodo => 'New to-do';

  @override
  String get shortcutKbSearch => 'Search articles';

  @override
  String get shortcutKbShare => 'Share article';

  @override
  String get shortcutPalette => 'Command palette';

  @override
  String get shortcutHelp => 'Keyboard shortcuts';

  @override
  String shortcutMenuItem(int n) {
    return 'Menu item $n';
  }

  @override
  String shortcutHint(String keys) {
    return 'Shortcut: $keys';
  }

  @override
  String get shortcutConfirm => 'Confirm';

  @override
  String get shortcutCancel => 'Cancel or leave';

  @override
  String get shortcutFind => 'Find';

  @override
  String get shortcutAddLine => 'Add line';

  @override
  String get shortcutHelpStandard => 'Standard keys';

  @override
  String get shortcutHelpNavigation => 'Navigation';

  @override
  String shortcutHelpAltKeys(String modifier) {
    return 'Hold $modifier to see a key on every button; press it to use the button.';
  }

  @override
  String get shortcutHelpEnter =>
      'Enter moves to the next field. Up and Down move between rows, Ctrl with an arrow jumps to the far end.';

  @override
  String get moduleTodo => 'To-do';

  @override
  String get todoTitle => 'To-dos';

  @override
  String get todoAdd => 'Add to-do';

  @override
  String get todoAddSub => 'Add sub-item';

  @override
  String get todoWhat => 'What needs doing?';

  @override
  String get todoNotes => 'Notes';

  @override
  String get todoDueDate => 'Due date';

  @override
  String get todoSetDue => 'Set due date';

  @override
  String get todoClearDue => 'Clear due date';

  @override
  String todoDue(String date) {
    return 'Due $date';
  }

  @override
  String get todoOverdue => 'Overdue';

  @override
  String get todoFilterOpen => 'Open';

  @override
  String get todoFilterDone => 'Done';

  @override
  String get todoFilterAll => 'All';

  @override
  String get todoEmpty => 'Nothing to do. Add your first to-do.';

  @override
  String get todoEmptyDone => 'No finished to-dos.';

  @override
  String get todoComplete => 'Mark as done';

  @override
  String get todoReopen => 'Reopen';

  @override
  String todoDeleteConfirm(String title) {
    return 'Delete \"$title\"? Its sub-items are deleted too.';
  }

  @override
  String get todoCompleteAllTitle => 'Complete the sub-items too?';

  @override
  String todoCompleteAllBody(String title) {
    return '\"$title\" still has open sub-items. Completing it marks them as done too.';
  }

  @override
  String get todoCompleteAll => 'Complete all';

  @override
  String get todoLinkedItem => 'Linked item';

  @override
  String todoFromOwner(String name) {
    return 'From $name';
  }

  @override
  String todoSubProgress(int done, int total) {
    return '$done of $total sub-items done';
  }

  @override
  String get todoReorder => 'Drag to reorder';

  @override
  String get changeProduct => 'Change product';

  @override
  String changeProductOf(String product) {
    return 'New main product for $product';
  }

  @override
  String get changeProductNew => 'New product';

  @override
  String changeProductNetNote(String product) {
    return '$product has a net price: the line discount was cleared.';
  }

  @override
  String changeProductOnRequestNote(String product) {
    return '$product is priced on request: enter the price before sending.';
  }

  @override
  String optionsNotApplicable(int count, String product) {
    return '$count option(s) do not apply to $product: remove them.';
  }

  @override
  String removeNamedLine(String code) {
    return 'Remove $code';
  }

  @override
  String optionNotOffered(String product) {
    return 'Not offered with $product';
  }

  @override
  String sentWithNotApplicable(int count) {
    return 'Sent with $count option(s) that do not apply to their main product.';
  }

  @override
  String get tabCustomer => 'Customer';

  @override
  String get todoAdded => 'To-do added';

  @override
  String get todoLinkToScreen => 'Link to current screen';

  @override
  String get todoLinkNotAvailable => 'This screen has no record to link to.';

  @override
  String get todoOpenLink => 'Open the linked record';

  @override
  String get todoRemoveLink => 'Remove link from my to-dos';

  @override
  String get recordNotFound =>
      'This record was not found. It may have been deleted, or you may not have access to it.';

  @override
  String get todoForObject => 'To-dos for this record';

  @override
  String todoForObjectCount(int count) {
    return 'To-dos for this record ($count open)';
  }

  @override
  String get todoForObjectEmpty => 'No open to-dos for this record.';

  @override
  String get todoEmailReminders => 'E-mail reminders';

  @override
  String get csvExportCsv => 'Export as CSV';

  @override
  String get csvExportXlsx => 'Export as Excel (XLSX)';

  @override
  String get csvExportOds => 'Export as OpenDocument (ODS)';

  @override
  String get adminImport => 'Import';

  @override
  String get impNew => 'New import';

  @override
  String get impHistory => 'History';

  @override
  String get impStepFile => 'File';

  @override
  String get impStepWhat => 'What and where';

  @override
  String get impStepColumns => 'Columns';

  @override
  String get impStepCheck => 'Check';

  @override
  String get impStepApply => 'Import';

  @override
  String get impFileHelp =>
      'CSV, Excel (XLSX) or OpenDocument (ODS) file, up to 50 MiB. The file is stored for a week.';

  @override
  String get impChooseFile => 'Choose file';

  @override
  String get impChooseOther => 'Choose another file';

  @override
  String get impUploading => 'Uploading...';

  @override
  String get impFileTooLarge => 'The file is larger than the limit of 50 MiB.';

  @override
  String impFileFormatSize(String format, String size) {
    return 'Format: $format, size: $size';
  }

  @override
  String get impEntity => 'What do you import?';

  @override
  String get impNoEntities =>
      'You need the permission to write an entity, for example customers or products, to import it here.';

  @override
  String get impSheet => 'Sheet';

  @override
  String get impPreview => 'Preview';

  @override
  String impRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count data rows',
      one: '1 data row',
    );
    return '$_temp0';
  }

  @override
  String impFirstRows(int count) {
    return 'The first $count rows are shown.';
  }

  @override
  String get impNoHeader => 'The file has no header row.';

  @override
  String get impColFile => 'File column';

  @override
  String get impColSample => 'Example';

  @override
  String get impColField => 'Field';

  @override
  String get impIgnore => 'Ignore';

  @override
  String get impRequiredNew => 'Required for new records';

  @override
  String get impKeyBadge => 'Key';

  @override
  String impKeyMissing(String field) {
    return 'Key field without a column or fixed value: $field. Rows are matched on it: choose a file column, or add a fixed value below.';
  }

  @override
  String impDuplicateField(String field) {
    return 'The field $field is chosen for more than one column.';
  }

  @override
  String impUnmapped(String fields) {
    return 'Fields without a column: $fields';
  }

  @override
  String impUnmappedRequired(String fields) {
    return 'Needed to create new records: $fields';
  }

  @override
  String get impAllMapped => 'Every field has a column.';

  @override
  String get impFixedValues => 'Fixed values';

  @override
  String get impFixedHelp =>
      'A fixed value fills a field in every row, read like a cell of the file (a date as 2027-01-01).';

  @override
  String get impAddFixed => 'Add fixed value';

  @override
  String get impFixedValue => 'Value';

  @override
  String impRemoveFixed(String field) {
    return 'Remove the fixed value of $field';
  }

  @override
  String impWaitStep(int step) {
    return 'Finish step $step first.';
  }

  @override
  String impWaitKeys(String fields) {
    return 'Missing for the key: $fields (choose a column or add a fixed value).';
  }

  @override
  String get impWaitCheck => 'Run the check in step 4 first.';

  @override
  String get impFixedDateHint => 'YYYY-MM-DD, or pick a date';

  @override
  String get impFixedDateInvalid => 'Enter a date as YYYY-MM-DD.';

  @override
  String get impPickDate => 'Pick a date';

  @override
  String get impSkipRows => 'Skip rows';

  @override
  String get impSkipHelp =>
      'Rows where any condition holds are left out of the check and the import.';

  @override
  String get impAddCondition => 'Add condition';

  @override
  String get impConditionColumn => 'File column';

  @override
  String get impConditionOp => 'Condition';

  @override
  String get impOpEquals => 'is';

  @override
  String get impOpNotEquals => 'is not';

  @override
  String get impOpEmpty => 'is empty';

  @override
  String get impOpNotEmpty => 'is not empty';

  @override
  String impRemoveCondition(String column) {
    return 'Remove the condition on $column';
  }

  @override
  String impConditionColumnMissing(String column) {
    return 'The file has no column $column here: remove this condition before the check.';
  }

  @override
  String get impDuplicateKeys => 'Duplicate keys';

  @override
  String get impDuplicateKeysHelp =>
      'What to do when several rows have the same key.';

  @override
  String get impDupError => 'Report as error';

  @override
  String get impDupFirst => 'Use the first row';

  @override
  String get impDupLast => 'Use the last row';

  @override
  String get impSkippedRows => 'Rows skipped';

  @override
  String impNeedOneOf(String fields) {
    return 'Needed to create new records: one of $fields (a column or a fixed value)';
  }

  @override
  String get impZonesTruncated =>
      'The file has more than 500 different zone codes: only the first 500 were compared, and the check reports any others that do not exist.';

  @override
  String get impEntityZonePrices => 'Prices per zone';

  @override
  String get impEntityPriceListItems =>
      'Price list items (positions and group titles)';

  @override
  String get impEntityStockOpeningBalances => 'Stock opening balances';

  @override
  String get impEntityLotOpeningBalances => 'Lot-tracked opening balances';

  @override
  String get impEntityOpenHelpdeskTickets => 'Open Helpdesk tickets';

  @override
  String get impEntityOpenQuotations => 'Open quotations';

  @override
  String get impEntityOpenSalesOrders => 'Open sales orders';

  @override
  String get impEntitySerialOpeningBalances =>
      'Serial-tracked opening balances';

  @override
  String get impEntityExchangeRates => 'Exchange rates';

  @override
  String get impExtRefsHint =>
      'This kind of record keeps the ids of another system: map the old id to external_id and give external_source a fixed value that names the system (for example legacy). Later imports find the records by these ids only when Match rows on is set to External id.';

  @override
  String get impExtSourceMissing =>
      'external_id needs external_source: map a column to it or give it a fixed value.';

  @override
  String get impMatchOn => 'Match rows on';

  @override
  String get impMatchOnKey => 'Key';

  @override
  String get impMatchOnExternalId => 'External id';

  @override
  String get impMatchOnHelp =>
      'A row whose external id is already known updates that record, even when its code in the file differs (the record keeps its own code). Other rows are matched on the key and get the id.';

  @override
  String get extRefsTitle => 'External references';

  @override
  String extRefsDelete(String id) {
    return 'Remove reference $id';
  }

  @override
  String extRefsDeleteConfirm(String id, String source) {
    return 'Remove the reference $id ($source)? Imports will no longer find this record by it.';
  }

  @override
  String get extRefsDeleted => 'Reference removed';

  @override
  String get impQueuedNote =>
      'Waiting for the background worker: files over 5 MB or 20,000 rows are checked and imported there, smaller ones right away.';

  @override
  String get impNoWorker =>
      'No background worker is running, so this job will not start until one does.';

  @override
  String impZonesMissing(String codes) {
    return 'Price zones in the file that do not exist yet: $codes. Rows with them fail the check.';
  }

  @override
  String get impZonesCreate => 'Create price zones…';

  @override
  String get impZonesNoPermission =>
      'Someone with the right to change prices can create them under Administration → Price zones.';

  @override
  String get impZonesDialogTitle => 'Create price zones';

  @override
  String get impZonesNameColumn => 'Names from column';

  @override
  String get impZonesNoNameColumn => 'None: type the names';

  @override
  String impZonesCreated(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count price zones created',
      one: '1 price zone created',
    );
    return '$_temp0';
  }

  @override
  String get impMappingsMenu => 'Saved mappings';

  @override
  String get impNoMappings => 'No saved mappings for this entity yet.';

  @override
  String get impSaveMapping => 'Save mapping';

  @override
  String get impMappingName => 'Name of the mapping';

  @override
  String get impOverwriteTitle => 'Replace the mapping?';

  @override
  String impOverwriteBody(String name) {
    return 'A mapping named $name already exists. Replace it with the current one?';
  }

  @override
  String get impOverwriteAction => 'Replace';

  @override
  String impMappingSaved(String name) {
    return 'Mapping $name saved';
  }

  @override
  String impDeleteMapping(String name) {
    return 'Delete mapping $name';
  }

  @override
  String impDeleteMappingConfirm(String name) {
    return 'Delete the saved mapping $name?';
  }

  @override
  String impMappingDeleted(String name) {
    return 'Mapping $name deleted';
  }

  @override
  String impProposalSaved(String name) {
    return 'Columns taken from the saved mapping $name.';
  }

  @override
  String get impProposalByName =>
      'Columns paired with fields of the same name. Check them before you continue.';

  @override
  String get impRunCheck => 'Check the file';

  @override
  String get impChecking => 'Checking the file...';

  @override
  String get impBackgroundNote =>
      'Large files run in the background. You can leave this page: the job appears in the history.';

  @override
  String get impOutdated =>
      'The file, entity, sheet or columns changed after this check. Run the check again.';

  @override
  String get impCheckClean =>
      'No problems found. Nothing has been imported yet.';

  @override
  String get impStatusQueued => 'Queued';

  @override
  String get impStatusRunning => 'Running';

  @override
  String get impStatusDone => 'Done';

  @override
  String impStatusDoneErrors(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Done with $count errors',
      one: 'Done with 1 error',
    );
    return '$_temp0';
  }

  @override
  String get impStatusFailed => 'Failed';

  @override
  String get impStatusCancelled => 'Cancelled';

  @override
  String get impPhaseReading => 'Reading the file';

  @override
  String get impPhaseValidating => 'Validating the rows';

  @override
  String get impPhaseWriting => 'Writing the records';

  @override
  String impProgress(int done, int total) {
    return '$done of $total rows';
  }

  @override
  String get impCancelJob => 'Cancel job';

  @override
  String get impDownloadErrors => 'Download error report';

  @override
  String impErrorsTotal(int shown, int total) {
    return 'Showing the first $shown of $total problems. The error report lists the same problems. A file with very many problems lists only the first ones: fix these and check again.';
  }

  @override
  String get impApplyHint =>
      'Importing is possible after a check without problems.';

  @override
  String get impApplyAction => 'Import now';

  @override
  String impApplyConfirmTitle(String entity) {
    return 'Import $entity?';
  }

  @override
  String impApplyConfirmBody(int created, int updated) {
    return '$created will be created and $updated updated. This changes data.';
  }

  @override
  String get impImportAnother => 'Import another file';

  @override
  String get impHistoryEmpty => 'No imports yet.';

  @override
  String get impDryRun => 'Check only';

  @override
  String get impApplied => 'Imported';

  @override
  String impCountsPlanned(int created, int updated, int unchanged) {
    return '$created to create, $updated to update, $unchanged unchanged';
  }

  @override
  String impCountsDone(int created, int updated, int unchanged) {
    return '$created created, $updated updated, $unchanged unchanged';
  }

  @override
  String impJobBy(String name) {
    return 'By $name';
  }

  @override
  String get impJobDetails => 'Import details';

  @override
  String get impJobMessage => 'Message';

  @override
  String impJobSheet(String sheet) {
    return 'Sheet $sheet';
  }

  @override
  String get impRefresh => 'Refresh';

  @override
  String get actionSendEmail => 'Send e-mail';

  @override
  String get mailRecipient => 'Recipient';

  @override
  String get mailRecipientCustomer => 'The customer';

  @override
  String get mailRecipientAssignee => 'The assignee';

  @override
  String get mailRecipientTeam => 'A team';

  @override
  String get mailRecipientAddress => 'A fixed address';

  @override
  String get mailAddress => 'E-mail address';

  @override
  String get mailBody => 'Message';

  @override
  String get mailPeriodHours => 'At most one mail per ticket in (hours)';

  @override
  String get mailPeriodInvalid => 'The period must be a whole number of hours.';

  @override
  String mailPlaceholdersHint(String placeholders) {
    return 'Placeholders: $placeholders';
  }

  @override
  String actionSendEmailSummary(String recipient, String subject) {
    return '$recipient: $subject';
  }

  @override
  String get slaNotices => 'Customer notices';

  @override
  String get slaNoticesHelp =>
      'Send the customer an acknowledgement with the ticket number and the target response time when a request arrives by e-mail or the portal, and optionally a notice when the first response time has run out (only during business hours). The most specific rule wins: team and priority, then team, then priority, then all. Nothing is sent without a rule. Mails are in the customer\'s language.';

  @override
  String get slaNoticesNone => 'No notices are sent to customers.';

  @override
  String get slaNoticesAllTeams => 'All teams';

  @override
  String get slaNoticesAllPriorities => 'All priorities';

  @override
  String get slaNoticeAck => 'Acknowledgement';

  @override
  String get slaNoticeBreach => 'Late notice';

  @override
  String get slaNoticesAdd => 'Add a rule';

  @override
  String get rsTitle => 'Scheduled report mails';

  @override
  String get rsOpen => 'Scheduled mails';

  @override
  String get rsHelp =>
      'Mail a saved report, a helpdesk report or a financial report on a schedule, as a file, to colleagues and other addresses. Each mail is built with the permissions of the schedule\'s owner at the time it is sent.';

  @override
  String get rsNew => 'New schedule';

  @override
  String get rsEdit => 'Schedule';

  @override
  String get rsEmpty => 'No reports are scheduled.';

  @override
  String get rsSource => 'Kind of report';

  @override
  String get rsSourceCustom => 'Saved report';

  @override
  String get rsSourceHelpdesk => 'Helpdesk report';

  @override
  String get rsReport => 'Report';

  @override
  String get rsTable => 'Table';

  @override
  String get rsPeriod => 'Period';

  @override
  String get rsPeriodYesterday => 'Yesterday';

  @override
  String get rsPeriodLast7 => 'The last 7 days';

  @override
  String get rsPeriodLastWeek => 'Last week (Monday to Sunday)';

  @override
  String get rsPeriodLast30 => 'The last 30 days';

  @override
  String get rsPeriodLastMonth => 'Last calendar month';

  @override
  String get rsFrequency => 'Frequency';

  @override
  String get rsDaily => 'Daily';

  @override
  String get rsWeekly => 'Weekly';

  @override
  String get rsMonthly => 'Monthly';

  @override
  String get rsWeekday => 'Weekday';

  @override
  String get rsDayOfMonth => 'Day of the month (1-28)';

  @override
  String get rsTime => 'Time (HH:MM)';

  @override
  String get rsFormat => 'Format';

  @override
  String get rsColleagues => 'Colleagues';

  @override
  String get rsAddresses => 'Other e-mail addresses (separated by commas)';

  @override
  String get rsMon => 'Monday';

  @override
  String get rsTue => 'Tuesday';

  @override
  String get rsWed => 'Wednesday';

  @override
  String get rsThu => 'Thursday';

  @override
  String get rsFri => 'Friday';

  @override
  String get rsSat => 'Saturday';

  @override
  String get rsSun => 'Sunday';

  @override
  String rsSummary(String when, String format, int recipients) {
    return '$when · $format · $recipients recipients';
  }

  @override
  String rsNextRun(String when) {
    return 'Next mail: $when';
  }

  @override
  String rsLastSent(String when) {
    return 'Last run: queued $when';
  }

  @override
  String rsLastFailed(String when, String reason) {
    return 'Last run failed ($when): $reason';
  }

  @override
  String get rsSendNow => 'Send now';

  @override
  String rsQueued(int count) {
    return '$count mails queued.';
  }

  @override
  String get rsPaused => 'Paused';

  @override
  String get rsNeedsRecipient => 'Choose at least one recipient.';

  @override
  String get powerVoltageMin => 'Min voltage (V)';

  @override
  String get powerVoltageMax => 'Max voltage (V)';

  @override
  String get powerBoundsHint =>
      'Optional voltage range. Leave both empty to use the nominal voltage ± tolerance.';

  @override
  String get powerBoundsIncomplete =>
      'Enter both the minimum and the maximum voltage, or neither.';

  @override
  String get powerBoundsInvalid =>
      'Voltage bounds must be whole numbers from 1 to 100000.';

  @override
  String get powerBoundsOrder =>
      'The minimum voltage must not exceed the maximum.';

  @override
  String get powerBoundsNominal =>
      'The nominal voltage must lie within the minimum and maximum.';

  @override
  String get suitabilityTab => 'Suitability';

  @override
  String get suitabilityHelp =>
      'What this product is suitable for. Empty fields are not stored.';

  @override
  String get suitabilityEmpty =>
      'No product attributes are defined yet. An administrator can add them under Administration, Attributes.';

  @override
  String get attrMin => 'Min';

  @override
  String get attrMax => 'Max';

  @override
  String get attrEnterNumber => 'Enter a number.';

  @override
  String get attrRangeIncomplete =>
      'Enter both the minimum and the maximum, or neither.';

  @override
  String get attrRangeOrder => 'The minimum must not exceed the maximum.';

  @override
  String get attrNotInOptions => 'Choose one of the listed options.';

  @override
  String get adminAttributes => 'Attributes';

  @override
  String get attrDefsTitle => 'Attribute definitions';

  @override
  String get attrDefsEmpty => 'No attribute definitions yet.';

  @override
  String get newAttrDef => 'New attribute';

  @override
  String get editAttrDef => 'Edit attribute';

  @override
  String get attrKey => 'Key';

  @override
  String get attrLabel => 'Label';

  @override
  String get attrScope => 'Scope';

  @override
  String get attrKindNumber => 'Number';

  @override
  String get attrKindRange => 'Range';

  @override
  String get attrKindSelect => 'Select';

  @override
  String get attrKindText => 'Text';

  @override
  String get attrKindBoolean => 'Yes/No';

  @override
  String get attrOptions => 'Options';

  @override
  String get attrOptionValue => 'Value';

  @override
  String get attrOptionLabel => 'Option label';

  @override
  String get attrAddOption => 'Add option';

  @override
  String get attrKeyInvalid =>
      'The key must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters.';

  @override
  String get attrLabelRequired => 'A label is required.';

  @override
  String get attrSelectNeedsOptions => 'A select needs at least one option.';

  @override
  String get attrOptionBlank => 'Every option needs a value and a label.';

  @override
  String get attrOptionDuplicate => 'Option values must be unique.';

  @override
  String attrDefDeleteConfirm(String key) {
    return 'Delete attribute $key? If it is in use, deactivate it instead.';
  }

  @override
  String get attrDefDeleted => 'Attribute deleted.';

  @override
  String get baselineTitle => 'Site baseline';

  @override
  String get baselineEmpty =>
      'Nothing recorded yet. Add the clock dials and bells at the site so suitable products can be found.';

  @override
  String get baselineAdd => 'Add item';

  @override
  String get baselineNewItem => 'New baseline item';

  @override
  String get baselineEditItem => 'Edit baseline item';

  @override
  String get baselineParent => 'Placed under';

  @override
  String get baselineTopLevel => 'Top level';

  @override
  String get baselineNoTypes =>
      'No baseline item types are available. An administrator can add them under Administration, Baseline types.';

  @override
  String get baselineNoFields => 'This type has no attributes defined.';

  @override
  String get baselineTypeRequired => 'Choose an item type.';

  @override
  String get baselineParentRequired => 'Choose the item to place this under.';

  @override
  String get baselineQuantityInvalid =>
      'Quantity must be a whole number of at least 1.';

  @override
  String baselineQty(int count) {
    return 'Qty $count';
  }

  @override
  String baselineDeleteConfirm(String name) {
    return 'Delete $name?';
  }

  @override
  String get baselineDeleted => 'Item deleted.';

  @override
  String get adminBaselineTypes => 'Baseline types';

  @override
  String get baselineTypesTitle => 'Baseline item types';

  @override
  String get baselineTypesEmpty => 'No baseline item types yet.';

  @override
  String get newBaselineType => 'New baseline type';

  @override
  String get editBaselineType => 'Edit baseline type';

  @override
  String get baselineTypeParents => 'Allowed parent types';

  @override
  String get baselineTypeTopLevel => 'Can stand at the top level';

  @override
  String get baselineTypeCodeInvalid =>
      'The code must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters.';

  @override
  String get baselineTypeCodeReserved =>
      'The code product is reserved for the product attributes; choose another code.';

  @override
  String get baselineTypeNameRequired => 'A name is required.';

  @override
  String get baselineTypePlacement =>
      'Choose at least one parent type or allow the top level, or items of this type could never be placed.';

  @override
  String baselineTypeDeleteConfirm(String code) {
    return 'Delete type $code? If it is in use, deactivate it instead.';
  }

  @override
  String get baselineTypeDeleted => 'Baseline type deleted.';

  @override
  String get attrScopeProduct => 'Product';

  @override
  String get matchesTitle => 'Product matches';

  @override
  String get matchesEmpty => 'No products to show.';

  @override
  String matchesShowing(int shown, int total) {
    return 'Showing $shown of $total products';
  }

  @override
  String get matchesSuggest => 'Suggest products';

  @override
  String matchesForItem(String name) {
    return 'Products for $name';
  }

  @override
  String get matchesSuitable => 'Suitable';

  @override
  String get matchesUnknown => 'Unknown';

  @override
  String get matchesUnsuitable => 'Not suitable';

  @override
  String get matchesNoReason => 'Could not be judged.';

  @override
  String baselineUnknownSet(String label) {
    return '$label: unknown — set';
  }

  @override
  String get baselineImportTower => 'Import from tower configurator';

  @override
  String get baselineImportTitle => 'Import preview';

  @override
  String baselineImportCreates(int groups, int bells, int dials) {
    return 'Creates $groups bell group(s), $bells bell(s) and $dials clock dial(s).';
  }

  @override
  String baselineImportReplaces(int count) {
    return 'This replaces $count item(s) from a previous import of the same source; items entered by hand are kept.';
  }

  @override
  String get baselineImportFresh => 'There is no previous import to replace.';

  @override
  String get baselineImportWarnings => 'Warnings';

  @override
  String baselineImportWarning(String bell, String field, String message) {
    return '$bell, $field: $message';
  }

  @override
  String get baselineImportUnmapped =>
      'Fields not mapped (kept with the imported item)';

  @override
  String baselineImportUnmappedRow(String field, int count) {
    return '$field ($count)';
  }

  @override
  String get baselineImportConfirm => 'Import';

  @override
  String get baselineImportDone => 'Baseline imported.';

  @override
  String get baselineImportBadFile => 'This file is not valid JSON.';

  @override
  String get baselineImportReadFailed => 'The file could not be read.';

  @override
  String get baselineImported => 'imported';

  @override
  String get plTitle => 'Price lists';

  @override
  String get plNew => 'New price list';

  @override
  String get plEdit => 'Edit price list';

  @override
  String get plNone => 'No price lists yet.';

  @override
  String plDeleteConfirm(String code) {
    return 'Delete price list $code with its groups and items? Products and prices are not affected.';
  }

  @override
  String get plDeleted => 'Price list deleted';

  @override
  String get plShowLogo => 'Print the company logo';

  @override
  String get plImportSettings => 'Import';

  @override
  String get plImportSettingsHelp =>
      'How an import of price list items reads positions and group titles.';

  @override
  String get plImportLevels => 'Group levels in a position';

  @override
  String get plImportTitles => 'When rows give a group different titles';

  @override
  String get plImportTitlesLowest => 'The row with the lowest position wins';

  @override
  String get plImportTitlesFirst => 'The first row of the file wins';

  @override
  String get plImportTitlesError => 'Report an error';

  @override
  String get plImportShort => 'A position with fewer group levels';

  @override
  String get plImportShortShallower => 'Put the item in the group it names';

  @override
  String get plImportShortError => 'Report an error';

  @override
  String plProductCount(int count) {
    return '$count products';
  }

  @override
  String get plOpen => 'Edit layout';

  @override
  String get plBack => 'Price lists';

  @override
  String get plGroups => 'Groups';

  @override
  String get plAddGroup => 'Add group';

  @override
  String get plAddSubgroup => 'Add subgroup';

  @override
  String get plGroupTitle => 'Group title';

  @override
  String get plGroupTitleRequired => 'Enter a title in at least one language.';

  @override
  String get plPageBreak => 'Page break before';

  @override
  String get plShowTitle => 'Print title';

  @override
  String get plGapMm => 'Gap (mm)';

  @override
  String get plGapInvalid => 'The gap must be a number from 0 to 50.';

  @override
  String get plIndent => 'Make subgroup of the group above';

  @override
  String get plOutdent => 'Move up one level';

  @override
  String get plDepthMax => 'Groups can be nested at most four levels deep.';

  @override
  String plDeleteGroupConfirm(String title) {
    return 'Delete group \"$title\"? Only empty groups can be deleted.';
  }

  @override
  String get plNoGroups => 'Add a group first, then add products to it.';

  @override
  String get plTitleHidden => 'title not printed';

  @override
  String get plItems => 'Products';

  @override
  String get plAddProduct => 'Add product';

  @override
  String get plSortKey => 'Sort key';

  @override
  String get plSortKeyInvalid =>
      'Use dotted letters and digits, for example 2.10.3.';

  @override
  String get plGroup => 'Group';

  @override
  String get plPriceOnRequest => 'Price on request';

  @override
  String get plNet => 'Net';

  @override
  String get plIndicative => 'Indicative';

  @override
  String get plHidden => 'Hidden';

  @override
  String get plDescriptionOverride => 'Description (replaces the product name)';

  @override
  String get plNoItems => 'No products in this list yet.';

  @override
  String get plNotPrintedNote =>
      'Hidden products, and products without a zone price that are not \"price on request\", are not printed.';

  @override
  String get plNotPrinted => 'not printed';

  @override
  String get plGenerate => 'Generate';

  @override
  String get plGeneratePdf => 'PDF';

  @override
  String get plGenerateXlsx => 'Excel';

  @override
  String get adminCompany => 'Company';

  @override
  String get logoTitle => 'Company logo';

  @override
  String get logoHint =>
      'PNG, JPEG or SVG, at most 512 KB. Printed in the header of price lists.';

  @override
  String get logoNone => 'No logo uploaded.';

  @override
  String get logoChoose => 'Choose file';

  @override
  String get logoRemove => 'Remove logo';

  @override
  String get logoRemoveConfirm => 'Remove the company logo?';

  @override
  String get logoTooBig => 'The file is larger than 512 KB.';

  @override
  String get logoBadType => 'Only PNG, JPEG or SVG files are accepted.';

  @override
  String get logoSaved => 'Logo saved';

  @override
  String get logoRemoved => 'Logo removed';

  @override
  String get open => 'Open';

  @override
  String fileSavedTo(String path) {
    return 'Saved to $path';
  }

  @override
  String get plZones => 'Zones and languages';

  @override
  String get plZonesHint =>
      'The list is published for these zones, in this order, each in its own languages. The first language of a zone is its default.';

  @override
  String get plNoZones =>
      'No zones yet. Add a zone to be able to generate files.';

  @override
  String get plAddZone => 'Add zone';

  @override
  String get plExports => 'Export profiles';

  @override
  String get plExportsHint =>
      'Each profile is one file per zone and language, with the chapters you choose. The whole list is always generated as well.';

  @override
  String get plNoExports => 'No export profiles yet.';

  @override
  String get plAddExport => 'Add profile';

  @override
  String get plEditExport => 'Edit export profile';

  @override
  String get plPerChapter => 'One profile per chapter';

  @override
  String get plPerLevelTitle => 'One profile per level';

  @override
  String get plPerLevelHint =>
      'Choose the level of the groups that each get a profile (level 1 = top level). Groups that already have a profile of their own are skipped.';

  @override
  String plLevelN(int n) {
    return 'Level $n';
  }

  @override
  String get plWholeList => 'Whole list';

  @override
  String plExportDeleteConfirm(String name) {
    return 'Delete export profile \"$name\"?';
  }

  @override
  String get plExportCodeLength => 'The code can have at most 32 characters.';

  @override
  String get plChapters => 'Chapters';

  @override
  String get plChaptersHint =>
      'Tick the groups in this file, at any level. Everything below a ticked group is included automatically. None ticked means the whole list.';

  @override
  String get plFileName => 'File name template (optional)';

  @override
  String plFileNameHint(String placeholders) {
    return 'Placeholders: $placeholders. Without a template the profile name is used.';
  }

  @override
  String get plGroupInUseTitle => 'Group is in use';

  @override
  String plGenSummary(int written, int total) {
    return '$written of $total files saved';
  }

  @override
  String plGenTargetFolder(String folder) {
    return 'Folder: $folder';
  }

  @override
  String get plGenSentToBrowser =>
      'The files were handed to the browser or the share sheet.';

  @override
  String get plGenDownloads => 'Folder: Downloads';

  @override
  String get plGenChooseFolder => 'Choose folder';

  @override
  String get plGenNothing =>
      'Nothing to generate: add zones and chapters first.';

  @override
  String plGenProgress(int current, int total, String file) {
    return 'File $current of $total: $file';
  }

  @override
  String get plGenOpenFolder => 'Open folder';

  @override
  String get plGenBack => 'Back to the plan';

  @override
  String get vatRegimeDomesticReverseCharge =>
      'Domestic reverse charge (construction)';

  @override
  String get vatRegimeOverride => 'VAT regime override';

  @override
  String get vatRegimeAuto => 'Automatic (default)';

  @override
  String get domesticReverseChargeNotice =>
      'VAT reverse charge — work on immovable property';

  @override
  String get buildingConstructionYear => 'Building construction year';

  @override
  String get buildingConstructionYearHint =>
      'Optional (800–2200) for renovation VAT rules';

  @override
  String get buildingConstructionYearError =>
      'Enter a year between 800 and 2200';

  @override
  String get vatCategory => 'VAT category';

  @override
  String get vatCategoryStandard => 'Standard';

  @override
  String get vatCategoryIntermediate => 'Intermediate';

  @override
  String get vatCategoryReduced => 'Reduced';

  @override
  String get vatCategoryZero => 'Zero rate';

  @override
  String get vatCategoryConstruction => 'Construction (renovation)';

  @override
  String get vatRateOverride => 'Custom VAT rate override (%)';

  @override
  String get vatRateOverrideHint =>
      'Leave empty to use the company\'s country default';

  @override
  String get adminVatRates => 'VAT rates';

  @override
  String get vatRatesTitle => 'Country VAT rates';

  @override
  String get vatRateAdd => 'Add VAT rate';

  @override
  String get vatRateEdit => 'Edit VAT rate';

  @override
  String get vatRateCountry => 'Country code';

  @override
  String get vatRateCategory => 'Category';

  @override
  String get vatRatePercent => 'Rate (%)';

  @override
  String get vatRateMinBuildingAge => 'Min. building age (years)';

  @override
  String get vatRateStartDate => 'Start date (YYYY-MM-DD)';

  @override
  String get vatRateEndDate => 'End date (optional)';

  @override
  String get vatRateNotes => 'Notes';

  @override
  String get vatRateClosePrevious => 'Close previous open rule automatically';

  @override
  String get vatRateOverlapError =>
      'Dates overlap an existing rule for this country and category';

  @override
  String vatRateDeleteConfirm(String country, String category) {
    return 'Delete VAT rate rule for $country ($category)?';
  }

  @override
  String get vatRateOngoing => 'Ongoing';

  @override
  String get reloadRecord => 'Reload';

  @override
  String recordUpdatedBy(String name) {
    return 'Updated by $name. Reload to see the latest changes.';
  }

  @override
  String get recordConflictMessage =>
      'Someone else saved changes to this record. Reload to see their changes before saving again.';

  @override
  String ticketLiveChange(String kind, String name) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'note': '$name added a message.',
      'escalated': '$name escalated this ticket.',
      'delegated': '$name handed this ticket over.',
      'tag': '$name changed the tags.',
      'timeEntry': '$name logged time.',
      'merge': '$name merged tickets.',
      'split': '$name split this ticket.',
      'attachment': '$name added an attachment.',
      'checklist': '$name changed the checklist.',
      'links': '$name changed the linked tickets.',
      'other': '$name changed this ticket.',
    });
    return '$_temp0';
  }

  @override
  String ticketLiveUnsaved(String name) {
    return '$name changed this ticket while you have unsaved edits. Compare before you save.';
  }

  @override
  String ticketLiveMerged(String name) {
    return '$name changed this ticket. Their changes were merged into your form.';
  }

  @override
  String get ticketMergeSomeone => 'Someone';

  @override
  String get linksTitle => 'Linked tickets';

  @override
  String get linksNone => 'No linked tickets.';

  @override
  String get linksAdd => 'Add link…';

  @override
  String get linksAddAction => 'Link';

  @override
  String get linksParent => 'Part of the bundle of';

  @override
  String get linksChildren => 'Bundle';

  @override
  String linksBundleProgress(int open, int total) {
    return '$open of $total still open';
  }

  @override
  String get linksRelated => 'Related';

  @override
  String get linksDuplicateOf => 'Duplicate of';

  @override
  String get linksDuplicates => 'Duplicates';

  @override
  String get linksMerged => 'Merged';

  @override
  String get linksRemove => 'Remove link';

  @override
  String get linksSearch => 'Search tickets';

  @override
  String get linksNoMatches => 'No tickets found.';

  @override
  String get linksRelationChild => 'Add the other ticket to this bundle';

  @override
  String get linksRelationParent => 'Join the bundle of the other ticket';

  @override
  String get linksRelationRelated => 'Related to the other ticket';

  @override
  String get linksRelationDuplicateOf =>
      'This ticket is a duplicate of the other';

  @override
  String get linksRelationDuplicatedBy =>
      'The other ticket is a duplicate of this one';

  @override
  String get bundleFilter => 'Bundled tickets';

  @override
  String get bundleCloseTitle => 'Close bundle parent';

  @override
  String get bundleCloseHelp =>
      'Close only the parent, or preview which child tickets can also be closed.';

  @override
  String get bundleCloseParentOnly => 'Close parent only';

  @override
  String get bundleCloseSelected => 'Close parent and selected tickets';

  @override
  String get bundleParentClosed => 'Parent ticket closed.';

  @override
  String get bundleUpdate => 'Update bundle…';

  @override
  String get bundleUpdateTitle => 'Update the bundle';

  @override
  String get bundleUpdateHelp =>
      'Send the same reply, note or status to every ticket in the bundle. You see what would happen first; nothing changes until you apply.';

  @override
  String get bundleActionReply => 'Reply to the customers';

  @override
  String get bundleActionNote => 'Internal note';

  @override
  String get bundleActionStatus => 'Change status';

  @override
  String get bundleStatusAfter => 'Status afterwards';

  @override
  String get bundleStatusUnchanged => 'Unchanged';

  @override
  String get bundlePreview => 'Preview';

  @override
  String get bundleEdit => 'Edit';

  @override
  String bundleApply(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Apply to $count tickets',
      one: 'Apply to 1 ticket',
    );
    return '$_temp0';
  }

  @override
  String bundleDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tickets updated.',
      one: '1 ticket updated.',
    );
    return '$_temp0';
  }

  @override
  String get bundleOutcomeWouldApply => 'Will be updated';

  @override
  String get bundleOutcomeApplied => 'Updated';

  @override
  String get bundleOutcomeSkipped => 'Left out';

  @override
  String get bundleOutcomeFailed => 'Refused';

  @override
  String bundleRecipient(String email) {
    return 'to $email';
  }

  @override
  String get ticketMergeCompare => 'Compare';

  @override
  String get ticketMergeTitle => 'Your changes and theirs';

  @override
  String ticketMergeIntro(String name) {
    return '$name saved changes to fields you also edited. Choose which value to keep for each.';
  }

  @override
  String get ticketMergeMine => 'Mine';

  @override
  String ticketMergeTheirs(String name) {
    return '$name\'s';
  }

  @override
  String get ticketMergeApply => 'Apply';

  @override
  String get ticketMergeEmpty => '(empty)';

  @override
  String ticketMergeTakenOver(String fields) {
    return 'Also taken over from their change: $fields';
  }

  @override
  String get checklistTitle => 'Checklist';

  @override
  String checklistProgress(int done, int total) {
    return '$done/$total';
  }

  @override
  String get checklistAddItem => 'Add checklist item';

  @override
  String get checklistApplyTemplate => 'Apply template';

  @override
  String get checklistNoTemplates => 'No checklist templates available';

  @override
  String get checklistEmpty => 'No checklist items yet';

  @override
  String get checklistTemplatesTitle => 'Checklist templates';

  @override
  String get checklistTemplateNew => 'New checklist template';

  @override
  String get checklistTemplateName => 'Template name';

  @override
  String get checklistTemplateItemsHint => 'Items (one per line)';

  @override
  String get teamRequireChecklistDone =>
      'Require checklist done before closing';

  @override
  String get ticketCloseBlockedChecklist =>
      'Complete all checklist items before closing this ticket';

  @override
  String get automationActionApplyChecklist => 'Apply checklist';

  @override
  String get automationTemplateLabel => 'Checklist template';

  @override
  String get answerUnavailable => 'Unavailable';

  @override
  String get themeMenu => 'Theme';

  @override
  String get themeSystem => 'System';

  @override
  String get themeLight => 'Light';

  @override
  String get themeDark => 'Dark';

  @override
  String get appSwitcherTitle => 'Applications';

  @override
  String get appSwitcherTooltip => 'Switch application';

  @override
  String get breadcrumbLabel => 'Breadcrumbs';

  @override
  String get appGroupSales => 'Sales';

  @override
  String get appGroupService => 'Service';

  @override
  String get appGroupOperations => 'Operations';

  @override
  String get appGroupMasterData => 'Master data';

  @override
  String get appGroupBackOffice => 'Back office';

  @override
  String get appGroupInsight => 'Insight';

  @override
  String globalSearchTooltip(String shortcut) {
    return 'Search ($shortcut)';
  }

  @override
  String get globalSearchHint => 'Search records and sections';

  @override
  String get globalSearchGoTo => 'Go to';

  @override
  String get globalSearchStart =>
      'Type to search customers, orders, tickets and more.';

  @override
  String globalSearchEmpty(String query) {
    return 'No results for \"$query\"';
  }

  @override
  String globalSearchFailed(String entity) {
    return '$entity could not be searched';
  }

  @override
  String get globalSearchSuppliers => 'Suppliers';

  @override
  String get globalSearchSupplierInvoices => 'Supplier invoices';

  @override
  String get notificationsTooltip => 'Notifications';

  @override
  String get notificationsEmpty => 'Nothing needs your attention';

  @override
  String notificationsOverdueTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count overdue to-dos',
      one: '1 overdue to-do',
    );
    return '$_temp0';
  }

  @override
  String notificationsOpenTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count open to-dos',
      one: '1 open to-do',
    );
    return '$_temp0';
  }

  @override
  String notificationsTodosDueToday(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count due today',
      one: '1 due today',
    );
    return '$_temp0';
  }

  @override
  String get notificationsWorkerDown => 'The background worker is down';

  @override
  String get notificationsWorkerNeverSeen =>
      'The background worker has never reported';

  @override
  String get notificationsWorkerSubtitle => 'Mail is neither sent nor fetched';

  @override
  String get listColumns => 'Columns';

  @override
  String get listResetLayout => 'Reset layout';

  @override
  String listSortBy(String column) {
    return 'Sort by $column';
  }

  @override
  String get listSortedAscending => 'sorted ascending';

  @override
  String get listSortedDescending => 'sorted descending';

  @override
  String get listNotSorted => 'not sorted';

  @override
  String listResizeColumn(String column) {
    return 'Resize column $column';
  }

  @override
  String get listSelectAll => 'Select all loaded rows';

  @override
  String listSelectRow(String name) {
    return 'Select $name';
  }

  @override
  String listSelectedCount(int count) {
    return '$count selected';
  }

  @override
  String get listClearSelection => 'Clear selection';

  @override
  String get listConfirm => 'Confirm';

  @override
  String get listFilters => 'Filters';

  @override
  String get listClearFilters => 'Clear filters';

  @override
  String get listOr => 'or';

  @override
  String listRemoveFilter(String filter) {
    return 'Remove filter $filter';
  }

  @override
  String listFiltersActive(int count) {
    return '$count active';
  }

  @override
  String get listFavourites => 'Favourites';

  @override
  String get listSaveFavourite => 'Save current view as favourite';

  @override
  String get listFavouriteName => 'Favourite name';

  @override
  String get listNoFavourites => 'No favourites yet';

  @override
  String listDeleteFavourite(String name) {
    return 'Delete favourite $name';
  }

  @override
  String listApplyFavourite(String name) {
    return 'Apply favourite $name';
  }

  @override
  String get formChooseFromList => 'Choose an entry from the list';

  @override
  String get formClearValue => 'Clear';

  @override
  String formOpenRecord(String name) {
    return 'Open $name';
  }

  @override
  String formStatusCurrent(String status) {
    return 'Status: $status';
  }

  @override
  String get formUnsavedChanges => 'Unsaved changes';

  @override
  String get chatterTitle => 'Chatter';

  @override
  String get chatterNoteHint => 'Write a note…';

  @override
  String get chatterPost => 'Post';

  @override
  String get chatterEmpty => 'No messages yet.';

  @override
  String get chatterEdited => 'edited';

  @override
  String get chatterEditNote => 'Edit';

  @override
  String get chatterDeleteNote => 'Delete';

  @override
  String get chatterSaveNote => 'Save';

  @override
  String get chatterLoadOlder => 'Show older';

  @override
  String get chatterFollow => 'Follow';

  @override
  String get chatterFollowing => 'Following';

  @override
  String chatterFollowers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count followers',
      one: '1 follower',
      zero: 'No followers',
    );
    return '$_temp0';
  }

  @override
  String get chatterActivities => 'Activities';

  @override
  String get chatterSchedule => 'Schedule activity';

  @override
  String get chatterKindTodo => 'To do';

  @override
  String get chatterKindCall => 'Call';

  @override
  String get chatterKindEmail => 'E-mail';

  @override
  String get chatterKindMeeting => 'Meeting';

  @override
  String get chatterSummary => 'Summary';

  @override
  String get chatterAssignee => 'Assigned to';

  @override
  String get chatterDueDate => 'Due';

  @override
  String get chatterNote => 'Note';

  @override
  String get chatterMarkDone => 'Mark done';

  @override
  String get chatterDoneNote => 'What came of it? (optional)';

  @override
  String get chatterOverdue => 'Overdue';

  @override
  String chatterDueOn(String date) {
    return 'Due $date';
  }

  @override
  String get chatterSystemActor => 'System';

  @override
  String chatterChanged(String who, String field, String from, String to) {
    return '$who changed $field: $from → $to';
  }

  @override
  String chatterActivityDone(String who, String kind, String summary) {
    return '$who completed $kind: $summary';
  }

  @override
  String get chatterFieldName => 'Name';

  @override
  String get chatterFieldVatNumber => 'VAT number';

  @override
  String get chatterFieldVatRegime => 'VAT regime';

  @override
  String get chatterFieldEmail => 'E-mail';

  @override
  String get chatterFieldPhone => 'Phone';

  @override
  String get chatterFieldLanguage => 'Language';

  @override
  String get chatterFieldActive => 'Active';

  @override
  String get chatterFieldDiscount => 'Discount %';

  @override
  String get chatterFieldStatus => 'Status';

  @override
  String get chatterFieldStage => 'Stage';

  @override
  String get chatterFieldRevision => 'Revision';

  @override
  String get chatterFieldOrderSent => 'Order sent';

  @override
  String get chatterFieldOrderConfirmed => 'Order confirmed';

  @override
  String get chatterLoadFailed => 'The messages could not be loaded.';

  @override
  String get chatterRetry => 'Retry';

  @override
  String notificationsChatterUnread(int count, String label) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count new messages on $label',
      one: '1 new message on $label',
    );
    return '$_temp0';
  }

  @override
  String notificationsActivityDue(String kind, String summary) {
    return '$kind: $summary';
  }

  @override
  String get kanbanMoveTo => 'Move to…';

  @override
  String kanbanMoveToColumn(String column) {
    return 'Move to $column';
  }

  @override
  String get kanbanEmpty => 'Nothing here';

  @override
  String kanbanMore(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Show $count more',
      one: 'Show 1 more',
    );
    return '$_temp0';
  }

  @override
  String get kanbanColumnFailed => 'This column could not be loaded.';

  @override
  String kanbanAdd(String column) {
    return 'Add to $column';
  }

  @override
  String get kanbanViewList => 'List';

  @override
  String get kanbanViewBoard => 'Board';

  @override
  String get kanbanLostCancelled =>
      'Moved back: a reason is needed to mark an opportunity as lost.';

  @override
  String get ticketsBoardCloseTitle => 'Close this ticket?';

  @override
  String ticketsBoardCloseBody(String number) {
    return 'Closing $number can send the customer a satisfaction survey, which cannot be taken back.';
  }

  @override
  String get ticketsBoardClose => 'Close ticket';

  @override
  String get documentLibrary => 'Documents';

  @override
  String get documentNew => 'New document';

  @override
  String get documentTitle => 'Document title';

  @override
  String get documentMemo => 'Technical memo';

  @override
  String get documentPresentation => 'Product presentation';

  @override
  String get documentKeywords => 'Keywords (comma separated)';

  @override
  String get documentProductCodes => 'Product codes (comma separated)';

  @override
  String get documentUpload => 'Upload PDF';

  @override
  String get documentPublish => 'Publish revision';

  @override
  String get documentShareInHelpdesk => 'Allow in customer replies';

  @override
  String documentRevision(int revision) {
    return 'Revision $revision';
  }

  @override
  String get documentDraft => 'Draft';

  @override
  String get documentDownload => 'Download PDF';

  @override
  String get documentPreview => 'Preview PDF';

  @override
  String get attachFromDocuments => 'Attach from Documents';

  @override
  String get noLibraryPdfs => 'No published PDFs found.';

  @override
  String get libraryLanguageUnavailable =>
      'No PDF in the ticket language. Choose an available language.';

  @override
  String get mailMerge => 'Mail merge';

  @override
  String get mergeRevision => 'Published revision';

  @override
  String get mergeSavePreview => 'Save and preview';

  @override
  String get mergePreviewStale => 'Save to refresh the preview.';

  @override
  String get mergeAudience => 'Audience preview';

  @override
  String get mergeSelectContact => 'Select a contact';

  @override
  String get mergeMissingAddress => 'Missing email address';

  @override
  String get mergeMissingTranslation =>
      'Missing subject or message translation';

  @override
  String get mergeMissingPdf => 'Missing PDF in this language';

  @override
  String get mergeDuplicateAddress => 'Duplicate email address';

  @override
  String get mergeConfirm => 'Confirm mailing';

  @override
  String mergeConfirmBody(int count) {
    return 'Queue one email for each of the $count eligible recipients in this preview?';
  }

  @override
  String get mergeQueue => 'Queue mailing';

  @override
  String get mergeHistory => 'Delivery history';

  @override
  String get mergeRefresh => 'Refresh status';

  @override
  String get mergeQueued => 'Queued';

  @override
  String get mergeSent => 'Sent';

  @override
  String get mergeFailed => 'Failed';

  @override
  String get mergeOptedOut => 'Unsubscribed from mailings';

  @override
  String get mergeOptOuts => 'Unsubscribed addresses';

  @override
  String get mergeOptOutsHelp =>
      'These addresses receive no mailings from this company. Add an address when someone asks not to be mailed; remove it only when they ask to receive mailings again.';

  @override
  String get mergeOptOutsEmpty => 'No unsubscribed addresses.';

  @override
  String get mergeOptOutViaLink => 'Via the unsubscribe link';

  @override
  String mergeOptOutViaStaff(String name) {
    return 'Added by $name';
  }

  @override
  String get mergeUnsubscribeFooter =>
      'Every email ends with an unsubscribe link in the recipient\'s language.';

  @override
  String get unsubscribeTitle => 'Unsubscribe from mailings';

  @override
  String unsubscribeQuestion(String company, String email) {
    return 'Stop receiving mailings from $company at $email?';
  }

  @override
  String get unsubscribeAction => 'Unsubscribe';

  @override
  String get unsubscribeDone =>
      'You have been unsubscribed. You will no longer receive these mailings.';

  @override
  String get unsubscribeAlready => 'This address is already unsubscribed.';

  @override
  String get unsubscribeInvalid => 'This unsubscribe link is not valid.';

  @override
  String get productMedia => 'Pictures & videos';

  @override
  String get addPictureOrVideo => 'Add pictures or videos';

  @override
  String get noMedia => 'No pictures or videos yet.';

  @override
  String get makeDefault => 'Make default';

  @override
  String get defaultMedia => 'Default';

  @override
  String get tutAttributesTitle => 'Custom product properties';

  @override
  String get tutAttributesSummary =>
      'Define company-specific product attributes in Admin and fill them in on a product.';

  @override
  String get tutAttributesNeedsTitle => 'Tutorial controller required';

  @override
  String get tutAttributesNeedsBody =>
      'This chapter records technical properties on PLC-BASE (Standard PLC). Create PLC-BASE in Chapter 2 (PLCs, parallel licensing & network) or use Assist to create it now.';

  @override
  String get tutAttributesIntroTitle => 'Why generic product properties';

  @override
  String get tutAttributesIntroBody =>
      'Every company has properties specific to its own product lines—such as relay counts, FET counts, digital inputs, or 4-20 mA analog inputs, RS-485 ports, I2C bus, or licensed outputs—that are irrelevant to other companies. Instead of hard-coding columns, an administrator defines them once under Admin → Attributes, and they immediately appear on every product.';

  @override
  String get tutAttributesOpenAdminTitle => 'Open Admin → Attributes';

  @override
  String get tutAttributesOpenAdminBody =>
      'Open Admin from the navigation rail and select the Attributes tab.';

  @override
  String get tutAttributesRelaysTitle => 'Define the relay count property';

  @override
  String get tutAttributesRelaysBody =>
      'Click New attribute and create a Number property with key relay_count, label Relays, type Number, and scope Product.';

  @override
  String get tutAttributesRelaysHint =>
      'Keys use snake_case (lowercase letters, digits, and underscores) so configurators and match rules can reference them reliably.';

  @override
  String get tutAttributesFetsTitle => 'Define the FET count property';

  @override
  String get tutAttributesFetsBody =>
      'Click New attribute and create a Number property with key fet_count, label FETs, type Number, and scope Product.';

  @override
  String get tutAttributesDigitalInputsTitle =>
      'Define the digital inputs property';

  @override
  String get tutAttributesDigitalInputsBody =>
      'Click New attribute and create a Number property with key digital_inputs, label Digital inputs, type Number, and scope Product.';

  @override
  String get tutAttributesOpenControllerTitle => 'Open the Controller product';

  @override
  String get tutAttributesOpenControllerBody =>
      'Open Products and select PLC-BASE (Controller).';

  @override
  String get tutAttributesSuitabilityTabTitle => 'Open the Suitability tab';

  @override
  String get tutAttributesSuitabilityTabBody =>
      'Switch to the Suitability tab. Every active Product-scope attribute you defined in Admin now appears here as a typed input.';

  @override
  String get tutAttributesFillPropertiesTitle =>
      'Record the controller properties';

  @override
  String get tutAttributesFillPropertiesBody =>
      'Fill in the fields for keys relay_count = 4, fet_count = 6, digital_inputs = 8, and analog_4_20ma_inputs = 2, rs485_ports = 2, i2c_bus = Yes, licensed_outputs_tier = 10 (if a displayed label differs, use the existing field with that key), then click Save.';

  @override
  String get tutAttributesFillPropertiesHint =>
      'Leave any property blank if it does not apply to a given product; only filled values are saved.';

  @override
  String get tutAttributesDoneTitle => 'Company-specific properties saved';

  @override
  String get tutAttributesDoneBody =>
      'PLC-BASE now stores typed, validated properties specific to your product line. Configurator formulas can read them with product(code).attr(\'relay_count\') and CRM match rules can check them without changing the database schema.';

  @override
  String get tutDeliveringTitle => 'Delivering and invoicing';

  @override
  String get tutDeliveringSummary =>
      'Hats: warehouse and accountant. Reserve the conveyors, ship them to Brightwheel and invoice what was shipped.';

  @override
  String get tutDeliveringNeedsTitle => 'Chapter 12 first';

  @override
  String get tutDeliveringNeedsBody =>
      'This chapter needs Brightwheel\'s order from chapter 12, with customer reference TUT-PO-1 and fully produced, and could not find it. Finish chapter 12 first.';

  @override
  String get tutDeliveringOpenOrderTitle => 'Back to Brightwheel\'s order';

  @override
  String get tutDeliveringOpenOrderBody =>
      'Ten conveyors are built and waiting in the warehouse. Open the order: its status says that it is ready for shipping.';

  @override
  String get tutDeliveringReserveTitle => 'Reserve the stock';

  @override
  String get tutDeliveringReserveBody =>
      'Under Stock availability you see what is on hand and what is still free. Press Reserve: from now on these ten conveyors are kept for Brightwheel, and nobody can promise them to another customer.';

  @override
  String get tutDeliveringReserveHint =>
      'A delivery proposes what was reserved for the order. Without a reservation its picking list is empty.';

  @override
  String get tutDeliveringPlanTitle => 'Plan the delivery';

  @override
  String get tutDeliveringPlanBody =>
      'Under Deliveries, press New delivery. It opens a delivery note with the address of the customer and a picking list: what to take, how many, and from which location.';

  @override
  String get tutDeliveringShipTitle => 'Ship it';

  @override
  String get tutDeliveringShipBody =>
      'Check the picking list, and press Ship. The conveyors leave the stock, the reservation is used up, and the order becomes shipped.';

  @override
  String get tutDeliveringShipHint =>
      'A carrier and a tracking number are optional. A mistake in the quantity is corrected here, before you ship.';

  @override
  String get tutDeliveringTurnoverTitle =>
      'One question before the first invoice';

  @override
  String get tutDeliveringTurnoverBody =>
      'Customers can get a rebate on what they buy in a year. So every product has to say whether it counts. Open CONV-BELT-1M, press Edit, set Counts toward rebate turnover to Yes, and save.';

  @override
  String get tutDeliveringTurnoverHint =>
      'You set this once per product. An invoice with a product that does not say it cannot be posted.';

  @override
  String get tutDeliveringDraftTitle => 'Draft the invoice';

  @override
  String get tutDeliveringDraftBody =>
      'In Finance, choose Customer invoices and press New customer invoice. Pick the shipped delivery of Brightwheel, and press Save draft. The lines and prices come from the delivery and the order.';

  @override
  String get tutDeliveringDraftHint =>
      'Type Brightwheel in the Shipped delivery box to find it. You invoice what was shipped, not what was ordered.';

  @override
  String get tutDeliveringPostTitle => 'Post the invoice';

  @override
  String get tutDeliveringPostBody =>
      'Open the draft in the list, check it, and press Post document. It gets its number and a payment reference: the customer puts that on the payment, and you will need it in chapter 17.';

  @override
  String get tutDeliveringPostHint =>
      'A posted invoice can no longer be changed. A mistake is corrected with a credit note.';

  @override
  String get tutDeliveringDoneTitle => 'What you learned';

  @override
  String get tutDeliveringDoneBody =>
      'Reserving keeps the goods for one customer, a delivery takes them out of the stock, and the invoice follows what was shipped. Next: starting the books.';

  @override
  String get tutBooksTitle => 'Starting the books';

  @override
  String get tutBooksSummary =>
      'Hat: accountant. Set up a chart of accounts, let documents post by themselves, and read the entry of your invoice.';

  @override
  String get tutBooksNeedsTitle => 'Chapter 15 first';

  @override
  String get tutBooksNeedsBody =>
      'This chapter needs the posted invoice to Brightwheel from chapter 15 and could not find it. Finish chapter 15 first.';

  @override
  String get tutBooksOpenTitle => 'Open Accounting';

  @override
  String get tutBooksOpenBody =>
      'You bought, produced, shipped and invoiced. The ledger puts all of that in euros. It is still empty: open Accounting, under Back office.';

  @override
  String get tutBooksSetupTitle => 'Set up the accounts';

  @override
  String get tutBooksSetupBody =>
      'Choose Posting and press Set up accounting. You get a chart of accounts, the journals, and for every kind of transaction the account it goes to.';

  @override
  String get tutBooksSetupHint =>
      'This is a generic start. In your own company, let your accountant check the accounts before you use them.';

  @override
  String get tutBooksAutomaticTitle => 'Let documents post by themselves';

  @override
  String get tutBooksAutomaticBody =>
      'Switch on Automatic posting. From now on an invoice, a goods receipt or a delivery makes its own entry, and nobody has to type it over.';

  @override
  String get tutBooksEarlierTitle => 'Post what came before';

  @override
  String get tutBooksEarlierBody =>
      'The documents of the earlier chapters are not in the books yet. At Post earlier documents, press Post them. You first see what would be posted; press Post them again to do it.';

  @override
  String get tutBooksEarlierHint =>
      'Every document is posted on its own date. A draft or a disputed invoice is left out.';

  @override
  String get tutBooksEntryTitle => 'Open the entry of your invoice';

  @override
  String get tutBooksEntryBody =>
      'Choose Entries. There they are: the goods receipts, the supplier invoice, the delivery and your customer invoice. Open the one of the sales journal, whose number starts with SAL.';

  @override
  String get tutBooksEntryHint =>
      'The first letters are the journal: PUR for purchases, SAL for sales, STK for stock.';

  @override
  String get tutBooksReadTitle => 'Read the entry';

  @override
  String get tutBooksReadBody =>
      'Every entry has two sides that are equal. Here, debit says that Brightwheel owes you the money, and credit says that you earned it with a sale. You could not post this entry with a difference. Press Next.';

  @override
  String get tutBooksDoneTitle => 'What you learned';

  @override
  String get tutBooksDoneBody =>
      'The setup gives you the accounts, automatic posting keeps the books up to date while others do their work, and every entry leads back to its document. Next: getting paid.';

  @override
  String get tutBankTitle => 'Getting paid';

  @override
  String get tutBankSummary =>
      'Hat: accountant. Add your bank account, receive a statement, and match the payment with the invoice.';

  @override
  String get tutBankNeedsTitle => 'Chapter 16 first';

  @override
  String get tutBankNeedsBody =>
      'This chapter needs the invoice to Brightwheel in the books, and it is not there (yet). Finish chapter 16 first.';

  @override
  String get tutBankAccountTitle => 'Add your bank account';

  @override
  String get tutBankAccountBody =>
      'In Accounting, choose Bank and press Bank accounts, then New bank account. Type the IBAN BE68 5390 0754 7034 and save. The bank journal is filled in already.';

  @override
  String get tutBankAccountHint =>
      'This is an example number. A statement of an account that you did not add is refused.';

  @override
  String get tutBankStatementTitle => 'The bank sends a statement';

  @override
  String get tutBankStatementBody =>
      'Close the window with the accounts. Normally you download a statement from your bank (CODA or CAMT.053) and press Import statement. Here the button below does it for you: Brightwheel has paid.';

  @override
  String get tutBankStatementAction => 'Simulate bank statement';

  @override
  String get tutBankConfirmTitle => 'Confirm the match';

  @override
  String get tutBankConfirmBody =>
      'Open the statement under Bank. The payment carries the reference of your invoice and its exact amount, so TradoCraft is certain what it is for. Press Confirm 1 certain.';

  @override
  String get tutBankConfirmHint =>
      'Nothing is booked until a person confirms it. When the reference is missing, you match the payment yourself.';

  @override
  String get tutBankPaidTitle => 'The invoice is paid';

  @override
  String get tutBankPaidBody =>
      'In Finance, look at Customer invoices again. The invoice of Brightwheel now says paid. Nobody marked it by hand: it follows from the payment. Press Next.';

  @override
  String get tutBankDoneTitle => 'What you learned';

  @override
  String get tutBankDoneBody =>
      'The payment reference on the invoice comes back on the statement, and that is how the two find each other. From Maya\'s first e-mail to the money in the bank, you have followed one order all the way. Next: paying suppliers.';

  @override
  String get tutPayingTitle => 'Paying suppliers';

  @override
  String get tutPayingSummary =>
      'Hat: accountant. Record your supplier\'s bank account, have it checked, and prepare a payment run for the invoices that are due.';

  @override
  String get tutPayingNeedsTitle => 'Chapters 7 and 16 first';

  @override
  String get tutPayingNeedsBody =>
      'This chapter needs the approved invoice TUT-INV-001 of Voltaic Drives in the books, and it is not there (yet). Finish chapters 7 and 16 first.';

  @override
  String get tutPayingAccountTitle => 'Where does the money go?';

  @override
  String get tutPayingAccountBody =>
      'You still have to pay Voltaic Drives for the parts. In Finance, choose Supplier bank accounts and press Add a bank account. Search for Voltaic, type the IBAN DE89 3704 0044 0532 0130 00 and save.';

  @override
  String get tutPayingAccountHint =>
      'This is an example number. Never copy a new account number from an e-mail without checking it: false invoices work exactly that way.';

  @override
  String get tutPayingAloneTitle => 'Two people, or one';

  @override
  String get tutPayingAloneBody =>
      'The account now waits for confirmation. Normally a colleague does that: whoever enters an account cannot confirm it. You are alone here, so choose Settings in Finance, switch on One person may pay alone, and save.';

  @override
  String get tutPayingAloneHint =>
      'This is only for a company with one person in finance. With two people, leave it off: it protects the company, and both of you.';

  @override
  String get tutPayingCheckTitle => 'Confirm the account';

  @override
  String get tutPayingCheckBody =>
      'Go back to Supplier bank accounts and press Confirm at Voltaic Drives. In your own company, compare the number with another source first, for example by calling a phone number you already had.';

  @override
  String get tutPayingPrepareTitle => 'Prepare the payment run';

  @override
  String get tutPayingPrepareBody =>
      'Choose Payment runs and press New payment run. The invoice of Voltaic is due 30 days after its date, so change Invoices due by to a day more than a month from now. Then press Prepare.';

  @override
  String get tutPayingPrepareHint =>
      'Every approved invoice that is due by that day is collected, less credit notes, in one transfer per supplier. The disputed invoice TUT-INV-002 stays out. No bank account to pay from? Add it first in chapter 17.';

  @override
  String get tutPayingApproveTitle => 'Approve the run';

  @override
  String get tutPayingApproveBody =>
      'Look at the supplier, the account and the amount, and press Approve. This too is normally the work of a second person.';

  @override
  String get tutPayingFileTitle => 'The file for the bank';

  @override
  String get tutPayingFileBody =>
      'In your own company you now press Make the file, and you upload that file to your bank. One file pays all suppliers at once. This is a practice environment, where TradoCraft refuses to make it, so that no exercise can ever reach a bank. Press Next.';

  @override
  String get tutPayingFileHint =>
      'When the bank has paid, the run is on your statement as one amount. Confirm it, and all its invoices are paid.';

  @override
  String get tutPayingStateTitle => 'The invoice is in payment';

  @override
  String get tutPayingStateBody =>
      'Choose Supplier invoices. TUT-INV-001 now says In payment, so a second run cannot pay it again. It says paid once you confirm the payment on the bank statement. Press Next.';

  @override
  String get tutPayingDoneTitle => 'What you learned';

  @override
  String get tutPayingDoneBody =>
      'One person enters an account and another confirms it. One person prepares a run and another approves it. That is how you pay many invoices at once, and only the right ones. Next: reading the figures.';

  @override
  String get tutFiguresTitle => 'Reading the figures';

  @override
  String get tutFiguresSummary =>
      'Hat: owner. See what you earned, what is behind an amount, what you own and owe, and where the money went.';

  @override
  String get tutFiguresNeedsTitle => 'Chapter 16 first';

  @override
  String get tutFiguresNeedsBody =>
      'This chapter reads the books, and there is no customer invoice in them (yet). Finish chapter 16 first.';

  @override
  String get tutFiguresProfitTitle => 'Did we earn anything?';

  @override
  String get tutFiguresProfitBody =>
      'In Accounting, choose Financial reports. Profit and loss is the first one you see.';

  @override
  String get tutFiguresMarginTitle => 'Read it from top to bottom';

  @override
  String get tutFiguresMarginBody =>
      'Revenue is what you invoiced to Brightwheel. Below it are the costs of the conveyors that left the warehouse. What is left is your gross margin. Press Next.';

  @override
  String get tutFiguresMarginHint =>
      'Wages, rent and electricity are not in these books yet. That is why the result looks so good.';

  @override
  String get tutFiguresBehindTitle => 'What is behind an amount?';

  @override
  String get tutFiguresBehindBody =>
      'Click the amount of account 5000, Cost of goods sold. You see the entries it is made of.';

  @override
  String get tutFiguresBehindHint =>
      'This works for every amount of an account. Every entry leads to its document, so a question about a figure always has an answer.';

  @override
  String get tutFiguresBalanceTitle => 'What do we own and owe?';

  @override
  String get tutFiguresBalanceBody =>
      'Go back to Financial reports and choose Balance sheet.';

  @override
  String get tutFiguresSidesTitle => 'Two sides, one total';

  @override
  String get tutFiguresSidesBody =>
      'On top is what the company owns, such as stock and money in the bank. Below is where that came from: the profit you made, and what you still owe Voltaic. Both sides have the same total. Press Next.';

  @override
  String get tutFiguresSidesHint =>
      'Voltaic is still there although the invoice is in payment. It goes when the bank has really paid.';

  @override
  String get tutFiguresCashTitle => 'Where did the money go?';

  @override
  String get tutFiguresCashBody =>
      'Profit is not the same as money in the bank. Choose Cash flow to see the difference.';

  @override
  String get tutFiguresMovedTitle => 'From profit to cash';

  @override
  String get tutFiguresMovedBody =>
      'It starts with your result and ends with your bank account. Stock that you bought takes money. An invoice that you have not paid yet leaves you with more of it. So a company can make a profit and still run out of money. Press Next.';

  @override
  String get tutFiguresAgedTitle => 'What must we pay, and when?';

  @override
  String get tutFiguresAgedBody =>
      'Choose Aged balances, and then Suppliers. Voltaic Drives is under Not due. If you wait too long, the amount moves to the columns on the right.';

  @override
  String get tutFiguresAgedHint =>
      'The same list for Customers shows who still has to pay you. Select a customer there to send a statement.';

  @override
  String get tutFiguresDoneTitle => 'What you learned';

  @override
  String get tutFiguresDoneBody =>
      'Profit and loss shows what you earned, the balance sheet where you stand, and the cash flow where the money went. PDF or Excel gives the same report as a file, for example for your accountant. From Maya\'s first e-mail to the figures of the company: this is the whole story. Next: daily work, starting with the scanner in the warehouse.';

  @override
  String get tutScanningTitle => 'Barcodes and counting';

  @override
  String get tutScanningSummary =>
      'Hat: warehouse. Give the conveyor a barcode, and count it with a scanner.';

  @override
  String get tutScanningNeedsTitle => 'Chapters 1 to 15 first';

  @override
  String get tutScanningNeedsBody =>
      'This chapter counts CONV-BELT-1M, and it could not find that product. Finish chapters 1 to 15 first.';

  @override
  String get tutScanningBarcodeTitle => 'Give the conveyor a barcode';

  @override
  String get tutScanningBarcodeBody =>
      'Open CONV-BELT-1M and press Edit. Under Barcodes, type 2000000000015 in Add a barcode and press Enter. Then save.';

  @override
  String get tutScanningBarcodeHint =>
      'No scanner at hand? You do not need one: a scanner types the code and presses Enter, and you can do the same. This number is meant for use inside a company. On your own products you scan the code that is on the box.';

  @override
  String get tutScanningCountTitle => 'Start a count';

  @override
  String get tutScanningCountBody =>
      'Is the stock on the screen also on the shelf? Open Stock, choose Stock counts and press New count. Choose the warehouse MAIN and, under Only one product, CONV-BELT-1M. Then press Start count.';

  @override
  String get tutScanningCountHint =>
      'Without a product you count the whole warehouse, or one location.';

  @override
  String get tutScanningScanTitle => 'Count with the scanner';

  @override
  String get tutScanningScanBody =>
      'Walk to the shelf: one conveyor fewer is standing there than the screen says. Scan every conveyor you see: type 2000000000015 in the Scan field and press Enter, once per conveyor. When Counted is one less than Expected, press Post count and confirm.';

  @override
  String get tutScanningScanHint =>
      'Rather not scan? Type the number under Counted. Nothing on the shelf? Then type 0. Do not move goods while you count: once the count is posted, what you counted is the stock.';

  @override
  String get tutScanningDoneTitle => 'What you learned';

  @override
  String get tutScanningDoneBody =>
      'A barcode finds the product, and a count puts the stock right. A scan is quicker than typing, and it does not make typing mistakes. Next: with the scanner to the shelves, for two orders at once.';

  @override
  String get tutPickingTitle => 'Picking, packing and shipping';

  @override
  String get tutPickingSummary =>
      'Hat: warehouse. Fetch the goods of two orders in one walk, pack them and send them on their way.';

  @override
  String get tutPickingOrdersTitle => 'Two orders at once';

  @override
  String get tutPickingOrdersBody =>
      'In chapter 15 you shipped one order straight away. In a busy warehouse you fetch the goods of several orders in one walk. The button below prepares two orders of spare parts: rollers for Alpha Installaties, and bearings and belts for Bêta Industrie.';

  @override
  String get tutPickingOrdersHint =>
      'The button makes the warehouse TUT with three places, puts the parts there, and reserves them for two confirmed orders. Each order gets a delivery for the carrier Demo Express.';

  @override
  String get tutPickingOrdersAction => 'Prepare two orders';

  @override
  String get tutPickingPlanTitle => 'Plan the walk';

  @override
  String get tutPickingPlanBody =>
      'Open Deliveries, press Pick lists and then Plan picking. Select the two deliveries of Demo Express, press Make pick lists, and press it again in the window. Leave One list per zone off.';

  @override
  String get tutPickingPlanHint =>
      'You need one list with both deliveries on it. Did you make another one? Open it, press Close list, and plan again.';

  @override
  String get tutPickingOpenTitle => 'Open the pick list';

  @override
  String get tutPickingOpenBody =>
      'Open the new pick list. It shows one pick at a time, in walking order: first A-01, then A-02, then B-01. On a phone or a handheld you see the same screen.';

  @override
  String get tutPickingPlaceTitle => 'Scan the place';

  @override
  String get tutPickingPlaceBody =>
      'You stand in front of A-01. Scan its label, so that TradoCraft knows you are at the right place. No scanner? Type TUT-A-01 in the scan field and press Enter.';

  @override
  String get tutPickingPlaceHint =>
      'A scanner does exactly the same: it types the code and presses Enter. If you scan another place, the screen says so.';

  @override
  String get tutPickingGoodsTitle => 'Scan the goods';

  @override
  String get tutPickingGoodsBody =>
      'Take two rollers and scan each of them: type TUT-ROLLER and press Enter, twice. After the second one the pick is confirmed, and the next one appears.';

  @override
  String get tutPickingGoodsHint =>
      'Every scan counts one piece. A wrong product is refused, so the wrong goods never end up in the box.';

  @override
  String get tutPickingButtonTitle => 'Or press the button';

  @override
  String get tutPickingButtonBody =>
      'The label of the bearings at A-02 is damaged. That happens. Count four bearings and press the big button that says they are picked.';

  @override
  String get tutPickingButtonHint =>
      'Everything can be done without scanning. A scan is safer, because it checks the place and the product.';

  @override
  String get tutPickingShortTitle => 'One belt too few';

  @override
  String get tutPickingShortBody =>
      'At B-01 you should take three drive belts, but only two are there. Press Less found, fill in 2, keep Not enough there and Deliver it later, and press Confirm.';

  @override
  String get tutPickingShortHint =>
      'With Look for it elsewhere, TradoCraft looks for the missing belt at another place and adds it to your walk. These belts are at one place only.';

  @override
  String get tutPickingPackTitle => 'Pack the first delivery';

  @override
  String get tutPickingPackBody =>
      'All goods are on your cart. Press Pack at the delivery of Alpha Installaties, the one with the rollers. Scan TUT-ROLLER, or press Rest in package 1, until both rollers are packed.';

  @override
  String get tutPickingPackHint =>
      'The first scan makes package 1. For a second box, press New package. Take me there opens the right delivery.';

  @override
  String get tutPickingWeightTitle => 'Weigh the package';

  @override
  String get tutPickingWeightBody =>
      'Press Edit at package 1, fill in the weight, for example 3.5 kg, and save.';

  @override
  String get tutPickingWeightHint =>
      'The carrier often asks for the weight and the size. The SSCC is a number that identifies one package worldwide. You can leave it empty.';

  @override
  String get tutPickingPapersTitle => 'The papers';

  @override
  String get tutPickingPapersBody =>
      'At the top right you make the packing slips and the package labels as a PDF. The slip goes in the box and the label on it. Have a look if you like, and press Next.';

  @override
  String get tutPickingShipTitle => 'Ship it';

  @override
  String get tutPickingShipBody =>
      'Everything is packed. Press Ship, fill in the tracking number of the carrier, for example DEMO-0001, and press Ship again. Now the rollers leave the stock.';

  @override
  String get tutPickingShipHint =>
      'Ship stays off while something is not packed yet, or while a package is empty.';

  @override
  String get tutPickingSecondTitle => 'Now you alone';

  @override
  String get tutPickingSecondBody =>
      'Do the same for Bêta Industrie: pack the four bearings and the two belts, and ship the delivery. Take me there opens it.';

  @override
  String get tutPickingSecondHint =>
      'Scan TUT-BEARING and TUT-BELT, or use the button that puts the rest in package 1. Both products can go in one package.';

  @override
  String get tutPickingRestTitle => 'The third belt';

  @override
  String get tutPickingRestBody =>
      'Open the order of Bêta Industrie. It is partially shipped: one belt is still to come. When you have it, New delivery plans the rest. Nothing has to be typed again. Press Next.';

  @override
  String get tutPickingRestHint =>
      'The stock still counts the missing belt at B-01, because a short pick does not correct the stock. Count the place to put it right.';

  @override
  String get tutPickingDoneTitle => 'What you learned';

  @override
  String get tutPickingDoneBody =>
      'One walk for several orders, a check at every scan, a reason when something is missing, and a delivery that contains what really was in the box. The rest stays on the order until you deliver it. Next: a meeting with Maya.';

  @override
  String get tutCalendarTitle => 'The calendar';

  @override
  String get tutCalendarSummary =>
      'Hat: helpdesk. Plan a meeting from Maya\'s ticket, at a time that suits everybody, and book a room for it.';

  @override
  String get tutCalendarNeedsTitle => 'Chapter 10 first';

  @override
  String get tutCalendarNeedsBody =>
      'This chapter plans a meeting from the ticket of Maya\'s e-mail, and it could not find that ticket. Finish chapter 10 first.';

  @override
  String get tutCalendarOpenTitle => 'Who does what, and when?';

  @override
  String get tutCalendarOpenBody =>
      'Maya wants to talk about the installation of her conveyors. Open the Calendar in the menu.';

  @override
  String get tutCalendarRoomTitle => 'A room to meet in';

  @override
  String get tutCalendarRoomBody =>
      'Press the gear, Calendar settings. Under Rooms and resources, type the name Meeting room and 8 seats, and press Add. Then save the settings.';

  @override
  String get tutCalendarRoomHint =>
      'You do this once. A van or a projector works the same way: whatever is in the list can be booked by one meeting at a time.';

  @override
  String get tutCalendarPlanTitle => 'Plan the meeting from the ticket';

  @override
  String get tutCalendarPlanBody =>
      'Open Maya\'s ticket and press the calendar button at the top. Type a title, such as Installation at Brightwheel. Press Add colleague and choose somebody. Tick the Meeting room or another room. Then press Find a time, choose one of the times and save.';

  @override
  String get tutCalendarPlanHint =>
      'Find a time looks for moments when you, your colleagues and the room are all free, within working hours. No colleagues in this environment? Add an e-mail address instead.';

  @override
  String get tutCalendarLookTitle => 'There it is';

  @override
  String get tutCalendarLookBody =>
      'Go back to the Calendar. The meeting stands on its day. Click it to see who is invited and which ticket it is about. Press Next.';

  @override
  String get tutCalendarLookHint =>
      'Not on the screen? Press the arrow for the next week, or choose Month. In real use everybody invited gets a message, unless they switched that off, and can answer Accept, Maybe or Decline.';

  @override
  String get tutCalendarMoveTitle => 'Maya calls: can it be later?';

  @override
  String get tutCalendarMoveBody =>
      'Open the meeting, press Change, choose another time with Find a time and save. In real use everybody invited gets a message about it, unless they switched that off.';

  @override
  String get tutCalendarMoveHint =>
      'You can also drag a meeting to another time: press and hold it, then move it.';

  @override
  String get tutCalendarPeopleTitle => 'Is your colleague free?';

  @override
  String get tutCalendarPeopleBody =>
      'Press Only me and tick the colleague you invited. Press Show: you now see both calendars in one. Press Next.';

  @override
  String get tutCalendarPeopleHint =>
      'Did you invite only an e-mail address? Then just press Next. You see that somebody is busy with a private meeting, but not with what. In Calendar settings you can also subscribe to this calendar on your phone.';

  @override
  String get tutCalendarDoneTitle => 'What you learned';

  @override
  String get tutCalendarDoneBody =>
      'You planned a meeting from a ticket, so everybody who reads the ticket knows about it. TradoCraft found the time and kept the room free. Next: buying at the right price.';

  @override
  String get tutOffersTitle => 'Buying at the right price';

  @override
  String get tutOffersSummary =>
      'Hat: buyer. Record what a supplier charges per quantity and from which date, and order at the price that applies.';

  @override
  String get tutOffersNeedsTitle => 'Chapter 5 first';

  @override
  String get tutOffersNeedsBody =>
      'This chapter buys from the supplier Ironbridge Frames, TUT-SUP-B, and could not find it. Finish chapter 5 first.';

  @override
  String get tutOffersProductTitle => 'A second offer for the drives';

  @override
  String get tutOffersProductBody =>
      'You buy your drives from Voltaic for 45 euros. Ironbridge now offers them too. Open Ironbridge Frames and press Add product. Choose VFD-3P-055, leave the unit price empty, and type 5 days as the lead time and 1 as the minimum order quantity. Then save.';

  @override
  String get tutOffersProductHint =>
      'The price stays empty because Ironbridge has two of them, depending on how many you buy. You enter those in the next step.';

  @override
  String get tutOffersBreaksTitle => 'The more you buy, the cheaper';

  @override
  String get tutOffersBreaksBody =>
      'At VFD-3P-055, press the calendar button, Prices by date, and then New prices from a date. Choose today. Enter 46 from quantity 1, press Add a quantity break and enter 41 from quantity 25. Then save.';

  @override
  String get tutOffersBreaksHint =>
      'Do the prices say Planned? Then they start on a later day. Add the same prices with today as the start date.';

  @override
  String get tutOffersLaterTitle => 'Next month\'s prices';

  @override
  String get tutOffersLaterBody =>
      'Ironbridge has announced new prices. Press New prices from a date again and choose a day next month. Enter 48 from quantity 1 and 43 from quantity 25, and save.';

  @override
  String get tutOffersLaterHint =>
      'These prices are Planned: they start by themselves on their day. Until then you can still change them. The old prices stay on the list, so you can always see what you paid.';

  @override
  String get tutOffersOrderTitle => 'Order at the right price';

  @override
  String get tutOffersOrderBody =>
      'Close the window, open Purchase orders and press New purchase order. Choose Ironbridge, tick VFD-3P-055 and type 25 as the quantity. The price goes from 46 to 41. Then save.';

  @override
  String get tutOffersOrderHint =>
      'With 24 drives you pay 1,104 euros, with 25 only 1,025. That one extra drive saves you money. Have the prices of next month started already? Then you see 48 and 43.';

  @override
  String get tutOffersReadTitle => 'Look at the order';

  @override
  String get tutOffersReadBody =>
      'The order has 25 drives at the price from 25 drives. TradoCraft chose the price of today for this quantity, and you did not have to look it up. Press Next.';

  @override
  String get tutOffersReadHint =>
      'From here it goes on as in chapter 6: approve, send, receive.';

  @override
  String get tutOffersDoneTitle => 'What you learned';

  @override
  String get tutOffersDoneBody =>
      'Prices change on their own day, and an order takes the one that applies. Next: a machine of your own.';

  @override
  String get tutAssetsTitle => 'A machine of your own';

  @override
  String get tutAssetsSummary =>
      'Hat: accountant. Buy a machine, make it a fixed asset, and spread its price over the years you use it.';

  @override
  String get tutAssetsNeedsTitle => 'Chapter 16 first';

  @override
  String get tutAssetsNeedsBody =>
      'This chapter needs the books of chapter 16, with automatic posting switched on. Finish chapter 16 first.';

  @override
  String get tutAssetsCategoryTitle => 'What kind of thing is it?';

  @override
  String get tutAssetsCategoryBody =>
      'You will use a machine for years, so it is no cost of one month. In Accounting, choose Fixed assets, press Asset categories and then New category. Name it Machines. Choose 1500 as Asset account, 1510 as Account of what was depreciated and 6100 as Expense account. Leave 60 months, and save.';

  @override
  String get tutAssetsCategoryHint =>
      '60 months is five years. In your own company, your accountant knows how long to count for a machine, a car or a computer. The two accounts for profit and loss are for the day you sell something.';

  @override
  String get tutAssetsInvoiceTitle => 'The invoice of the machine';

  @override
  String get tutAssetsInvoiceBody =>
      'Ironbridge Frames delivered an assembly machine. In Finance, create a supplier invoice for Ironbridge, number TUT-INV-003, leave the order empty and add one line: description Assembly machine, quantity 1, unit price 12000, and Investment goods as the Kind of purchase. Then save.';

  @override
  String get tutAssetsInvoiceHint =>
      'Why no purchase order? What you order goes into stock, and this machine is not for sale. The kind of purchase puts the machine in the right place on the VAT return.';

  @override
  String get tutAssetsApproveTitle => 'Approve it with a reason';

  @override
  String get tutAssetsApproveBody =>
      'As in chapter 7, the match fails, because there is no order to compare with. This time you know the invoice is right: press Approve and give a reason, for example machine agreed with Ironbridge.';

  @override
  String get tutAssetsApproveHint =>
      'The reason stays with the invoice, so everybody can see later who approved it and why.';

  @override
  String get tutAssetsCreateTitle => 'Make it a fixed asset';

  @override
  String get tutAssetsCreateBody =>
      'The whole 12,000 is now a cost of this month. That is not fair: the machine works for five years. Press Create asset on the line, choose Machines as the category and press Create asset.';

  @override
  String get tutAssetsCreateHint =>
      'The button is there once the invoice is approved and in the books.';

  @override
  String get tutAssetsActivateTitle => 'Activate it';

  @override
  String get tutAssetsActivateBody =>
      'The asset is a draft, so you can still check it. Is everything right? Press Activate and confirm. The 12,000 moves from your costs to what the company owns.';

  @override
  String get tutAssetsPlanTitle => 'Every month a piece';

  @override
  String get tutAssetsPlanBody =>
      'Below you see the plan: 200 a month for 60 months. The book value is what the machine is still worth in your books. Press Next.';

  @override
  String get tutAssetsPlanHint =>
      '12,000 divided by 60 is 200. The month in which it starts counts in full.';

  @override
  String get tutAssetsMonthTitle => 'Post the first month';

  @override
  String get tutAssetsMonthBody =>
      'Go back to Fixed assets and press Depreciation. It suggests the last month that is over, but the machine is new. Press the date, choose a day of this month, and then press Post.';

  @override
  String get tutAssetsMonthHint =>
      'With Post every month automatically, TradoCraft does this by itself when a month is over.';

  @override
  String get tutAssetsProfitTitle => 'What does it do to the profit?';

  @override
  String get tutAssetsProfitBody =>
      'Close the window. Choose Financial reports, and look at Profit and loss.';

  @override
  String get tutAssetsReadTitle => '200 instead of 12,000';

  @override
  String get tutAssetsReadBody =>
      'Look for account 6100, Depreciation: 200. The other 11,800 are on the balance sheet, because you still own the machine. Press Next.';

  @override
  String get tutAssetsReadHint =>
      'Next month another 200 follows, and so on, until the machine is worth nothing in the books.';

  @override
  String get tutAssetsDoneTitle => 'What you learned';

  @override
  String get tutAssetsDoneBody =>
      'What you use for years, you pay once and count in pieces. If you sell the machine one day, or it breaks down, press Sell or dispose of on the asset. Next: a plan for the money.';

  @override
  String get tutBudgetsTitle => 'A plan for the money';

  @override
  String get tutBudgetsSummary =>
      'Hat: accountant. Make a budget for the year, see an order go over it, and change the plan.';

  @override
  String get tutBudgetsNeedsTitle => 'Chapter 16 first';

  @override
  String get tutBudgetsNeedsBody =>
      'This chapter needs the books of chapter 16, with automatic posting switched on. Finish chapter 16 first.';

  @override
  String get tutBudgetsCentreTitle => 'Who spends the money?';

  @override
  String get tutBudgetsCentreBody =>
      'The workshop gets its own budget, so TradoCraft must know the workshop. In Accounting, choose Cost centres and press New cost centre or project. Choose Cost centre as the type, WORK as the code and Workshop as the name. Then save.';

  @override
  String get tutBudgetsCentreHint =>
      'A cost centre is a part of the company that spends money. A project works in the same way, but it ends one day.';

  @override
  String get tutBudgetsBudgetTitle => 'Make a budget';

  @override
  String get tutBudgetsBudgetBody =>
      'Choose Budgets and press New budget. Name it Plan, leave this year, and save.';

  @override
  String get tutBudgetsBudgetHint =>
      'A budget is what you expect to earn and spend in a year.';

  @override
  String get tutBudgetsYearTitle => 'What you know already';

  @override
  String get tutBudgetsYearBody =>
      'The machine costs 200 a month: 2,400 in a whole year. Press Add a line, choose account 6100 and type 2400 as the amount of the year. Then save.';

  @override
  String get tutBudgetsYearHint =>
      'TradoCraft spreads the amount over the twelve months. With Per period you fill in each month yourself. No chapter 24? The line works without the machine too.';

  @override
  String get tutBudgetsWorkshopTitle => 'Money for the workshop';

  @override
  String get tutBudgetsWorkshopBody =>
      'Press Add a line again. Choose account 6000, choose the cost centre Workshop, and type 500 as the amount of the year. Then save.';

  @override
  String get tutBudgetsApproveTitle => 'Approve the budget';

  @override
  String get tutBudgetsApproveBody =>
      'Is the plan right? Press Approve and confirm. From now on, the reports compare with this budget.';

  @override
  String get tutBudgetsApproveHint =>
      'An approved budget can no longer change, so everybody looks at the same plan.';

  @override
  String get tutBudgetsCompareTitle => 'Plan and reality';

  @override
  String get tutBudgetsCompareBody =>
      'Go back to Accounting, choose Financial reports, and then Budget against actual.';

  @override
  String get tutBudgetsReadTitle => '200 of 2,400';

  @override
  String get tutBudgetsReadBody =>
      'Look for account 6100: planned 2,400, booked 200. The difference is what is still to come this year. Press Next.';

  @override
  String get tutBudgetsReadHint =>
      'Accounts without a plan are in the list too, with an empty budget.';

  @override
  String get tutBudgetsOrderTitle => 'The workshop wants spare drives';

  @override
  String get tutBudgetsOrderBody =>
      'In Purchasing, open Purchase orders and press New purchase order. Choose Ironbridge, choose the cost centre Workshop, tick VFD-3P-055 and type 15 as the quantity. Then save.';

  @override
  String get tutBudgetsOrderHint =>
      'The cost centre says who the order is for. Without it, TradoCraft cannot compare the order with the budget of the workshop.';

  @override
  String get tutBudgetsWarningTitle => 'Too much for the plan';

  @override
  String get tutBudgetsWarningBody =>
      'The order says in red that the workshop goes over its budget: 500 is planned, and the order is more. You see this before you buy, not when the invoice comes. Press Next.';

  @override
  String get tutBudgetsWarningHint =>
      '15 drives at 46 are 690, so 190 too much. Has the next price of chapter 23 started already? Then it is 220.';

  @override
  String get tutBudgetsCopyTitle => 'A second plan';

  @override
  String get tutBudgetsCopyBody =>
      'The drives are really needed, so the plan must change. Open the budget Plan and press Copy. Name the copy Plan 2, leave the percentage empty, and save.';

  @override
  String get tutBudgetsCopyHint =>
      'With a percentage, all amounts go up at once. That is handy for the budget of next year.';

  @override
  String get tutBudgetsRaiseTitle => 'More for the workshop';

  @override
  String get tutBudgetsRaiseBody =>
      'Click the line of the workshop. Choose Per year, type 1000 and save.';

  @override
  String get tutBudgetsRaiseHint =>
      'The line opens with an amount per month. Per year gives you one amount again.';

  @override
  String get tutBudgetsAgainTitle => 'Approve the second plan';

  @override
  String get tutBudgetsAgainBody =>
      'Press Approve and confirm. The budget that was approved last is the one that counts.';

  @override
  String get tutBudgetsAgainHint =>
      'The first plan stays, so you can always see what you expected before.';

  @override
  String get tutBudgetsBuyTitle => 'Now it fits';

  @override
  String get tutBudgetsBuyBody =>
      'Go back to the order and press Approve. TradoCraft looks at the budget again, and asks nothing this time.';

  @override
  String get tutBudgetsDoneTitle => 'What you learned';

  @override
  String get tutBudgetsDoneBody =>
      'You make a plan, you see in time when it does not fit, and then you decide. The warning is advice: with a good reason, you can approve an order that is too expensive. Next: what do we need for a very big order?';

  @override
  String get tutPlanningTitle => 'What do we need?';

  @override
  String get tutPlanningSummary =>
      'Hat: planner. A big order comes in. Let TradoCraft work out what to build, what to buy and what must come sooner.';

  @override
  String get tutPlanningOrderTitle => 'A very big order';

  @override
  String get tutPlanningOrderBody =>
      'Brightwheel opens a second warehouse and orders 32 conveyors at once. Are there enough? And enough motors? The button below puts the order in TradoCraft.';

  @override
  String get tutPlanningOrderHint =>
      'The button makes a quotation, turns it into an order and confirms it. You did that yourself in chapters 11 and 12.';

  @override
  String get tutPlanningOrderAction => 'Take the big order';

  @override
  String get tutPlanningRunTitle => 'Let TradoCraft count';

  @override
  String get tutPlanningRunBody =>
      'Open Production and press the button Planning proposals at the top, the one with the checklist. Then press Run planning.';

  @override
  String get tutPlanningRunHint =>
      'The button is on the list of purchase orders too. 90 days means: look at everything that is needed in the next 90 days.';

  @override
  String get tutPlanningReadTitle => 'Three proposals';

  @override
  String get tutPlanningReadBody =>
      'Build 24 conveyors: 32 are ordered, and 8 are in stock or being made. Buy 13 motors: TradoCraft looks in the bill of materials and counts the parts too. And 15 drives are on their way, but they come too late. Press Next.';

  @override
  String get tutPlanningReadHint =>
      'Do you see other numbers? Then you built, bought or used something more than the story does. That is fine. A proposal is only advice: with the cross you set it aside.';

  @override
  String get tutPlanningBuildTitle => 'Build the conveyors';

  @override
  String get tutPlanningBuildBody =>
      'Look for the line CONV-BELT-1M and press Create order. The workshop gets a production order for 24 conveyors.';

  @override
  String get tutPlanningBuildHint =>
      'The production order is released straight away, and keeps the parts for itself. You find it in Production.';

  @override
  String get tutPlanningBuyTitle => 'Buy the motors';

  @override
  String get tutPlanningBuyBody =>
      'Look for the line MOT-3P-055 and press Create order. TradoCraft asks who you buy it from. Choose Voltaic Drives Ltd and press Create order again.';

  @override
  String get tutPlanningBuyHint =>
      'Give a product a preferred supplier, and TradoCraft no longer asks. The price comes from that supplier\'s price list.';

  @override
  String get tutPlanningApproveTitle => 'Look before you buy';

  @override
  String get tutPlanningApproveBody =>
      'The planning made a draft purchase order: 13 motors for Voltaic. Check it and press Approve.';

  @override
  String get tutPlanningApproveHint =>
      'A draft does not count yet. If you run the planning again before you approve, it asks for the same motors again.';

  @override
  String get tutPlanningSoonerTitle => 'The drives must come sooner';

  @override
  String get tutPlanningSoonerBody =>
      'Go back to the planning proposals. The line VFD-3P-055 shows an order that comes too late. Press Reschedule.';

  @override
  String get tutPlanningSoonerHint =>
      'This changes the expected date of the order in TradoCraft. In real life you also call the supplier. These are the drives of chapter 25.';

  @override
  String get tutPlanningAgainTitle => 'Is everything arranged?';

  @override
  String get tutPlanningAgainBody =>
      'Press Run planning once more. Nothing to buy or build: every conveyor of the big order is taken care of.';

  @override
  String get tutPlanningAgainHint =>
      'Is there still a line? Then something is still missing. Create the order, or set the line aside with the cross.';

  @override
  String get tutPlanningDoneTitle => 'What you learned';

  @override
  String get tutPlanningDoneBody =>
      'TradoCraft counts, and you decide. Run the planning every day or every week, and you never find out too late that a part is missing. Next: a conveyor comes back.';

  @override
  String get tutRepairsTitle => 'A conveyor comes back';

  @override
  String get tutRepairsSummary =>
      'Hat: repair desk. A conveyor stops working. Take the parcel in, send it to the workshop, and return it repaired.';

  @override
  String get tutRepairsAnnounceTitle => 'Maya calls';

  @override
  String get tutRepairsAnnounceBody =>
      'One conveyor at Brightwheel stops after ten minutes. Maya sends it back to you. The button below announces the repair in TradoCraft.';

  @override
  String get tutRepairsAnnounceHint =>
      'An announced repair is waiting for its product. You see it in Repairs, in the application Service.';

  @override
  String get tutRepairsAnnounceAction => 'Announce the repair';

  @override
  String get tutRepairsRegisterTitle => 'The parcel arrives';

  @override
  String get tutRepairsRegisterBody =>
      'A few days later the parcel is at the door. Switch to Service and open Receiving. Choose Brightwheel as the customer, choose a carrier, and press Register parcel.';

  @override
  String get tutRepairsRegisterHint =>
      'At the door you only write down what you see on the box. With a scanner, you scan the tracking number. Is the box damaged? Say so here, with a photo.';

  @override
  String get tutRepairsOpenTitle => 'What is in the box?';

  @override
  String get tutRepairsOpenBody =>
      'Now you are the repair desk. Open Repair intake and press Open parcel. It is a repair, so press Open parcel again.';

  @override
  String get tutRepairsOpenHint =>
      'Is it something else? Then choose that and write a note, and the parcel is finished at once.';

  @override
  String get tutRepairsMatchTitle => 'Find the repair';

  @override
  String get tutRepairsMatchBody =>
      'Choose the tab To process and press Match with a repair. TradoCraft suggests the repair that Maya announced. Press Match with a repair there, and then Confirm and link.';

  @override
  String get tutRepairsMatchHint =>
      'The score says how well it fits: the customer, the serial number, the product. Is nothing announced? Then make a new repair from the parcel.';

  @override
  String get tutRepairsRouteTitle => 'To the right people';

  @override
  String get tutRepairsRouteBody =>
      'Choose the tab To route and press Route to department. Choose the Mechanical workshop, and press Route to department again.';

  @override
  String get tutRepairsRouteHint =>
      'You can choose a colleague and write a note too. Only people of a department can work on its repairs. An administrator makes the departments.';

  @override
  String get tutRepairsStartTitle => 'Start work';

  @override
  String get tutRepairsStartBody =>
      'Now you are the mechanic. Open the repair and press Start work.';

  @override
  String get tutRepairsStartHint =>
      'You find it in Repairs too. The history at the bottom says who did what, and when.';

  @override
  String get tutRepairsFindingsTitle => 'What was wrong?';

  @override
  String get tutRepairsFindingsBody =>
      'Under Findings, type what you found, for example: the belt is worn. Type what you did about it under Diagnosis. Then press Save findings.';

  @override
  String get tutRepairsFindingsHint =>
      'The next time this conveyor comes back, everybody can read what happened.';

  @override
  String get tutRepairsReadyTitle => 'It runs again';

  @override
  String get tutRepairsReadyBody =>
      'Press Mark as completed. You may type a note. Then press OK.';

  @override
  String get tutRepairsReadyHint =>
      'Do you need a part, or an answer from the customer? Then choose Waiting for parts or Waiting for customer, and go on later.';

  @override
  String get tutRepairsShipTitle => 'Back to Brightwheel';

  @override
  String get tutRepairsShipBody =>
      'Put the conveyor in a box and press Mark as shipped back.';

  @override
  String get tutRepairsDoneTitle => 'What you learned';

  @override
  String get tutRepairsDoneBody =>
      'Every repair has one place, from the first call to the way back. Under Warranty you can see whether the customer has to pay, when the product has a serial number. Next: Tom puts the conveyor back in place.';

  @override
  String get tutServiceTitle => 'Tom goes to Brightwheel';

  @override
  String get tutServiceSummary =>
      'Hat: technician. Plan a job at the customer, do the work, and let the customer sign for it.';

  @override
  String get tutServicePlanTitle => 'Plan the job';

  @override
  String get tutServicePlanBody =>
      'The repaired conveyor is back at Brightwheel. Somebody has to put it in place. Switch to Service, open Jobs and press New job. Type a title, choose Brightwheel as the customer, and press Tom Technician. Under Tasks, type two lines: Put the conveyor in place, and Test it. Then press Save.';

  @override
  String get tutServicePlanHint =>
      'Every line under Tasks is one task to tick later. You may also choose a start and an end. Without them the job says Not scheduled, and you can plan it later on the planning board.';

  @override
  String get tutServiceStartTitle => 'Tom is there';

  @override
  String get tutServiceStartBody =>
      'Now you are Tom. Tom has driven to Brightwheel. Press Start job.';

  @override
  String get tutServiceStartHint =>
      'Tom sees only the jobs that are for Tom. This works on a telephone too, also without a connection: TradoCraft sends everything later.';

  @override
  String get tutServiceTasksTitle => 'Do the work';

  @override
  String get tutServiceTasksBody =>
      'Put the conveyor in place, and test it. Tick the two tasks under Tasks.';

  @override
  String get tutServiceTimeTitle => 'How long did it take?';

  @override
  String get tutServiceTimeBody =>
      'Press Log work. TradoCraft fills in the last hour. Press Save.';

  @override
  String get tutServiceTimeHint =>
      'Choose Travel for the time in the van. The page adds up work and travel for you.';

  @override
  String get tutServicePartTitle => 'What did you use?';

  @override
  String get tutServicePartBody =>
      'Under Parts used, press Add part. Type floor bolts as the description and 4 as the quantity, and press Save.';

  @override
  String get tutServicePartHint =>
      'You can choose one of your products too. This list is for the report only: it takes nothing out of your stock.';

  @override
  String get tutServiceSignTitle => 'The customer signs';

  @override
  String get tutServiceSignBody =>
      'Under Customer signature, press Capture signature. Type the name Maya Okafor, draw a signature with the mouse or a finger, and press Save.';

  @override
  String get tutServiceSignHint =>
      'Does the customer not want to sign? Choose that, and write down why. That counts as well.';

  @override
  String get tutServiceCompleteTitle => 'The job is done';

  @override
  String get tutServiceCompleteBody =>
      'At the top, press Complete job. Write what you did, for example: conveyor in place, runs well. Then press Complete job again.';

  @override
  String get tutServiceCompleteHint =>
      'Is a task still open? You can finish the job, but TradoCraft shows it, so write down why.';

  @override
  String get tutServiceReportTitle => 'The report';

  @override
  String get tutServiceReportBody =>
      'Under Service report, press View report. You get a PDF with the tasks, the time, the parts and the signature.';

  @override
  String get tutServiceReportHint =>
      'Send report by e-mail sends it to the customer. After that, nobody can change the signature.';

  @override
  String get tutServiceDoneTitle => 'What you learned';

  @override
  String get tutServiceDoneBody =>
      'One job holds everything: who went there, what was done, how long it took, and who signed for it. Next: 200 euros back for a lost day.';

  @override
  String get tutCreditTitle => 'Saying sorry with a credit note';

  @override
  String get tutCreditSummary =>
      'Hat: finance. Brightwheel lost a day because of the broken conveyor. Give 200 euros back, on paper that is right.';

  @override
  String get tutCreditOpenTitle => 'Find the invoice';

  @override
  String get tutCreditOpenBody =>
      'Brightwheel could not work for a day, and you want to give 200 euros back. Switch to Back office, open Finance and choose Customer invoices. Open the paid invoice of Brightwheel.';

  @override
  String get tutCreditOpenHint =>
      'A posted invoice cannot be changed or deleted, not even by you. That is why there is a credit note: a second document that takes a part back.';

  @override
  String get tutCreditDraftTitle => 'Make the credit note';

  @override
  String get tutCreditDraftBody =>
      'Press New credit note. Type a reason: one day without the conveyor. Change the quantity from 10 to 1, and type 200 under Excluding VAT. Then press Save draft.';

  @override
  String get tutCreditDraftHint =>
      'Do you leave Excluding VAT empty? Then you credit the full price of that quantity. You can never credit more than was on the invoice.';

  @override
  String get tutCreditPostTitle => 'Post it';

  @override
  String get tutCreditPostBody =>
      'Close the invoice. The draft is at the top of the list. Open it, check it, and press Post document.';

  @override
  String get tutCreditPostHint =>
      'Only now does it get a number, and an entry in the ledger. Is something wrong? Press Discard draft and make a new one.';

  @override
  String get tutCreditOwedTitle => 'Who owes whom?';

  @override
  String get tutCreditOwedBody =>
      'Open Accounting and choose Aged balances, and then Customers. Brightwheel has minus 200 euros: this time you owe the customer.';

  @override
  String get tutCreditOwedHint =>
      'A minus in the list of customers is money the customer still has to get. You can click the customer to see the documents behind it.';

  @override
  String get tutCreditSettleTitle => 'Settle it';

  @override
  String get tutCreditSettleBody =>
      'You have two ways. Brightwheel pays 200 euros less on the next invoice, or you pay the money back from your bank. Look at the list, and press Next.';

  @override
  String get tutCreditSettleHint =>
      'With the next invoice, choose Open items and match the invoice with the credit note. Until then, the amount stays in this list, so nobody forgets it.';

  @override
  String get tutCreditDoneTitle => 'What you learned';

  @override
  String get tutCreditDoneBody =>
      'The invoice is still the same, the credit note says why, and the books agree. Next: the VAT return.';

  @override
  String get tutVatTitle => 'What do we owe the taxman?';

  @override
  String get tutVatSummary =>
      'Hat: finance. Everything you bought and sold, on one page for the VAT office.';

  @override
  String get tutVatNeedsTitle => 'Belgium only';

  @override
  String get tutVatNeedsBody =>
      'This report is there for companies in Belgium with posted invoices in the books. Finish chapter 16 first. Is your company in another country? Then skip this chapter.';

  @override
  String get tutVatOpenTitle => 'Open the VAT return';

  @override
  String get tutVatOpenBody =>
      'In Accounting, choose Financial reports, and then VAT return (Belgium).';

  @override
  String get tutVatOpenHint =>
      'You typed nothing for this report. TradoCraft kept the VAT of every invoice that you posted.';

  @override
  String get tutVatMonthTitle => 'Choose the month';

  @override
  String get tutVatMonthBody =>
      'There is a warning at the top: a return is for one month or one quarter. Choose the month of the invoice to Brightwheel, first under From period and then under To period.';

  @override
  String get tutVatMonthHint =>
      'Are your invoices in two months of the same quarter? Then choose its first and its last month. Is the invoice from last year? Then first choose that Fiscal year.';

  @override
  String get tutVatSalesTitle => 'What you sold';

  @override
  String get tutVatSalesBody =>
      'Grid 45 is the invoice of Brightwheel: 14,500 euros. Grid 49 is your credit note. Look at them, and press Next.';

  @override
  String get tutVatSalesHint =>
      'There is no VAT on them. You did work at a company in Belgium, and then the customer declares the VAT. This is called reverse charge. No grid 49? Then you made the credit note in another month.';

  @override
  String get tutVatBehindTitle => 'What is behind it?';

  @override
  String get tutVatBehindBody =>
      'Grid 59 is the VAT that you may deduct. Click that row to see where it comes from.';

  @override
  String get tutVatBehindHint =>
      'You see the invoices of Voltaic Drives and of Ironbridge Frames. No grid 59, or only one invoice? Then the other purchases are in another month.';

  @override
  String get tutVatResultTitle => 'The result';

  @override
  String get tutVatResultBody =>
      'Close the window. The last row is grid 72: you get this VAT back. The taxman owes you! Press Next.';

  @override
  String get tutVatResultHint =>
      'Is it grid 71? Then you have to pay. TradoCraft does not send the return: File for Intervat makes the file that you upload there. Let your accountant check the first one.';

  @override
  String get tutVatClientsTitle => 'The client listing';

  @override
  String get tutVatClientsBody =>
      'Once a year, the VAT office wants to know your customers in Belgium too. Choose Client listing (Belgium), and the year of the invoice to Brightwheel under Calendar year.';

  @override
  String get tutVatClientsHint =>
      'It opens on last year, because that is the year you normally file. A customer is on it with more than 250 euros in a year.';

  @override
  String get tutVatListingTitle => 'Brightwheel is on it';

  @override
  String get tutVatListingBody =>
      'There is one line: Brightwheel, for 14,300 euros. That is the invoice of 14,500 minus the credit note of 200. Press Next.';

  @override
  String get tutVatListingHint =>
      'A warning at the top? Then the year is not over yet. You file the listing by 31 March of the next year. Is it 14,500? Then you made the credit note in the next year.';

  @override
  String get tutVatDoneTitle => 'What you learned';

  @override
  String get tutVatDoneBody =>
      'You did not type one VAT amount for this: the invoices did it. Next: closing the year.';

  @override
  String get tutYearEndTitle => 'How did the year go?';

  @override
  String get tutYearEndSummary =>
      'Hat: finance. Get the year ready to close, and see the profit.';

  @override
  String get tutYearEndNeedsTitle => 'Chapter 16 first';

  @override
  String get tutYearEndNeedsBody =>
      'This chapter reads the books, and there is no customer invoice in them (yet). Finish chapter 16 first.';

  @override
  String get tutYearEndOpenTitle => 'Open the fiscal years';

  @override
  String get tutYearEndOpenBody =>
      'In Accounting, choose Fiscal years. A fiscal year is the year of your books.';

  @override
  String get tutYearEndOpenHint =>
      'Often it runs from January to December, but it can start in another month.';

  @override
  String get tutYearEndNextTitle => 'Add the next year';

  @override
  String get tutYearEndNextBody =>
      'Press New fiscal year. TradoCraft proposes the first day after the last year. Press OK.';

  @override
  String get tutYearEndNextHint =>
      'Without a next year, you cannot post an invoice after the last day of this one.';

  @override
  String get tutYearEndOfficialTitle => 'Your official books';

  @override
  String get tutYearEndOfficialBody =>
      'Switch on TradoCraft is our official ledger, and press Save.';

  @override
  String get tutYearEndOfficialHint =>
      'In your own company, ask your accountant first. When another package keeps your official books, you close the year there.';

  @override
  String get tutYearEndCloseTitle => 'Close the year';

  @override
  String get tutYearEndCloseBody =>
      'Click the year of your invoices to open it, and press Close the year. Nothing happens yet: first you see what it will do.';

  @override
  String get tutYearEndCloseHint =>
      'Not sure which year? The other one has no income.';

  @override
  String get tutYearEndResultTitle => 'The profit';

  @override
  String get tutYearEndResultBody =>
      'You see what came in, what it cost, and the profit that is left: more than 12,000 euros. It goes to Retained earnings, the profit that stays in the company. Press Cancel, and then Next.';

  @override
  String get tutYearEndResultHint =>
      'The year has not ended yet? Then you cannot close it now, and that is right. After the last day, press the same button: your months close, and nobody changes them by accident.';

  @override
  String get tutYearEndDoneTitle => 'What you learned';

  @override
  String get tutYearEndDoneBody =>
      'One button, and the year is ready for your accountant. Next: what your goods really cost.';

  @override
  String get tutLandedTitle => 'What did it really cost?';

  @override
  String get tutLandedSummary =>
      'Hat: purchasing. Make the bill for the transport a part of what your goods cost, and see what your stock is worth.';

  @override
  String get tutLandedNeedsTitle => 'Chapter 6 first';

  @override
  String get tutLandedNeedsBody =>
      'This chapter needs the goods of chapter 6 in your warehouse, and they are not there (yet). Finish chapter 6 first.';

  @override
  String get tutLandedInvoiceTitle => 'A bill for the transport';

  @override
  String get tutLandedInvoiceBody =>
      'Voltaic Drives sends a bill for the transport of your order. In Finance, create a supplier invoice for Voltaic, number TUT-INV-004, leave the order empty and add one line: description Transport, quantity 1, unit price 180. Then save.';

  @override
  String get tutLandedInvoiceHint =>
      'Does the forwarder send you a bill, or customs? It works the same way: the invoice can come from any supplier.';

  @override
  String get tutLandedApproveTitle => 'Approve it with a reason';

  @override
  String get tutLandedApproveBody =>
      'Again there is no order to compare with. Press Approve and give a reason, for example transport of our order.';

  @override
  String get tutLandedChooseTitle => 'Which goods did it bring?';

  @override
  String get tutLandedChooseBody =>
      'On the line of the invoice, press Spread over receipts. Tick both deliveries, choose Quantity, and press Show the shares.';

  @override
  String get tutLandedChooseHint =>
      'Value gives the most to expensive goods, and Weight to heavy goods. For Weight, every product needs a weight. Already spread in another way? Press Take back on the invoice first.';

  @override
  String get tutLandedBookTitle => 'Two euros each';

  @override
  String get tutLandedBookBody =>
      '180 euros for 90 pieces: every piece carries 2 euros. Look at the columns, and press Spread over receipts.';

  @override
  String get tutLandedBookHint =>
      'Not 2 euros each? Press Back, tick both deliveries and choose Quantity. Already booked? Press Take back on the invoice, and spread it again.';

  @override
  String get tutLandedResultTitle => 'In stock, or already gone?';

  @override
  String get tutLandedResultBody =>
      'The goods that are still in your warehouse are now worth more. For the goods that already left, the amount is a price difference: a cost, because their stock is gone. Press Next.';

  @override
  String get tutLandedResultHint =>
      'Wrong deliveries? Press Take back. The amount is an expense again, and you can spread it in another way.';

  @override
  String get tutLandedValueTitle => 'What is your stock worth?';

  @override
  String get tutLandedValueBody =>
      'Go to Stock and press Stock value. This page shows what the goods in your warehouse cost, per product and in total.';

  @override
  String get tutLandedValueHint =>
      'No such button? Then you are not allowed to see cost prices. An administrator can change that.';

  @override
  String get tutLandedMotorTitle => 'A motor costs 122 euros';

  @override
  String get tutLandedMotorBody =>
      'At the top is the total value of your stock. Look for the 3-Phase AC Motor below it: its average cost is now 122 euros, not the 120 of the order. Press it to see why.';

  @override
  String get tutLandedMotorHint =>
      'Your accountant asks for the stock value at the end of the year? Press the date at the top, and choose the last day of last year. Then choose today again: the motor was not there yet.';

  @override
  String get tutLandedWhyTitle => 'What changed the cost?';

  @override
  String get tutLandedWhyBody =>
      'Under Cost price you see everything that changed it, the newest first. Extra costs, from your invoice TUT-INV-004, took the average cost from 120 to 122 euros. Press Next.';

  @override
  String get tutLandedDoneTitle => 'The whole price';

  @override
  String get tutLandedDoneBody =>
      'The price on the order is not the whole price, and now you know where to see the rest. Next comes the warehouse: the motors you ordered in chapter 26 are on their way.';

  @override
  String get tutPutAwayTitle => 'Where do the goods go?';

  @override
  String get tutPutAwaySummary =>
      'Hat: warehouse. Receive the motors at the door, and let a rule say which rack they belong in.';

  @override
  String get tutPutAwayNeedsTitle => 'Chapter 26 first';

  @override
  String get tutPutAwayNeedsBody =>
      'This chapter needs the motors you ordered in chapter 26, and there is no approved order for them (yet). Finish chapter 26 first.';

  @override
  String get tutPutAwayPlacesTitle => 'A door and a rack';

  @override
  String get tutPutAwayPlacesBody =>
      'Until now everything lay in one big place: MAIN. Go to Stock and press Warehouses. At the warehouse MAIN, press the New location icon and make the location IN. Do it once more for M-01, the rack for the motors.';

  @override
  String get tutPutAwayPlacesHint =>
      'The code has to be exactly IN and M-01: the next steps use them. Each location gets its own barcode, which you can print as a label.';

  @override
  String get tutPutAwayReceivingTitle => 'Goods arrive here';

  @override
  String get tutPutAwayReceivingBody =>
      'Press the location IN. Choose Receiving as its Type and save. TradoCraft now knows that goods come in there, and still have to be put away.';

  @override
  String get tutPutAwayReceivingHint =>
      'M-01 stays Storage: that is where goods are kept. Did you make M-01 a receiving location too? Press it, choose Storage and save.';

  @override
  String get tutPutAwayRuleTitle => 'Motors go to M-01';

  @override
  String get tutPutAwayRuleBody =>
      'Go back to Stock, press Put away and then Put-away rules. Press New rule. Choose Product at For, look up MOT-3P-055, choose M-01 at To, and save.';

  @override
  String get tutPutAwayRuleHint =>
      'A rule can also be for a whole product family, or for everything. The rule for the product goes first. Do you see another warehouse? Choose MAIN at the top.';

  @override
  String get tutPutAwayReceiveTitle => 'The motors are here';

  @override
  String get tutPutAwayReceiveBody =>
      'The truck is at the door with the 13 motors of chapter 26. Open the purchase order, press Receive goods, and look at the destination: TradoCraft already chose IN. Press Receive goods again.';

  @override
  String get tutPutAwayReceiveHint =>
      'If the destination is empty, choose MAIN/IN. TradoCraft only chooses it when there is one receiving location.';

  @override
  String get tutPutAwayListTitle => 'What still has to be put away?';

  @override
  String get tutPutAwayListBody =>
      'Go to Stock and press Put away. There are the motors: they stand in IN, and the rule says they go to M-01.';

  @override
  String get tutPutAwayListHint =>
      'Nothing there? Then the motors were received at another location. Move them to IN with Transfer on the stock page of the motor, and open Put away again.';

  @override
  String get tutPutAwayGoodsTitle => 'Scan the motors';

  @override
  String get tutPutAwayGoodsBody =>
      'Pick up the motors and scan one: type MOT-3P-055 in the scan field and press Enter. TradoCraft tells you where to go.';

  @override
  String get tutPutAwayGoodsHint =>
      'You can also press the motors in the list. If you put away less, change the quantity.';

  @override
  String get tutPutAwayRackTitle => 'Scan the rack';

  @override
  String get tutPutAwayRackBody =>
      'You stand in front of M-01. Scan its label: type MAIN-M-01 and press Enter. That books the move, so you do not have to press anything else.';

  @override
  String get tutPutAwayRackHint =>
      'Is the rack full? Scan another one. TradoCraft shows it first, and books it when you scan it a second time.';

  @override
  String get tutPutAwayStockTitle => 'Everyone can find them';

  @override
  String get tutPutAwayStockBody =>
      'This is the stock page of the motor. Under Stock by location you see which motors are in M-01, and which ones still lie in MAIN. Press Next.';

  @override
  String get tutPutAwayDoneTitle => 'Everything in its place';

  @override
  String get tutPutAwayDoneBody =>
      'Nobody has to remember where the motors go: the rule knows. But the rack is far from production, and that costs a lot of walking. The next chapter does something about it.';

  @override
  String get tutReplenishTitle => 'The shelf is almost empty';

  @override
  String get tutReplenishSummary =>
      'Hat: warehouse. Make a shelf with motors close to production, and fill it from the rack before it runs out.';

  @override
  String get tutReplenishNeedsTitle => 'Chapter 33 first';

  @override
  String get tutReplenishNeedsBody =>
      'This chapter needs motors that are free in a storage location of the warehouse MAIN, and there are none (yet). Finish chapter 33 first.';

  @override
  String get tutReplenishShelfTitle => 'A shelf close by';

  @override
  String get tutReplenishShelfBody =>
      'The rack M-01 is far away, and production needs motors all day. A small shelf close by saves a lot of walking. Go to Stock and press Warehouses. At the warehouse MAIN, press the New location icon and make the location P-01.';

  @override
  String get tutReplenishShelfHint =>
      'The code has to be exactly P-01: the next steps use it.';

  @override
  String get tutReplenishPickingTitle => 'A place to pick from';

  @override
  String get tutReplenishPickingBody =>
      'Press the location P-01. Choose Picking as its Type and save. Orders now take their goods from this shelf first.';

  @override
  String get tutReplenishPickingHint =>
      'Among goods with the same expiry date, that is: what expires first still goes first.';

  @override
  String get tutReplenishLevelTitle => 'At least 4, at most 10';

  @override
  String get tutReplenishLevelBody =>
      'Go back to Stock, press Fill picking locations and then Minimum and maximum. Press Add product. Look up MOT-3P-055, choose P-01 as the picking location, 4 as the minimum and 10 as the maximum, and save.';

  @override
  String get tutReplenishLevelHint =>
      'Below the minimum, TradoCraft proposes to fill the shelf up to the maximum. That way nobody walks for one motor. Do you see another warehouse? Choose MAIN at the top.';

  @override
  String get tutReplenishListTitle => 'What has to be filled?';

  @override
  String get tutReplenishListBody =>
      'Go to Stock and press Fill picking locations. The shelf is empty, so it is on the list: 10 motors, from M-01 to P-01.';

  @override
  String get tutReplenishListHint =>
      'Does it say that storage does not have enough free? Then the motors are reserved for orders, or they still have to be put away.';

  @override
  String get tutReplenishGoodsTitle => 'Take the motors';

  @override
  String get tutReplenishGoodsBody =>
      'Go to the rack and scan a motor: type MOT-3P-055 in the scan field and press Enter. TradoCraft tells you where to take it from and where to bring it.';

  @override
  String get tutReplenishGoodsHint =>
      'Are you at a rack and wondering what to take there? Scan the rack: TradoCraft shows it. You can also press the motors in the list.';

  @override
  String get tutReplenishFillTitle => 'Fill the shelf';

  @override
  String get tutReplenishFillBody =>
      'Bring them to the shelf and scan its label: type MAIN-P-01 and press Enter. That books the move.';

  @override
  String get tutReplenishFillHint =>
      'Do you take more or less? Change the quantity before you scan the shelf. As long as it holds fewer than 4, it stays on the list.';

  @override
  String get tutReplenishStockTitle => 'Close at hand';

  @override
  String get tutReplenishStockBody =>
      'This is the stock page of the motor. Under Stock by location you see the motors in P-01. The total did not change: they only moved. Press Next.';

  @override
  String get tutReplenishDoneTitle => 'Never an empty shelf';

  @override
  String get tutReplenishDoneBody =>
      'Look at the list Fill picking locations once a day, and the shelf is filled before anybody stands in front of it for nothing. But motors are not only needed here: the other warehouse asks for some too. That is the next chapter.';

  @override
  String get tutTransferTitle => 'On its way';

  @override
  String get tutTransferSummary =>
      'Hat: warehouse. Send motors to the other warehouse, and receive them there in two parts.';

  @override
  String get tutTransferNeedsTitle => 'Motors and two warehouses';

  @override
  String get tutTransferNeedsBody =>
      'This chapter needs six motors that are free in one place in the warehouse MAIN, and the spare parts warehouse TUT of chapter 21. One of them is not there (yet). Finish chapters 21 and 33 first.';

  @override
  String get tutTransferCreateTitle => 'From MAIN to TUT';

  @override
  String get tutTransferCreateBody =>
      'The spare parts warehouse, TUT, asks for six motors. Go to Stock and press Transfers between warehouses, then New transfer. Choose MAIN at From and TUT at To, and press New transfer.';

  @override
  String get tutTransferCreateHint =>
      'A transfer is a list of goods that travel together. Expected on is not required, but with a date TradoCraft shows which goods are late.';

  @override
  String get tutTransferGoodsTitle => 'Six motors';

  @override
  String get tutTransferGoodsBody =>
      'Press Add goods and look up MOT-3P-055. Choose a place that holds at least 6 at Taken from, enter 6 and press Add goods.';

  @override
  String get tutTransferGoodsHint =>
      'Scanning works too: first the location, then every motor. Is it another number than 6? Remove the line with the bin, and add the motors again.';

  @override
  String get tutTransferSendTitle => 'The van leaves';

  @override
  String get tutTransferSendBody =>
      'Press Send, and Send once more. The motors leave the warehouse now.';

  @override
  String get tutTransferSendHint =>
      'Until you send it, you can change everything, or cancel the transfer.';

  @override
  String get tutTransferUnderwayTitle => 'Neither here nor there';

  @override
  String get tutTransferUnderwayBody =>
      'This is the stock page of the motor. The motors you sent are no longer in MAIN, and not in TUT yet. At the top, under On its way, you see them. So nothing gets lost between two buildings. Press Next.';

  @override
  String get tutTransferPartTitle => 'Only five in the box';

  @override
  String get tutTransferPartBody =>
      'The van arrives, and you count five motors. Open the transfer, enter 5 at the motors, choose MAIN at Received in, and press Receive.';

  @override
  String get tutTransferPartHint =>
      'MAIN is also the name of a place in the warehouse TUT. You can scan every motor too: TradoCraft counts along.';

  @override
  String get tutTransferRestTitle => 'The last one';

  @override
  String get tutTransferRestBody =>
      'The sixth motor is still on its way: TradoCraft remembers it. A day later it arrives. Press Everything arrived and then Receive.';

  @override
  String get tutTransferRestHint =>
      'Does something never arrive? Then you write it off as lost, with the reason. And with Send back, it returns to the place it came from.';

  @override
  String get tutTransferStockTitle => 'Safely there';

  @override
  String get tutTransferStockBody =>
      'On the stock page you see the motors that arrived in TUT/MAIN now, and nothing is on its way any more. Press Next.';

  @override
  String get tutTransferDoneTitle => 'Nothing lost on the way';

  @override
  String get tutTransferDoneBody =>
      'Between leaving and arriving, goods have a place too: on their way. Whoever looks for them, finds them. But is what the system says really on the shelf? You find out in the next chapter.';

  @override
  String get tutCycleTitle => 'Count a little every day';

  @override
  String get tutCycleSummary =>
      'Let TradoCraft plan the counts, count a wrong number twice, and see how accurate the stock is.';

  @override
  String get tutCycleNeedsTitle => 'First: motors in MAIN';

  @override
  String get tutCycleNeedsBody =>
      'This chapter needs motors in the warehouse MAIN. They are not there (yet). Finish chapter 33 first.';

  @override
  String get tutCyclePlanTitle => 'No more counting day';

  @override
  String get tutCyclePlanBody =>
      'Counting the whole warehouse once a year stops all the work. A little every day is better. Go to Stock and press Stock counts, then Planned counts and Settings. See that the switch at the top is on and that 5 is filled in at % of the stock, and save.';

  @override
  String get tutCyclePlanHint =>
      'Do you see another warehouse? Choose MAIN at the top first. The settings say how often each class is counted, and from which difference something is counted again.';

  @override
  String get tutCycleClassesTitle => 'A, B and C';

  @override
  String get tutCycleClassesBody =>
      'TradoCraft made three classes, by the value of what was used. Class A holds the motors and the conveyors: most of the money, so counted every 30 days. The drives are B. The PLC is C: once a year is enough. Press Next.';

  @override
  String get tutCycleClassesHint =>
      'You can also choose the class of a product yourself, in the list on this page.';

  @override
  String get tutCycleNowTitle => 'The count of today';

  @override
  String get tutCycleNowBody =>
      'From now on TradoCraft looks every working day at what has to be counted, and makes a count of it. You do not have to wait for that: press Make a count now.';

  @override
  String get tutCycleNowHint =>
      'The list has something of every class that is due. The next planned count only comes when this one is posted.';

  @override
  String get tutCycleFirstTitle => 'Two motors?';

  @override
  String get tutCycleFirstBody =>
      'In the rack you see only 2 motors. Type 2 at the motors. At the other products, type the number under Expected. Then press Check.';

  @override
  String get tutCycleFirstHint =>
      'Do 2 motors not differ from what is expected? Then type a number that is clearly too low. Colleagues who are not stock administrators do not see what is expected, so they really have to count.';

  @override
  String get tutCycleSecondTitle => 'Count again';

  @override
  String get tutCycleSecondBody =>
      'That differs too much, so TradoCraft asks for a second count. You look behind the box, and there is the third motor. Type the number that is expected at the motors, press Post count, and confirm.';

  @override
  String get tutCycleSecondHint =>
      'The second count stands. Is there still a difference? Then posting corrects the stock.';

  @override
  String get tutCycleAccuracyTitle => 'How accurate is the stock?';

  @override
  String get tutCycleAccuracyBody =>
      'Go back to Stock counts and press Stock accuracy. Here you see how many of the counted lines were right. The motors count as right, because of the second count. At the bottom is the conveyor that was missing in chapter 20. Press Next.';

  @override
  String get tutCycleDoneTitle => 'Stock you can trust';

  @override
  String get tutCycleDoneBody =>
      'A little counting every day, and most often where the money is: so the stock stays right all year. In the next chapter a supplier calls with bad news about goods you already sold.';

  @override
  String get tutRecallTitle => 'Call back a bad lot';

  @override
  String get tutRecallSummary =>
      'A lot turns out to be bad: block it, see which customers have it, and reach every one of them.';

  @override
  String get tutRecallGoodsTitle => 'Bad news about a lot';

  @override
  String get tutRecallGoodsBody =>
      'Voltaic calls. The light sensors of lot LS-2024-07 stop working when they get warm. Some of them were already sold. The button below puts those sensors in TradoCraft: 20 came in, 6 went to Brightwheel and 4 to Alpha Installaties.';

  @override
  String get tutRecallGoodsHint =>
      'The button makes the product TUT-SENSOR, which is kept by lot, and puts a lot of it in the warehouse TUT. A lot is a group of goods that were made together and share one number. Then it ships two orders.';

  @override
  String get tutRecallGoodsAction => 'Prepare the sensors';

  @override
  String get tutRecallOpenTitle => 'Find the lot';

  @override
  String get tutRecallOpenBody =>
      'Go to Stock and press Lots. Open the lot LS-2024-07. You see that 10 sensors are left.';

  @override
  String get tutRecallOpenHint =>
      'Do you not see it? Type LS-2024 in the search field.';

  @override
  String get tutRecallBlockTitle => 'Stop it first';

  @override
  String get tutRecallBlockBody =>
      'Nobody may ship the 10 sensors that are left. Press Block, type Fails when warm as the reason, and press Block again.';

  @override
  String get tutRecallBlockHint =>
      'A blocked lot cannot be reserved, shipped or used, wherever it lies. Only a stock administrator can release it again.';

  @override
  String get tutRecallTraceTitle => 'Who has the others?';

  @override
  String get tutRecallTraceBody =>
      'Press Trace. TradoCraft follows the lot: what came in, what went out, and which customers received it. You see Alpha Installaties and Brightwheel. Press Next.';

  @override
  String get tutRecallTraceHint =>
      'Were the sensors built into something with its own lot or serial number? Then the trace goes on from there, to who has that. If somebody may be missing, it says so.';

  @override
  String get tutRecallCallTitle => 'Call them back';

  @override
  String get tutRecallCallBody =>
      'Press Call back on this page. Type Fails when warm as the reason and press Call back again. TradoCraft makes a recall, with both customers and what each of them received.';

  @override
  String get tutRecallCallHint =>
      'A recall keeps this list, so that nobody is forgotten. One serial number can be called back in the same way.';

  @override
  String get tutRecallPhoneTitle => 'Alpha is on the phone';

  @override
  String get tutRecallPhoneBody =>
      'You call Alpha Installaties, and they send their 4 sensors back today. Press the pencil next to Alpha Installaties. Type Called, sends them back as the note, switch on Dealt with, and save.';

  @override
  String get tutRecallPhoneHint =>
      'Did you mark Brightwheel instead? Press the pencil next to Brightwheel and switch Dealt with off again.';

  @override
  String get tutRecallWriteTitle => 'A mail to the others';

  @override
  String tutRecallWriteBody(String goods) {
    return 'Brightwheel does not answer the phone. Press Write to the customers. As the subject, type Please send back your sensors. As the message, type You received: $goods and press Save and preview.';
  }

  @override
  String tutRecallWriteHint(String goods) {
    return 'TradoCraft replaces $goods by what each customer received. Does the preview say that something is missing? Brightwheel gets the text in its own language, so choose that at Language first.';
  }

  @override
  String get tutRecallSendTitle => 'Read it, then send it';

  @override
  String get tutRecallSendBody =>
      'Open Brightwheel in the preview: there are the 6 sensors, with their lot and delivery note. Alpha is not in the list, because it was dealt with. Press Confirm mailing and then Queue mailing.';

  @override
  String get tutRecallSendHint =>
      'Nothing really leaves this practice environment. A recall also goes to customers who unsubscribed from mailings, because they have to know.';

  @override
  String get tutRecallAnswerTitle => 'Brightwheel answers';

  @override
  String get tutRecallAnswerBody =>
      'Brightwheel sends the sensors back too. A sent mail does not say that, so you do. Go back to the recall, press the pencil next to Brightwheel, switch on Dealt with, and save.';

  @override
  String get tutRecallAnswerHint =>
      'The recall shows for every customer whether the mail was sent, and what was agreed.';

  @override
  String get tutRecallCloseTitle => 'Everybody was reached';

  @override
  String get tutRecallCloseBody =>
      '2 of 2 dealt with. Only now can you press Close the recall.';

  @override
  String get tutRecallCloseHint =>
      'As long as one customer waits, the recall cannot be closed. Does it say that the mail to Brightwheel was not sent? This practice environment does not send mails by itself, and TradoCraft stops a waiting mail to a customer who was dealt with.';

  @override
  String get tutRecallDoneTitle => 'Nobody was forgotten';

  @override
  String get tutRecallDoneBody =>
      'From a phone call to two customers who know what to do, in a few minutes. Next: look ahead at what you will sell.';

  @override
  String get tutAheadTitle => 'Look ahead';

  @override
  String get tutAheadSummary =>
      'Hat: planner. Nobody has ordered yet, but you know that they will. Buy and build in time, also when the supplier is closed.';

  @override
  String get tutAheadForecastTitle => 'What will you sell?';

  @override
  String get tutAheadForecastBody =>
      'Brightwheel keeps growing. You expect to sell 20 conveyors in the month after next. Open Planning proposals, press Demand forecasts and then New forecast. Choose CONV-BELT-1M, take the month after next as the first period, type 20 and save.';

  @override
  String get tutAheadForecastHint =>
      'A forecast is what you expect, not an order. Did you choose another month or another number? Remove the forecast with the bin and add a new one.';

  @override
  String get tutAheadRunTitle => 'Let TradoCraft count';

  @override
  String get tutAheadRunBody =>
      'Go back to the planning proposals and press Run planning. TradoCraft now counts what you expect to sell as well.';

  @override
  String get tutAheadRunHint =>
      'The planning looks 90 days ahead, and the month after next is within that.';

  @override
  String get tutAheadReadTitle => 'Before anyone ordered';

  @override
  String get tutAheadReadBody =>
      'Build 20 conveyors, and buy 20 motors and 18 drives: 2 drives are still in stock. But look at the motors. Order by and Needed show the same day, because TradoCraft does not know yet who delivers them. Press Next.';

  @override
  String get tutAheadReadHint =>
      'Do you see other numbers? Then you built, bought or used something more than the story does. That is fine.';

  @override
  String get tutAheadSupplierTitle => 'Who delivers the motors?';

  @override
  String get tutAheadSupplierBody =>
      'You buy the motors from Voltaic. Open Purchasing, then Suppliers, and choose Voltaic Drives Ltd.';

  @override
  String get tutAheadSupplierHint =>
      'Two suppliers sell this motor. Voltaic is cheaper, and Ironbridge is faster.';

  @override
  String get tutAheadPreferredTitle => 'Always Voltaic';

  @override
  String get tutAheadPreferredBody =>
      'In the price list, press the pencil next to MOT-3P-055. The lead time is 14 days. Switch on Preferred supplier and save.';

  @override
  String get tutAheadPreferredHint =>
      'A product has one preferred supplier. The planning takes the lead time and the price from there, and no longer asks who you buy it from.';

  @override
  String get tutAheadAgainTitle => 'Count again';

  @override
  String get tutAheadAgainBody =>
      'Go back to the planning proposals and press Run planning once more. Watch the date on the line of the motors.';

  @override
  String get tutAheadAgainHint =>
      'The lead time counts the days on which the supplier works, so 14 days are almost three weeks.';

  @override
  String get tutAheadClosedTitle => 'Voltaic closes for a week';

  @override
  String get tutAheadClosedBody =>
      'The motors now say Order by a day about three weeks earlier. But Voltaic writes that it is closed that month, from the 10th to the 16th. Open Voltaic, press Add closure, choose those days in the month before your forecast, and save.';

  @override
  String get tutAheadClosedHint =>
      'Did you save other days? Remove the closure with the bin and add it again.';

  @override
  String get tutAheadEarlierTitle => 'Around the closed week';

  @override
  String get tutAheadEarlierBody =>
      'Run the planning again. A closed week does not count, so the motors have to be ordered a week earlier.';

  @override
  String get tutAheadEarlierHint =>
      'On the supplier you can also choose the days on which it takes orders. The planning never proposes to order on another day.';

  @override
  String get tutAheadOrderTitle => 'The first real order';

  @override
  String get tutAheadOrderBody =>
      'The motors moved up by a week, and you know it in time. And there is Brightwheel already, with an order for 5 conveyors in the month of your forecast. The button below puts it in TradoCraft.';

  @override
  String get tutAheadOrderHint =>
      'The button makes a quotation, turns it into an order and confirms it. The conveyors have to be there on the 10th of that month.';

  @override
  String get tutAheadOrderAction => 'Take the order';

  @override
  String get tutAheadSoldTitle => 'Nothing counts twice';

  @override
  String get tutAheadSoldBody =>
      'Open Demand forecasts again. Ordered: 5, still expected: 15. The order uses up a part of the forecast, so you still build 20 and not 25. Press Next.';

  @override
  String get tutAheadSoldHint =>
      'An order counts for the period in which it has to be delivered.';

  @override
  String get tutAheadAutomaticTitle => 'Every morning by itself';

  @override
  String get tutAheadAutomaticBody =>
      'Open Planning proposals and press Automatic planning. Switch on Plan automatically and save. From now on TradoCraft counts every working day, before you come in.';

  @override
  String get tutAheadAutomaticHint =>
      'The page shows when the next run is. In this practice environment nothing may happen at that time, because the program that does it is usually not running here.';

  @override
  String get tutAheadDoneTitle => 'You are ahead';

  @override
  String get tutAheadDoneBody =>
      'What you expect, what was ordered and when a supplier is closed: TradoCraft weighs it all, and you decide. Next: who builds it all, and what does that work cost?';

  @override
  String get tutBenchesTitle => 'Benches and work steps';

  @override
  String get tutBenchesSummary =>
      'Hat: production planner. Tell TradoCraft where a conveyor is built, in which steps and how long that takes. Then you know what the work costs.';

  @override
  String get tutBenchesNeedsTitle => 'Chapter 1 first';

  @override
  String get tutBenchesNeedsBody =>
      'This chapter needs the conveyor CONV-BELT-1M with its bill of materials, and could not find it. Finish chapter 1 (Conveyor belts & motors) first.';

  @override
  String get tutBenchesFirstTitle => 'The first bench';

  @override
  String get tutBenchesFirstBody =>
      'The parts of a conveyor cost money, but so does the work. Open Production, then Work centres, and press Add work centre. Code BENCH-1, name Assembly bench 1, cost per hour 45. Save.';

  @override
  String get tutBenchesFirstHint =>
      'A work centre is a place where work is done: a bench, a machine or a team. Did you save another code or cost? Correct it with the pencil.';

  @override
  String get tutBenchesSecondTitle => 'And a second one';

  @override
  String get tutBenchesSecondBody =>
      'There are two benches in the workshop. Add the other one in the same way: code BENCH-2, name Assembly bench 2, cost per hour 45.';

  @override
  String get tutBenchesSecondHint =>
      'Without hours of its own, a bench works from Monday to Friday, eight hours a day. The clock on the line changes that.';

  @override
  String get tutBenchesRevisionTitle => 'A new revision';

  @override
  String get tutBenchesRevisionBody =>
      'Open CONV-BELT-1M, go to Bill of materials and press New revision. It starts with the same motor and drive.';

  @override
  String get tutBenchesRevisionHint =>
      'A revision that is in use cannot be changed, so an order always shows how it was really built. You work on a draft instead.';

  @override
  String get tutBenchesStepsTitle => 'How do you build one?';

  @override
  String get tutBenchesStepsBody =>
      'Under Routing, press Add operation twice. First Assemble: setup 60, run per unit 60. Then Test run: setup 0, run per unit 15. Both on BENCH-1. Press Save draft.';

  @override
  String get tutBenchesStepsHint =>
      'Setup is the time to get the bench ready, once for each order. Run per unit is the time for each conveyor. The step is done when these numbers and the bench are right.';

  @override
  String get tutBenchesActivateTitle => 'From now on';

  @override
  String get tutBenchesActivateBody =>
      'Press Activate. Every new production order for this conveyor gets these two steps.';

  @override
  String get tutBenchesActivateHint =>
      'Orders that were released before keep the revision they started with.';

  @override
  String get tutBenchesCostTitle => 'What does the work cost?';

  @override
  String get tutBenchesCostBody =>
      'Press Cost roll-up. The labour for one conveyor is 101.25 euros. Now type 10 as the quantity and press Calculate: only 60.75 euros of labour each, because you set up the bench only once. Close the window and press Next.';

  @override
  String get tutBenchesCostHint =>
      'The motor and the drive only count once they have a standard cost. Without one, the material is 0 and the list at the bottom says so.';

  @override
  String get tutBenchesBuildTitle => 'Build one';

  @override
  String get tutBenchesBuildBody =>
      'Open Production and press Build for stock. Choose CONV-BELT-1M, leave the quantity at 1 and release it.';

  @override
  String get tutBenchesBuildHint =>
      'This chapter counts with one conveyor. Did you release another quantity? Then release one more order, for 1.';

  @override
  String get tutBenchesStartTitle => 'Start the first step';

  @override
  String get tutBenchesStartBody =>
      'The order now shows two operations, each with its bench, its minutes and its day. Press the play button of Assemble.';

  @override
  String get tutBenchesStartHint =>
      'The first step that starts also starts the order.';

  @override
  String get tutBenchesFinishTitle => 'It took longer';

  @override
  String get tutBenchesFinishBody =>
      'Two hours were planned, but a bolt was stuck. Press the check mark of Assemble, change the minutes to 150 and finish it.';

  @override
  String get tutBenchesFinishHint =>
      'Did you finish it with other minutes? Press the arrow to reopen the step, and finish it again.';

  @override
  String get tutBenchesCompareTitle => 'Planned and real';

  @override
  String get tutBenchesCompareBody =>
      'Look at Cost, lower on the page. Planned: 101.25 euros of labour for the whole conveyor. Actual: 112.50 already, and the test run still has to come. Press Next.';

  @override
  String get tutBenchesCompareHint =>
      'One late step says little. When it keeps happening, the time in the routing is too short and your price is too low.';

  @override
  String get tutBenchesDoneTitle => 'Now the work counts too';

  @override
  String get tutBenchesDoneBody =>
      'The benches, the steps and the minutes: TradoCraft now knows what it takes to build a conveyor. Next: what do you do when a bench has too much work?';

  @override
  String get tutFullBenchTitle => 'A full bench';

  @override
  String get tutFullBenchSummary =>
      'Hat: production planner. One bench gets more work than it can do in a day. Find room on the other one, and decide what is done first.';

  @override
  String get tutFullBenchNeedsTitle => 'Chapter 39 first';

  @override
  String get tutFullBenchNeedsBody =>
      'This chapter needs the benches BENCH-1 and BENCH-2, both active and in the same division, and could not find them. Finish chapter 39 (Benches and work steps) first, or correct the benches with the pencil under Work centres.';

  @override
  String get tutFullBenchRoutingTitle => 'Chapter 39 first';

  @override
  String get tutFullBenchRoutingBody =>
      'The conveyor CONV-BELT-1M does not have the two work steps of chapter 39 on BENCH-1: Assemble (setup 60, run per unit 60) and Test run (setup 0, run per unit 15). Make a new revision with these steps and activate it.';

  @override
  String get tutFullBenchOrdersTitle => 'Two orders for one Monday';

  @override
  String get tutFullBenchOrdersBody =>
      'Two customers want conveyors in the same week. Press the button below: it releases an order for 5 conveyors and one for 2, both to start on the first free Monday.';

  @override
  String get tutFullBenchOrdersHint =>
      'TradoCraft plans the steps on the bench of the bill of materials. It does not move work by itself when a day gets too full: that is up to you.';

  @override
  String get tutFullBenchOrdersAction => 'Release the two orders';

  @override
  String get tutFullBenchNoFreeDay =>
      'There is no Monday in the next eight weeks on which both benches are free for 8 hours. Nothing was released. Under Production › Work centres, check that BENCH-1 and BENCH-2 are open on Monday for 8 hours with a capacity of 1, or finish the work that is planned there.';

  @override
  String get tutFullBenchOpenTitle => 'Open the board';

  @override
  String get tutFullBenchOpenBody =>
      'Open Production, then Capacity, then Work-centre board. Press the arrow to the right until you see the week of that Monday.';

  @override
  String get tutFullBenchOpenHint =>
      'Take me there opens the right week at once.';

  @override
  String get tutFullBenchFullTitle => 'Too much for one day';

  @override
  String get tutFullBenchFullBody =>
      'Behind the blocks of BENCH-1, Monday is red: too much work. The two orders together need 645 minutes there, and a day has 480. BENCH-2 has nothing to do. Look at the four blocks and press Next.';

  @override
  String get tutFullBenchFullHint =>
      'The percentage next to a bench is about the whole week. So it can be low, while one day is too full.';

  @override
  String get tutFullBenchMoveTitle => 'Find a free slot';

  @override
  String get tutFullBenchMoveBody =>
      'Press the numbered list next to BENCH-1. Find the Assemble of 3 hours and press its magnifying glass. Press Not before and choose that Monday. BENCH-2 is free the same day, BENCH-1 only later: press Move here at BENCH-2.';

  @override
  String get tutFullBenchMoveHint =>
      'You can also drag the block to the row of BENCH-2 on the board. If the move causes a problem, TradoCraft says so before you let go.';

  @override
  String get tutFullBenchQueueTitle => 'What is done first?';

  @override
  String get tutFullBenchQueueBody =>
      'Monday fits in one day again. The 2 conveyors come off BENCH-2 at 11 o\'clock, while BENCH-1 is still busy, so test them first. In the list of BENCH-1, drag the Test run of 30 minutes above the one of 75 minutes. Then press Close.';

  @override
  String get tutFullBenchQueueHint =>
      'List closed? Press the numbered list next to BENCH-1 again. A test run cannot come before the assembly of the same order on the same bench: TradoCraft refuses that.';

  @override
  String get tutFullBenchDoneTitle => 'The day fits';

  @override
  String get tutFullBenchDoneBody =>
      'No bench is too full, and everybody knows what comes first. Next: what happens before a customer asks for a quotation?';

  @override
  String get tutFullBenchDoneHint =>
      'Work that should have been finished before this week is listed on the right of the board, under Late operations. You may see the test run of chapter 39 there.';

  @override
  String get tutChancesTitle => 'Will they buy?';

  @override
  String get tutChancesSummary =>
      'Hat: salesperson. Brightwheel may want a second hall full of conveyors, but nothing is certain. Follow the chance until they say yes.';

  @override
  String get tutChancesNeedsTitle => 'Earlier chapters first';

  @override
  String get tutChancesNeedsBody =>
      'This chapter needs the customer Brightwheel Logistics BV (chapter 10) and the conveyor CONV-BELT-1M (chapter 1), and could not find both. Finish those chapters first.';

  @override
  String get tutChancesOpenTitle => 'Sales that may come';

  @override
  String get tutChancesOpenBody =>
      'A sale starts long before the quotation. TradoCraft calls a possible sale an opportunity. Open Opportunities and choose Board, at the top right.';

  @override
  String get tutChancesAddTitle => 'A second hall';

  @override
  String get tutChancesAddBody =>
      'Brightwheel is thinking about a second hall. Press the + of the column “lead”. Title: Conveyors for the second hall. Customer: Brightwheel Logistics BV. Expected value: 29000. Leave the rest and press Save.';

  @override
  String get tutChancesAddHint =>
      'A lead has a chance of 10%. So these 29,000 euros count for 2,900 in the weighted amount above the column: what you can really expect.';

  @override
  String get tutChancesCallTitle => 'Do not forget to call';

  @override
  String get tutChancesCallBody =>
      'Open the card you just made. The activities are at the very bottom: Show control takes you there. Press Schedule activity. Choose Call, and as summary: How many conveyors do they need? The date is already tomorrow. Press Schedule activity.';

  @override
  String get tutChancesCallHint =>
      'Every colleague who may see this opportunity sees the call too. You can also give it to somebody else.';

  @override
  String get tutChancesCalledTitle => 'You called';

  @override
  String get tutChancesCalledBody =>
      'A day later, you have called. Press the check mark next to the activity. Write what came of it, for example: Twenty, in two months. Then press Mark done.';

  @override
  String get tutChancesCalledHint =>
      'The note stays in the history of this opportunity. A colleague who takes over reads what was said.';

  @override
  String get tutChancesQualifyTitle => 'They mean it';

  @override
  String get tutChancesQualifyBody =>
      'Twenty conveyors: this is a real plan. Go back to the board. Hold the card for a moment, then drag it to the column “qualified”.';

  @override
  String get tutChancesQualifyHint =>
      'No mouse? Use the three dots on the card. The chance is now 25%. You can set another percentage with Edit on the opportunity.';

  @override
  String get tutChancesQuoteTitle => 'Now a quotation';

  @override
  String get tutChancesQuoteBody =>
      'Open the card again and press New quotation, at the top. The customer is already filled in. Add 20 of CONV-BELT-1M and press Save draft.';

  @override
  String get tutChancesQuoteHint =>
      'Start the quotation here, not under Quotations: then it belongs to this opportunity.';

  @override
  String get tutChancesProposalTitle => 'It moved by itself';

  @override
  String get tutChancesProposalBody =>
      'Go back to the board. The card is now in “proposal”, and you did not move it: the quotation did. The chance is 50%, so it counts for 14,500 euros. Press Next.';

  @override
  String get tutChancesProposalHint =>
      'The next column, “negotiation”, is for when you are still talking about the price. You can skip columns.';

  @override
  String get tutChancesLostTitle => 'Not every chance works out';

  @override
  String get tutChancesLostBody =>
      'Bêta Industrie bought its pumps somewhere else. Move the card Pump retrofit to “lost”. TradoCraft asks for the reason, for example: Chose a cheaper supplier.';

  @override
  String get tutChancesLostHint =>
      '“Lost” is the last column: scroll the board to the right, or use the three dots on the card. If you do not see Pump retrofit, take another card, but not Brightwheel\'s.';

  @override
  String get tutChancesAcceptTitle => 'They say yes';

  @override
  String get tutChancesAcceptBody =>
      'Open the quotation for Brightwheel. Press Mark as sent. A week later they agree: press Accepted.';

  @override
  String get tutChancesAcceptHint =>
      'Convert to order does the same and makes the order too. We stop at the yes: chapters 12 and 15 showed what comes after it.';

  @override
  String get tutChancesDoneTitle => 'Won!';

  @override
  String get tutChancesDoneBody =>
      'Look at the board: the card is in “won”, again by itself. Next: who are your best customers?';

  @override
  String get tutChancesDoneHint =>
      'Won and lost opportunities stay on the board. The reasons for the lost ones show what you can do better next time.';

  @override
  String get tutReportTitle => 'Who buys the most?';

  @override
  String get tutReportSummary =>
      'Hat: manager. You have a question, and no ready-made page answers it. Build your own report, and get it by mail every Monday.';

  @override
  String get tutReportNeedsTitle => 'Earlier chapters first';

  @override
  String get tutReportNeedsBody =>
      'This chapter compares customers, so it needs orders of at least two of them. Finish chapters 12 and 21 first.';

  @override
  String get tutReportOpenTitle => 'Your own question';

  @override
  String get tutReportOpenBody =>
      'Who are your best customers? Open Reports, in the group Insight, and press New report.';

  @override
  String get tutReportCountTitle => 'How many orders each?';

  @override
  String get tutReportCountBody =>
      'At Report on, choose Orders. Press Add grouping and choose Customer. Then press Add column: Number of records is already chosen. Press Run, at the bottom.';

  @override
  String get tutReportCountHint =>
      'Grouping puts all orders of one customer together in one line. Without it, you see every order apart.';

  @override
  String get tutReportTotalTitle => 'How much money?';

  @override
  String get tutReportTotalBody =>
      'The number of orders does not say everything. Press Add column again. Field: Total. Summary: Sum. Then press Add sort, choose Total (sum) and switch on Descending. Press Run.';

  @override
  String get tutReportTotalHint =>
      'Descending means: the highest amount first. Closed the page before you saved? Then start the report again.';

  @override
  String get tutReportChartTitle => 'See it at a glance';

  @override
  String get tutReportChartBody =>
      'At Chart, choose Pie. Categories stays Customer. At Values, choose Total (sum). Press Run. Brightwheel brings in almost everything.';

  @override
  String get tutReportChartHint =>
      'TradoCraft draws the shares as bars, with the percentage next to them. One very big customer is nice, but also a risk: what if they leave?';

  @override
  String get tutReportSaveTitle => 'Keep it';

  @override
  String get tutReportSaveBody =>
      'Go to the top of the page. Name: Who buys the most? Switch on Share with everyone in the company. Then press Save.';

  @override
  String get tutReportSaveHint =>
      'TradoCraft keeps the question, not the answer. Each time you open the report, it counts again. A colleague who may not see orders does not see this report either.';

  @override
  String get tutReportPdfTitle => 'On paper';

  @override
  String get tutReportPdfBody =>
      'This is your report. Press Export PDF, to take it to a meeting.';

  @override
  String get tutReportPdfHint =>
      'Export CSV gives a file for a spreadsheet, such as Excel.';

  @override
  String get tutReportMailTitle => 'Every Monday in your mailbox';

  @override
  String get tutReportMailBody =>
      'Go back to Reports and press Scheduled mails, then New schedule. Name: Best customers. Report: Who buys the most? Weekly, Monday, 07:00 and PDF are already filled in. Choose who gets it, for example yourself, and press Save.';

  @override
  String get tutReportMailHint =>
      'The file is made on Monday morning, with the figures of that moment.';

  @override
  String get tutReportDoneTitle => 'You asked, TradoCraft answered';

  @override
  String get tutReportDoneBody =>
      'You made a report without asking anyone for help, and it comes to you every Monday. That same Monday, the mailbox of the helpdesk fills up. Next: what comes first?';

  @override
  String get tutReportDoneHint =>
      'Try another question, for example: how many quotations did you make each month? Choose Quotations and group by Quote date, By month.';

  @override
  String get tutUrgentTitle => 'First things first';

  @override
  String get tutUrgentSummary =>
      'Hat: helpdesk manager. On Monday morning the mailbox fills up. Make a rule that puts the urgent mail on top by itself.';

  @override
  String get tutUrgentNoRule =>
      'No rule sorts these mails yet, so nothing was sent. Go to Automation rules and check your rule: it is switched on, Subject contains is stopped, the other conditions are empty, and there are three actions: priority urgent, a tag, and a mail to the customer.';

  @override
  String get tutUrgentNeedsTitle => 'Chapter 10 first';

  @override
  String get tutUrgentNeedsBody =>
      'You will test your rule on the ticket from chapter 10, and that ticket is not here. Finish chapter 10 first.';

  @override
  String get tutUrgentOpenTitle => 'Let the helpdesk sort its own mail';

  @override
  String get tutUrgentOpenBody =>
      'A customer with a stopped conveyor must not wait behind a question about opening hours. Open Helpdesk, in the group Service. Press Helpdesk settings, then Automation rules.';

  @override
  String get tutUrgentOpenHint =>
      'A rule does what you would do by hand for every new ticket, but at once, and also at night.';

  @override
  String get tutUrgentRuleTitle => 'When does it apply?';

  @override
  String get tutUrgentRuleBody =>
      'Press New rule. Name: Standing still. At When, A ticket is created is already chosen. Scroll down to Subject contains and type: stopped. Leave the window open and press Next here.';

  @override
  String get tutUrgentRuleHint =>
      'All conditions you fill in must match. Leave the others empty. Capitals do not matter.';

  @override
  String get tutUrgentActionsTitle => 'What must happen?';

  @override
  String get tutUrgentActionsBody =>
      'Scroll down and press Add action. Set priority is already chosen: choose urgent next to it. Press Add action again, choose Add tag and type: breakdown. Leave the window open and press Next here.';

  @override
  String get tutUrgentActionsHint =>
      'One rule can do several things. They happen from top to bottom.';

  @override
  String get tutUrgentMailTitle => 'Tell the customer';

  @override
  String tutUrgentMailBody(String code) {
    return 'Press Add action once more and choose Send e-mail. The customer is already chosen. Subject: We are on it: $code. Message: We call you within the hour. Then press Save.';
  }

  @override
  String tutUrgentMailHint(String code) {
    return 'TradoCraft replaces $code by the real number. Did you save, and does this step stay here? Press the pencil next to your rule and check it: one condition and three actions.';
  }

  @override
  String get tutUrgentDryRunTitle => 'Try it first';

  @override
  String get tutUrgentDryRunBody =>
      'Press Try on a ticket. At Ticket, type CONV and choose the ticket from chapter 10. Then press Run test. That mail was about a quotation, so you see: no match.';

  @override
  String get tutUrgentDryRunHint =>
      'A test changes nothing and sends nothing. So you can safely see what a rule would do.';

  @override
  String get tutUrgentMondayTitle => 'Monday morning, 8 o\'clock';

  @override
  String get tutUrgentMondayBody =>
      'Your rule is ready. Close the test window. Press the button: three customers write to you, one after the other. The second one is Maya.';

  @override
  String get tutUrgentMondayHint =>
      'The button plays the customers. With a real mailbox, mails arrive by themselves.';

  @override
  String get tutUrgentMondayAction => 'Let three mails arrive';

  @override
  String get tutUrgentListTitle => 'What is on top?';

  @override
  String tutUrgentListBody(String subject) {
    return 'Open Helpdesk and press All. $subject is above the other two new mails, although it was not the last to arrive. Open it.';
  }

  @override
  String get tutUrgentListHint =>
      'The list shows urgent tickets first. Without your rule, the newest mail would be on top.';

  @override
  String get tutUrgentReadTitle => 'Sorted before you looked';

  @override
  String get tutUrgentReadBody =>
      'Look at the properties: the priority is urgent, and the tag is there. At First response you have 1 hour, not the usual 8. The answer to Maya is ready too. Look around, then press Next.';

  @override
  String get tutUrgentReadHint =>
      'The answer is waiting to be sent. In this tutorial no mail really leaves.';

  @override
  String get tutUrgentDoneTitle => 'The helpdesk sorts its own mail';

  @override
  String get tutUrgentDoneBody =>
      'Nobody had to read three mails to find the one that could not wait. But Maya still waits for an answer. In the next chapter you write it, once and for all.';

  @override
  String get tutUrgentDoneHint =>
      'Try a second rule, for example: when the subject contains invoice, add the tag bookkeeping.';

  @override
  String get tutOnceTitle => 'Write it once';

  @override
  String get tutOnceSummary =>
      'Hat: helpdesk agent. Maya still waits for an answer. Write it down once, and the helpdesk offers it again to the next customer, in their own language.';

  @override
  String get tutOnceNoArticle =>
      'No article fits yet, so nothing was sent. Open Knowledge base and check your article: it is about a conveyor, in two languages, the audience is Customer portal, and it is published.';

  @override
  String get tutOnceNeedsTitle => 'Chapter 43 first';

  @override
  String get tutOnceNeedsBody =>
      'Maya\'s mail about the stopped conveyor comes from chapter 43, and it is not here. Finish chapter 43 first.';

  @override
  String get tutOnceLanguagesTitle => 'Two languages';

  @override
  String get tutOnceLanguagesBody =>
      'You write an article in English and in Dutch, and your company does not use both. Open Administration, tab Company. At Content languages, press Add language, choose the missing language, and press Save.';

  @override
  String get tutOnceLanguagesHint =>
      'This step goes on by itself after you save.';

  @override
  String get tutOnceOpenTitle => 'Maya still waits';

  @override
  String get tutOnceOpenBody =>
      'Maya\'s conveyor stands still, and the answer is three simple checks. Others will ask the same, so write it down once. Open Knowledge base, in the group Service, and press New article.';

  @override
  String get tutOnceOpenHint =>
      'An article is an answer that the whole helpdesk can find.';

  @override
  String get tutOnceWriteTitle => 'Write the answer';

  @override
  String get tutOnceWriteBody =>
      'Audience: Customer portal. Title: My conveyor has stopped. Text: Release the red button. Remove what is stuck. Switch it off and on again. Then press Save.';

  @override
  String get tutOnceWriteHint =>
      'Leave the rest empty. Did you save, and does this step stay here? The word conveyor must be in the title, and the audience must not be Internal.';

  @override
  String get tutOnceTranslateTitle => 'Add a second language';

  @override
  String get tutOnceTranslateBody =>
      'There is a tab for each language above the title. Press Nederlands. Title: Mijn transportband staat stil. Text: Draai de rode knop los. Haal weg wat klem zit. Zet hem uit en weer aan. Then press Save.';

  @override
  String get tutOnceTranslateHint =>
      'It is still one article, now in two languages.';

  @override
  String get tutOncePublishTitle => 'Publish it';

  @override
  String get tutOncePublishBody =>
      'Your article is still a draft, so the helpdesk does not offer it yet. Press Publish.';

  @override
  String get tutOncePublishHint =>
      'You can still change it later. TradoCraft keeps the earlier versions.';

  @override
  String get tutOnceInsertTitle => 'Found for you';

  @override
  String tutOnceInsertBody(String subject) {
    return 'Open Maya\'s ticket: $subject. Your article is now at Suggested articles, under the messages. Press Insert text.';
  }

  @override
  String get tutOnceInsertHint =>
      'TradoCraft compares the words of the mail with your articles. Is yours not there? Press Insert article and choose it yourself.';

  @override
  String get tutOnceSendTitle => 'Send the answer';

  @override
  String get tutOnceSendBody =>
      'The three checks are in your answer, and you did not type them again. If your company has a portal address, a link below them leads to the article in the customer portal. Change what you like and press Send.';

  @override
  String get tutOnceSendHint =>
      'In this tutorial the link does not work, and no mail really leaves.';

  @override
  String get tutOnceNextTitle => 'The next customer';

  @override
  String get tutOnceNextBody =>
      'A week later, Robin Claes has the same problem, and writes in another language. Press the button.';

  @override
  String get tutOnceNextHint =>
      'The button plays the customer. With a real mailbox, mails arrive by themselves.';

  @override
  String get tutOnceNextAction => 'Let the mail arrive';

  @override
  String get tutOnceFindTitle => 'Back to the helpdesk';

  @override
  String tutOnceFindBody(String subject) {
    return 'Open Helpdesk and press All. There is a new ticket: $subject. Open it.';
  }

  @override
  String get tutOnceFindHint => 'Is it not in the list? Press Take me there.';

  @override
  String get tutOnceAgainTitle => 'Same answer, other language';

  @override
  String get tutOnceAgainBody =>
      'Your article is suggested again, now in the language of this customer. Press Insert text and look at the answer.';

  @override
  String get tutOnceAgainHint =>
      'TradoCraft recognises the language of the mail. Without a text in that language, you get the English one, or another if there is no English text.';

  @override
  String get tutOnceDoneTitle => 'Written once, used every time';

  @override
  String get tutOnceDoneBody =>
      'Two customers, two languages, one article. The customers are helped. But have they all paid? In the next chapter you find out.';

  @override
  String get tutOnceDoneHint =>
      'Write a second article, for example about your opening hours. In chapter 43, Tom asked about Saturday.';

  @override
  String get tutLateTitle => 'Who still has to pay?';

  @override
  String get tutLateSummary =>
      'Hat: accountant. Two customers are late. See who, send a friendly reminder, and book what they pay.';

  @override
  String get tutLateNeedsTitle => 'Chapter 17 first';

  @override
  String get tutLateNeedsBody =>
      'This chapter needs a bank account in euros to receive a payment, and there is none yet. Finish chapter 17 first.';

  @override
  String get tutLateOldTitle => 'Old invoices come along';

  @override
  String get tutLateOldBody =>
      'Sending an invoice is not the same as being paid. When you started with TradoCraft, two invoices from your old program were still open. Press the button to put them in the books.';

  @override
  String get tutLateOldHint =>
      'In a real company, you enter these once, as opening balances.';

  @override
  String get tutLateOldAction => 'Enter the old invoices';

  @override
  String get tutLateAgedTitle => 'Who owes you money?';

  @override
  String get tutLateAgedBody =>
      'Open Accounting, under Back office, and choose Aged balances.';

  @override
  String get tutLateAgedHint =>
      'Is the list already open, without Bêta? Choose another tab, and then Aged balances again.';

  @override
  String get tutLateReadTitle => 'Further right is later';

  @override
  String get tutLateReadBody =>
      'Bêta is 45 days late with 1,240 euros. Alpha is 5 days late with 310 euros. Every column further to the right is a month later. So start with Bêta.';

  @override
  String get tutLateReadHint =>
      'Does Brightwheel have a minus? That is the 200 euros from the credit note in chapter 29. This time it is you who owes them.';

  @override
  String get tutLatePdfTitle => 'Everything on one page';

  @override
  String get tutLatePdfBody =>
      'Click Bêta. You see what is still open. Then press Statement as PDF, and look at the page that your customer gets.';

  @override
  String get tutLatePdfHint =>
      'It is in French, the language of Bêta, with the days late and your bank account. The first date is the day you put the invoice in TradoCraft.';

  @override
  String get tutLateMailTitle => 'Send a reminder';

  @override
  String get tutLateMailBody =>
      'Press Mail the statement. The address of Bêta is already there. Press Send.';

  @override
  String get tutLateMailHint => 'In this tutorial, no mail really leaves.';

  @override
  String get tutLatePaysTitle => 'Bêta pays a part';

  @override
  String get tutLatePaysBody =>
      'Close the window. A few days later, 500 euros arrive at your bank. Press the button to get the bank statement.';

  @override
  String get tutLatePaysHint =>
      'The button plays the bank. Normally you press Import statement.';

  @override
  String get tutLatePaysAction => 'Receive the payment';

  @override
  String get tutLateBookTitle => 'Check and confirm';

  @override
  String get tutLateBookBody =>
      'Choose Bank and open the top statement. Bêta typed the number of the invoice, but the amount is different. So TradoCraft makes a proposal, and asks you to check it. Is it right? Press Confirm.';

  @override
  String get tutLateBookHint =>
      'TradoCraft only says that it is certain when your payment reference and the amount both match.';

  @override
  String get tutLateAgainTitle => 'What is left?';

  @override
  String get tutLateAgainBody =>
      'Choose Aged balances again, and look at Bêta.';

  @override
  String get tutLateAgainHint => 'Everything you book is in this list at once.';

  @override
  String get tutLateDoneTitle => 'You know who still has to pay';

  @override
  String get tutLateDoneBody =>
      'Bêta still owes 740 euros, and you know it without searching. From the first idea to the last bolt, and to the last euro, you have now seen the whole company at work. Everything you made here stays, so look around as much as you like.';

  @override
  String get tutLateDoneHint =>
      'Send Alpha a statement too. It is in Dutch, without you choosing that.';

  @override
  String get cbAddLine => 'Add line';

  @override
  String get cbAddSchedule => 'Add schedule';

  @override
  String get cbAddTier => 'Add tier';

  @override
  String get cbAnnualRebates => 'Annual rebates';

  @override
  String get cbApproveRate => 'Approve rate';

  @override
  String get cbApprovedRate => 'Approved rate';

  @override
  String get cbAssignedSchedule => 'Assigned schedule';

  @override
  String get cbConversionBlocked =>
      'Shipped before unit conversions were recorded: cannot be invoiced until the ordered quantity is recorded in the stock unit.';

  @override
  String cbConversionIntro(
    String product,
    String ordered,
    String orderUnit,
    String shipped,
    String stockUnit,
  ) {
    return '$product: ordered $ordered $orderUnit, shipped $shipped $stockUnit. Enter the whole ordered quantity in $stockUnit, as verified in a source document. It cannot be changed afterwards.';
  }

  @override
  String get cbConversionNote => 'Note: how the conversion was verified';

  @override
  String get cbCredit => 'Credit note';

  @override
  String get cbCreditReason => 'Credit reason';

  @override
  String get cbCurrency => 'Currency';

  @override
  String get cbCustomerInvoices => 'Customer invoices';

  @override
  String get cbCutoff => 'Cutoff date';

  @override
  String get cbDate => 'Document date';

  @override
  String get cbDescription => 'Description';

  @override
  String get cbDiscard => 'Discard draft';

  @override
  String get cbDomestic => 'Domestic';

  @override
  String get cbDraft => 'Draft';

  @override
  String get cbEligible => 'Counts toward rebate turnover';

  @override
  String get cbEligibleSales => 'Eligible sales';

  @override
  String get cbEvidence => 'Accounting evidence reference';

  @override
  String get cbHidden => 'Hidden on invoices';

  @override
  String get cbHighestTierWording => 'Highest-tier wording';

  @override
  String get cbImportBalance => 'Import verified balance';

  @override
  String get cbIntraEu => 'Intra-EU';

  @override
  String get cbInvoice => 'Invoice';

  @override
  String get cbInvoiceWording => 'Invoice wording';

  @override
  String get cbLegacyInvoice => 'Historical invoice';

  @override
  String get cbNet => 'Excluding VAT';

  @override
  String get cbNewCredit => 'New credit note';

  @override
  String get cbNewInvoice => 'New customer invoice';

  @override
  String get cbNextTierWording => 'Next-tier wording';

  @override
  String get cbNoDocuments => 'No customer invoices or credit notes';

  @override
  String get cbNoSchedule => 'No schedule';

  @override
  String get cbOpeningBalances => 'Verified opening balances';

  @override
  String get cbOrderedStockQuantity => 'Ordered quantity in stock unit';

  @override
  String get cbOriginal => 'Original invoice number';

  @override
  String get cbOutsideEu => 'Outside EU';

  @override
  String get cbPost => 'Post document';

  @override
  String get cbProductCode => 'Product code';

  @override
  String get cbQuantity => 'Quantity';

  @override
  String get cbRate => 'Rebate (%)';

  @override
  String get cbRateUnavailable => 'Earned rate unavailable';

  @override
  String get cbRateYear => 'Rate year';

  @override
  String get cbRecordConversion => 'Record verified conversion';

  @override
  String get cbRegisterLegacy => 'Register historical invoice';

  @override
  String get cbRemoveLine => 'Remove';

  @override
  String get cbReverseCharge => 'Domestic reverse charge';

  @override
  String get cbReviewRate => 'Review earned rate';

  @override
  String get cbSalesYear => 'Sales year';

  @override
  String get cbSave => 'Save';

  @override
  String get cbSaveDraft => 'Save draft';

  @override
  String get cbScheduleName => 'Schedule name';

  @override
  String get cbSchedules => 'Rebate schedules';

  @override
  String get cbShippedDelivery => 'Shipped delivery';

  @override
  String get cbShowProgress => 'Show rebate progress on invoices';

  @override
  String get cbStockUnit => 'Stock unit';

  @override
  String get cbThreshold => 'Eligible sales threshold';

  @override
  String get cbTotal => 'Total';

  @override
  String get cbUnit => 'Unit';

  @override
  String get cbVatRate => 'VAT rate (%)';

  @override
  String get cbVatRegime => 'VAT regime';

  @override
  String get cbVatTotal => 'VAT amount';

  @override
  String get cbVisible => 'Shown on invoices';

  @override
  String get cbWordingHelp => 'Use these placeholders in your invoice wording.';

  @override
  String get defaultMultiplier => 'Default multiplier';

  @override
  String get defaultMultiplierHelp =>
      'Relative to the first zone (e.g. 1.15 = +15%)';

  @override
  String get defaultMultiplierInvalid => 'Multiplier must be a positive number';

  @override
  String get defaultRounding => 'Rounding';

  @override
  String get roundingNone => 'None';

  @override
  String get baseZone => 'Base';

  @override
  String get formula => 'Formula';

  @override
  String get enterAtLeastOnePrice => 'Enter at least one price';

  @override
  String get resetToFormula => 'Reset to formula';

  @override
  String get applyFormulas => 'Apply formulas';

  @override
  String get copyFromProduct => 'Copy from product...';

  @override
  String copiedFromProduct(String code) {
    return 'Copied from $code';
  }

  @override
  String get selectProductToCopy => 'Select product to copy properties from';

  @override
  String get filterSelectAll => 'Select all';

  @override
  String get listDeselectAll => 'Deselect all';

  @override
  String get userPreferences => 'Preferences';

  @override
  String get shortcutsTab => 'Shortcuts';

  @override
  String get shortcutSelectAll => 'Select all / Deselect all';

  @override
  String get shortcutResetDefaults => 'Reset all to defaults';

  @override
  String get shortcutReset => 'Reset';

  @override
  String get shortcutPressKeys => 'Press a key combination...';

  @override
  String shortcutConflict(String action, String keys) {
    return 'Conflicts with: $action ($keys)';
  }

  @override
  String get shortcutNeedsModifier => 'Use Ctrl, Alt, or Cmd with a key';

  @override
  String get shortcutCustom => 'Custom';

  @override
  String get tutConveyorsTitle => 'Conveyor belts & motors';

  @override
  String get tutConveyorsSummary =>
      'Create single-phase and three-phase motors, a VFD, and a conveyor belt assembly with an SVG diagram and BOM.';

  @override
  String get tutConveyorsOpenTitle => 'Products';

  @override
  String get tutConveyorsOpenBody =>
      'Open the Products section to build the conveyor belt and motor line.';

  @override
  String get tutConveyorsMotor1pTitle => 'Single-phase AC motor';

  @override
  String get tutConveyorsMotor1pBody =>
      'Create code MOT-1P-037, name Single-Phase AC Motor, type Purchased (for fixed-speed belts via PLC relay outputs).';

  @override
  String get tutConveyorsMotorTitle => 'Three-phase AC motor';

  @override
  String get tutConveyorsMotorBody =>
      'Create code MOT-3P-055, name 3-Phase AC Motor, type Purchased (for variable-speed main conveyors).';

  @override
  String get tutConveyorsMotorHint =>
      'Product codes do not need a prefix; keep them clean and descriptive.';

  @override
  String get tutConveyorsVfdTitle => 'Variable frequency drive';

  @override
  String get tutConveyorsVfdBody =>
      'Create code VFD-3P-055, name Variable Frequency Drive, type Purchased to control the 3-phase motor.';

  @override
  String get tutConveyorsConveyorTitle => 'Conveyor belt assembly';

  @override
  String get tutConveyorsConveyorBody =>
      'Create code CONV-BELT-1M, name Conveyor Belt Assembly, type Manufactured.';

  @override
  String get tutConveyorsOpenConveyorTitle => 'Open the conveyor assembly';

  @override
  String get tutConveyorsOpenConveyorBody =>
      'Open CONV-BELT-1M to inspect its SVG assembly diagram and bill of materials.';

  @override
  String get tutConveyorsSvgPreviewTitle =>
      'SVG assembly preview (with or without motor)';

  @override
  String get tutConveyorsSvgPreviewBody =>
      'Use the toggles below to preview the conveyor belt SVG with or without a motor (1-phase or 3-phase + VFD). You can also upload image/svg+xml drawings on the Media tab.';

  @override
  String get tutConveyorsBomTabTitle => 'Bill of materials';

  @override
  String get tutConveyorsBomTabBody =>
      'Open the Bill of materials tab on CONV-BELT-1M, then press Next.';

  @override
  String get tutConveyorsRevisionTitle => 'Create a BOM revision';

  @override
  String get tutConveyorsRevisionBody =>
      'Press New revision to start a draft BOM.';

  @override
  String get tutConveyorsLinesTitle => 'Add motor and VFD';

  @override
  String get tutConveyorsLinesBody =>
      'Add MOT-3P-055 and VFD-3P-055 to the draft BOM, then save.';

  @override
  String get tutConveyorsLinesHint =>
      'Search for MOT-3P-055 and VFD-3P-055 in the component picker.';

  @override
  String get tutConveyorsActivateTitle => 'Activate the BOM';

  @override
  String get tutConveyorsActivateBody =>
      'Press Activate so production and configurators can use this conveyor assembly.';

  @override
  String get tutConveyorsDoneTitle => 'Conveyor assembly ready';

  @override
  String get tutConveyorsDoneBody =>
      'You created the conveyor belt, 1-phase/3-phase motors, VFD, SVG assembly preview, and active BOM.';

  @override
  String get tutPlcTitle => 'PLCs, parallel licensing & network';

  @override
  String get tutPlcSummary =>
      'Model standard PLCs (10 outputs), parallel output licenses (30/50/100), RS-485 expansion, and a master controller.';

  @override
  String get tutPlcOpenTitle => 'Open Products';

  @override
  String get tutPlcOpenBody =>
      'Open Products to add the PLC family and its parallel licensing SKUs.';

  @override
  String get tutPlcBaseTitle => 'Standard PLC (10 outputs)';

  @override
  String get tutPlcBaseBody =>
      'Create code PLC-BASE, name Standard PLC (10 Outputs), type Purchased.';

  @override
  String get tutPlcBaseHint =>
      'A standard PLC ships with 10 usable outputs; parallel licenses unlock 30, 50, or 100 outputs.';

  @override
  String get tutPlcLic30Title => '30-output parallel license';

  @override
  String get tutPlcLic30Body =>
      'Create code PLC-LIC-30, name PLC 30-Output Parallel License, type Service.';

  @override
  String get tutPlcLic50Title => '50-output parallel license';

  @override
  String get tutPlcLic50Body =>
      'Create code PLC-LIC-50, name PLC 50-Output Parallel License, type Service.';

  @override
  String get tutPlcLic100Title => '100-output parallel license';

  @override
  String get tutPlcLic100Body =>
      'Create code PLC-LIC-100, name PLC 100-Output Parallel License, type Service.';

  @override
  String get tutPlcExpansionTitle => 'RS-485 I/O expansion module';

  @override
  String get tutPlcExpansionBody =>
      'Create code PLC-EXP-RS485, name RS-485 I/O Expansion Module, type Purchased.';

  @override
  String get tutPlcMasterTitle => 'Master network controller';

  @override
  String get tutPlcMasterBody =>
      'Create code PLC-MASTER, name Master Network Controller, type Purchased to govern networked PLCs.';

  @override
  String get tutPlcDoneTitle => 'PLC & licensing catalog ready';

  @override
  String get tutPlcDoneBody =>
      'The PLC-CONVEYOR-LINE configurator validates required outputs against the 10/30/50/100 license tier and adds RS-485 expansion and Master Controller automatically.';

  @override
  String get tutDisplaysTitle => 'RS-485 displays & I2C peripherals';

  @override
  String get tutDisplaysSummary =>
      'Add operator displays on the RS-485 bus with I2C swipe card and temperature measurement modules.';

  @override
  String get tutDisplaysOpenTitle => 'Open Products';

  @override
  String get tutDisplaysOpenBody =>
      'Open Products to add the RS-485 display and its I2C bus peripherals.';

  @override
  String get tutDisplaysDisplayTitle => 'RS-485 operator display';

  @override
  String get tutDisplaysDisplayBody =>
      'Create code DISP-RS485, name RS-485 Operator Display, type Purchased.';

  @override
  String get tutDisplaysDisplayHint =>
      'DISP-RS485 connects to the PLC over RS-485 and exposes an I2C bus for local peripherals.';

  @override
  String get tutDisplaysSwipeTitle => 'I2C swipe card reader';

  @override
  String get tutDisplaysSwipeBody =>
      'Create code MOD-I2C-SWIPE, name I2C Swipe Card Reader, type Purchased.';

  @override
  String get tutDisplaysTempTitle => 'I2C temperature sensor';

  @override
  String get tutDisplaysTempBody =>
      'Create code SENS-I2C-TEMP, name I2C Temperature Sensor, type Purchased.';

  @override
  String get tutDisplaysDoneTitle => 'Displays & I2C bus ready';

  @override
  String get tutDisplaysDoneBody =>
      'Operators can authenticate via swipe card and monitor cabinet temperature over the display I2C bus.';

  @override
  String get tutSensorsTitle => 'Sensors & PowerFET devices';

  @override
  String get tutSensorsSummary =>
      'Add IR digital inputs, 4-20 mA analog sensors, and PowerFET-operated solenoid actuators.';

  @override
  String get tutSensorsOpenTitle => 'Open Products';

  @override
  String get tutSensorsOpenBody =>
      'Open Products to add the line sensors and PowerFET solenoid devices.';

  @override
  String get tutSensorsIrTitle => 'IR photoelectric sensor';

  @override
  String get tutSensorsIrBody =>
      'Create code SENS-IR-24V, name IR Photoelectric Sensor, type Purchased (digital input).';

  @override
  String get tutSensorsIrHint =>
      'Detects products passing on the conveyor belt and feeds a PLC digital input.';

  @override
  String get tutSensorsAnalogTitle => '4-20 mA analog sensor';

  @override
  String get tutSensorsAnalogBody =>
      'Create code SENS-420MA, name 4-20 mA Analog Sensor, type Purchased.';

  @override
  String get tutSensorsPusherTitle => 'PowerFET solenoid pusher';

  @override
  String get tutSensorsPusherBody =>
      'Create code SOL-PUSH, name PowerFET Solenoid Pusher, type Purchased.';

  @override
  String get tutSensorsLabelerTitle => 'PowerFET label stamper';

  @override
  String get tutSensorsLabelerBody =>
      'Create code SOL-LABEL, name PowerFET Label Stamper, type Purchased.';

  @override
  String get tutSensorsDoneTitle => 'Sensors & actuators ready';

  @override
  String get tutSensorsDoneBody =>
      'Your automation catalog now covers conveyors, motors, PLCs, buses, sensors, and PowerFET mechanical devices.';

  @override
  String get tutAttributesAnalog420Title => 'Define 4-20 mA analog inputs';

  @override
  String get tutAttributesAnalog420Body =>
      'Create a Number property with key analog_4_20ma_inputs, label 4-20 mA analog inputs, scope Product.';

  @override
  String get tutAttributesRs485PortsTitle => 'Define RS-485 ports';

  @override
  String get tutAttributesRs485PortsBody =>
      'Create a Number property with key rs485_ports, label RS-485 ports, scope Product.';

  @override
  String get tutAttributesI2cBusTitle => 'Define I2C peripheral bus';

  @override
  String get tutAttributesI2cBusBody =>
      'Create a Yes/No property with key i2c_bus, label I2C peripheral bus, scope Product.';

  @override
  String get tutAttributesLicensedOutputsTitle =>
      'Define licensed outputs tier';

  @override
  String get tutAttributesLicensedOutputsBody =>
      'Create a Number property with key licensed_outputs_tier, label Licensed outputs tier, scope Product.';

  @override
  String get tutConveyorsSvgWithMotor => 'With motor';

  @override
  String get tutConveyorsSvgThreePhase => '3-Phase + VFD';

  @override
  String get tutConveyorsSvgOnePhase => '1-Phase';

  @override
  String get tutConveyorsSvgWithoutMotor => 'without motor';

  @override
  String get quotationLineLayoutTitle => 'Quotation item layout';

  @override
  String get quotationSingleLineLabel => 'Single line per item';

  @override
  String get quotationSingleLineHelp =>
      'Show each item on one compact row with remarks in a dialog; turn off to show remark fields on a second line.';

  @override
  String get quotationSettingsSaved => 'Company settings saved';

  @override
  String get remarks => 'Remarks';

  @override
  String get autosaveTitle => 'Draft autosave';

  @override
  String get autosaveOff => 'Off';

  @override
  String autosaveMinutes(int minutes) {
    return '$minutes min';
  }

  @override
  String autosaveDefault(int minutes) {
    return 'Company default ($minutes min)';
  }

  @override
  String get autosaveDefaultOff => 'Company default (Off)';

  @override
  String get autosaveUserHelp => 'Override how often open drafts autosave.';

  @override
  String get autosaveAdminHelp =>
      'Default interval for autosaving open drafts (users can override this in their preferences).';

  @override
  String get listGroupBy => 'Group by';

  @override
  String get listGroupNone => 'None';

  @override
  String listGroupChip(String group) {
    return 'Group: $group';
  }

  @override
  String listRemoveGrouping(String group) {
    return 'Remove grouping $group';
  }

  @override
  String listGroupExpanded(String label, int count) {
    return '$label, $count rows, expanded';
  }

  @override
  String listGroupCollapsed(String label, int count) {
    return '$label, $count rows, collapsed';
  }

  @override
  String get adminLanguagesTitle => 'Content languages';

  @override
  String get adminLanguagesHelp =>
      'The languages your company writes and prints in: product texts, price lists, knowledge base, answers, mails and documents. Language pickers offer these languages in this order.';

  @override
  String get adminLanguagesDefault => 'Default';

  @override
  String get adminLanguagesMakeDefault => 'Make default';

  @override
  String get adminLanguagesRemove => 'Remove language';

  @override
  String get adminLanguagesAdd => 'Add language';

  @override
  String get adminLanguagesSearch => 'Search by name or code';

  @override
  String get adminLanguagesSaved => 'Languages saved';

  @override
  String get adminTranslations => 'Translations';

  @override
  String get translationsTitle => 'Translations';

  @override
  String get translationsHelp =>
      'Add an interface language or correct texts without a new release: export the English template, translate it and import the file. Texts missing in a language are shown in English.';

  @override
  String get translationsDomainApp => 'Interface';

  @override
  String get translationsDomainDocuments => 'Documents';

  @override
  String get translationsDomainMail => 'System mails';

  @override
  String get translationsExportTemplate => 'Export English template';

  @override
  String get translationsImport => 'Import file';

  @override
  String get translationsExport => 'Export';

  @override
  String get translationsDelete => 'Remove company texts';

  @override
  String get translationsShipped => 'Included';

  @override
  String translationsCompanyTexts(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count company texts',
      one: '1 company text',
      zero: 'no company texts',
    );
    return '$_temp0';
  }

  @override
  String get translationsSaved => 'Translations saved';

  @override
  String get translationsDeleted => 'Company texts removed';

  @override
  String get translationsExported => 'File exported';

  @override
  String get translationsBadFile =>
      'The file is not an ARB or JSON file with texts.';

  @override
  String translationsBadKeys(String keys) {
    return 'Unknown keys or invalid messages: $keys';
  }

  @override
  String get translationsMissingOnly => 'Missing only';

  @override
  String get adminServiceAccounts => 'Service accounts';

  @override
  String get saHelp =>
      'A service account is a sign-in for an external tool, not for a person. Give it roles and an access key; the tool sends the key with every request. Whatever its roles, a service account cannot manage users, access keys or sign-in.';

  @override
  String get saNew => 'New service account';

  @override
  String get saEdit => 'Edit service account';

  @override
  String get saNone => 'No service accounts yet.';

  @override
  String get saRolesHelp => 'Give only the roles the tool needs.';

  @override
  String get saActiveHelp =>
      'A deactivated account cannot sign in; its access keys are kept.';

  @override
  String get saNewKey => 'New access key';

  @override
  String get saKeyLabel => 'What is it for?';

  @override
  String get saKeyDays => 'Valid for (days, 1 to 366)';

  @override
  String get saKeyCreate => 'Create access key';

  @override
  String get saKeyShownOnce =>
      'Copy the access key now and store it in the tool\'s secret store. It is shown only this once.';

  @override
  String get saCopy => 'Copy';

  @override
  String get saCopied => 'Copied';

  @override
  String get saRevoke => 'Revoke';

  @override
  String get saRevokeConfirm =>
      'Revoke this access key? The tool that uses it can no longer sign in.';

  @override
  String get saNoKeys => 'No access keys: this account cannot sign in yet.';

  @override
  String saKeyExpires(String date) {
    return 'expires $date';
  }

  @override
  String saKeyExpired(String date) {
    return 'expired $date';
  }

  @override
  String saKeyRevoked(String date) {
    return 'revoked $date';
  }

  @override
  String saKeyLastUsed(String date) {
    return 'last used $date';
  }

  @override
  String get saKeyNeverUsed => 'never used';

  @override
  String get adminPacks => 'Packs';

  @override
  String get packHelp =>
      'A pack is one file from your integrator with product families, price zones and their markups, baseline types, attributes, match rules, import mappings, configurators and document templates. Choose the file to see what loading it would do; nothing is stored until you load it. A load creates what is missing and updates what differs. Items that are not in the pack are kept, with one exception: for each price zone listed under markups in the pack, its markups are replaced, so markups the pack does not list for that zone are removed. Loading markups does not change any prices. Loading the same pack again changes nothing.';

  @override
  String get packChoose => 'Choose pack file';

  @override
  String get packChooseOther => 'Choose another pack file';

  @override
  String get packNotJson => 'This file is not a JSON document.';

  @override
  String get packNotObject =>
      'This file is not a pack: it must hold one JSON object.';

  @override
  String get packTooLarge =>
      'The file is too large: a pack can be up to 50 MiB.';

  @override
  String packSubtitle(String code, String version, String file) {
    return '$code · version $version · $file';
  }

  @override
  String get packCanLoad => 'The pack can be loaded. Nothing is stored yet.';

  @override
  String get packInPlace =>
      'Everything in this pack is already in place. Loading it changes nothing.';

  @override
  String get packHasProblems =>
      'The pack has problems and cannot be loaded. Nothing was stored.';

  @override
  String get packWasLoaded => 'The pack was loaded.';

  @override
  String packCounts(int created, int updated, int unchanged, int errors) {
    return 'New: $created · Changed: $updated · Unchanged: $unchanged · Problems: $errors';
  }

  @override
  String packUnchangedHidden(int count) {
    return 'Unchanged items are not listed ($count).';
  }

  @override
  String get packLoad => 'Load pack';

  @override
  String get packKindFamily => 'Product family';

  @override
  String get packKindAttribute => 'Attribute';

  @override
  String get packKindMapping => 'Import mapping';

  @override
  String get packKindConfigurator => 'Configurator';

  @override
  String get packOutcomeCreated => 'New';

  @override
  String get packOutcomeUpdated => 'Changed';

  @override
  String get packOutcomeUnchanged => 'Unchanged';

  @override
  String get packOutcomeError => 'Problem';

  @override
  String get packLoadedTitle => 'Loaded packs';

  @override
  String get packNoneLoaded => 'No pack has been loaded yet.';

  @override
  String packLoadedLine(String code, String version, String date) {
    return '$code · version $version · loaded $date';
  }

  @override
  String packLastLoad(int created, int updated, int unchanged) {
    return 'Last load: $created new, $updated changed, $unchanged unchanged';
  }

  @override
  String get packExportTitle => 'Export as a pack';

  @override
  String get packExportHelp =>
      'Writes the configuration of this company to a pack file: every product family, price zone with its markups, baseline type, attribute, match rule and saved import mapping, the active revision of every configurator in use, and the company\'s own document templates. Keep the file in a repository or load it into another installation. Loading it back here changes nothing, unless a configurator in the file has a draft revision: then the load is refused, so the draft is not overwritten.';

  @override
  String get packExportCode => 'Code (lowercase letters, digits, . _ -)';

  @override
  String get packExportName => 'Name (the code when empty)';

  @override
  String get packExportVersion => 'Version (today\'s date when empty)';

  @override
  String get packExport => 'Export';

  @override
  String packExportSaved(String file) {
    return 'Saved as $file';
  }

  @override
  String get packKindZone => 'Price zone';

  @override
  String get packKindBaselineType => 'Baseline type';

  @override
  String get packKindMatchRule => 'Match rule';

  @override
  String get packKindZoneMarkups => 'Markups of price zone';

  @override
  String get packKindDocumentTemplate => 'Document template';

  @override
  String get adminTemplates => 'Document templates';

  @override
  String get tplHelp =>
      'Documents are laid out by templates in the Typst language. This company can have its own template for each document; the others are made with the template that comes with TradoCraft. A template is not checked when you save it. Preview makes a PDF of what is in the editor with sample data, before anything is saved. A real document can hold data the sample lacks, so make one after saving too. If it fails, correct the template or return to the shipped one.';

  @override
  String get tplShipped => 'Shipped template';

  @override
  String get tplOwn => 'Own template';

  @override
  String tplOwnChanged(String date) {
    return 'Own template, changed $date';
  }

  @override
  String get tplEdit => 'Edit';

  @override
  String get tplIsOwn => 'This is the company\'s own template.';

  @override
  String get tplIsOwnDirty =>
      'The company\'s own template, with changes that are not saved.';

  @override
  String get tplIsShipped =>
      'This is the shipped template. Change it and save to give the company its own.';

  @override
  String get tplIsShippedDirty =>
      'The shipped template, with changes that are not saved.';

  @override
  String get tplSource => 'Typst source';

  @override
  String get tplSave => 'Save as the company\'s template';

  @override
  String get tplSaved =>
      'Saved. The next document of this kind is made with this template: make one to check it.';

  @override
  String get tplChooseFile => 'Take from a file (.typ)';

  @override
  String get tplDownload => 'Download';

  @override
  String get tplUndo => 'Undo changes';

  @override
  String get tplReset => 'Use the shipped template again';

  @override
  String get tplResetBody =>
      'The company\'s own template is removed and cannot be brought back from here. If you may need it again, download it first. Download takes the text in the editor: to keep the saved template, undo your changes before downloading, which discards them.';

  @override
  String get tplResetConfirm => 'Remove own template';

  @override
  String get tplResetDone => 'The shipped template is in use again.';

  @override
  String get tplDiscardTitle => 'Discard changes?';

  @override
  String tplDiscardBody(String document) {
    return 'Your changes to the template of $document are not saved.';
  }

  @override
  String get tplDiscard => 'Discard changes';

  @override
  String get tplKeep => 'Keep editing';

  @override
  String get tplEmpty => 'The template is empty.';

  @override
  String get tplTooLarge =>
      'The template is too large: it can be up to 256 KiB.';

  @override
  String get tplNotText =>
      'This file is not plain text (UTF-8), so it is not a Typst template.';

  @override
  String get tplDocCustomerInvoice => 'Customer invoice and credit note';

  @override
  String get tplDocDeliveryNote => 'Delivery note';

  @override
  String get tplDocOrderConfirmation => 'Order confirmation';

  @override
  String get tplDocPriceList => 'Price list';

  @override
  String get tplDocProductionOrder => 'Production order';

  @override
  String get tplDocQuotation => 'Quotation';

  @override
  String get tplDocReport => 'Report';

  @override
  String get tplDocServiceReport => 'Field service report';

  @override
  String get tplPreviewSaved =>
      'Preview saved: a PDF made with sample data. Nothing was stored.';

  @override
  String get loginErrInsecure =>
      'An access token is not sent over an unencrypted connection to another computer. Use an https:// address (plain http is only allowed for localhost).';

  @override
  String get portalSignOutNotForgotten =>
      'You are signed out, but this device could not forget the sign-in. It may come back after a restart; clear the site data of this browser to be sure.';

  @override
  String get portalSessionEnded =>
      'Your session has ended: you are signed out after an hour without activity, and after a day at most. Request a new login link to continue.';

  @override
  String get portalSignOutEverywhere => 'Sign out everywhere';

  @override
  String get portalSignOutEverywhereHelp =>
      'Signed in on a device you no longer use? This signs you out on every device and browser, this one included.';

  @override
  String get signOutNotForgotten =>
      'You are signed out, but this device could not forget the sign-in. It may come back the next time the app starts.';

  @override
  String get signOutEverywhere => 'Sign out everywhere';

  @override
  String get signOutEverywhereBody =>
      'Sign out on every device and browser where you are signed in now, this one included? To go on working somewhere, sign in there again.';

  @override
  String signOutEverywhereFailed(String error) {
    return 'Could not confirm signing out everywhere: $error';
  }

  @override
  String get baselineItemChangedElsewhere =>
      'Someone else changed this item meanwhile. Close this window to see their change, then make yours again.';

  @override
  String get plGenCancelled => 'not saved (cancelled)';

  @override
  String cbSavedNotRefreshed(String error) {
    return 'Saved. The list could not be refreshed: $error';
  }

  @override
  String get rsDayOfMonthInvalid => 'Enter a day of the month from 1 to 28.';

  @override
  String get adminCustomFields => 'Additional fields';

  @override
  String get cfEntityCustomer => 'Customers';

  @override
  String get cfEntityContact => 'Contacts';

  @override
  String get cfEntitySupplier => 'Suppliers';

  @override
  String get cfEntityProduct => 'Products';

  @override
  String get cfEntityLabel => 'Fields of';

  @override
  String get cfKindText => 'Text';

  @override
  String get cfKindNumber => 'Number';

  @override
  String get cfKindBoolean => 'Yes/No';

  @override
  String get cfKindDate => 'Date';

  @override
  String get cfKindChoice => 'Choice';

  @override
  String get cfNew => 'New field';

  @override
  String get cfEdit => 'Edit additional field';

  @override
  String get cfEmpty => 'No additional fields defined yet.';

  @override
  String get cfKey => 'Key';

  @override
  String get cfKeyInvalid =>
      'The key must be lowercase letters, digits and underscores, start with a letter and have at most 64 characters.';

  @override
  String cfLabelIn(String language) {
    return 'Label ($language)';
  }

  @override
  String get cfLabelRequired =>
      'Give the field a label in at least one language.';

  @override
  String get cfOptionsNeeded => 'A choice needs between 1 and 200 options.';

  @override
  String get cfOptionValueBlank => 'Every option needs a value.';

  @override
  String get cfOptionDuplicate => 'Option values must be unique.';

  @override
  String get cfOptionsTooMany => 'A choice can have at most 200 options.';

  @override
  String cfDeleteConfirm(String key) {
    return 'Delete the additional field \"$key\"? If records already have a value for it, deactivate it instead (clear Active).';
  }

  @override
  String get cfDeleted => 'Additional field deleted.';

  @override
  String cfLoadFailed(String error) {
    return 'The additional fields could not be loaded: $error';
  }

  @override
  String get cfSection => 'Additional fields';

  @override
  String cfSectionFor(String name) {
    return 'Additional fields · $name';
  }

  @override
  String get cfLoading => 'Loading additional fields...';

  @override
  String get cfSave => 'Save additional fields';

  @override
  String get cfSaved => 'Additional fields saved.';

  @override
  String get cfChanged =>
      'These fields were changed by someone else. The latest values are shown; make your change again.';

  @override
  String get cfFix => 'Correct the marked fields and save again.';

  @override
  String get cfErrNumber => 'Enter a number, for example 12.5.';

  @override
  String get cfErrText => 'Use at most 2000 characters.';

  @override
  String get cfErrDate => 'Enter a date as YYYY-MM-DD.';

  @override
  String get cfUnset => 'Not set';

  @override
  String get cfYes => 'Yes';

  @override
  String get cfNo => 'No';

  @override
  String cfInactiveLabel(String label) {
    return '$label (inactive)';
  }

  @override
  String get cfPickDate => 'Pick a date';

  @override
  String get cfClear => 'Clear';

  @override
  String get cfReload => 'Reload';

  @override
  String get cfUnsavedTitle => 'Unsaved additional fields';

  @override
  String get cfUnsavedBody =>
      'The additional fields have changes that are not saved. Go back to save them with \"Save additional fields\", or discard them.';

  @override
  String get cfGoBack => 'Go back';

  @override
  String get cfDiscard => 'Discard them';

  @override
  String impCustomMissing(String fields) {
    return 'The saved mapping uses additional fields that no longer exist or are inactive: $fields. Those mapped columns are ignored, and fixed values for those fields are left out of the import.';
  }

  @override
  String impCustomUnknown(String fields) {
    return 'Unknown additional field: $fields. Choose another field or Ignore.';
  }

  @override
  String impCustomLoadFailed(String error) {
    return 'The additional fields could not be loaded, so they cannot be mapped: $error';
  }

  @override
  String get custMobile => 'Mobile';

  @override
  String get custFax => 'Fax';

  @override
  String get custWebsite => 'Website';

  @override
  String get custDeliveryAddress => 'Delivery address';

  @override
  String get custDeliverySame => 'Same as the main address';

  @override
  String get custDeliveryCountryRequired =>
      'A delivery country is required when a delivery address is given.';

  @override
  String get custBlocked => 'Blocked';

  @override
  String get custNotBlocked => 'Not blocked';

  @override
  String get custBlockedReason => 'Reason for blocking';

  @override
  String get custBlockedHelp =>
      'No new quotations or orders. Existing documents stay available.';

  @override
  String custMaxChars(int max) {
    return 'At most $max characters';
  }

  @override
  String get impChangeValues => 'Change values';

  @override
  String impChangeTranslate(int count) {
    return 'Translate ($count)';
  }

  @override
  String impChangeDate(String pattern) {
    return 'Date $pattern';
  }

  @override
  String impChangeLookup(String entity) {
    return 'Look up $entity';
  }

  @override
  String impChangeTitle(String column) {
    return 'Change values of $column';
  }

  @override
  String get impChangeKind => 'What to do with the values';

  @override
  String get impChangeNone => 'Leave the values as they are';

  @override
  String get impChangeKindTranslate => 'Translate values';

  @override
  String get impChangeKindDate => 'Date format';

  @override
  String get impChangeKindLookup => 'Look up another record';

  @override
  String get impChangeSuggestDate =>
      'This field is a date, so a date format is suggested.';

  @override
  String get impTrFrom => 'In the file';

  @override
  String get impTrTo => 'Becomes';

  @override
  String get impTrAdd => 'Add value';

  @override
  String impTrRemove(int n) {
    return 'Remove row $n';
  }

  @override
  String get impTrLoad => 'Load values from file';

  @override
  String impTrLoaded(int count) {
    return '$count values from the file added.';
  }

  @override
  String get impTrTruncated =>
      'The file has more than 500 different values: only the first 500 were loaded.';

  @override
  String impTrRowCount(int count) {
    return '$count rows';
  }

  @override
  String get impTrCompareHelp =>
      'Values are compared without spaces around them and without regard to capitals. Leave the first box empty to give empty cells a default.';

  @override
  String get impTrOtherwise => 'Other values';

  @override
  String get impTrKeep => 'Keep as they are';

  @override
  String get impTrMakeEmpty => 'Make empty';

  @override
  String get impTrReportError => 'Report an error';

  @override
  String get impTrOtherwiseHelp =>
      'Applies to unlisted nonblank values. Blank cells stay blank unless you set a default.';

  @override
  String get impTrNoEntries => 'Add at least one value.';

  @override
  String impTrTooMany(int max) {
    return 'At most $max values.';
  }

  @override
  String impTrFromLong(int max) {
    return 'At most $max characters.';
  }

  @override
  String impTrToLong(int max) {
    return 'At most $max characters.';
  }

  @override
  String get impTrDuplicate =>
      'This value is in the list twice (spaces and capitals are ignored).';

  @override
  String get impDateHelp =>
      'Choose how the file writes dates, for example 31/01/2026 is DD/MM/YYYY. The cells become YYYY-MM-DD. Spreadsheet date cells need no format.';

  @override
  String get impDatePattern => 'Date pattern';

  @override
  String get impDateOther => 'Other pattern';

  @override
  String get impDateCustom => 'Your pattern';

  @override
  String get impDateCustomHelp =>
      'Use YYYY or YY, MM or M, DD or D, and separators.';

  @override
  String get impDateTime => 'Values may include a time';

  @override
  String get impDateTimeHelp =>
      'Times in text are checked and dropped. Spreadsheet date-time cells keep their time.';

  @override
  String get impDatePreview => 'Preview';

  @override
  String get impDateNotRecognised => 'not recognised';

  @override
  String get impDateNoSamples => 'No sample values to preview.';

  @override
  String get impDateErrEmpty => 'Enter a date pattern.';

  @override
  String impDateErrTooLong(int max) {
    return 'At most $max characters.';
  }

  @override
  String impDateErrToken(String token) {
    return 'Unknown part \"$token\" in the pattern.';
  }

  @override
  String get impDateErrParts =>
      'A pattern needs a year (YYYY or YY), a month (MM or M) and a day (DD or D), each once.';

  @override
  String get impDateErrAdjacent =>
      'M and D must be separated from the next number by a separator, for example D/M/YYYY.';

  @override
  String get impLkHelp =>
      'The cells hold the id that another system gave to a record. They become that record\'s key. Import those records first, with their external ids and the same source, and you need permission to read them.';

  @override
  String get impLkEntity => 'Look up in';

  @override
  String get impLkSource => 'Source';

  @override
  String get impLkSourceHelp =>
      'The label of the other system, as given when those records were imported.';

  @override
  String get impLkNoEntities =>
      'No entity that you may read keeps external references.';

  @override
  String get impLkNoSources =>
      'No records of this kind have been imported with an external id yet. Import them first, with their external id and a source.';

  @override
  String impLkSourcesInUse(String sources) {
    return 'In use: $sources';
  }

  @override
  String impLkNamesLong(int max) {
    return 'The source is at most $max characters.';
  }

  @override
  String get impSkipRaw =>
      'Conditions look at the values as they are in the file, before any change of values.';

  @override
  String get impProfExport => 'Export profile…';

  @override
  String get impProfImport => 'Import profile…';

  @override
  String get impProfExportTitle => 'Export an import profile';

  @override
  String get impProfExportHelp =>
      'A profile is one file with the saved mappings you choose (columns, changes of values, fixed values, conditions and rules) and the additional fields they use. It holds no imported records and no company details, but fixed values, conditions and translated values are copied as they are: check them before you share the file.';

  @override
  String get impProfName => 'Name of the profile';

  @override
  String get impProfChoose => 'Saved mappings to put in the profile';

  @override
  String get impProfNoMappings =>
      'There are no saved mappings yet. Save a mapping in the Columns step first.';

  @override
  String impProfTooMany(int max) {
    return 'A profile takes at most $max mappings.';
  }

  @override
  String get impProfExportAction => 'Export';

  @override
  String get impProfSaved => 'Profile saved.';

  @override
  String get impProfWarnings => 'Worth knowing:';

  @override
  String get impProfImportTitle => 'Import an import profile';

  @override
  String get impProfImportHelp =>
      'Choose a profile file to see what importing it would do. Nothing is stored until you choose Import. Additional fields that are missing are created; fields and mappings that exist are never changed without your say.';

  @override
  String get impProfChooseFile => 'Choose profile file';

  @override
  String get impProfNotJson => 'This file is not a JSON document.';

  @override
  String get impProfNotObject =>
      'This file is not an import profile: it must hold one JSON object.';

  @override
  String get impProfApply => 'Import';

  @override
  String get impProfExisting => 'Saved mappings with the same name that differ';

  @override
  String get impProfExistingSkip => 'Keep the mappings of this company';

  @override
  String get impProfExistingReplace =>
      'Replace them with the mappings of the profile';

  @override
  String get impProfFields => 'Additional fields';

  @override
  String get impProfMappings => 'Saved mappings';

  @override
  String get impProfCreated => 'Created';

  @override
  String get impProfReplaced => 'Replaced';

  @override
  String get impProfSkipped => 'Kept (differs from the profile)';

  @override
  String get impProfUnchanged => 'Already the same';

  @override
  String get impProfExists => 'Exists already, kept as it is';

  @override
  String get impProfConflict => 'Problem';

  @override
  String get impProfWouldCreate => 'Will be created';

  @override
  String get impProfWouldReplace => 'Will be replaced';

  @override
  String get impProfVerdictApplied => 'The profile was imported.';

  @override
  String get impProfVerdictConflicts =>
      'The profile has problems and cannot be imported. Nothing was stored.';

  @override
  String get impProfVerdictReady =>
      'The profile can be imported. Nothing is stored yet.';

  @override
  String get impProfVerdictNothing =>
      'Importing this profile with the options chosen changes nothing.';

  @override
  String get impSuggested => 'Suggested';

  @override
  String get impNewField => 'New additional field…';

  @override
  String impNewFieldFor(String column) {
    return 'New additional field for $column';
  }

  @override
  String get impNewFields => 'New additional fields for unpaired columns…';

  @override
  String get impNewFieldsTitle => 'New additional fields for unpaired columns';

  @override
  String get impNewFieldLabel => 'Label';

  @override
  String get impNewFieldKind => 'Kind';

  @override
  String get impNewFieldOptions => 'Options, one per line';

  @override
  String get impNewFieldReading => 'Reading the values of the column…';

  @override
  String impNewFieldValuesFailed(String error) {
    return 'The values of the column could not be read, so the kind is not proposed: $error';
  }

  @override
  String impNewFieldDateFormat(String pattern) {
    return 'The dates are written as $pattern: the column will be read with that pattern.';
  }

  @override
  String get impNewFieldCreate => 'Create';

  @override
  String get impNewFieldKeyTaken =>
      'Another additional field of this entity has this key.';

  @override
  String get impNewFieldLabelInvalid => 'Give a label of 1 to 200 characters.';

  @override
  String get impNewFieldOptionsInvalid =>
      'A choice needs 1 to 200 options of at most 200 characters each.';

  @override
  String impNewFieldCreated(String key, String column) {
    return 'Additional field $key created and chosen for $column.';
  }

  @override
  String impNewFieldExisted(String key, String column) {
    return 'Additional field $key already existed and was chosen for $column.';
  }

  @override
  String impNewFieldNotPaired(String key, String column) {
    return 'Additional field $key is there, but $column was not paired with it: choose it in the column\'s list.';
  }

  @override
  String get impNewFieldsHelp =>
      'Check the columns to create an additional field for. Each field is created in turn and chosen for its column.';

  @override
  String get impNewFieldsNone => 'Every column has a field.';

  @override
  String get impNewFieldsCreateChecked => 'Create checked fields';

  @override
  String impNewFieldsSelect(String column) {
    return 'Create an additional field for $column';
  }

  @override
  String get impColLanguage => 'Language';

  @override
  String get impNewFieldsUndo => 'Undo (delete this field)';

  @override
  String get impNewFieldsRowCreated => 'Created';

  @override
  String get impNewFieldsRowExisted => 'Already existed, chosen for the column';

  @override
  String get impNewFieldsRowNotPaired =>
      'There, but not chosen for the column: choose it in its list';

  @override
  String impNewFieldsRowFailed(String error) {
    return 'Failed: $error';
  }

  @override
  String impNewFieldsDone(int created, int failed) {
    return '$created created, $failed failed.';
  }

  @override
  String get impLeaveRow => 'Leave this row out';

  @override
  String impLeaveRowHelp(String column, String value) {
    return 'Adds a condition under Skip rows: every row where $column is “$value” is left out.';
  }

  @override
  String get impBlankValue => 'Import without this value';

  @override
  String impBlankValueHelp(String column, String value) {
    return 'Changes the values of $column: “$value” is read as an empty cell. On an existing record the field is cleared, or keeps its value if it cannot be empty.';
  }

  @override
  String get scanWithCamera => 'Scan with the camera';

  @override
  String get scanTorch => 'Light';

  @override
  String scanCameraUnavailable(String error) {
    return 'The camera cannot be used: $error';
  }

  @override
  String get scanFieldLabel => 'Scan';

  @override
  String get scanFieldHint => 'Scan, or type a code and press Enter';

  @override
  String get scanSettings => 'Scanner settings';

  @override
  String get scanSettingsHelp =>
      'These settings apply to this device only. A scanner in keyboard mode should end every code with Enter.';

  @override
  String get scanSettingsMaxGap =>
      'Longest pause between two characters of a scan (ms)';

  @override
  String get scanSettingsMinLength => 'Shortest code';

  @override
  String get scanSettingsSeparator =>
      'Character the scanner sends for the GS1 separator';

  @override
  String get scanSettingsIntentAction => 'Intent action (Android handheld)';

  @override
  String get scanSettingsIntentExtras =>
      'Intent extras with the code, separated by commas';

  @override
  String scanLocationSet(String location) {
    return 'Location $location';
  }

  @override
  String scanAmbiguous(String code) {
    return '$code stands for several records: choose by hand.';
  }

  @override
  String scanDoesNotFit(String code) {
    return '$code does not fit here.';
  }

  @override
  String scanClearQuantityFirst(String code) {
    return '$code: first clear the quantity, which is for another product, lot or unit.';
  }

  @override
  String scanNotInStock(String code) {
    return '$code is not in stock: no such lot or serial unit to take.';
  }

  @override
  String productBarcodeGs1WithoutGtin(String code) {
    return '$code is a GS1 code without a GTIN; scan or type the product\'s own barcode.';
  }

  @override
  String scanNothingFound(String code) {
    return 'Nothing is known by the code $code.';
  }

  @override
  String scanOtherProduct(String code, String product) {
    return '$code is product $product, not the product of this move.';
  }

  @override
  String get productBarcodes => 'Barcodes';

  @override
  String get productBarcodeAdd => 'Add a barcode';

  @override
  String productBarcodeCheckDigit(String code, String kind, String digit) {
    return '$code looks like an $kind, but its check digit is wrong: the last digit should be $digit.';
  }

  @override
  String productBarcodeTwice(String code) {
    return '$code is already a barcode of this product.';
  }

  @override
  String countScanAt(String location) {
    return 'Scanning at $location';
  }

  @override
  String countScanCounted(String product, String quantity, String location) {
    return '$product: $quantity counted at $location';
  }

  @override
  String countScanWhichLocation(String product) {
    return '$product is counted at several locations: scan the location first.';
  }

  @override
  String countScanNoLine(String product) {
    return '$product has no line here yet: add it.';
  }

  @override
  String get labelsPrint => 'Print labels';

  @override
  String get labelsSize => 'Label size';

  @override
  String get labelsSizeSheet => 'A4 sheet, 3 × 8 labels';

  @override
  String get locationBarcode => 'Code to scan';

  @override
  String get tplDocLabels =>
      'Labels for locations, lots, serial units and products';

  @override
  String get calTitle => 'Calendar';

  @override
  String get moduleCalendar => 'Calendar';

  @override
  String get moduleAccounting => 'Accounting';

  @override
  String get calToday => 'Today';

  @override
  String get calDay => 'Day';

  @override
  String get calWeek => 'Week';

  @override
  String get calMonth => 'Month';

  @override
  String get calPrevious => 'Previous';

  @override
  String get calNext => 'Next';

  @override
  String get calNewMeeting => 'New meeting';

  @override
  String get calPlanMeeting => 'Plan meeting';

  @override
  String get calPeople => 'People';

  @override
  String get calMe => 'Me';

  @override
  String get calOnlyMe => 'Only me';

  @override
  String calPeopleCount(int count) {
    return '$count people';
  }

  @override
  String get calColleagues => 'Colleagues';

  @override
  String get calTeams => 'Teams';

  @override
  String get calShow => 'Show';

  @override
  String get calTruncated =>
      'Not everything is shown. Pick fewer people or a shorter period.';

  @override
  String get calEmptyDay => 'Nothing planned';

  @override
  String get calBusy => 'Busy';

  @override
  String get calKindMeeting => 'Meeting';

  @override
  String get calKindFieldJob => 'Field job';

  @override
  String get calKindActivity => 'Activity';

  @override
  String get calKindAbsence => 'Absence';

  @override
  String get calLoadFailed => 'The calendar could not be loaded.';

  @override
  String get calRetry => 'Try again';

  @override
  String get calAllDay => 'All day';

  @override
  String get calSettings => 'Calendar settings';

  @override
  String get calSettingsTimeZone => 'My time zone';

  @override
  String calSettingsTimeZoneHint(String zone) {
    return 'Without a zone of your own, the company zone ($zone) is used';
  }

  @override
  String get calSettingsReminder => 'Reminder before a meeting';

  @override
  String get calReminderOff => 'No reminder';

  @override
  String calReminderMinutes(int minutes) {
    return '$minutes minutes before';
  }

  @override
  String get calSettingsMail => 'Mail me about invitations and changes';

  @override
  String get calSettingsActivities => 'Mail me my due activities';

  @override
  String get calSettingsCompanyZone => 'Company time zone';

  @override
  String get calSettingsSaved => 'Settings saved';

  @override
  String get calMeetingNew => 'New meeting';

  @override
  String get calMeetingEdit => 'Change meeting';

  @override
  String get calFieldTitle => 'Title';

  @override
  String get calStartDate => 'First day';

  @override
  String get calEndDate => 'Last day';

  @override
  String get calFrom => 'From';

  @override
  String get calUntilTime => 'Until';

  @override
  String get calDate => 'Date';

  @override
  String get calTimeZone => 'Time zone';

  @override
  String calTimesIn(String zone) {
    return 'Times in $zone';
  }

  @override
  String get calZoneHint =>
      'The calendar shows times in this zone. Change it in the calendar settings.';

  @override
  String calMovedTo(String when) {
    return 'Meeting moved to $when';
  }

  @override
  String get calMoveHint => 'Press and hold one of your meetings to move it.';

  @override
  String get calZonePick => 'Choose a time zone';

  @override
  String get calZoneSearch => 'Search for a city or region';

  @override
  String get calZoneNoMatch => 'No time zone matches.';

  @override
  String calZoneCompany(String zone) {
    return 'The company zone ($zone)';
  }

  @override
  String get calRepeat => 'Repeat';

  @override
  String get calRepeatNone => 'Does not repeat';

  @override
  String get calRepeatDaily => 'Daily';

  @override
  String get calRepeatWeekly => 'Weekly';

  @override
  String get calRepeatMonthly => 'Monthly';

  @override
  String get calRepeatCustom => 'Custom rule (kept as it is)';

  @override
  String get calRepeatEvery => 'Every';

  @override
  String get calUnitDays => 'day(s)';

  @override
  String get calUnitWeeks => 'week(s)';

  @override
  String get calUnitMonths => 'month(s)';

  @override
  String get calRepeatOn => 'On';

  @override
  String get calRepeatEnds => 'Ends';

  @override
  String get calEndsNever => 'Never';

  @override
  String get calEndsOnDate => 'On a date';

  @override
  String get calEndsAfter => 'After a number of times';

  @override
  String get calCount => 'Times';

  @override
  String get calLocation => 'Place';

  @override
  String get calOnlineUrl => 'Link to online meeting';

  @override
  String get calDescription => 'Description';

  @override
  String get calVisibility => 'Visibility';

  @override
  String get calPublic => 'Public: colleagues see the details';

  @override
  String get calPrivate => 'Private: others see only \"busy\"';

  @override
  String get calAbout => 'About';

  @override
  String get calNoRecord => 'Nothing';

  @override
  String get calAttendees => 'Invited';

  @override
  String get calAddColleague => 'Add colleague';

  @override
  String get calAddTeam => 'Add team';

  @override
  String get calAddContact => 'Add contact';

  @override
  String get calAddEmail => 'Add e-mail address';

  @override
  String get calEmail => 'E-mail address';

  @override
  String get calRequired => 'Required';

  @override
  String get calOptional => 'Optional';

  @override
  String get calRemove => 'Remove';

  @override
  String calConflict(String names) {
    return 'Busy at this time: $names';
  }

  @override
  String get calNoConflict => 'The invited colleagues are free at this time.';

  @override
  String calOutsideHours(String names) {
    return 'Outside working hours: $names';
  }

  @override
  String get calFindTime => 'Find a time';

  @override
  String get calFindLength =>
      'Free times are found for meetings of 5 minutes to a day.';

  @override
  String get calNoFreeTime =>
      'No times found within working hours in the two weeks from the chosen day.';

  @override
  String get calResources => 'Rooms and resources';

  @override
  String get calResourcesHint =>
      'Rooms, vehicles and equipment that can be booked with a meeting. Each is booked by one meeting at a time; switch one off to stop new bookings.';

  @override
  String get calResourceRoom => 'Room';

  @override
  String get calResourceVehicle => 'Vehicle';

  @override
  String get calResourceEquipment => 'Equipment';

  @override
  String get calResourceName => 'Name';

  @override
  String get calResourceCapacity => 'Seats';

  @override
  String get calResourceAdd => 'Add';

  @override
  String calResourceSeats(int count) {
    return '$count seats';
  }

  @override
  String get calErrTitle => 'Enter a title';

  @override
  String get calErrEnd => 'The end must be after the start';

  @override
  String get calErrUrl => 'The link must start with http:// or https://';

  @override
  String get calErrEmail => 'Not a valid e-mail address';

  @override
  String get calErrCount => 'Enter a number of 1 or more';

  @override
  String get calErrWeekdays => 'Pick at least one weekday';

  @override
  String get calErrUntil => 'The last day must not be before the first meeting';

  @override
  String calOrganizer(String name) {
    return 'Organizer: $name';
  }

  @override
  String get calYourAnswer => 'Your answer';

  @override
  String get calAccept => 'Accept';

  @override
  String get calTentative => 'Maybe';

  @override
  String get calDecline => 'Decline';

  @override
  String get calRespNeedsAction => 'No answer yet';

  @override
  String get calRespAccepted => 'Accepted';

  @override
  String get calRespDeclined => 'Declined';

  @override
  String get calRespTentative => 'Maybe';

  @override
  String get calEdit => 'Change';

  @override
  String get calCancelMeeting => 'Cancel meeting';

  @override
  String calCancelConfirm(String title) {
    return 'Cancel \"$title\"? Customers and outside guests with an e-mail address get a cancellation they can add to their calendar; colleagues are told if they receive meeting mail.';
  }

  @override
  String get calKeep => 'Keep';

  @override
  String get calScopeTitle => 'Repeating meeting';

  @override
  String get calScopeChange => 'Which meetings do you want to change?';

  @override
  String get calScopeCancel => 'Which meetings do you want to cancel?';

  @override
  String get calScopeThis => 'This meeting only';

  @override
  String get calScopeFollowing => 'This and the following';

  @override
  String get calScopeAll => 'All meetings';

  @override
  String calOpenRecord(String label) {
    return 'Open $label';
  }

  @override
  String get calJoin => 'Join online';

  @override
  String get calSaved => 'Meeting saved';

  @override
  String get calCancelled => 'Meeting cancelled';

  @override
  String get calAnswered => 'Answer sent';

  @override
  String get calClose => 'Close';

  @override
  String get calSave => 'Save';

  @override
  String get calRepeating => 'Repeating';

  @override
  String get calOrganizerShort => 'Organizer';

  @override
  String get calPickDate => 'Pick date';

  @override
  String get calPickTime => 'Pick time';

  @override
  String chatterMeetingScheduled(String who, String title) {
    return '$who scheduled the meeting \"$title\"';
  }

  @override
  String chatterMeetingRescheduled(String who, String title) {
    return '$who changed the time of the meeting \"$title\"';
  }

  @override
  String chatterMeetingCancelled(String who, String title) {
    return '$who cancelled the meeting \"$title\"';
  }

  @override
  String get calSettingsInvites => 'Invitations as calendar files';

  @override
  String get calSettingsInvitesHint =>
      'Get a real invitation that your calendar program adds and answers, instead of a plain mail';

  @override
  String get calFeedTitle => 'Subscribe in your calendar app';

  @override
  String get calFeedHint =>
      'A private link to your meetings, from 30 days ago to a year ahead. Anyone who has the link can read them.';

  @override
  String get calFeedNone => 'You have no link yet.';

  @override
  String calFeedActive(String date) {
    return 'Link made on $date.';
  }

  @override
  String get calFeedCreate => 'Create link';

  @override
  String get calFeedRotate => 'New link';

  @override
  String get calFeedRevoke => 'Revoke link';

  @override
  String get calFeedCopy => 'Copy link';

  @override
  String get calFeedCopied => 'Copied';

  @override
  String get calFeedShownOnce =>
      'Copy the link now and add it to your calendar app as a subscription: it is shown only once. A new link stops the old one.';

  @override
  String get calFeedRevoked => 'The link no longer works.';

  @override
  String chatterMeetingAnswered(String who, String answer, String title) {
    return '$who answered \"$answer\" to the meeting invitation \"$title\"';
  }

  @override
  String get calErrInterval => 'Enter a repeat interval of 1 or more';

  @override
  String get calErrOccurrenceOnly =>
      'For this meeting only, you can change the time, title, place, link and description. To change all day, the guests, who can see it, the time zone or the repetition, choose the following or all meetings.';

  @override
  String calRepeatOnZone(String zone) {
    return 'On (days in $zone)';
  }

  @override
  String get calSettingsMicrosoft =>
      'Put my meetings in my Microsoft 365 calendar';

  @override
  String get calSettingsMicrosoftHint =>
      'Meetings you organize from now on go to the Outlook calendar of your e-mail address in TradoCraft, and Outlook sends the invitations and collects the answers. A meeting that repeats in a way Outlook cannot (for example on the 31st) keeps its invitations by e-mail.';

  @override
  String get calMicrosoftTitle => 'Microsoft 365 calendars';

  @override
  String get calMicrosoftHint =>
      'The company\'s Entra application (application permission Calendars.ReadWrite). The worker reads its secret from MAILBOX_SECRET_<name>, allowed by MAILBOX_BIND_<name>, as for a helpdesk mailbox.';

  @override
  String get calMicrosoftTenant => 'Tenant (directory id or domain)';

  @override
  String get calMicrosoftClient => 'Application (client) id';

  @override
  String get calMicrosoftSecretRef => 'Secret name';

  @override
  String get calMicrosoftActive => 'Sync switched on';

  @override
  String get calMicrosoftSave => 'Save connection';

  @override
  String get calMicrosoftRemove => 'Remove connection';

  @override
  String get calMicrosoftSaved => 'Connection saved.';

  @override
  String calMicrosoftError(String error) {
    return 'Last attempt failed: $error';
  }

  @override
  String calMicrosoftOk(String at) {
    return 'Last synced: $at';
  }

  @override
  String get calMicrosoftWaiting => 'Not synced yet.';

  @override
  String get calSettingsGoogle => 'Put my meetings in my Google calendar';

  @override
  String get calSettingsGoogleHint =>
      'Meetings you organize from now on go to the Google calendar of your e-mail address in TradoCraft, and Google sends the invitations and collects the answers. Your meetings go to one calendar: Microsoft 365 or Google.';

  @override
  String get calGoogleTitle => 'Google calendars';

  @override
  String get calGoogleHint =>
      'The company\'s Google Workspace service account, with domain-wide delegation for the scope https://www.googleapis.com/auth/calendar.events. The worker finds its key (the JSON key file) in MAILBOX_SECRET_<name>, allowed by MAILBOX_BIND_<name>.';

  @override
  String get calGoogleAccount => 'Service account (address)';

  @override
  String get accTitle => 'Accounting';

  @override
  String get accEntries => 'Entries';

  @override
  String get accEntry => 'Journal entry';

  @override
  String get accChart => 'Chart of accounts';

  @override
  String get accJournals => 'Journals';

  @override
  String get accJournal => 'Journal';

  @override
  String get accKind => 'Kind';

  @override
  String get accKindAsset => 'Asset';

  @override
  String get accKindLiability => 'Liability';

  @override
  String get accKindEquity => 'Equity';

  @override
  String get accKindIncome => 'Income';

  @override
  String get accKindExpense => 'Expense';

  @override
  String get accKindFixedWhenUsed =>
      'The kind cannot change once the account has entries.';

  @override
  String get accSubkind => 'Subkind';

  @override
  String get accSubkindHint =>
      'For example receivable, payable, bank, cash, stock or vat';

  @override
  String get accReconcilable => 'Reconcilable';

  @override
  String get accNewAccount => 'New account';

  @override
  String get accLedger => 'Ledger';

  @override
  String get accNewJournal => 'New journal';

  @override
  String get accJournalGeneral => 'General';

  @override
  String get accJournalSales => 'Sales';

  @override
  String get accJournalPurchase => 'Purchases';

  @override
  String get accJournalBank => 'Bank';

  @override
  String get accJournalCash => 'Cash';

  @override
  String get accJournalStock => 'Stock';

  @override
  String get accJournalOpening => 'Opening';

  @override
  String get accJournalClosing => 'Closing';

  @override
  String get accDraft => 'Draft';

  @override
  String get accPosted => 'Posted';

  @override
  String get accNumber => 'Number';

  @override
  String get accReference => 'Reference';

  @override
  String get accMemo => 'Memo';

  @override
  String get accDebit => 'Debit';

  @override
  String get accCredit => 'Credit';

  @override
  String get accBalance => 'Balance';

  @override
  String get accAccount => 'Account';

  @override
  String get accAccountHint => 'Code or name';

  @override
  String get accLabel => 'Label';

  @override
  String get accNewEntry => 'New entry';

  @override
  String get accAddLine => 'Add line';

  @override
  String get accRemoveLine => 'Remove line';

  @override
  String get accSaveDraft => 'Save draft';

  @override
  String get accPost => 'Post';

  @override
  String get accEntryPosted => 'The entry is posted.';

  @override
  String get accReverse => 'Reverse';

  @override
  String get accReversalOf => 'Reversal of';

  @override
  String get accReversedBy => 'Reversed by';

  @override
  String get accSourceDocument => 'Source document';

  @override
  String get accDeleteDraft => 'Delete draft';

  @override
  String get accDeleteDraftConfirm =>
      'Delete this draft entry? This cannot be undone.';

  @override
  String get accEntryChangedElsewhere =>
      'This entry was changed by someone else. Reload it to see the latest version.';

  @override
  String get accJournalRequired => 'Choose a journal.';

  @override
  String get accDateInvalid => 'Enter a date as dd/mm/yyyy.';

  @override
  String get accAccountRequired =>
      'Every line with an amount needs an account.';

  @override
  String get accAmountInvalid =>
      'An amount is not a number; correct it or clear it.';

  @override
  String get accBalanced => 'Balanced';

  @override
  String get accEntryShortcuts =>
      'Ctrl+S saves the draft, Ctrl+Enter posts it, Ctrl+L adds a line; Enter on the last credit also adds one.';

  @override
  String get accOpening => 'Opening balance';

  @override
  String get accClosing => 'Closing balance';

  @override
  String get accLedgerEmpty => 'No posted lines.';

  @override
  String get accLedgerTruncated =>
      'Only the first lines are shown; narrow the period to see the rest.';

  @override
  String accOutOfBalance(String amount) {
    return 'Out of balance by $amount';
  }

  @override
  String get accPosting => 'Posting';

  @override
  String get accAutomaticPosting => 'Automatic posting';

  @override
  String get accAutomaticPostingHint =>
      'Customer invoices and credit notes post to the ledger when the document is posted, goods receipts when they are booked, and supplier invoices when they are approved. It can only be switched on when every posting role has an account.';

  @override
  String get accSetupTitle => 'Start with a standard set of accounts';

  @override
  String get accSetupHint =>
      'Adds a generic chart of accounts, the journals, an account for every posting role, the VAT rates of your country and a fiscal year for this calendar year. What is there already is left as it is.';

  @override
  String get accSetupRun => 'Set up accounting';

  @override
  String accSetupDone(int accounts, int journals) {
    return 'Accounting is set up: $accounts accounts and $journals journals added.';
  }

  @override
  String get accBackfill => 'Post earlier documents';

  @override
  String get accBackfillHint =>
      'Posts what was booked while automatic posting was off, each document on its own date, with the accounts mapped now: check them first. You see what would be posted before anything is.';

  @override
  String accBackfillPreview(int count) {
    return '$count entries would be posted. Their dates need open periods.';
  }

  @override
  String accBackfillDone(int count) {
    return '$count entries posted.';
  }

  @override
  String get accBackfillNothing => 'There are no earlier documents to post.';

  @override
  String get accBackfillBlocked =>
      'These cannot be posted automatically, because the entry of the document in brackets was reversed or is on another account. Book them by hand:';

  @override
  String get accBackfillRun => 'Post them';

  @override
  String accBackfillKind(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'customer_invoice': 'Customer invoices',
      'customer_credit_note': 'Credit notes',
      'goods_receipt': 'Goods receipts',
      'stock_opening_value': 'Opening stock value',
      'delivery_note': 'Shipments',
      'production_order': 'Production orders',
      'stock_count': 'Stock counts',
      'stock_move': 'Stock moves',
      'supplier_invoice': 'Supplier invoices',
      'replaced_invoice_lines': 'Revaluations of replaced invoice lines',
      'landed_cost': 'Landed costs',
      'deleted_landed_cost': 'Landed costs taken back, of deleted invoices',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get accExports => 'Exports';

  @override
  String get accExportHint =>
      'Exports the posted entries not exported yet, for your accounting package, as CSV or as XML. Each entry goes into one export; an earlier file can be downloaded again.';

  @override
  String accExportPending(int count, String total) {
    return '$count entries to export, $total in debits.';
  }

  @override
  String get accExportNothing => 'There are no posted entries left to export.';

  @override
  String get accExportRun => 'Export';

  @override
  String get accExportAllJournals => 'All journals';

  @override
  String accExportDone(int number, int count) {
    return 'Export $number has $count entries.';
  }

  @override
  String accExportNumber(int number) {
    return 'Export $number';
  }

  @override
  String accExportLine(int count, String total, String name, String date) {
    return '$count entries, $total, by $name on $date';
  }

  @override
  String get accExportNone => 'No exports yet.';

  @override
  String get accExportDownload => 'Download';

  @override
  String get accBank => 'Bank';

  @override
  String get accBankHint =>
      'Import the statements of your bank and say what each movement is. Nothing is booked before you confirm it.';

  @override
  String get accBankImport => 'Import statement';

  @override
  String accBankImported(int count) {
    return 'Statements imported: $count';
  }

  @override
  String get accBankAccounts => 'Bank accounts';

  @override
  String get accBankNoAccounts =>
      'Add your bank account first, then import its statements.';

  @override
  String get accBankNewAccount => 'New bank account';

  @override
  String get accBankJournalNeeded => 'Bank journal';

  @override
  String get accBankNoJournal =>
      'There is no bank journal with a default account. Add one under Journals first.';

  @override
  String get accBankJournalOff =>
      'This journal is switched off or has no default account. Choose another one, or switch the bank account off.';

  @override
  String get accBankNone => 'No statements yet.';

  @override
  String accBankToDo(int open, int lines) {
    return '$open of $lines to do';
  }

  @override
  String get accBankDone => 'Done';

  @override
  String get accBankGap => 'A statement before this one is missing.';

  @override
  String accBankDuplicate(String date) {
    return 'Also on the statement of $date. Nothing to do.';
  }

  @override
  String accBankMaybeDuplicate(String date) {
    return 'Perhaps also on the statement of $date. Is it the same payment?';
  }

  @override
  String get accBankSamePayment => 'Same payment';

  @override
  String accBankDuplicates(int count) {
    return '$count also on another statement';
  }

  @override
  String accBankBalance(String opening, String closing) {
    return 'Balance $opening → $closing';
  }

  @override
  String get accBankAll => 'All statements';

  @override
  String accBankConfirmCertain(int count) {
    return 'Confirm $count certain';
  }

  @override
  String get accBankDelete => 'Delete statement';

  @override
  String get accBankDeleteAsk =>
      'Delete this statement? You can import it again.';

  @override
  String get accBankCertain => 'Certain';

  @override
  String get accBankLikely => 'Check this';

  @override
  String get accBankWhyReference => 'payment reference';

  @override
  String get accBankWhyBatch => 'payment references of the batch';

  @override
  String accBankWhyRegistered(String number) {
    return 'registered before as $number';
  }

  @override
  String get accBankWhyNumber => 'invoice number in the text';

  @override
  String get accBankWhyAccount => 'account used before';

  @override
  String get accBankConfirm => 'Confirm';

  @override
  String get accBankMatch => 'Match…';

  @override
  String accBankLinked(String number) {
    return 'Linked to $number';
  }

  @override
  String accBankBooked(String number) {
    return 'Booked as $number';
  }

  @override
  String get accBankUndoAsk =>
      'Undo this? The entry is reversed and the items it settled are open again.';

  @override
  String accBankBatch(int count) {
    return 'Batch of $count';
  }

  @override
  String get accBankPartner => 'Find a customer or supplier';

  @override
  String get accBankForPartner => 'Amount for these items';

  @override
  String accBankSettles(String currency) {
    return 'Settles in $currency';
  }

  @override
  String accBankRest(String amount) {
    return '$amount goes to an account:';
  }

  @override
  String get accBankRestLabel => 'Description';

  @override
  String accBankAdvance(String name) {
    return 'No items picked: the amount stays open for $name.';
  }

  @override
  String get accBankBook => 'Book';

  @override
  String get accOpenItems => 'Open items';

  @override
  String get accOpenItemsHint =>
      'Invoices, bills and payments that are not settled yet. Select items of one partner to reconcile them, or to register what was received or paid for them.';

  @override
  String get accOpenCustomers => 'Customers';

  @override
  String get accOpenSuppliers => 'Suppliers';

  @override
  String get accOpenNone => 'Nothing is open.';

  @override
  String accOpenDue(String date) {
    return 'due $date';
  }

  @override
  String accOpenResidual(String residual, String amount) {
    return '$residual open of $amount';
  }

  @override
  String accOpenSelected(int count, String total) {
    return '$count selected, $total';
  }

  @override
  String get accOnePartner => 'Select items of one partner.';

  @override
  String get accReconcile => 'Reconcile';

  @override
  String get accReconciled => 'The reconciliation is saved.';

  @override
  String get accUndo => 'Undo';

  @override
  String get accRegisterPayment => 'Register payment';

  @override
  String get accPaymentDiscount => 'Early-payment discount';

  @override
  String get accPaymentReference => 'Reference';

  @override
  String accPaymentRegistered(String number) {
    return '$number is registered.';
  }

  @override
  String get accAccountMappings => 'Account mappings';

  @override
  String get accTaxMappings => 'Tax mappings';

  @override
  String get accAddOverride => 'Add override';

  @override
  String get accCompanyWide => 'Whole company';

  @override
  String get accNoAccount => 'No account';

  @override
  String get accRole => 'Posting role';

  @override
  String get accDirection => 'Direction';

  @override
  String get accDirectionSales => 'Sales';

  @override
  String get accDirectionPurchase => 'Purchases';

  @override
  String get accVatRate => 'VAT rate';

  @override
  String get accTaxCode => 'Tax code';

  @override
  String get accBaseTags => 'Base tags';

  @override
  String get accTaxTags => 'VAT tags';

  @override
  String get accTagsHint => 'Separated by commas';

  @override
  String get accNewTaxMapping => 'New tax mapping';

  @override
  String get accRemoveMappingConfirm => 'Remove this mapping?';

  @override
  String signInWith(String name) {
    return 'Sign in with $name';
  }

  @override
  String get signInOrOther => 'or';

  @override
  String get signInWaiting =>
      'Continue in your browser. This window waits until you have signed in there.';

  @override
  String get signInNoBrowserHint =>
      'No browser opened? Copy the link and open it yourself.';

  @override
  String get signInCopyLink => 'Copy link';

  @override
  String get signInLinkCopied => 'Link copied';

  @override
  String get signInErrNoBrowserAnswer =>
      'No answer came back from the browser. The identity provider may not accept this app\'s sign-in address; ask your administrator.';

  @override
  String get signInErrRejected => 'The identity provider refused the sign-in.';

  @override
  String get signInErrUnreachable =>
      'The identity provider cannot be reached. Check the connection and try again.';

  @override
  String get signInErrInsecure =>
      'Sign-in tokens are not sent over an unencrypted connection to another computer. Use an https:// address (plain http is only allowed for localhost).';

  @override
  String get signInExpired =>
      'Your sign-in has ended. Sign in again to continue.';

  @override
  String get signInMemoryOnly =>
      'The sign-in could not be stored securely on this device, so it lasts only until the app closes.';

  @override
  String get finMatchOverCredited => 'credits more than billed';

  @override
  String get finCreditNote => 'Credit note';

  @override
  String get finLandedSpread => 'Spread over receipts';

  @override
  String get finLandedCosts => 'Landed costs';

  @override
  String get finLandedHelp =>
      'The cost becomes part of the value of the goods you choose. For goods that have already left the stock, it is booked as a price difference.';

  @override
  String get finLandedBasis => 'Spread by';

  @override
  String get finLandedByValue => 'Value';

  @override
  String get finLandedByQuantity => 'Quantity';

  @override
  String get finLandedByWeight => 'Weight';

  @override
  String get finLandedSearch => 'Search a receipt, order, supplier or product';

  @override
  String get finLandedNone => 'No goods receipts found.';

  @override
  String get finLandedPreview => 'Show the shares';

  @override
  String finLandedChosen(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count lines chosen',
      one: '1 line chosen',
      zero: 'Nothing chosen',
    );
    return '$_temp0';
  }

  @override
  String get finLandedShare => 'Share';

  @override
  String get finLandedInStock => 'In stock value';

  @override
  String get finLandedIssued => 'Price difference';

  @override
  String finLandedEarlier(String amount) {
    return 'already $amount of landed costs';
  }

  @override
  String get finLandedNoWeight => 'no weight';

  @override
  String get finLandedTakeBack => 'Take back';

  @override
  String get finLandedTakeBackConfirm =>
      'What is still in stock of the cost leaves the stock value, and the whole amount is an expense again. You can then spread it differently.';

  @override
  String finLandedTakenBack(String date) {
    return 'Taken back on $date';
  }

  @override
  String get finCreateCreditNote => 'Create credit note';

  @override
  String finCreditsInvoice(String number) {
    return 'Credits invoice $number';
  }

  @override
  String get finCreditNoteHelp =>
      'Enter what the supplier credits of each invoice line. A line left empty is not credited.';

  @override
  String get finCreditNoteNoLines => 'Enter a quantity on at least one line.';

  @override
  String get finCreditNoteNumber => 'Credit note number';

  @override
  String get finCreditNotes => 'Credit notes';

  @override
  String get payRuns => 'Payment runs';

  @override
  String get payHint =>
      'A payment run pays the approved supplier invoices due by a date, less their credit notes, in one SEPA credit transfer file. A second person approves the run before the file is made, unless the finance settings let one person pay alone; the payment of the batch on the bank statement then books it.';

  @override
  String get payNew => 'New payment run';

  @override
  String get payNone => 'No payment runs yet.';

  @override
  String get payNoBankAccount =>
      'Record a bank account in euros, with an active bank journal, under Accounting › Bank statements first.';

  @override
  String paySkipped(String reasons) {
    return 'Not in this run: $reasons';
  }

  @override
  String get payStatusDraft => 'Draft';

  @override
  String get payStatusApproved => 'Approved';

  @override
  String get payStatusExported => 'File made';

  @override
  String get payStatusExecuted => 'Executed';

  @override
  String get payStatusCancelled => 'Cancelled';

  @override
  String payExecutionOn(String date) {
    return 'Paid on $date';
  }

  @override
  String payPlannedOn(String date) {
    return 'To be paid on $date';
  }

  @override
  String payDueByOn(String date) {
    return 'Due by $date';
  }

  @override
  String payTransfers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count transfers',
      one: '1 transfer',
      zero: 'no transfers',
    );
    return '$_temp0';
  }

  @override
  String get payBankAccount => 'Pay from';

  @override
  String get payDueBy => 'Invoices due by';

  @override
  String get payExecutionDate => 'Day the bank pays';

  @override
  String get payPrepare => 'Prepare';

  @override
  String get payApprove => 'Approve';

  @override
  String get payExport => 'Make the file';

  @override
  String get payDownload => 'Download the file';

  @override
  String get payExecute => 'Book as paid';

  @override
  String get payCancelRun => 'Cancel the run';

  @override
  String payCancelTitle(String number) {
    return 'Cancel $number?';
  }

  @override
  String get payCancelBody =>
      'Its invoices become open again and can be paid in another run.';

  @override
  String get payNotUploaded => 'The file was not uploaded to the bank';

  @override
  String get payRemove => 'Take out of the run';

  @override
  String get payRemoved => 'taken out';

  @override
  String payRejectTitle(String supplier) {
    return 'Take $supplier out of the run?';
  }

  @override
  String get payRejectBody =>
      'Only for a transfer that the bank rejected. Its invoices become open again, and the file of this run can no longer be downloaded. If the file was not uploaded yet, cancel the run instead.';

  @override
  String get payBankRejected => 'The bank rejected this transfer';

  @override
  String get payUndo => 'Undo the booking';

  @override
  String payUndoTitle(String number) {
    return 'Undo the booking of $number?';
  }

  @override
  String get payUndoBody =>
      'Its entry is reversed, and its invoices are in payment again.';

  @override
  String get payCreditNote => 'credit note';

  @override
  String payDue(String date) {
    return 'Due $date';
  }

  @override
  String payEntry(String number) {
    return 'Entry $number';
  }

  @override
  String get sbaTitle => 'Supplier bank accounts';

  @override
  String get sbaHint =>
      'Payment runs pay suppliers on these accounts. A new or changed account is paid only once a second person confirmed it, preferably by calling the supplier on a number you already had. When the finance settings let one person pay alone, that person confirms it.';

  @override
  String get sbaAdd => 'Add a bank account';

  @override
  String get sbaNone => 'No supplier bank accounts.';

  @override
  String get sbaUnconfirmedOnly => 'Waiting for confirmation';

  @override
  String get sbaUnconfirmed => 'Waiting for confirmation';

  @override
  String get sbaConfirmed => 'Confirmed';

  @override
  String sbaChangedOn(String date) {
    return 'changed on $date';
  }

  @override
  String sbaConfirmedOn(String date) {
    return 'confirmed on $date';
  }

  @override
  String get sbaConfirm => 'Confirm';

  @override
  String sbaConfirmTitle(String supplier) {
    return 'Confirm the account of $supplier?';
  }

  @override
  String sbaConfirmBody(String iban) {
    return 'Confirm only once you checked $iban with the supplier yourself.';
  }

  @override
  String sbaDeleteConfirm(String supplier) {
    return 'Remove the bank account of $supplier?';
  }

  @override
  String get sbaIban => 'IBAN';

  @override
  String get sbaBic => 'BIC (optional)';

  @override
  String get sbaHolder => 'Account holder (optional)';

  @override
  String get sbaHolderHelp => 'When it differs from the supplier\'s name';

  @override
  String get sbaNeedsConfirmation =>
      'A second person confirms the account before it is paid, unless one person may pay alone.';

  @override
  String get finPaymentInPayment => 'In payment';

  @override
  String get finPaymentsOnePerson => 'One person may pay alone';

  @override
  String get finPaymentsOnePersonHelp =>
      'Lets the person who prepared a payment run approve it, and the person who entered a supplier bank account confirm it. Only for companies with a single person in finance.';

  @override
  String get finRemittanceReference => 'Payment reference';

  @override
  String get finRemittanceReferenceHelp =>
      'The reference the supplier asks to be paid with: +++090/9337/55493+++, RF… or a text; a payment run sends it when the transfer pays only this invoice';

  @override
  String accBankWhyRun(String number, int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count transfers',
      one: '1 transfer',
    );
    return 'payment run $number, $_temp0';
  }

  @override
  String get tplDocCustomerStatement => 'Customer statement';

  @override
  String get accAged => 'Aged balances';

  @override
  String get accAgedHint =>
      'What is open at the end of a day, by how long it is overdue, in the company currency. Payments and credits that settle no invoice yet are subtracted. Select a row for its items.';

  @override
  String accAgedOn(String date) {
    return 'On $date';
  }

  @override
  String get accAgedPartner => 'Name';

  @override
  String get accAgedNotDue => 'Not due';

  @override
  String accAgedDays(String range) {
    return '$range days';
  }

  @override
  String get accAgedNoPartner => 'Without customer or supplier';

  @override
  String accAgedAgrees(String accounts) {
    return 'The total is the balance of $accounts on that day.';
  }

  @override
  String accAgedDiffers(String account, String open, String balance) {
    return '$account: the items add up to $open, but the balance is $balance.';
  }

  @override
  String get accStatementPdf => 'Statement as PDF';

  @override
  String get accStatementMail => 'Mail the statement';

  @override
  String get accStatementTo => 'Send to';

  @override
  String accStatementSent(String to) {
    return 'The statement is on its way to $to.';
  }

  @override
  String get accRevalue => 'Revalue foreign currency';

  @override
  String get accRevalueHint =>
      'Books what open invoices and bills in a foreign currency are worth more or less at the rates of a day, and takes it back the day after.';

  @override
  String accRevalueLine(String booked, String value, String rate, String date) {
    return 'booked at $booked, worth $value at $rate (rate of $date)';
  }

  @override
  String accRevalueTotals(String gain, String loss) {
    return 'Gain $gain, loss $loss';
  }

  @override
  String get accRevalueNothing => 'There is nothing to revalue on this day.';

  @override
  String get accRevalueBooked =>
      'This day is revalued already. Undo that first to do it again.';

  @override
  String get accRevalueBook => 'Book';

  @override
  String get accRevalueEarlier => 'Earlier revaluations';

  @override
  String get accRevalueUndone => 'Undone';

  @override
  String accRevalueUndoAsk(String date) {
    return 'Undo the revaluation of $date? The opposite entries are posted on the same days.';
  }

  @override
  String get accReports => 'Financial reports';

  @override
  String get accReportProfitLoss => 'Profit and loss';

  @override
  String get accReportBalanceSheet => 'Balance sheet';

  @override
  String get accReportTrialBalance => 'Trial balance';

  @override
  String get accReportVat => 'VAT by grid';

  @override
  String get accReportGeneralLedger => 'General ledger';

  @override
  String get accReportYear => 'Fiscal year';

  @override
  String get accReportFrom => 'From period';

  @override
  String get accReportTo => 'To period';

  @override
  String get accReportFirst => 'The first';

  @override
  String get accReportLast => 'The last';

  @override
  String get accReportCompare => 'Compare with';

  @override
  String get accReportNoCompare => 'Nothing';

  @override
  String get accReportPreviousYear => 'The same periods last year';

  @override
  String get accReportPreviousPeriod => 'The periods before';

  @override
  String get accReportPerPeriod => 'A column per period';

  @override
  String get accReportAnalytic => 'Analytic';

  @override
  String get accReportAll => 'The whole company';

  @override
  String accReportPerValue(String dimension) {
    return 'A column per value of $dimension';
  }

  @override
  String get accReportWithoutValue => 'Without value';

  @override
  String get accReportLayout => 'Layout';

  @override
  String get accReportDefaultLayout => 'The default';

  @override
  String get accReportAccounts => 'Show the accounts';

  @override
  String get accReportFileOnly =>
      'This report can be long, so it is made as a file. One account can be read on the screen from the chart of accounts.';

  @override
  String get accReportUnassigned => 'Not in the layout';

  @override
  String get accReportUnassignedHint =>
      'The layout has no line for some accounts. The totals do not include them; they are shown as debit minus credit.';

  @override
  String get accReportOpening => 'Opening balance';

  @override
  String get accReportClosing => 'Closing balance';

  @override
  String get accReportBalance => 'Balance';

  @override
  String get accReportGrid => 'Grid';

  @override
  String get accReportVatHint =>
      'What was booked with each grid of the VAT mappings, to check against the return. Select a row for its lines.';

  @override
  String get accReportNoGrids =>
      'Nothing was booked with a grid. Fill in the grids of the VAT mappings under Posting; they count for entries posted after that.';

  @override
  String get accReportBelgianVat => 'VAT return (Belgium)';

  @override
  String get accReportBelgianVatHint =>
      'The amounts for the grids of the periodic return, from posted invoices and credit notes. Entries made by hand count when their lines have a grid. Choose one month or quarter. Select a grid for its entries.';

  @override
  String get accReportBelgianVatEmpty => 'No amounts for these periods.';

  @override
  String get accReportClientListing => 'Client listing (Belgium)';

  @override
  String get accReportClientListingHint =>
      'Customers with a Belgian VAT number and more than 250 euro of turnover in the year after credit notes, or below -250. File it at Intervat by 31 March.';

  @override
  String get accReportIntraEuListing => 'Intra-EU listing (Belgium)';

  @override
  String get accReportIntraEuListingHint =>
      'Sales to customers with a VAT number of another EU country. L is goods, S is services. Choose the month or quarter of your VAT return.';

  @override
  String get accReportListingEmpty => 'No customers to list.';

  @override
  String get accReportCalendarYear => 'Calendar year';

  @override
  String get accReportTurnover => 'Turnover excl. VAT';

  @override
  String get accReportVatAmount => 'VAT';

  @override
  String get accReportListingCode => 'Code';

  @override
  String get accReportCorrects => 'Corrects';

  @override
  String get accReportIntervat => 'File for Intervat';

  @override
  String get accIntervatHint =>
      'Makes the XML file that you upload at Intervat. TradoCraft does not send it. Check the figures and the messages above the report first.';

  @override
  String get accIntervatRefund => 'Ask to pay out the VAT that comes back';

  @override
  String get accIntervatNoListing =>
      'There are no customers for the yearly client listing';

  @override
  String get accIntervatReplaces => 'Replaces the filing with this reference';

  @override
  String get accIntervatReplacesHint =>
      'Only when you correct what you filed before. The reference is on the receipt of Intervat.';

  @override
  String get accIntervatMake => 'Make the file';

  @override
  String get finNature => 'Kind of purchase';

  @override
  String get finNatureAutomatic => 'Follows the product';

  @override
  String get finNatureGoods => 'Goods to sell or use';

  @override
  String get finNatureOtherGoods => 'Other goods';

  @override
  String get finNatureServices => 'Services';

  @override
  String get finNatureInvestment => 'Investment goods';

  @override
  String get accReportWithoutGrid => 'On VAT accounts without a grid';

  @override
  String get accReportWithoutGridHint =>
      'Entries made by hand, such as the payment of the VAT, or VAT mappings without grids.';

  @override
  String accReportTruncated(int count) {
    return 'Only the first $count lines are shown.';
  }

  @override
  String get tplDocFinancialReport => 'Financial report';

  @override
  String get accReportLedgerResult => 'Result in the ledger';

  @override
  String get accReportLedgerScope =>
      'The ledger behind an account shows all its entries on these days, not only those of the analytic value.';

  @override
  String get accReportCashFlow => 'Cash flow';

  @override
  String get rsSourceFinancial => 'Financial report';

  @override
  String get rsPeriodLastFiscal => 'The last period that has ended';

  @override
  String get rsPeriodYearToDate => 'The fiscal year up to that period';

  @override
  String get rsPeriodLastYear => 'The last fiscal year that has ended';

  @override
  String get accAssets => 'Fixed assets';

  @override
  String get accNewAsset => 'New asset';

  @override
  String get accAssetCategories => 'Asset categories';

  @override
  String get accNewAssetCategory => 'New category';

  @override
  String get accAssetNoCategory =>
      'There is no asset category yet. Add one under Accounting > Fixed assets > Asset categories.';

  @override
  String get accAssetAccount => 'Asset account';

  @override
  String get accDepreciationAccount => 'Account of what was depreciated';

  @override
  String get accDepreciationExpense => 'Expense account';

  @override
  String get accAssetStart => 'In use from';

  @override
  String get accSalvageValue => 'Salvage value';

  @override
  String get accAssetMethod => 'Method';

  @override
  String get accMethodStraight => 'Straight-line';

  @override
  String get accMethodDeclining => 'Declining balance';

  @override
  String get accLifeMonths => 'Useful life in months';

  @override
  String get accDecliningRate => 'Rate per year (%)';

  @override
  String get accDecliningRateHint => 'Empty: twice the straight-line rate';

  @override
  String get accProration => 'First month';

  @override
  String get accProrationMonth => 'Counts in full';

  @override
  String get accProrationDay => 'Counts by its days';

  @override
  String get accAssetFromAccount => 'Bought on account';

  @override
  String get accAssetFromAccountHint =>
      'Activating the asset moves its value from this account to the asset account. Leave it empty when the value is there already.';

  @override
  String get accPriorDepreciation => 'Depreciated earlier, outside TradoCraft';

  @override
  String get accPriorUntil => 'Depreciated earlier until';

  @override
  String get accDepreciated => 'Depreciated';

  @override
  String get accBookValue => 'Book value';

  @override
  String get accAssetEntry => 'Entry';

  @override
  String get accAssetActivate => 'Activate';

  @override
  String accAssetActivateAsk(String number) {
    return 'Activate $number? Its value and start date are fixed after that, and its depreciation can be posted.';
  }

  @override
  String get accAssetToDraft => 'Back to draft';

  @override
  String accAssetToDraftAsk(String number) {
    return 'Take $number back to draft? The entry that moved its value, if there is one, is reversed.';
  }

  @override
  String get accAssetUndo => 'Undo last month';

  @override
  String accAssetUndoAsk(String date) {
    return 'Undo the depreciation of $date? The entry is reversed.';
  }

  @override
  String accAssetDeleteAsk(String number) {
    return 'Delete $number?';
  }

  @override
  String get accAssetOtherDate => 'Another date for the entry';

  @override
  String get accDepreciation => 'Depreciation';

  @override
  String get accDepreciationHint =>
      'Posts one entry per asset and month, for every month that is not posted yet.';

  @override
  String accDepreciationThrough(String date) {
    return 'Through $date';
  }

  @override
  String get accDepreciationMonth => 'Month ending';

  @override
  String accDepreciationMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count months',
      one: '1 month',
    );
    return '$_temp0';
  }

  @override
  String accDepreciationTotal(String amount) {
    return 'Total: $amount';
  }

  @override
  String get accDepreciationNothing => 'Nothing is due.';

  @override
  String accDepreciationDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count entries posted',
      one: '1 entry posted',
    );
    return '$_temp0';
  }

  @override
  String get accDepreciationPlanned => 'Planned';

  @override
  String get accDepreciationAutomatic => 'Post every month automatically';

  @override
  String get accDepreciationAutomaticHint =>
      'When a month is over, its depreciation is posted in the name of who switches this on.';

  @override
  String get accDepreciationProblem =>
      'The last automatic run could not do everything:';

  @override
  String get accAssetFromLine => 'Create asset';

  @override
  String get accAssetPerUnit => 'One asset per unit';

  @override
  String accAssetsMade(String numbers) {
    return 'Added as drafts: $numbers';
  }

  @override
  String get accAssetDispose => 'Sell or dispose of';

  @override
  String get accAssetDisposed => 'Sold or disposed of';

  @override
  String get accAssetDisposedOn => 'Day it left';

  @override
  String get accAssetProceeds => 'Sold for, without VAT';

  @override
  String get accAssetProceedsHint =>
      'Leave this empty when it was thrown away.';

  @override
  String get accAssetProceedsAccount => 'The sale is booked on';

  @override
  String get accAssetProceedsAccountHint =>
      'Usually the revenue account of the sales invoice. The price moves from there to the profit or loss of the asset.';

  @override
  String accAssetDisposalDepreciation(String amount) {
    return 'Depreciation posted first: $amount';
  }

  @override
  String accAssetDisposalBookValue(String amount) {
    return 'Book value then: $amount';
  }

  @override
  String accAssetDisposalGain(String amount) {
    return 'Profit: $amount';
  }

  @override
  String accAssetDisposalLoss(String amount) {
    return 'Loss: $amount';
  }

  @override
  String get accAssetResult => 'Profit or loss';

  @override
  String get accAssetDisposalEntry => 'Entry of the disposal';

  @override
  String get accAssetDisposalUndo => 'Undo disposal';

  @override
  String accAssetDisposalUndoAsk(String number) {
    return 'Undo the disposal of $number? Its entry and the depreciation posted with it are reversed, and the asset is active again.';
  }

  @override
  String get accAssetGainAccount => 'Account for profit on a sale';

  @override
  String get accAssetLossAccount => 'Account for loss on a disposal';

  @override
  String get accReportFixedAssets => 'Depreciation table';

  @override
  String get whPickLists => 'Pick lists';

  @override
  String get whPickList => 'Pick list';

  @override
  String get whWavePlan => 'Plan picking';

  @override
  String get whWaveCreate => 'Make pick lists';

  @override
  String get whWaveHelp =>
      'Choose the delivery notes to pick in one walk. Only planned notes with lines that are not on a pick list yet are shown.';

  @override
  String get whWaveSplit => 'One list per zone';

  @override
  String get whWaveSplitHelp => 'So several people can pick at the same time';

  @override
  String whWaveMade(String numbers) {
    return 'Made: $numbers';
  }

  @override
  String get whWaveNothing => 'Nothing to pick.';

  @override
  String get whWave => 'Wave';

  @override
  String get whZone => 'Zone';

  @override
  String get whAllZones => 'All zones';

  @override
  String get whAllWarehouses => 'All warehouses';

  @override
  String whPlannedFrom(String date) {
    return 'From $date';
  }

  @override
  String whPlannedTo(String date) {
    return 'Up to $date';
  }

  @override
  String get whLinesToPick => 'To pick';

  @override
  String get whAssignedTo => 'Picked by';

  @override
  String get whAnybody => 'Anybody';

  @override
  String get whMine => 'Assigned to me';

  @override
  String get whTake => 'I pick this list';

  @override
  String get whStatusOpen => 'open';

  @override
  String get whStatusCompleted => 'completed';

  @override
  String get whProgress => 'Progress';

  @override
  String get whLinePicked => 'picked';

  @override
  String whLineShort(String picked, String asked) {
    return 'short: $picked of $asked picked';
  }

  @override
  String get whLineReleased => 'released';

  @override
  String whScanLocation(String location) {
    return 'Scan location $location';
  }

  @override
  String whScanProduct(String product) {
    return 'Scan $product';
  }

  @override
  String whScanLot(String lot) {
    return 'Scan lot $lot';
  }

  @override
  String get whScanAnyLot => 'Scan the lot';

  @override
  String get whScanSerial => 'Scan the serial number';

  @override
  String whWrongLocation(String location) {
    return 'Wrong place: this pick is at $location.';
  }

  @override
  String whLocationFirst(String location) {
    return 'First scan the location $location.';
  }

  @override
  String whWrongLot(String lot) {
    return 'Wrong lot: take lot $lot.';
  }

  @override
  String whWrongSerial(String serial) {
    return 'Wrong unit: take serial number $serial.';
  }

  @override
  String whTooMany(String quantity) {
    return 'More than asked: only $quantity to pick.';
  }

  @override
  String whCounted(String counted, String asked) {
    return '$counted of $asked scanned';
  }

  @override
  String whPickedAll(String quantity) {
    return '$quantity picked';
  }

  @override
  String get whPickLess => 'Less found';

  @override
  String get whSkip => 'Later';

  @override
  String get whFoundQuantity => 'How much did you pick?';

  @override
  String get whShortReason => 'Why is it less?';

  @override
  String get whReasonNotFound => 'Not there';

  @override
  String get whReasonTooFew => 'Not enough there';

  @override
  String get whReasonDamaged => 'Damaged';

  @override
  String get whReasonOther => 'Other';

  @override
  String get whShortRest => 'And the rest?';

  @override
  String get whBackOrder => 'Deliver it later';

  @override
  String get whBackOrderHelp =>
      'It stays open on the order for a next delivery.';

  @override
  String get whReallocate => 'Look for it elsewhere';

  @override
  String get whReallocateHelp =>
      'What is in stock at other places is added to this list.';

  @override
  String whReallocated(String quantity) {
    return '$quantity found elsewhere and added to the list';
  }

  @override
  String get whNothingElsewhere =>
      'Nothing found elsewhere: it stays open on the order.';

  @override
  String get whListDone => 'Everything on this list is done.';

  @override
  String get whListClose => 'Close list';

  @override
  String get whListCloseConfirm =>
      'The lines that are not picked yet are released, so that they can go on another list.';

  @override
  String get whPack => 'Pack';

  @override
  String get whPackages => 'Packages';

  @override
  String whPackage(int position) {
    return 'Package $position';
  }

  @override
  String get whNewPackage => 'New package';

  @override
  String get whPackageType => 'Type';

  @override
  String get whTypeBox => 'Box';

  @override
  String get whTypePallet => 'Pallet';

  @override
  String get whTypeCrate => 'Crate';

  @override
  String get whTypeEnvelope => 'Envelope';

  @override
  String get whTypeOther => 'Other';

  @override
  String get whWeight => 'Weight (kg)';

  @override
  String get whLength => 'Length (cm)';

  @override
  String get whWidth => 'Width (cm)';

  @override
  String get whHeight => 'Height (cm)';

  @override
  String get whSscc => 'SSCC';

  @override
  String get whSsccHelp => '18 digits; scan the label or type it. Optional.';

  @override
  String get whSsccGenerate => 'Make an SSCC';

  @override
  String get whPackageRemove => 'Remove package';

  @override
  String get whPackageRemoveConfirm => 'What is in it has to be packed again.';

  @override
  String get whPackageEmpty => 'Empty';

  @override
  String get whToPack => 'To pack';

  @override
  String whPackedOf(String packed, String quantity) {
    return '$packed of $quantity packed';
  }

  @override
  String whPackRest(int position) {
    return 'Rest in package $position';
  }

  @override
  String whPackedInto(String product, int position) {
    return '$product in package $position';
  }

  @override
  String whPackingInto(int position) {
    return 'Scan into package $position';
  }

  @override
  String whPackedAlready(String product) {
    return '$product is packed completely.';
  }

  @override
  String get whStillToPick => 'still to pick';

  @override
  String get whPackComplete => 'Everything is packed.';

  @override
  String get whPackingSlips => 'Packing slips';

  @override
  String get whPackageLabels => 'Package labels';

  @override
  String get whScanTracking =>
      'Scan or type the tracking number of the carrier.';

  @override
  String whBeingPicked(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count lines are still to be picked from a pick list. The lines cannot change until then.',
      one: '1 line is still to be picked from a pick list. Its lines cannot change until then.',
    );
    return '$_temp0';
  }

  @override
  String get whPickSequence => 'Pick order';

  @override
  String get whPickSequenceHelp =>
      'Pick lists follow these numbers from low to high; 0 comes last.';

  @override
  String get whPickSequenceInvalid => 'Enter a whole number of 0 or more.';

  @override
  String get putAwayTitle => 'Put away';

  @override
  String get putAwayRules => 'Put-away rules';

  @override
  String get putAwayRulesHelp =>
      'The rule for a product goes first, then the one for its family, then the one for everything. What no rule names goes where the product already is.';

  @override
  String get putAwayNewRule => 'New rule';

  @override
  String get putAwayNoRules => 'There are no rules yet.';

  @override
  String get putAwayGoods => 'For';

  @override
  String get putAwayFamily => 'Product family';

  @override
  String get putAwayEverything => 'Everything';

  @override
  String get putAwayOrder => 'Order';

  @override
  String get putAwayOrderHelp =>
      'Rules for the same goods are tried from low to high.';

  @override
  String get putAwayRuleIncomplete =>
      'Choose what the rule is for and where it goes.';

  @override
  String get putAwayNoPlace => 'Choose where it goes.';

  @override
  String get putAwayNoProposal =>
      'No rule names a place with room. Choose one yourself.';

  @override
  String get putAwayNothing => 'Nothing is waiting to be put away.';

  @override
  String get putAwayNoReceiving =>
      'This warehouse has no receiving location. Set the type of a location to Receiving under Warehouses.';

  @override
  String get putAwayScanGoods => 'Scan the goods';

  @override
  String get putAwayScanPlace => 'Scan the place';

  @override
  String get putAwayGoodsFirst => 'Scan or choose the goods first.';

  @override
  String get putAwayWrongPlace =>
      'Goods are not put away there: it is not a storage, picking or quarantine location of this warehouse.';

  @override
  String get locationPurposeLabel => 'Type';

  @override
  String get locationPurposeReceiving => 'Receiving';

  @override
  String get locationPurposeStorage => 'Storage';

  @override
  String get locationPurposePicking => 'Picking';

  @override
  String get locationPurposePacking => 'Packing';

  @override
  String get locationPurposeShipping => 'Shipping';

  @override
  String get locationPurposeQuarantine => 'Quarantine';

  @override
  String get locationReceivingHelp =>
      'Goods arrive here and wait to be put away.';

  @override
  String get locationQuarantineHelp =>
      'Stock here cannot be reserved, shipped or used.';

  @override
  String get locationMaxQuantity => 'Most stock units';

  @override
  String get locationMaxWeight => 'Most weight (kg)';

  @override
  String get locationMaxVolume => 'Most volume (m³)';

  @override
  String get locationLimitHelp =>
      'Empty: no limit. Only put-away keeps to the limits. A product without a weight or size does not count for that limit, but always counts for the units.';

  @override
  String get locationMixedProducts => 'Takes different products';

  @override
  String get locationMixedLots => 'Takes different lots of a product';

  @override
  String putAwayNotHere(String code) {
    return '$code is not waiting to be put away here.';
  }

  @override
  String putAwayOtherPlace(String place) {
    return '$place is not the place that was proposed. Scan it again or press the button to use it.';
  }

  @override
  String putAwayReserved(String amount) {
    return '$amount reserved for orders stays here';
  }

  @override
  String putAwayAnyOf(String zone) {
    return 'Any place in zone $zone';
  }

  @override
  String putAwayDone(String goods, String place) {
    return '$goods put away at $place';
  }

  @override
  String get whGs1Prefix => 'GS1 company prefix';

  @override
  String get whGs1PrefixHelp =>
      '4 to 12 digits, from your GS1 membership. Needed only to make SSCCs for package labels.';

  @override
  String get tplDocPackingSlip => 'Packing slip';

  @override
  String get tplDocPackageLabels => 'Package labels';

  @override
  String whWrongProduct(String product) {
    return 'Wrong product: take $product.';
  }

  @override
  String get accBudget => 'Budget';

  @override
  String get accBudgets => 'Budgets';

  @override
  String get accNewBudget => 'New budget';

  @override
  String get accBudgetApproved => 'Approved';

  @override
  String get accBudgetApprove => 'Approve';

  @override
  String accBudgetApproveAsk(String name) {
    return 'Approve budget $name? It can no longer change, and the reports of its year use it unless you choose another one.';
  }

  @override
  String get accBudgetToDraft => 'Back to draft';

  @override
  String accBudgetToDraftAsk(String name) {
    return 'Take budget $name back to draft? The reports then no longer use it by themselves.';
  }

  @override
  String accBudgetDeleteAsk(String name) {
    return 'Delete budget $name with all its lines?';
  }

  @override
  String get accBudgetCopy => 'Copy';

  @override
  String get accBudgetCopyFrom => 'Copy the lines of';

  @override
  String get accBudgetRaise => 'Raise the amounts by';

  @override
  String get accBudgetRaiseHint => 'Negative to lower them; empty keeps them.';

  @override
  String get accBudgetIncome => 'Income';

  @override
  String get accBudgetExpense => 'Expenses';

  @override
  String get accBudgetResult => 'Result';

  @override
  String get accBudgetActual => 'Actual';

  @override
  String get accBudgetDifference => 'Difference';

  @override
  String get accBudgetPercentage => '% of budget';

  @override
  String get accBudgetAddLine => 'Add a line';

  @override
  String get accBudgetLine => 'Budget line';

  @override
  String get accBudgetNoLines => 'This budget has no lines yet.';

  @override
  String get accBudgetAnalytics => 'Analytic accounts';

  @override
  String get accBudgetPerYear => 'Per year';

  @override
  String get accBudgetPerPeriod => 'Per period';

  @override
  String get accBudgetYearAmount => 'Amount of the year';

  @override
  String get accBudgetYearHint => 'Spread evenly over the periods.';

  @override
  String get accBudgetImport => 'Import budget lines';

  @override
  String get accReportBudget => 'Budget against actual';

  @override
  String get accReportLatestBudget => 'Approved last';

  @override
  String get accLedgerAnalyticOnly => 'Only the chosen analytic value';

  @override
  String get accLedgerWithoutOnly => 'Only without an analytic value';

  @override
  String get impEntityBudgetLines => 'Budget lines';

  @override
  String get accLedgerNoClosing => 'Without closing entries';

  @override
  String get analyticChoose => 'Choose';

  @override
  String purchBudgetOver(String name, String amount) {
    return '$name goes $amount over its budget';
  }

  @override
  String purchBudgetDetail(String budget, String used, String order) {
    return 'Budget $budget, booked and ordered so far $used, this order $order';
  }

  @override
  String purchBudgetCheckFailed(String error) {
    return 'The budget could not be checked: $error';
  }

  @override
  String get purchBudgetConfirm => 'Approve this order anyway?';

  @override
  String get accReportOrderBudget => 'Budget with orders';

  @override
  String get accOrderBudgetReceived => 'Received';

  @override
  String get accOrderBudgetOpen => 'Still to come';

  @override
  String get accOrderBudgetAvailable => 'Available';

  @override
  String get accOrderBudgetHint =>
      'Expenses of the whole year, with the purchase orders of that year at their prices without VAT. Goods received are in stock, not in the actual expenses. If you later book them as an expense of the same project, they count twice.';

  @override
  String get accOrderBudgetEmpty =>
      'Nothing planned, booked or ordered in this year.';

  @override
  String get accCostCentres => 'Cost centres';

  @override
  String get accAnalyticAccounts => 'Cost centres and projects';

  @override
  String get accNewAnalyticAccount => 'New cost centre or project';

  @override
  String get accAnalyticDimension => 'Type';

  @override
  String get accAnalyticActiveHint =>
      'Switched off it can no longer be chosen. What was booked on it stays.';

  @override
  String get accYears => 'Fiscal years';

  @override
  String get accYearNew => 'New fiscal year';

  @override
  String get accYearStart => 'First day of the fiscal year';

  @override
  String get accYearNone => 'There is no fiscal year yet.';

  @override
  String get accYearOpen => 'Open';

  @override
  String get accYearClosed => 'Closed';

  @override
  String get accYearLocked => 'Locked';

  @override
  String accYearResult(String amount) {
    return 'result $amount';
  }

  @override
  String get accYearClose => 'Close the year';

  @override
  String accYearEntry(String number) {
    return 'Closing entry $number';
  }

  @override
  String get accYearReopen => 'Reopen the year';

  @override
  String accYearReopenAsk(String name) {
    return 'Reopen $name? Its closing entry is reversed. The months stay closed: reopen the ones you need.';
  }

  @override
  String get accYearLock => 'Lock for good';

  @override
  String accYearLockAsk(String name) {
    return 'Lock $name for good? Nobody can reopen it after this.';
  }

  @override
  String get accPeriodClose => 'Close';

  @override
  String get accPeriodReopen => 'Reopen';

  @override
  String get accBookOfRecord => 'TradoCraft is our official ledger';

  @override
  String get accBookOfRecordHint =>
      'Off: your entries go to another accounting package, and the year is closed there.';

  @override
  String get accBookOfRecordOnAsk =>
      'Make TradoCraft your official ledger? Ask your accountant first.';

  @override
  String get accBookOfRecordOffAsk =>
      'Keep your official ledger in another package? You can no longer close a year here.';

  @override
  String get accYearCloseHint =>
      'This moves the result of the year to equity and closes all its months. The other balances carry over to the next year by themselves.';

  @override
  String get accYearIncome => 'Income';

  @override
  String get accYearExpenses => 'Expenses';

  @override
  String accYearProfit(String amount, String account) {
    return 'Profit of $amount to $account';
  }

  @override
  String accYearLoss(String amount, String account) {
    return 'Loss of $amount to $account';
  }

  @override
  String get accYearProblems => 'Fix this first:';

  @override
  String get accYearWarnings => 'Check this before you close:';

  @override
  String get accYearIssueExportMode =>
      'TradoCraft is not your official ledger. Turn that on under Fiscal years, or close the year in your accounting package.';

  @override
  String get accYearIssueNotEnded => 'The year has not ended yet.';

  @override
  String get accYearIssueEarlier =>
      'An earlier fiscal year is still open. Close that one first.';

  @override
  String get accYearIssueDrafts =>
      'There are draft entries in this year. Post or delete them.';

  @override
  String get accYearIssueLedger =>
      'The balances do not match the entries. Ask your administrator to rebuild them.';

  @override
  String get accYearIssueAccount =>
      'No equity account is set for the result. Choose one under Posting, at retained_earnings.';

  @override
  String get accYearIssueJournal =>
      'There is no active journal of the kind Closing. Add one under Journals.';

  @override
  String get accYearIssueDepreciation =>
      'Fixed assets still have depreciation to post for this year.';

  @override
  String get accYearIssuePostingOff =>
      'Automatic posting is off: invoices and stock moves may be missing.';

  @override
  String get accYearIssueNextYear =>
      'There is no next fiscal year yet. Add it, or nothing can be posted after this year.';

  @override
  String get purchRegimeDomestic => 'VAT on the invoice, or none due';

  @override
  String get purchRegimeReverseCharge => 'Reverse charge in our own country';

  @override
  String get purchRegimeIntraEu => 'Another EU country, no VAT charged';

  @override
  String get purchRegimeOutsideEu => 'Outside the EU, no VAT charged';

  @override
  String get finVatRegimeAuto => 'Automatic, by the country of the supplier';

  @override
  String get finVatChargedHint =>
      'Enter 0 as the VAT % if the supplier charged none.';

  @override
  String get finReverseChargeHint =>
      'You owe this VAT yourself. It is booked as due and as deductible, and is not added to what you pay the supplier.';

  @override
  String get finReverseChargeRate => 'VAT you owe %';

  @override
  String get finReverseChargeVat => 'VAT you owe yourself';

  @override
  String get accVatDueAccount => 'Account of the VAT due';

  @override
  String get accVatDeductible => 'Account of the deductible VAT';

  @override
  String get accDueTags => 'Tags of the VAT due';

  @override
  String get transferTitle => 'Transfers between warehouses';

  @override
  String get transferNew => 'New transfer';

  @override
  String get transferTwoWarehouses => 'Choose two different warehouses.';

  @override
  String get transferExpected => 'Expected on';

  @override
  String get transferLate => 'These goods should have arrived by now.';

  @override
  String get transferStatusInTransit => 'on its way';

  @override
  String get transferInTransit => 'On its way';

  @override
  String get transferSend => 'Send';

  @override
  String transferSendAsk(String from, String to) {
    return 'The goods leave $from now. They are on their way until they are received in $to.';
  }

  @override
  String get transferCancel => 'Cancel transfer';

  @override
  String get transferCancelAsk =>
      'Nothing was sent yet. The transfer cannot be used again.';

  @override
  String get transferAdd => 'Add goods';

  @override
  String get transferNoGoods => 'There are no goods on this transfer yet.';

  @override
  String get transferTakenFrom => 'Taken from';

  @override
  String get transferChooseFrom => 'Choose where the goods are taken from.';

  @override
  String get transferScanFrom =>
      'Scan or choose the location the goods are taken from first.';

  @override
  String transferNoStock(String product) {
    return '$product is not in stock in this warehouse.';
  }

  @override
  String transferAlreadyOnIt(String code) {
    return '$code is already on this transfer.';
  }

  @override
  String transferNotOnIt(String code) {
    return '$code is not on this transfer.';
  }

  @override
  String get transferSent => 'Sent';

  @override
  String get transferReceived => 'received';

  @override
  String get transferReturned => 'returned';

  @override
  String get transferLost => 'lost';

  @override
  String get transferReceiveInto => 'Received in';

  @override
  String get transferChooseInto =>
      'Choose the location the goods are received in.';

  @override
  String get transferEverything => 'Everything arrived';

  @override
  String get transferEnterQuantities =>
      'Enter the quantity of at least one line.';

  @override
  String transferTooMany(String quantity, String product) {
    return 'Only $quantity of $product is still on its way.';
  }

  @override
  String transferCounted(String goods, String quantity, String open) {
    return '$goods: $quantity of $open';
  }

  @override
  String get transferReturn => 'Send back';

  @override
  String get transferReturnAsk =>
      'The quantities you entered go back into stock at the location they were taken from.';

  @override
  String get transferWriteOff => 'Write off as lost';

  @override
  String get transferWriteOffHelp =>
      'The quantities you entered leave the stock for good. With automatic posting on, their value is booked as a cost.';

  @override
  String get transferLossNote => 'What happened?';

  @override
  String get stockReasonTransferSent => 'Sent to another warehouse';

  @override
  String get stockReasonTransferReceived => 'Received from another warehouse';

  @override
  String get stockReasonTransferReturned => 'Transfer sent back';

  @override
  String get stockReasonTransitLoss => 'Lost on the way';

  @override
  String get transferScanAgain =>
      'That scan was not used. Finish this step first, then scan again.';

  @override
  String get transferUnanswered =>
      'The server gave no answer, so the last step may or may not be booked. Try it again first; nothing is booked twice.';

  @override
  String get stockValueTitle => 'Stock value';

  @override
  String stockValueOn(String date) {
    return 'On $date';
  }

  @override
  String get stockValueTotal => 'Total value';

  @override
  String get stockAverageCost => 'Average cost';

  @override
  String get stockValueHint =>
      'What the goods in stock cost, goods on their way between warehouses included.';

  @override
  String stockValueNoCost(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count products in stock have no cost price, so the total may be too low.',
      one: '1 product in stock has no cost price, so the total may be too low.',
    );
    return '$_temp0';
  }

  @override
  String get stockValueNone => 'No stock on this day';

  @override
  String get stockNoCost => 'No cost price';

  @override
  String get stockCostTitle => 'Cost price';

  @override
  String get stockCostNoChanges => 'Nothing has changed the cost price yet';

  @override
  String stockCostChanged(String before, String after) {
    return 'Average cost $before → $after';
  }

  @override
  String stockCostSame(String cost) {
    return 'Average cost stays $cost';
  }

  @override
  String stockCostFirst(String cost) {
    return 'Average cost $cost';
  }

  @override
  String get stockCostNothingLeft => 'Nothing left in stock';

  @override
  String stockCostDifference(String amount) {
    return '$amount for goods that had already left';
  }

  @override
  String get stockCostReasonInvoice => 'Price on the supplier invoice';

  @override
  String get stockCostReasonLanded => 'Extra costs';

  @override
  String get stockCostReasonOpening => 'Opening value';

  @override
  String get stockCostKeepsChanging =>
      'Goods are being booked at this moment, so the list could not be read again. Try again.';

  @override
  String get replenishTitle => 'Fill picking locations';

  @override
  String get replenishConfirm => 'Move';

  @override
  String replenishDone(String goods, String place) {
    return '$goods moved to $place';
  }

  @override
  String replenishTake(String product, String from, String to) {
    return '$product: take it from $from to $to';
  }

  @override
  String replenishNotHere(String code) {
    return '$code is not on this list.';
  }

  @override
  String replenishHolds(String quantity, String min) {
    return 'holds $quantity, minimum $min';
  }

  @override
  String get replenishNoRoom =>
      'there is more in storage, but it does not fit here';

  @override
  String get replenishNoStock => 'storage does not have enough free';

  @override
  String get replenishNothing => 'No location with a minimum needs filling.';

  @override
  String get replenishLevels => 'Minimum and maximum';

  @override
  String get replenishLevelsHelp =>
      'When a picking location holds less than the minimum of a product, moves from storage are proposed to fill it up to the maximum.';

  @override
  String get replenishNoLevels => 'No minimum or maximum is set yet.';

  @override
  String get replenishNoPicking =>
      'This warehouse has no picking location. Set the type of a location to Picking under Warehouses.';

  @override
  String get replenishNewLevel => 'Add product';

  @override
  String get replenishPickingLocation => 'Picking location';

  @override
  String get replenishMin => 'Minimum';

  @override
  String get replenishMax => 'Maximum';

  @override
  String get replenishLevelIncomplete =>
      'Choose a product and a picking location.';

  @override
  String get replenishMinMax =>
      'Enter a minimum above 0 and a maximum that is not lower.';

  @override
  String get countPlanTitle => 'Planned counts';

  @override
  String get countPlanHelp =>
      'Products are divided into three classes by the value of what was used of them. Each class is counted once in its number of days, and every working day a count is made with a part of what is due. Products with serial numbers are not planned; count them separately.';

  @override
  String get countPlanNone => 'No counts are planned for this warehouse yet.';

  @override
  String get countPlanPaused => 'No counts are made automatically.';

  @override
  String get countPlanSettings => 'Settings';

  @override
  String get countPlanActive => 'Make a count every working day';

  @override
  String get countPlanMonths => 'Look at the use of the last months';

  @override
  String get countPlanAShare => 'Class A up to % of the value';

  @override
  String get countPlanBShare => 'Class B up to % of the value';

  @override
  String countPlanDays(String name) {
    return 'Count class $name every (days)';
  }

  @override
  String get countPlanInvalid =>
      'Fill in whole months (1 to 36) and days (1 to 1095), and percentages above 0 and up to 100 where class A is lower than class B.';

  @override
  String get countPlanNow => 'Make a count now';

  @override
  String countPlanOpen(String number) {
    return 'Open count $number';
  }

  @override
  String countPlanClass(String name) {
    return 'Class $name';
  }

  @override
  String countPlanProgress(int due, int places, int perDay, int days) {
    return '$due of $places places due · $perDay per working day · every $days days';
  }

  @override
  String countPlanProducts(int count) {
    return '$count products';
  }

  @override
  String countPlanClassified(String date) {
    return 'Classes of $date';
  }

  @override
  String countPlanOlder(String share) {
    return '$share% of the value is from before average cost and uses the standard cost of that time.';
  }

  @override
  String countPlanUnknown(int count) {
    return '$count product(s) were used without a known cost. Check their class.';
  }

  @override
  String countPlanUnknownUse(String quantity) {
    return 'used without a known cost: $quantity';
  }

  @override
  String countPlanUsed(String value) {
    return 'used: $value';
  }

  @override
  String countPlanAuto(String name) {
    return 'Automatic ($name)';
  }

  @override
  String get countPlanAllClasses => 'All classes';

  @override
  String get countPlanNoCost => 'Without a known cost';

  @override
  String get countPlanned => 'Planned';

  @override
  String get countBlind => 'You count without seeing what is expected.';

  @override
  String get countCheck => 'Check';

  @override
  String get countChecked => 'Nothing has to be counted again.';

  @override
  String countRecount(int count) {
    return '$count line(s) have to be counted again.';
  }

  @override
  String get countAgain => 'Count again';

  @override
  String get countTwice => 'Counted twice';

  @override
  String countFirst(String quantity) {
    return 'First count: $quantity';
  }

  @override
  String get countPlanTolerance =>
      'Count again when the difference is more than';

  @override
  String get countPlanTolerancePercent => '% of the stock (empty: not checked)';

  @override
  String countPlanToleranceValue(String currency) {
    return 'Value in $currency (empty: not checked)';
  }

  @override
  String get countPlanToleranceInvalid =>
      'Fill in a percentage up to 100 and a value of 0 or more, or leave them empty.';

  @override
  String get accuracyTitle => 'Stock accuracy';

  @override
  String get accuracyHelp =>
      'How often the stock in the system was exactly what was counted, from the posted counts.';

  @override
  String get accuracyNone => 'Nothing was counted in this period.';

  @override
  String accuracyMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Last $count months',
      one: 'Last month',
    );
    return '$_temp0';
  }

  @override
  String get accuracyAllWarehouses => 'All warehouses';

  @override
  String accuracyShare(String share) {
    return '$share% right';
  }

  @override
  String accuracyLines(int correct, int counted) {
    return '$correct of $counted lines';
  }

  @override
  String accuracyRecounted(int count) {
    return '$count counted twice';
  }

  @override
  String accuracySurplus(String value) {
    return 'surplus $value';
  }

  @override
  String accuracyShortage(String value) {
    return 'missing $value';
  }

  @override
  String get accuracyByClass => 'By class';

  @override
  String get accuracyByMonth => 'By month';

  @override
  String get accuracyProducts => 'Products with the largest differences';

  @override
  String get serialCountTitle => 'Serial number counts';

  @override
  String get serialCountNew => 'New serial number count';

  @override
  String get serialCountHelp =>
      'Scan every unit with a serial number at one location. The count then shows what is missing and what belongs somewhere else.';

  @override
  String get serialCountLocationRequired => 'Choose a location.';

  @override
  String get serialCountScanned => 'Scanned';

  @override
  String get serialCountBlind =>
      'Scan every unit you see. An inventory administrator sees what is missing.';

  @override
  String serialCountOtherLocation(String scanned, String location) {
    return 'This is $scanned. The count is for $location.';
  }

  @override
  String serialCountAgain(String serial) {
    return '$serial was already scanned.';
  }

  @override
  String serialCountChooseLocation(String serial) {
    return 'Choose where $serial is.';
  }

  @override
  String serialCountPostConfirm(int found, int scrapped, int moved, int kept) {
    return 'Found and booked at this location: $found. Missing: $scrapped written off, $moved moved, $kept left as they are.';
  }

  @override
  String get serialGroupMissing => 'Missing';

  @override
  String get serialGroupToBook => 'Found, will be booked at this location';

  @override
  String get serialGroupFound => 'Found, not here according to the system';

  @override
  String get serialGroupNotBooked => 'Scanned, nothing is booked';

  @override
  String get serialGroupHere => 'In their place';

  @override
  String get serialGroupLeft => 'Left during the count';

  @override
  String get serialAllMissing => 'All missing units';

  @override
  String get serialKeep => 'Leave as it is';

  @override
  String get serialWriteOff => 'Write off';

  @override
  String get serialMoveElsewhere => 'It is at another location';

  @override
  String get serialWrittenOff => 'Written off';

  @override
  String serialMovedTo(String location) {
    return 'Moved to $location';
  }

  @override
  String get serialMissing => 'Not scanned';

  @override
  String serialElsewhere(String location) {
    return 'At $location according to the system';
  }

  @override
  String get serialUnlocated => 'In stock, but without a location';

  @override
  String get serialScrappedBefore => 'Was written off before';

  @override
  String serialUnavailable(String status) {
    return '$status according to the system: check what happened';
  }

  @override
  String get serialOnItsWay => 'on its way to another warehouse';

  @override
  String get serialMoved =>
      'Moved after it was scanned. Scan it again if it is still here.';

  @override
  String get serialLeft => 'Left this location during the count';

  @override
  String get serialHere => 'In its place';

  @override
  String get serialUnscan => 'Take back this scan';

  @override
  String get lotsTitle => 'Lots';

  @override
  String get lotStatusAvailable => 'Available';

  @override
  String get lotStatusQuarantine => 'In quarantine';

  @override
  String get lotStatusBlocked => 'Blocked';

  @override
  String get lotToQuarantine => 'Put in quarantine';

  @override
  String get lotBlock => 'Block';

  @override
  String get lotRelease => 'Release';

  @override
  String get lotReason => 'Reason';

  @override
  String get lotReasonRequired => 'Give a reason.';

  @override
  String get lotRestrictedHelp =>
      'This lot counts as stock, but it cannot be reserved, shipped or used. It can be moved, counted and scrapped.';

  @override
  String lotReservedHelp(String quantity) {
    return '$quantity is reserved in this lot and covers nothing. Reserve again on the orders to take other stock.';
  }

  @override
  String get lotReleaseHelp => 'An inventory administrator can release it.';

  @override
  String get lotHistory => 'What was decided';

  @override
  String get lotArrivedInQuarantine => 'Arrived in quarantine';

  @override
  String get lotRulesTitle => 'Quarantine on arrival';

  @override
  String get lotRulesHelp =>
      'New lots of these products and from these suppliers start in quarantine. Lots you already have keep their status.';

  @override
  String get lotRulesNone => 'No lot starts in quarantine.';

  @override
  String get lotRuleProduct => 'Add a product';

  @override
  String get lotRuleSupplier => 'Add a supplier';

  @override
  String get traceTitle => 'Trace';

  @override
  String get traceCustomers => 'Customers who received it';

  @override
  String get traceNoCustomers => 'No customer received it.';

  @override
  String get traceInAndOut => 'In and out of stock';

  @override
  String get traceNoMoves => 'Nothing came in or went out.';

  @override
  String get traceMadeOf => 'What it was made of';

  @override
  String get traceNoSources =>
      'No parts with a lot or serial number are known.';

  @override
  String get traceUsedIn => 'What it was used in';

  @override
  String get traceNoUses => 'It was not used in anything.';

  @override
  String get traceIn => 'Into stock';

  @override
  String get traceOut => 'Out of stock';

  @override
  String traceMadeWith(String what) {
    return 'Made with $what';
  }

  @override
  String traceUsedFor(String what) {
    return 'Used for $what';
  }

  @override
  String traceRemoved(String date) {
    return 'taken out on $date';
  }

  @override
  String get traceUntracked =>
      'Has no lots or serial numbers, so it cannot be followed further.';

  @override
  String get traceOpenEnds =>
      'Some of it went into products without lots or serial numbers. Who received those is not known.';

  @override
  String traceWithoutCustomer(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          'It went out $count times without a customer being named, for example for a repair.',
      one: 'It went out once without a customer being named, for example for a repair.',
    );
    return '$_temp0';
  }

  @override
  String get traceHidden =>
      'Some numbers or names are left out, because you may not see them.';

  @override
  String get traceTruncated =>
      'This is not everything: there are too many lots and units to follow.';

  @override
  String get stockReasonOpeningBalance => 'Opening stock';

  @override
  String get recallsTitle => 'Recalls';

  @override
  String get recallTitle => 'Recall';

  @override
  String get recallStart => 'Call back';

  @override
  String get recallOpen => 'Open';

  @override
  String get recallClosed => 'Closed';

  @override
  String get recallStarted => 'Started';

  @override
  String get recallCustomers => 'Customers';

  @override
  String recallProgress(int handled, int total) {
    return '$handled of $total dealt with';
  }

  @override
  String get recallNoCustomers => 'No customers on the list.';

  @override
  String recallNewCustomers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count customers who received some are not on the list yet.',
      one: 'One customer who received some is not on the list yet.',
    );
    return '$_temp0';
  }

  @override
  String get recallLotUsable =>
      'This lot can still be shipped and used. Block it to stop that.';

  @override
  String get recallRefresh => 'Look for customers again';

  @override
  String get recallAddCustomer => 'Add customer';

  @override
  String get recallByHand => 'Added by hand';

  @override
  String get recallHandled => 'Dealt with';

  @override
  String get recallHandledHelp => 'Gets no more mail about this recall.';

  @override
  String get recallNotHandled => 'Not dealt with yet';

  @override
  String recallHandledBy(String name, String date) {
    return 'Dealt with by $name on $date';
  }

  @override
  String recallMailed(String date) {
    return 'Mail of $date';
  }

  @override
  String get recallMail => 'Write to the customers';

  @override
  String get recallMailHelp =>
      'This goes to every customer of the recall who was not dealt with yet, also to those who unsubscribed from mailings. Only write about the recall. The goods placeholder lists what each customer received.';

  @override
  String get recallNoDocument => 'No PDF';

  @override
  String get recallClose => 'Close the recall';

  @override
  String get recallReopen => 'Open again';

  @override
  String get lineDeliveryDate => 'Delivery date';

  @override
  String get lineDeliveryAsOrder => 'As the order';

  @override
  String lineDeliveryOn(String date) {
    return 'Delivery $date';
  }

  @override
  String get lineDeliveryClear => 'Use the date of the order';

  @override
  String get purchOrderDays => 'Order days';

  @override
  String get purchOrderDaysHelp =>
      'The planning proposes order dates on these days only, and counts the lead time in them.';

  @override
  String get purchOrderDaysRequired => 'Choose at least one order day.';

  @override
  String get purchClosuresHelp =>
      'On these days the supplier takes no orders and delivers nothing. The planning works around them.';
}
