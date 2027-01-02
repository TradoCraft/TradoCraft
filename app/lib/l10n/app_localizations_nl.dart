// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Dutch Flemish (`nl`).
class AppLocalizationsNl extends AppLocalizations {
  AppLocalizationsNl([String locale = 'nl']) : super(locale);

  @override
  String get accepted => 'Aanvaard';

  @override
  String get accessToken => 'Toegangstoken';

  @override
  String get account => 'Account';

  @override
  String get action => 'Actie';

  @override
  String get actionAddTag => 'Tag toevoegen';

  @override
  String get actionSetCategory => 'Categorie instellen';

  @override
  String get actionSetInternal => 'Als intern markeren';

  @override
  String get actionSetOwner => 'Eigenaar instellen';

  @override
  String get actionSetPriority => 'Prioriteit instellen';

  @override
  String get actionSetTeam => 'Team instellen';

  @override
  String get actions => 'Acties';

  @override
  String get activate => 'Activeren';

  @override
  String get active => 'Actief';

  @override
  String activeSince(String date) {
    return 'Actief sinds $date. Wijzigingen gebeuren via een nieuwe revisie.';
  }

  @override
  String get add => 'Toevoegen';

  @override
  String get addAction => 'Actie toevoegen';

  @override
  String get addClosure => 'Sluiting toevoegen';

  @override
  String get addComponent => 'Component toevoegen';

  @override
  String get addComponentBySerial =>
      'Component toevoegen op serienummer (in stock)';

  @override
  String get addEquipment => 'Installatie toevoegen';

  @override
  String get addMember => 'Lid toevoegen';

  @override
  String get addNote => 'Notitie toevoegen';

  @override
  String get addNoteHint => 'Interne opmerking toevoegen';

  @override
  String get addPart => 'Onderdeel toevoegen';

  @override
  String get addPhone => 'Telefoonnummer toevoegen';

  @override
  String get addPhoto => 'Foto toevoegen';

  @override
  String get addProduct => 'Product toevoegen';

  @override
  String get addRebate => 'Korting toevoegen';

  @override
  String get addTag => 'Label toevoegen';

  @override
  String get addTask => 'Taak toevoegen';

  @override
  String addedBy(String date, String name) {
    return 'toegevoegd $date door $name';
  }

  @override
  String get addressForm => 'Aanspreekvorm';

  @override
  String get addressFormal => 'Formeel (u)';

  @override
  String get addressInformal => 'Informeel (je)';

  @override
  String get addVisit => 'Bezoek toevoegen';

  @override
  String get agreed => 'Afgesproken';

  @override
  String get all => 'Alle';

  @override
  String get allCategories => 'Alle categorieën';

  @override
  String get allOwners => 'Alle eigenaars';

  @override
  String get allProducts => 'Alle producten';

  @override
  String get allStatuses => 'Alle statussen';

  @override
  String get allTags => 'Alle labels';

  @override
  String get allTeams => 'Alle teams';

  @override
  String get always => 'altijd';

  @override
  String andMore(int count) {
    return '… en nog $count';
  }

  @override
  String get announceRepair => 'Herstelling aankondigen';

  @override
  String get announcedNotReceived => 'Aangekondigd, nog niet ontvangen';

  @override
  String answerFallback(String ticketLanguage, String usedLanguage) {
    return 'Nog geen tekst in het $ticketLanguage: de tekst in het $usedLanguage werd gebruikt. Vertaal voor verzending.';
  }

  @override
  String get anyValue => 'Alle';

  @override
  String get appLanguage => 'Taal';

  @override
  String get appTitle => 'TradoCraft';

  @override
  String get apply => 'Toepassen';

  @override
  String get assignTo => 'Toewijzen aan';

  @override
  String get attachFile => 'Bestand bijvoegen';

  @override
  String get attachments => 'Bijlagen';

  @override
  String get attachmentsHelp =>
      'Afbeeldingen (JPEG, PNG, WebP) en PDF, tot 12 MB';

  @override
  String get automatic => 'Automatisch';

  @override
  String get automationHelp =>
      'Regels worden in deze volgorde uitgevoerd wanneer een ticket wordt aangemaakt, gewijzigd, gekoppeld of door de klant beantwoord. Een regel geldt als al zijn voorwaarden kloppen. Regels kunnen tickets wijzigen en e-mail versturen.';

  @override
  String get automationRules => 'Automatiseringsregels';

  @override
  String get autoRenew => 'Automatisch verlengen';

  @override
  String get backIntoWork => 'Terug in behandeling';

  @override
  String get backToCurrentRevision => 'Terug naar de huidige revisie';

  @override
  String get backlogByOwner => 'Open tickets per eigenaar';

  @override
  String get backlogByPriority => 'Open tickets per prioriteit';

  @override
  String get backlogByStatus => 'Open tickets per status';

  @override
  String get backlogByTeam => 'Open tickets per team';

  @override
  String get basisBusiness => 'openingsuren';

  @override
  String get basisElapsed => 'verstreken tijd';

  @override
  String get billOfMaterials => 'Stuklijst';

  @override
  String get billable => 'Factureerbaar';

  @override
  String get bomActive => 'actief';

  @override
  String get bomObsolete => 'vervallen';

  @override
  String get bomRev => 'Stuklijstrev.';

  @override
  String get bomRevision => 'Stuklijstrevisie';

  @override
  String get breached => 'Overschreden';

  @override
  String get breachesByTeam => 'SLA-overschrijdingen per team';

  @override
  String get builtInto => 'Ingebouwd in';

  @override
  String get bulkKeepsQuotes =>
      'Offertes vóór deze datum blijven de huidige prijzen gebruiken';

  @override
  String get bulkPriceChange => 'Prijzen in bulk wijzigen';

  @override
  String get businessHours => 'Openingsuren';

  @override
  String get businessHoursEnabled => 'Alleen openingsuren tellen';

  @override
  String get businessHoursHelp =>
      'Servicetermijnen tellen alleen de uren hieronder, op dagen die geen feestdag zijn. Uitgeschakeld lopen ze de klok rond.';

  @override
  String get businessHoursInvalidTime => 'Geef uren in als UU:MM.';

  @override
  String get businessHoursRecompute =>
      'Opslaan berekent de vervaltijden van alle open tickets opnieuw.';

  @override
  String get businessHoursSaved => 'Opgeslagen. Open tickets zijn herberekend.';

  @override
  String get byStage => 'volgens fase';

  @override
  String get callIncoming => 'Inkomend gesprek';

  @override
  String get callLogged => 'Gesprek geregistreerd';

  @override
  String get callMinutes => 'Duur (minuten)';

  @override
  String get callOutgoing => 'Uitgaand gesprek';

  @override
  String get callSummary => 'Wat werd er besproken';

  @override
  String callWith(String name) {
    return 'Gesprek met $name';
  }

  @override
  String get canStillKeep => 'Je kunt de afgesproken prijzen nog behouden.';

  @override
  String get cancel => 'Annuleren';

  @override
  String get cancelJob => 'Opdracht annuleren';

  @override
  String get cancelOrder => 'Order annuleren';

  @override
  String get cancelReasonLabel => 'Reden van annulering';

  @override
  String get cancelRepair => 'Herstelling annuleren';

  @override
  String get cancelled => 'geannuleerd';

  @override
  String cancelledReason(String reason) {
    return 'Geannuleerd: $reason';
  }

  @override
  String get cannotConfirmNewer =>
      'Er wordt een nieuwere revisie van deze order voorbereid. U kunt ze bevestigen zodra ze naar u is verstuurd.';

  @override
  String get cannotConfirmOther => 'Deze order kan niet worden bevestigd.';

  @override
  String get captureSignature => 'Handtekening vastleggen';

  @override
  String get category => 'Categorie';

  @override
  String get categoryComplaint => 'klacht';

  @override
  String get categoryLead => 'lead (nieuwe vraag)';

  @override
  String get categoryOrderConfirmation => 'orderbevestiging';

  @override
  String get categoryOther => 'andere';

  @override
  String get categoryProductionQuestion => 'vraag van productie';

  @override
  String get categoryQuestion => 'vraag';

  @override
  String get categoryQuoteChange => 'offerte aanpassen';

  @override
  String get categoryService => 'service / herstelling';

  @override
  String get cc => 'Cc';

  @override
  String get change => 'Wijziging';

  @override
  String get changePriority => 'Prioriteit wijzigen';

  @override
  String get channel => 'Kanaal';

  @override
  String get channelEmail => 'E-mail';

  @override
  String get channelInternal => 'Interne vraag';

  @override
  String get channelManual => 'Manueel ingevoerd';

  @override
  String get channelPhone => 'Telefoon';

  @override
  String get channelPortal => 'Portaal';

  @override
  String get checklistOnePerLine => 'Checklist (één taak per regel)';

  @override
  String get chooseCustomerAndLine =>
      'Kies een klant en voeg minstens één geldige lijn toe.';

  @override
  String get choosePhoto => 'Kies uit galerij';

  @override
  String get chooseRebateTarget =>
      'Kies een product of familie en geef een percentage in.';

  @override
  String get chooseZonePrice => 'Kies een zone en geef een prijs in.';

  @override
  String get city => 'Gemeente';

  @override
  String get clear => 'Wissen';

  @override
  String get close => 'Sluiten';

  @override
  String get closedLabel => 'gesloten';

  @override
  String get closes => 'Sluit';

  @override
  String get closureKindCollectiveLeave => 'Collectief verlof';

  @override
  String get closureKindHoliday => 'Feestdag';

  @override
  String get closureKindInventory => 'Inventaris';

  @override
  String get closureKindLabel => 'Reden';

  @override
  String get closureKindOther => 'Andere';

  @override
  String get closureKindWorks => 'Werken';

  @override
  String get closurePolicyBlock => 'Niet toegestaan';

  @override
  String get closurePolicyBlockHelp =>
      'Een levering kan niet op een gesloten dag gepland worden; kies een andere datum.';

  @override
  String get closurePolicyOverride =>
      'Vraagt een reden en het recht om te overrulen';

  @override
  String get closurePolicyOverrideHelp =>
      'Alleen gebruikers die mogen overrulen kunnen op een gesloten dag plannen, met een reden.';

  @override
  String get closurePolicyTitle =>
      'Wanneer een levering gepland wordt op een dag dat de klant gesloten is';

  @override
  String get closurePolicyWarn => 'Alleen waarschuwen';

  @override
  String get closurePolicyWarnHelp =>
      'De datum wordt bewaard en de sluiting wordt als waarschuwing getoond.';

  @override
  String get closures => 'Sluitingsdagen';

  @override
  String get closuresShowPast => 'Verleden sluitingen tonen';

  @override
  String get code => 'Code';

  @override
  String get codeNameRequired => 'Code en naam zijn verplicht.';

  @override
  String get incomingCallNoOpenTickets =>
      'Geen openstaande tickets voor deze persoon.';

  @override
  String get incomingCallNoneOfThese => 'Geen van deze';

  @override
  String get incomingCallOpenTickets => 'Openstaande tickets';

  @override
  String get incomingCallShared =>
      'Meerdere personen delen dit nummer. Wie belt er?';

  @override
  String incomingCallStatusLine(String status, String date) {
    return '$status · bijgewerkt $date';
  }

  @override
  String get incomingCallSwitchAccount => 'Van account wisselen';

  @override
  String get poLineVatInvalid => 'Het btw-tarief moet tussen 0 en 100 liggen.';

  @override
  String get codeNameVatRequired => 'Code, naam en btw-tarief zijn verplicht.';

  @override
  String get completeJob => 'Opdracht afronden';

  @override
  String get completionNotes => 'Wat werd gedaan (en wat nog openstaat)';

  @override
  String get component => 'Component';

  @override
  String get componentHistory => 'Historiek componenten';

  @override
  String componentSince(String product, String date) {
    return '$product · sinds $date';
  }

  @override
  String get componentsAsBuilt => 'Componenten (zoals gebouwd)';

  @override
  String get confirm => 'bevestigen';

  @override
  String get confirmOnBehalf => 'Bevestigen namens de klant';

  @override
  String get confirmOnBehalfHelp =>
      'Leg vast dat de klant deze revisie heeft bevestigd, bijvoorbeeld telefonisch of per e-mail.';

  @override
  String get confirmOrder => 'Order bevestigen';

  @override
  String get confirmOrderHelp =>
      'Door te bevestigen gaat u akkoord met deze order zoals weergegeven.';

  @override
  String get confirmation => 'Bevestiging';

  @override
  String get confirmationDate => 'Bevestigd op';

  @override
  String get confirmed => 'bevestigd';

  @override
  String get confirmedRevision => 'Bevestigde revisie';

  @override
  String get confirmedVia => 'Bevestigd via';

  @override
  String get confirmedViaPortal => 'klantenportaal';

  @override
  String get confirmedViaStaff => 'medewerker, namens de klant';

  @override
  String conflictsOnDate(int count) {
    return '$count hebben al een prijs op deze datum';
  }

  @override
  String get contactName => 'Naam contactpersoon';

  @override
  String get contactPerson => 'Contactpersoon';

  @override
  String get contacts => 'Contactpersonen';

  @override
  String get contractEnded => 'Beëindigd';

  @override
  String get contractJobs => 'Opdrachten van dit contract';

  @override
  String contractLabel(String number) {
    return 'Contract $number';
  }

  @override
  String contractOpenJobs(String count) {
    return '$count open opdrachten';
  }

  @override
  String get contracts => 'Contracten';

  @override
  String get contractSuspended => 'Opgeschort';

  @override
  String get convertHelp =>
      'Wil de klant nog iets wijzigen? Maak eerst een nieuwe revisie van de offerte, koppel die hier en zet ze dan om.';

  @override
  String get convertToOrder => 'Omzetten naar order';

  @override
  String get countAddLine => 'Voorraad toevoegen die niet in de lijst staat';

  @override
  String get countCancel => 'Inventarisatie annuleren';

  @override
  String get countCounted => 'Geteld';

  @override
  String get countDifference => 'Verschil';

  @override
  String get countExpected => 'Verwacht';

  @override
  String get countInvalidQuantity => 'Een getelde hoeveelheid is geen getal.';

  @override
  String countMovedDuring(int count) {
    return 'Bij $count lijn(en) waren er bewegingen tijdens het tellen.';
  }

  @override
  String get countNew => 'Nieuwe inventarisatie';

  @override
  String countOf(int count, int total) {
    return '$count van $total';
  }

  @override
  String get countOneProduct => 'Slechts één product (optioneel)';

  @override
  String get countOverwriteWarning =>
      'Bewaar wat je op een locatie telt voordat daar goederen verplaatst worden. Wat beweegt nadat je het bewaard hebt, blijft behouden.';

  @override
  String get countPost => 'Inventarisatie boeken';

  @override
  String get countPostConfirm =>
      'De verschillen worden als voorraadcorrecties geboekt. Lijnen zonder getelde hoeveelheid blijven ongewijzigd.';

  @override
  String get countProgress => 'Geteld';

  @override
  String get countStart => 'Inventarisatie starten';

  @override
  String get countStatusCounting => 'Bezig';

  @override
  String get countStatusPosted => 'Geboekt';

  @override
  String countStockAtPost(String quantity) {
    return 'Voorraad bij het boeken: $quantity';
  }

  @override
  String get countWarehouseRequired => 'Kies een magazijn.';

  @override
  String get countWholeWarehouse => 'Heel het magazijn';

  @override
  String get countedBy => 'Gestart door';

  @override
  String get country => 'Land';

  @override
  String get create => 'Aanmaken';

  @override
  String get createLead => 'Lead aanmaken';

  @override
  String get createRepair => 'Herstelling aanmaken';

  @override
  String get created => 'aangemaakt';

  @override
  String get csatAlready => 'Deze enquête werd al beantwoord.';

  @override
  String get csatAverage => 'Klanttevredenheid';

  @override
  String get csatBad => 'Niet tevreden';

  @override
  String get csatComment => 'Opmerking (optioneel)';

  @override
  String get csatEnabled =>
      'Tevredenheidsenquête sturen bij het sluiten van een ticket';

  @override
  String get csatExpired => 'Deze link is verlopen.';

  @override
  String get csatGood => 'Tevreden';

  @override
  String get csatNone => 'Nog geen beoordeling';

  @override
  String csatQuestion(String number) {
    return 'Hoe tevreden bent u over de afhandeling van ticket $number?';
  }

  @override
  String csatResponses(int count) {
    return '$count antwoorden';
  }

  @override
  String get csatThanks => 'Bedankt voor uw feedback!';

  @override
  String get csatTitle => 'Klanttevredenheid';

  @override
  String get csvCopied => 'CSV gekopieerd naar het klembord';

  @override
  String get current => 'Huidig';

  @override
  String get customer => 'Klant';

  @override
  String get customerDeclinedToSign => 'De klant weigerde te tekenen';

  @override
  String get customerEquipment => 'Installaties van de klant';

  @override
  String get customerLanguage => 'Taal klant';

  @override
  String customerMainNumber(String name) {
    return 'Hoofdnummer van $name';
  }

  @override
  String customerNamed(String name) {
    return 'Klant: $name';
  }

  @override
  String get customerOptional => 'Klant (optioneel)';

  @override
  String get customerReference => 'Referentie klant';

  @override
  String get customers => 'Klanten';

  @override
  String get customerSignature => 'Handtekening klant';

  @override
  String get date => 'Datum';

  @override
  String declinedToSignWithReason(String reason) {
    return 'Weigerde te tekenen: $reason';
  }

  @override
  String get defaultTeam => 'Standaardteam voor nieuwe tickets';

  @override
  String get deleteRuleConfirm =>
      'Deze regel verwijderen? Tickets die ze wijzigde, behouden hun wijzigingen.';

  @override
  String get deliveries => 'Leveringen';

  @override
  String get deliveryBlocked =>
      'Leveren op een gesloten dag is niet toegestaan. Kies een andere datum.';

  @override
  String get deliveryCancel => 'Levering annuleren';

  @override
  String get deliveryCancelReason => 'Reden van annulering';

  @override
  String get deliveryChooseSerial => 'Kies serienummer';

  @override
  String deliveryClosedWarning(String from, String to, String next) {
    return 'De klant is gesloten van $from tot $to. Eerstvolgende open dag: $next.';
  }

  @override
  String get deliveryFailed => 'niet verzonden';

  @override
  String get deliveryLocation => 'Locatie';

  @override
  String get deliveryLot => 'Lot';

  @override
  String get deliveryNew => 'Nieuwe levering';

  @override
  String get deliveryNoDate => 'geen datum';

  @override
  String get deliveryNoLines =>
      'Nog niets te leveren: reserveer eerst voorraad voor de order.';

  @override
  String get deliveryOnClosure => 'tijdens een sluiting';

  @override
  String get deliveryOverrideNeedsRight =>
      'Leveren op een gesloten dag vraagt een reden en het recht om te overrulen.';

  @override
  String get deliveryOverrideReason =>
      'Reden om op een gesloten dag te leveren';

  @override
  String get deliveryPicking => 'Pickinglijst';

  @override
  String get deliveryPlannedDate => 'Geplande datum';

  @override
  String get deliveryQueued => 'wacht op verzending';

  @override
  String get deliverySent => 'verzonden';

  @override
  String get deliverySerial => 'Serienummer';

  @override
  String get deliverySettingsTitle => 'Leverinstellingen';

  @override
  String get deliveryShip => 'Verzenden';

  @override
  String get deliveryShipTo => 'Leveradres';

  @override
  String get deliveryShippedSnack => 'Levering verzonden';

  @override
  String get deliveryStatusPlanned => 'gepland';

  @override
  String get deliveryStatusShipped => 'verzonden';

  @override
  String deliveryUseDay(String date) {
    return 'Kies $date';
  }

  @override
  String get department => 'Afdeling';

  @override
  String get departmentCode => 'Code';

  @override
  String get departmentMembers => 'Collega\'s in deze afdeling';

  @override
  String get departments => 'Afdelingen';

  @override
  String get departmentsHelp =>
      'Herstellingen worden naar deze afdelingen doorgestuurd. Enkel collega\'s van een afdeling kunnen haar herstellingen behandelen.';

  @override
  String get description => 'Omschrijving';

  @override
  String get devModeHelp => 'De server moet draaien met AUTH_MODE=dev';

  @override
  String get developmentUser => 'Ontwikkelgebruiker';

  @override
  String get deviceLanguage => 'Taal van het toestel';

  @override
  String get difference => 'Verschil';

  @override
  String get dismiss => 'Afwijzen';

  @override
  String get dismissRequest => 'Aanvraag afwijzen';

  @override
  String get draftSaved => 'Concept opgeslagen';

  @override
  String get dryRun => 'Testen op een ticket';

  @override
  String get dryRunHelp =>
      'Toont welke regels op een ticket van toepassing zouden zijn en wat ze zouden wijzigen. Er wordt niets gewijzigd.';

  @override
  String get dryRunRun => 'Test uitvoeren';

  @override
  String get drawSignatureFirst => 'Teken eerst een handtekening';

  @override
  String dueOnDate(String date) {
    return 'Uit te voeren op $date';
  }

  @override
  String get edit => 'Bewerken';

  @override
  String get editClosure => 'Sluiting wijzigen';

  @override
  String get editContact => 'Contactpersoon bewerken';

  @override
  String get editDepartment => 'Afdeling bewerken';

  @override
  String get editJob => 'Opdracht bewerken';

  @override
  String get email => 'E-mail';

  @override
  String get emailAddresses => 'E-mailadressen (het eerste is het hoofdadres)';

  @override
  String get endContract => 'Contract beëindigen';

  @override
  String get endDate => 'Einddatum';

  @override
  String get enterChange => 'Geef de wijziging in, bv. 4,5 voor +4,5 %.';

  @override
  String enterValidNumbersLine(int line) {
    return 'Lijn $line: geef geldige getallen in.';
  }

  @override
  String get equipment => 'Installatie';

  @override
  String get estimatedMinutes => 'Geschatte minuten';

  @override
  String get expectedClose => 'Verwachte afsluiting';

  @override
  String expectedCloseDate(String date) {
    return 'Verwachte afsluiting $date';
  }

  @override
  String get expectedValue => 'Verwachte waarde';

  @override
  String get expectedValueEur => 'Verwachte waarde (€)';

  @override
  String get expectedValueOptional => 'Verwachte waarde (optioneel)';

  @override
  String get explode => 'Uitsplitsen';

  @override
  String get exportCsv => 'Kopiëren als CSV';

  @override
  String get families => 'Families';

  @override
  String get family => 'Familie';

  @override
  String familyNamed(String code) {
    return 'Familie $code';
  }

  @override
  String get faultDescription => 'Wat is er mis';

  @override
  String get firstDueDate => 'Eerste uitvoerdatum';

  @override
  String get firstName => 'Voornaam';

  @override
  String get firstResponseMinutes => 'Eerste reactie (min)';

  @override
  String get firstResponseTime => 'Eerste reactie';

  @override
  String get from => 'Vanaf';

  @override
  String get fromYou => 'U';

  @override
  String generalRebateInfo(String percent) {
    return 'Algemene korting op alle producten: $percent % (nettoproducten krijgen nooit korting).';
  }

  @override
  String get generalRebatePercent => 'Algemene korting %';

  @override
  String greetingPreview(String greeting) {
    return 'Aanspreking: $greeting';
  }

  @override
  String get helpdesk => 'Helpdesk';

  @override
  String get helpdeskReports => 'Rapporten';

  @override
  String get helpdeskSettings => 'Helpdesk-instellingen';

  @override
  String get history => 'Geschiedenis';

  @override
  String get holidayDate => 'Datum';

  @override
  String get holidayInvalid => 'Geef een datum (JJJJ-MM-DD) en een naam in.';

  @override
  String get holidays => 'Feestdagen';

  @override
  String get holidaysHelp => 'Dagen waarop de helpdesk gesloten is.';

  @override
  String get calendarFor => 'Kalender voor';

  @override
  String get calendarCompanyWide => 'Hele bedrijf';

  @override
  String get calendarInherited =>
      'Dit team heeft geen eigen kalender en gebruikt die van het bedrijf. Opslaan maakt er een voor het team.';

  @override
  String get calendarHolidaysInherited =>
      'De feestdagen van het bedrijf gelden ook voor dit team. Feestdagen die je hier toevoegt, zijn van het team zelf.';

  @override
  String get calendarUseCompany => 'Bedrijfskalender gebruiken';

  @override
  String get calendarRemoved => 'Het team gebruikt weer de bedrijfskalender.';

  @override
  String get basisMixed => 'openingsuren of verstreken tijd, per team';

  @override
  String get inactive => 'inactief';

  @override
  String get inactiveContact => 'Niet meer actief (vertrokken)';

  @override
  String priceOnRequestLine(String description) {
    return '$description (prijs op aanvraag, in te geven)';
  }

  @override
  String priceOnRequestToEnter(int count) {
    return '$count regel(s) met prijs op aanvraag zonder prijs: geef de afgesproken prijs in het veld lijstprijs in voor de offerte verzonden kan worden.';
  }

  @override
  String get insertPreparedAnswer => 'Standaardantwoord invoegen';

  @override
  String get instructions => 'Instructies';

  @override
  String get internalNote => 'Interne notitie';

  @override
  String internalQuestionHelp(String language) {
    return 'Interne vraag. Stel de vraag aan de klant in het $language via een antwoord, en zet het antwoord daarna als interne notitie voor je collega.';
  }

  @override
  String get internalTicket => 'Intern ticket';

  @override
  String get internalTicketHelp =>
      'Een vraag tussen collega\'s; er wordt niets naar de klant gestuurd.';

  @override
  String get interval => 'Interval';

  @override
  String get jobCancelled => 'Geannuleerd';

  @override
  String get jobCompleted => 'Afgewerkt';

  @override
  String jobCount(String count) {
    return '$count opdrachten';
  }

  @override
  String jobCreatedOnDate(String date) {
    return 'opdracht wordt aangemaakt op $date';
  }

  @override
  String get jobInProgress => 'Bezig';

  @override
  String get jobKindInspection => 'Inspectie';

  @override
  String get jobKindInstallation => 'Installatie';

  @override
  String get jobKindMaintenance => 'Onderhoud';

  @override
  String get jobKindOther => 'Andere';

  @override
  String get jobKindRepair => 'Herstelling';

  @override
  String get jobName => 'Titel';

  @override
  String get jobPlanned => 'Gepland';

  @override
  String get jobTitle => 'Functie';

  @override
  String get jobs => 'Opdrachten';

  @override
  String get keepAgreedPrices => 'Afgesproken prijzen behouden';

  @override
  String get language => 'Taal';

  @override
  String languageSameAsCustomer(String language) {
    return 'Zelfde als het bedrijf ($language)';
  }

  @override
  String lastDays(int days) {
    return 'Laatste $days dagen';
  }

  @override
  String get lastName => 'Achternaam';

  @override
  String get leadCreated => 'Lead aangemaakt';

  @override
  String get leadDays => 'Opdracht aanmaken (dagen vooraf)';

  @override
  String get lineDiscount => 'Extra kort. ±';

  @override
  String get listPrice => 'Lijstprijs';

  @override
  String get loadMore => 'Meer laden';

  @override
  String get logCall => 'Gesprek registreren';

  @override
  String get logTime => 'Tijd registreren';

  @override
  String get logWork => 'Werk registreren';

  @override
  String get loginLinkInvalid =>
      'Deze aanmeldlink is verlopen of al gebruikt. Vraag een nieuwe aan.';

  @override
  String get loginLinkSent =>
      'Als dit adres het portaal mag gebruiken, is er een aanmeldlink onderweg. Controleer uw inbox.';

  @override
  String get lookUp => 'Opzoeken';

  @override
  String get lost => 'Verloren';

  @override
  String get lostReason => 'Reden verlies';

  @override
  String get markAsLost => 'Markeren als verloren';

  @override
  String get markAsSent => 'Markeren als verzonden';

  @override
  String get markCompleted => 'Markeer als afgewerkt';

  @override
  String get markReceived => 'Markeer als ontvangen';

  @override
  String get markShipped => 'Markeer als teruggestuurd';

  @override
  String get markWaitingCustomer => 'Wacht op klant';

  @override
  String get markWaitingParts => 'Wacht op onderdelen';

  @override
  String get materialRequirements => 'Materiaalbehoefte (actieve revisie)';

  @override
  String get mergeAction => 'Samenvoegen';

  @override
  String get mergeHelp =>
      'Alle berichten, bestanden, labels en tijdsregistraties gaan naar het gekozen ticket van dezelfde klant. Dit ticket wordt gesloten. Dit kan niet ongedaan gemaakt worden.';

  @override
  String get mergeNoCandidates => 'Geen ander open ticket van deze klant.';

  @override
  String get mergeTicket => 'Samenvoegen met ander ticket…';

  @override
  String mergedInto(String number) {
    return 'Samengevoegd met $number';
  }

  @override
  String get message => 'Bericht';

  @override
  String get messageSent => 'Bericht verzonden';

  @override
  String get minutes => 'Minuten';

  @override
  String minutesShort(String minutes) {
    return '$minutes min';
  }

  @override
  String get moduleDelivery => 'Levering';

  @override
  String get moduleProduction => 'Productie';

  @override
  String get moveDown => 'Naar beneden';

  @override
  String get moveUp => 'Naar boven';

  @override
  String get months => 'Maanden';

  @override
  String get myJobs => 'Mijn opdrachten';

  @override
  String get myOrders => 'Mijn orders';

  @override
  String get myProfile => 'Mijn gegevens';

  @override
  String get myRepairs => 'Mijn herstellingen';

  @override
  String get myTickets => 'Mijn tickets';

  @override
  String get name => 'Naam';

  @override
  String get navigate => 'Navigeer';

  @override
  String get netPrice => 'Nettoprijs';

  @override
  String get newAnswer => 'Nieuw antwoord';

  @override
  String get newContact => 'Nieuwe contactpersoon';

  @override
  String get newContract => 'Nieuw contract';

  @override
  String get newCustomer => 'Nieuwe klant';

  @override
  String get newDepartment => 'Nieuwe afdeling';

  @override
  String get newFamily => 'Nieuwe familie';

  @override
  String get newItem => 'Nieuw';

  @override
  String get newJob => 'Nieuwe opdracht';

  @override
  String get newLabel => 'Nieuw';

  @override
  String get newOpportunity => 'Nieuwe opportuniteit';

  @override
  String get correctPrice => 'Geplande prijs corrigeren';

  @override
  String get newPrice => 'Nieuwe prijs';

  @override
  String newPricesValidFrom(String date) {
    return 'Nieuwe prijzen geldig vanaf $date';
  }

  @override
  String get newPriority => 'Nieuwe prioriteit';

  @override
  String get newProduct => 'Nieuw product';

  @override
  String get newQuotation => 'Nieuwe offerte';

  @override
  String get newRepair => 'Nieuwe herstelling';

  @override
  String get newRevision => 'Nieuwe revisie';

  @override
  String newRevisionOf(String number) {
    return 'Nieuwe revisie van $number';
  }

  @override
  String get newRule => 'Nieuwe regel';

  @override
  String get newTeam => 'Nieuw team';

  @override
  String get newTicket => 'Nieuw ticket';

  @override
  String get no => 'Nee';

  @override
  String get noAccess =>
      'Uw account heeft nog geen toegang tot een onderdeel. Vraag het aan een beheerder.';

  @override
  String get noActiveBom => 'Geen actieve stuklijst.';

  @override
  String get noBom => 'Nog geen stuklijst.';

  @override
  String get noClosures => 'Geen sluitingen geregistreerd.';

  @override
  String get noContactLinked => 'Geen contactpersoon gekoppeld';

  @override
  String get noContacts => 'Nog geen contactpersonen.';

  @override
  String get noContracts => 'Geen contracten';

  @override
  String get noCustomerEquipment =>
      'Deze klant heeft geen geïnstalleerde toestellen';

  @override
  String get noCustomerLinked => 'Geen klant gekoppeld';

  @override
  String get noEquipment => 'Geen installatie gekoppeld';

  @override
  String get noExpectedClose => 'Geen verwachte afsluitdatum';

  @override
  String get noJobsAssigned => 'Geen opdrachten aan u toegewezen.';

  @override
  String get noLines => 'Nog geen lijnen.';

  @override
  String get noOrdersYet => 'U hebt nog geen orders.';

  @override
  String get noParts => 'Geen onderdelen geregistreerd';

  @override
  String get noPermission =>
      'U hebt geen toelating om deze instellingen te wijzigen.';

  @override
  String get noPhotos => 'Nog geen foto\'s.';

  @override
  String get noPrices => 'Nog geen prijzen.';

  @override
  String get noPriorityChanges => 'Nog geen prioriteitswijzigingen.';

  @override
  String get noPriorityRequests => 'Geen aanvragen.';

  @override
  String get noQuotations => 'Nog geen offertes.';

  @override
  String get noRebates => 'Geen product- of familiekortingen.';

  @override
  String get noRepairs => 'Geen herstellingen.';

  @override
  String get noRepairsYet => 'U hebt nog geen herstellingen.';

  @override
  String get noRules => 'Nog geen regels.';

  @override
  String get noSerialComponents => 'Geen componenten met serienummer.';

  @override
  String get noSignature => 'Nog niet getekend';

  @override
  String get noTeam => 'Geen team';

  @override
  String get noTechnicians => 'Niemand toegewezen';

  @override
  String get noTicketsYet => 'U hebt nog geen tickets.';

  @override
  String get noTimeEntries => 'Nog geen tijd geregistreerd.';

  @override
  String get nobodyFound => 'Niemand gevonden met dit nummer.';

  @override
  String get nonBillable => 'Niet factureerbaar';

  @override
  String get none => 'Geen';

  @override
  String get notClosed => 'Niet afgesloten';

  @override
  String get notRouted => 'Nog niet doorgestuurd';

  @override
  String get notScheduled => 'Niet gepland';

  @override
  String get noteAdded => 'Notitie toegevoegd';

  @override
  String get noteOptional => 'Opmerking (optioneel)';

  @override
  String get notes => 'Opmerkingen';

  @override
  String get noUpcomingVisits => 'Geen bezoeken gepland';

  @override
  String get number => 'Nummer';

  @override
  String get numberRequired => 'Getal';

  @override
  String get obsoleteRevision => 'Vervallen revisie (alleen lezen).';

  @override
  String get oidcAccessToken => 'OIDC-toegangstoken';

  @override
  String get ok => 'OK';

  @override
  String get onSiteContact => 'Contactpersoon ter plaatse';

  @override
  String get openEnded => 'open';

  @override
  String get openJobsOnly => 'Enkel actieve';

  @override
  String get openOnly => 'Enkel open';

  @override
  String get openOpportunity => 'Opportuniteit openen';

  @override
  String openPriorityRequests(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count openstaande prioriteitsaanvragen',
      one: '1 openstaande prioriteitsaanvraag',
    );
    return '$_temp0';
  }

  @override
  String openRepairsCount(String count) {
    return '$count open';
  }

  @override
  String get opens => 'Opent';

  @override
  String get opportunities => 'Opportuniteiten';

  @override
  String get opportunity => 'Opportuniteit';

  @override
  String get opportunityOptional => 'Opportuniteit (optioneel)';

  @override
  String get order => 'Order';

  @override
  String orderAlreadyConfirmed(String date) {
    return 'Deze order is bevestigd op $date.';
  }

  @override
  String get orderAwaitingConfirmation => 'wacht op uw bevestiging';

  @override
  String get orderConfirmationQueued =>
      'Orderbevestiging staat klaar om te worden verzonden.';

  @override
  String get orderConfirmedSnack => 'Order bevestigd.';

  @override
  String get orderConfirmedThanks => 'Bedankt, uw order is bevestigd.';

  @override
  String get orderCreated => 'Order aangemaakt';

  @override
  String get orderSaved => 'Order opgeslagen.';

  @override
  String get orderStatusInPlanning => 'in planning';

  @override
  String get orderStatusInProduction => 'in productie';

  @override
  String get orderStatusPartiallyShipped => 'gedeeltelijk verzonden';

  @override
  String get orderStatusPlanned => 'ingepland';

  @override
  String get orderStatusReadyForShipping => 'klaar voor verzending';

  @override
  String get orderStatusShipped => 'verzonden';

  @override
  String get orderStockRelease => 'Vrijgeven';

  @override
  String get orderStockReserve => 'Reserveren';

  @override
  String get orderStockReserveHint =>
      'Voorraad kan gereserveerd worden zodra de klant de order bevestigd heeft.';

  @override
  String orderStockThisLine(String quantity) {
    return '$quantity gereserveerd voor deze lijn';
  }

  @override
  String get orderStockTitle => 'Voorraadbeschikbaarheid';

  @override
  String get orders => 'Orders';

  @override
  String get owner => 'Verantwoordelijke';

  @override
  String get ownerEmpty => 'Niemand';

  @override
  String get ownerSet => 'Iemand';

  @override
  String get p90 => '90% binnen';

  @override
  String get partFreeTextHint => 'Kies een product of typ een omschrijving';

  @override
  String get partsUsed => 'Gebruikte onderdelen';

  @override
  String get paymentDays => 'Betalingstermijn (dagen)';

  @override
  String get pdf => 'PDF';

  @override
  String get perDay => 'Per dag';

  @override
  String get perWeek => 'Per week';

  @override
  String get personTitle => 'Aanspreektitel';

  @override
  String get phone => 'Telefoon';

  @override
  String get phoneCall => 'Telefoongesprek';

  @override
  String get phoneDirect => 'Rechtstreeks';

  @override
  String get phoneHint => 'Met landcode, bv. +32 475 12 34 56';

  @override
  String get phoneMobile => 'Gsm';

  @override
  String get phoneNumber => 'Telefoonnummer';

  @override
  String get phoneNumbers => 'Telefoonnummers';

  @override
  String get phoneOther => 'Andere';

  @override
  String get phoneWork => 'Werk';

  @override
  String photoBy(String name) {
    return 'door $name';
  }

  @override
  String get photos => 'Foto\'s';

  @override
  String get photosAdded => 'Foto\'s toegevoegd';

  @override
  String get placeholdersHelp =>
      'Plaatshouders (klik om in te voegen in de huidige taal):';

  @override
  String get portalAccess => 'Toegang tot het klantenportaal';

  @override
  String get portalScope => 'Ziet in het portaal';

  @override
  String get portalScopeCustomer => 'Alle tickets van het bedrijf';

  @override
  String get portalScopeOwn => 'Enkel eigen tickets';

  @override
  String get portalSignInIntro =>
      'Geef uw e-mailadres op. U ontvangt een link om aan te melden, een wachtwoord is niet nodig.';

  @override
  String get portalTitle => 'Klantenportaal';

  @override
  String get postalCode => 'Postcode';

  @override
  String get preparedAnswers => 'Standaardantwoorden';

  @override
  String get preparedAnswersHelp =>
      'Herbruikbare antwoorden op terugkerende vragen, één tekst per taal. Plaatshouders zoals «quotation.number» worden ingevuld voor het ticket; de tekst kan nog aangepast worden voor verzending.';

  @override
  String get answerKind => 'Type';

  @override
  String answerKindName(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'reply': 'Antwoord',
      'internal_note': 'Interne notitie',
      'handover': 'Overdracht',
      'notice': 'Melding',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get answerTeam => 'Team';

  @override
  String get answerAllTeams => 'Alle teams';

  @override
  String get answerKeywords => 'Trefwoorden (door komma\'s gescheiden)';

  @override
  String get answerKeywordsHelp =>
      'Tickets waarvan het onderwerp een trefwoord bevat, krijgen dit antwoord eerst voorgesteld.';

  @override
  String get answerShortcutHint => 'Typ /code om een antwoord in te voegen';

  @override
  String ticketLanguageSource(String source) {
    String _temp0 = intl.Intl.selectLogic(source, {
      'record': 'Overgenomen van de contactpersoon of klant',
      'detected': 'Gedetecteerd uit het bericht',
      'agent': 'Ingesteld door een medewerker',
      'other': '$source',
    });
    return '$_temp0';
  }

  @override
  String get ticketLanguage => 'Taal van het ticket';

  @override
  String get mailTemplate => 'Sjabloon (optioneel)';

  @override
  String get mailTemplateNone => 'Schrijf de tekst hier';

  @override
  String get ticketLanguageCondition => 'Taal van het ticket';

  @override
  String get preview => 'Voorbeeld';

  @override
  String priceListOf(String date) {
    return 'Prijslijst van $date';
  }

  @override
  String get priceListValidOn => 'Prijslijst geldig op';

  @override
  String get priceZone => 'Prijszone';

  @override
  String pricedOnPriceListOf(String date) {
    return 'Geprijsd volgens de prijslijst van $date';
  }

  @override
  String get prices => 'Prijzen';

  @override
  String pricesCreated(int count, String date) {
    return '$count prijzen aangemaakt, geldig vanaf $date';
  }

  @override
  String pricesWillChange(int count) {
    return '$count prijzen wijzigen';
  }

  @override
  String get pricing => 'Prijszetting';

  @override
  String get pricingIndicative => 'indicatief';

  @override
  String get productIncludedInTurnover => 'Telt mee voor de omzetkorting';

  @override
  String get productTurnoverUnclassified => 'Niet geclassificeerd';

  @override
  String get pricingIndicativeHelp =>
      'Indicatieve prijs (afgedrukt als indicatief; kortingen van toepassing)';

  @override
  String get pricingNet => 'netto';

  @override
  String get pricingNetHelp =>
      'Geen korting (geen klantkorting, geen regelkorting)';

  @override
  String get pricingOnRequestHelp =>
      'Prijs op aanvraag (prijs per offerte ingeven)';

  @override
  String get pricingOnRequest => 'prijs op aanvraag';

  @override
  String get priority => 'Prioriteit';

  @override
  String priorityChangeLine(String date, String from, String to, String name) {
    return '$date: $from → $to door $name';
  }

  @override
  String get priorityChangedSnack => 'Prioriteit gewijzigd.';

  @override
  String get priorityExpedite => 'spoed';

  @override
  String get priorityHigh => 'hoog';

  @override
  String get priorityHistory => 'Historiek van de prioriteit';

  @override
  String get priorityLow => 'laag';

  @override
  String get priorityNormal => 'normaal';

  @override
  String get priorityRequestHelp =>
      'Ons team beslist of en hoe de prioriteit wordt aangepast.';

  @override
  String priorityRequestLine(String name, String priority) {
    return '$name vraagt prioriteit: $priority';
  }

  @override
  String get priorityRequestSent => 'Uw aanvraag is verzonden.';

  @override
  String get priorityRequests => 'Prioriteitsaanvragen van de klant';

  @override
  String get priorityUrgent => 'dringend';

  @override
  String get probability => 'Kans';

  @override
  String get probabilityPercent => 'Kans %';

  @override
  String get probabilityShort => 'Kans';

  @override
  String get product => 'Product';

  @override
  String productCount(int count) {
    return '$count producten';
  }

  @override
  String get productDescription => 'Product';

  @override
  String get productFamilies => 'Productfamilies';

  @override
  String get productFamily => 'Productfamilie';

  @override
  String get productRebates => 'Productkortingen';

  @override
  String get productTypeConfigurable => 'configureerbaar';

  @override
  String get productTypeManufactured => 'eigen productie';

  @override
  String get productTypePurchased => 'aangekocht';

  @override
  String get productTypeService => 'dienst';

  @override
  String get production => 'Productie';

  @override
  String productionBomRevision(String revision) {
    return 'Stuklijstrevisie $revision';
  }

  @override
  String get productionBuildComponent => 'Maken';

  @override
  String get productionBuildForStock => 'Voor voorraad maken';

  @override
  String get productionCancel => 'Productieorder annuleren';

  @override
  String get productionCancelReason => 'Reden van annulering';

  @override
  String get productionChooseSerials => 'Kies serienummers';

  @override
  String get productionComplete => 'Afronden';

  @override
  String get productionCompleted => 'Productieorder afgerond';

  @override
  String get productionComponents => 'Componenten';

  @override
  String get productionConsumed => 'Verbruikt';

  @override
  String get productionDivision => 'Afdeling';

  @override
  String get productionDivisionAdd => 'Afdeling toevoegen';

  @override
  String get productionDivisionEdit => 'Afdeling wijzigen';

  @override
  String get productionDivisions => 'Afdelingen';

  @override
  String get productionExpiry => 'Vervaldatum';

  @override
  String get productionExtraFrom => 'Extra voorraad genomen uit';

  @override
  String get productionLocation => 'Opslaan in';

  @override
  String get productionLot => 'Lotnummer';

  @override
  String get productionNoDivision => 'geen afdeling';

  @override
  String get productionNothingToRelease =>
      'Niets vrij te geven: elke te maken orderregel is gedekt door productieorders.';

  @override
  String get productionOrderCancelled =>
      'De verkooporder is geannuleerd. Annuleer deze productieorder om de componenten vrij te geven.';

  @override
  String get productionOrdersOfOrder => 'Productieorders';

  @override
  String get productionOutput => 'Resultaat';

  @override
  String get productionPlannedReady => 'Gepland klaar';

  @override
  String get productionPromised => 'Beloofd';

  @override
  String get productionQuantityBuilt => 'Gemaakte hoeveelheid';

  @override
  String get productionRelease => 'Vrijgeven aan productie';

  @override
  String get productionReleased => 'Vrijgegeven aan productie';

  @override
  String get productionRequired => 'Nodig';

  @override
  String get productionReserveAgain => 'Opnieuw reserveren';

  @override
  String get productionReserved => 'Gereserveerd';

  @override
  String get productionScrap => 'Afval';

  @override
  String get productionSerials => 'Serienummers, één per regel';

  @override
  String productionSerialsNeeded(String count) {
    return 'Kies $count serienummers';
  }

  @override
  String get productionShort => 'tekort aan voorraad';

  @override
  String get productionStart => 'Starten';

  @override
  String get productionStatusCompleted => 'afgerond';

  @override
  String get productionStatusInProgress => 'in uitvoering';

  @override
  String get productionStatusReleased => 'vrijgegeven';

  @override
  String get productionToRelease => 'Vrij te geven';

  @override
  String get products => 'Producten';

  @override
  String get profileHelp =>
      'Kies de taal en hoe wij u aanspreken in onze e-mails en in dit portaal.';

  @override
  String get quantity => 'Aantal';

  @override
  String get question => 'Vraag';

  @override
  String get questionToSales => 'Vraag aan verkoop';

  @override
  String questionToSalesHelp(String salesperson) {
    return '$salesperson krijgt deze vraag en stelt ze aan de klant in diens taal.';
  }

  @override
  String get quotation => 'Offerte';

  @override
  String get quotations => 'Offertes';

  @override
  String raisedBy(String name) {
    return 'Aangemaakt door $name';
  }

  @override
  String get reason => 'Reden';

  @override
  String get reasonRequired => 'Een reden is verplicht.';

  @override
  String get rebate => 'Std. korting';

  @override
  String rebateFor(String target, String percent) {
    return '$target: $percent %';
  }

  @override
  String get rebatePercent => 'Korting %';

  @override
  String get rebateSourceFamily => 'familie';

  @override
  String get rebateSourceGeneral => 'algemeen';

  @override
  String get rebateSourceProduct => 'product';

  @override
  String rebatesOf(String customer) {
    return 'Kortingen · $customer';
  }

  @override
  String get recurrenceMonthList => 'In gekozen maanden';

  @override
  String get recurrenceMonths => 'Om de N maanden';

  @override
  String get recurrenceWeeks => 'Om de N weken';

  @override
  String registerProduct(String product) {
    return '$product registreren';
  }

  @override
  String get registerUnit => 'Exemplaar registreren';

  @override
  String get registered => 'Geregistreerd';

  @override
  String get rejected => 'Geweigerd';

  @override
  String get remove => 'Verwijderen';

  @override
  String get removeAndScrap => 'Verwijderen en afdanken';

  @override
  String get removeBackToStock => 'Verwijderen, terug naar stock';

  @override
  String get removeLine => 'Regel verwijderen';

  @override
  String removedBy(String date, String name) {
    return 'verwijderd $date door $name';
  }

  @override
  String get reopenJob => 'Opdracht heropenen';

  @override
  String get repairAnnouncedByTicket =>
      'De klant kondigde het aan (het product is nog niet toegekomen)';

  @override
  String get repairAnnouncedOk =>
      'Herstelling aangekondigd. Schrijf het nummer op het pakket en stuur het product naar ons op.';

  @override
  String get repairPhotosHelp =>
      'Foto\'s van het product en het defect helpen ons enorm.';

  @override
  String get repairPortalAnnounced => 'Aangekondigd, nog niet ontvangen';

  @override
  String get repairPortalInRepair => 'In herstelling';

  @override
  String get repairPortalReady => 'Hersteld, klaar voor verzending';

  @override
  String get repairPortalWaitingCustomer => 'Wacht op uw antwoord';

  @override
  String get repairStatusAnnounced => 'Aangekondigd';

  @override
  String get repairStatusCancelled => 'Geannuleerd';

  @override
  String get repairStatusCompleted => 'Afgewerkt';

  @override
  String get repairStatusInProgress => 'In behandeling';

  @override
  String get repairStatusReceived => 'Ontvangen';

  @override
  String get repairStatusRouted => 'In wachtrij van afdeling';

  @override
  String get repairStatusShipped => 'Teruggestuurd';

  @override
  String get repairStatusWaitingCustomer => 'Wacht op klant';

  @override
  String get repairStatusWaitingParts => 'Wacht op onderdelen';

  @override
  String get repairs => 'Herstellingen';

  @override
  String get replaceSignature => 'Handtekening vervangen';

  @override
  String get replyQueued => 'Antwoord klaar voor verzending';

  @override
  String get replyToCustomer => 'Antwoord aan klant';

  @override
  String get reportQueued => 'De werkbon wordt verstuurd';

  @override
  String get reportSend => 'Werkbon per e-mail versturen';

  @override
  String reportSentTo(String to, String date) {
    return 'Verstuurd naar $to op $date';
  }

  @override
  String get reportView => 'Werkbon bekijken (PDF)';

  @override
  String repricingFailed(String error) {
    return 'De prijzen van vandaag konden niet berekend worden: $error';
  }

  @override
  String get requestDismissedSnack => 'Aanvraag afgewezen.';

  @override
  String get requestLessUrgent => 'Minder dringend';

  @override
  String get requestMoreUrgent => 'Dringender (spoed)';

  @override
  String get requestPriorityChange => 'Wijziging van prioriteit aanvragen';

  @override
  String get requestStatusApplied => 'toegepast';

  @override
  String get requestStatusDismissed => 'afgewezen';

  @override
  String get requestStatusOpen => 'open';

  @override
  String get required => 'Verplicht';

  @override
  String get resolutionHours => 'Oplossing binnen (uren)';

  @override
  String get resolutionMinutes => 'Oplossing (min)';

  @override
  String get resolutionTime => 'Oplossing';

  @override
  String get responseTimes => 'Reactie- en oplossingstijden';

  @override
  String get responseHours => 'Reactie binnen (uren)';

  @override
  String get retry => 'Opnieuw';

  @override
  String get revisionActivated => 'Revisie geactiveerd';

  @override
  String revisionItem(int revision, String status, int lines) {
    return 'Revisie $revision · $status · $lines lijnen';
  }

  @override
  String get revisionNotes => 'Revisienotities';

  @override
  String revisionNumber(int revision) {
    return 'Revisie $revision';
  }

  @override
  String revisionPriceLists(String agreed, String current) {
    return 'Afgesproken prijzen: prijslijst van $agreed. Huidige prijzen: prijslijst van $current.';
  }

  @override
  String revisionViewNotice(int revision, int current) {
    return 'U bekijkt revisie $revision (alleen lezen). De huidige revisie is $current.';
  }

  @override
  String get revisions => 'Revisies';

  @override
  String get roleInvoicing => 'Facturatie';

  @override
  String get roleManagement => 'Directie';

  @override
  String get roleOther => 'Andere';

  @override
  String get rolePurchasing => 'Aankoop';

  @override
  String get roleQuality => 'Kwaliteit';

  @override
  String get roleSalesContact => 'Commercieel contact';

  @override
  String get roleTechnical => 'Technicus';

  @override
  String get roles => 'Rollen';

  @override
  String get roundTo => 'Afronden op';

  @override
  String get routeNote => 'Opmerking voor de afdeling';

  @override
  String get routeRepair => 'Doorsturen naar afdeling';

  @override
  String get ruleActions => 'Acties';

  @override
  String get ruleConditions => 'Voorwaarden (alle moeten kloppen)';

  @override
  String get ruleConditionsHelp =>
      'Kies per lijn evenveel waarden als je wilt; een ticket heeft er één van nodig. Lege lijnen tellen niet mee.';

  @override
  String get ruleNameRequired => 'Een regel heeft een naam nodig.';

  @override
  String get ruleResultAfterStop => 'overgeslagen (gestopt)';

  @override
  String get ruleResultInactive => 'uit';

  @override
  String get ruleResultMatched => 'geldt';

  @override
  String get ruleResultNoMatch => 'past niet';

  @override
  String get ruleResultOtherTrigger => 'andere gebeurtenis';

  @override
  String get ruleTrigger => 'Wanneer';

  @override
  String get ruleTriggerCreated => 'Een ticket wordt aangemaakt';

  @override
  String get ruleTriggerCustomerReplied => 'De klant antwoordt';

  @override
  String get ruleTriggerUpdated =>
      'Een ticket wordt door een medewerker gewijzigd';

  @override
  String get ruleTriggerLinked => 'Een ticket wordt gekoppeld';

  @override
  String get ruleLinkRelations => 'Koppelingsrelatie';

  @override
  String get ruleLinkChild => 'Heeft kind in bundel';

  @override
  String get ruleLinkParent => 'In een bundel';

  @override
  String get ruleLinkRelated => 'Gerelateerd';

  @override
  String get ruleLinkDuplicateOf => 'Duplicaat van';

  @override
  String get ruleLinkDuplicatedBy => 'Heeft duplicaat';

  @override
  String get salesperson => 'Verkoper';

  @override
  String get save => 'Opslaan';

  @override
  String get saveChanges => 'Wijzigingen opslaan';

  @override
  String get saveDraft => 'Concept opslaan';

  @override
  String get saved => 'Opgeslagen';

  @override
  String savedNumber(String number) {
    return '$number opgeslagen';
  }

  @override
  String get scheduledEnd => 'Einde';

  @override
  String get scheduledStart => 'Start';

  @override
  String get scrapPercent => 'Uitval %';

  @override
  String get search => 'Zoeken';

  @override
  String get send => 'Verzenden';

  @override
  String get sendBackToTriage => 'Terug naar triage';

  @override
  String get sendLoginLink => 'Verstuur aanmeldlink';

  @override
  String get sendOrderConfirmation => 'Orderbevestiging verzenden';

  @override
  String get sendOrderConfirmationHelp =>
      'De orderbevestiging wordt als pdf naar de klant gemaild. Daarna kan de revisie niet meer worden bewerkt.';

  @override
  String get senderDomain => 'Domein van de afzender';

  @override
  String get serial => 'serienummer';

  @override
  String get serialBuiltIn => 'ingebouwd';

  @override
  String get serialDelivered => 'geleverd';

  @override
  String get serialInStock => 'in stock';

  @override
  String get serialInstalled => 'geïnstalleerd';

  @override
  String get serialNumber => 'Serienummer';

  @override
  String get serialNumbers => 'Serienummers';

  @override
  String get serialNumbersHelp =>
      'Elk exemplaar krijgt een eigen serienummer en historiek';

  @override
  String get serialScrapped => 'afgedankt';

  @override
  String get server => 'Server';

  @override
  String get serviceReport => 'Werkbon';

  @override
  String get setWarranty => 'Garantie instellen';

  @override
  String get showInactive => 'Toon inactieve';

  @override
  String signedByOn(String name, String date) {
    return 'Getekend door $name op $date';
  }

  @override
  String get signerName => 'Naam van de ondertekenaar';

  @override
  String get signHere => 'Teken hier';

  @override
  String get signIn => 'Aanmelden';

  @override
  String get signOut => 'Afmelden';

  @override
  String signedInAs(String name) {
    return 'Aangemeld als $name';
  }

  @override
  String get signingIn => 'Aanmelden…';

  @override
  String get singleProduct => 'Eén product';

  @override
  String get siteAddress => 'Waar naartoe';

  @override
  String get siteName => 'Naam van de locatie';

  @override
  String skippedWithoutPrice(int count) {
    return '$count product/zone-combinaties hebben geen prijs en worden overgeslagen';
  }

  @override
  String get sla => 'SLA';

  @override
  String get slaAndSatisfaction => 'SLA en tevredenheid';

  @override
  String get slaAtRisk => 'Dreigt te laat';

  @override
  String get slaBreached => 'Overschreden';

  @override
  String get slaCompliance => 'SLA-naleving';

  @override
  String slaComplianceDetail(int breached, int total) {
    return '$breached van $total overschreden';
  }

  @override
  String slaDue(String date) {
    return 'Uiterlijk $date';
  }

  @override
  String get slaFilterAny => 'Elke SLA-status';

  @override
  String get slaFirstResponse => 'Eerste reactie';

  @override
  String slaLeft(String time) {
    return 'nog $time';
  }

  @override
  String get slaMet => 'Gehaald';

  @override
  String get slaNone => 'Geen SLA';

  @override
  String get slaOnTime => 'Op schema';

  @override
  String slaOverdue(String time) {
    return '$time te laat';
  }

  @override
  String get slaPaused => 'Klok gestopt: wacht op de klant';

  @override
  String get slaPolicies => 'Servicelevels (SLA)';

  @override
  String get slaPoliciesHelp =>
      'Gewone verstreken tijd, werkuren tellen niet mee. De klok stopt zolang een ticket op de klant wacht.';

  @override
  String get slaResolution => 'Oplossing';

  @override
  String get splitAction => 'Splitsen';

  @override
  String splitFiles(int count) {
    return '$count bestand(en)';
  }

  @override
  String get splitHelp =>
      'Kies de berichten die naar een nieuw ticket voor dezelfde klant gaan. Hun bestanden gaan mee. Dit kan niet ongedaan gemaakt worden (tickets kunnen wel opnieuw samengevoegd worden).';

  @override
  String get splitKeepOne => 'Minstens één bericht moet in dit ticket blijven.';

  @override
  String get splitSubjectOptional =>
      'Onderwerp van het nieuwe ticket (optioneel)';

  @override
  String get splitTicket => 'Ticket splitsen…';

  @override
  String get stage => 'Fase';

  @override
  String get stageLead => 'lead';

  @override
  String get stageLost => 'verloren';

  @override
  String get stageNegotiation => 'onderhandeling';

  @override
  String get stageProposal => 'voorstel';

  @override
  String get stageQualified => 'gekwalificeerd';

  @override
  String get stageWon => 'gewonnen';

  @override
  String get startDate => 'Startdatum';

  @override
  String get startJob => 'Start opdracht';

  @override
  String get startWork => 'Start werk';

  @override
  String get status => 'Status';

  @override
  String get statusAccepted => 'aanvaard';

  @override
  String get statusAfterwards => 'Status daarna';

  @override
  String get statusDraft => 'concept';

  @override
  String get statusRejected => 'geweigerd';

  @override
  String get statusSent => 'verzonden';

  @override
  String get statusSuperseded => 'vervangen';

  @override
  String get stopOnMatch => 'Stoppen na deze regel';

  @override
  String get stopOnMatchHelp =>
      'Als ze past, worden de regels erna overgeslagen.';

  @override
  String get stockAdjust => 'Corrigeren';

  @override
  String get stockAdjustReason => 'Waarom wordt de voorraad gecorrigeerd?';

  @override
  String get stockAdjustRequired =>
      'Kies een locatie, geef een hoeveelheid in en een reden.';

  @override
  String get stockAllWarehouses => 'Alle magazijnen';

  @override
  String get stockAssignedTo => 'Toegewezen aan';

  @override
  String get stockAvailable => 'Beschikbaar';

  @override
  String get stockBarcode => 'Barcode';

  @override
  String get stockBelowReorder => 'Onder bestelpunt';

  @override
  String get stockChangeBy => 'Wijzigen met (+/−)';

  @override
  String get stockCounts => 'Inventarisaties';

  @override
  String stockQuarantinedQty(String quantity) {
    return '$quantity in quarantaine of geblokkeerd';
  }

  @override
  String stockExpiredQty(String quantity) {
    return '$quantity vervallen';
  }

  @override
  String get stockExpiry => 'Vervaldatum';

  @override
  String get stockFrom => 'Van';

  @override
  String get stockInVans => 'In bestelwagens';

  @override
  String get stockInvalidNumbers =>
      'Kostprijs, bestelpunten en levertijd moeten getallen zijn.';

  @override
  String get stockIssue => 'Uitgeven';

  @override
  String get stockKindVan => 'Servicewagen';

  @override
  String get stockKindWarehouse => 'Magazijn';

  @override
  String get stockLeadTime => 'Levertijd (dagen)';

  @override
  String get stockLocation => 'Locatie';

  @override
  String get stockLocations => 'Voorraad per locatie';

  @override
  String get stockLot => 'Lot';

  @override
  String get stockLotNumber => 'Lotnummer';

  @override
  String get stockLotTrackingHelp => 'Loten / batches';

  @override
  String get stockMoves => 'Bewegingen';

  @override
  String get stockNewLocation => 'Nieuwe locatie';

  @override
  String get stockNewLot => 'Nieuw lot';

  @override
  String get stockNewQuantity => 'Nieuwe hoeveelheid';

  @override
  String get stockNewVan => 'Nieuwe servicewagen';

  @override
  String get stockNewWarehouse => 'Nieuw magazijn';

  @override
  String get stockNoMoves => 'Nog geen bewegingen';

  @override
  String get stockNoLocationsHint =>
      'Nog geen locaties. Een beheerder maakt onder Voorraad > Magazijnen een magazijn en een locatie aan.';

  @override
  String get stockNoWarehouses =>
      'Nog geen magazijnen. Een beheerder maakt ze hier aan.';

  @override
  String get stockNote => 'Opmerking';

  @override
  String get stockNothingInStock => 'Niets op voorraad';

  @override
  String get stockOnHand => 'In voorraad';

  @override
  String get stockOnlyInStock => 'Alleen op voorraad';

  @override
  String get stockProductQuantityRequired =>
      'Kies een product en geef een hoeveelheid in.';

  @override
  String get stockReasonConsumption => 'Verbruik';

  @override
  String get stockReasonCorrection => 'Correctie';

  @override
  String get stockReasonCount => 'Inventarisatie';

  @override
  String get stockReasonManualReceipt => 'Handmatige ontvangst';

  @override
  String get stockReasonProductionOutput => 'Productie-oplevering';

  @override
  String get stockReasonPurchaseReceipt => 'Ontvangst inkoop';

  @override
  String get stockReasonRepairUse => 'Gebruikt bij herstelling';

  @override
  String get stockReasonReturn => 'Klantenretour';

  @override
  String get stockReasonReversal => 'Terugdraaiing';

  @override
  String get stockReasonScrap => 'Afschrijving';

  @override
  String get stockReasonShipment => 'Levering';

  @override
  String get stockReasonVanReplenishment => 'Bestelwagen aanvullen';

  @override
  String get stockReceive => 'Ontvangen';

  @override
  String get stockReorderMax => 'Maximumvoorraad';

  @override
  String get stockReorderMin => 'Minimumvoorraad';

  @override
  String get stockReservations => 'Gereserveerd voor orders';

  @override
  String get stockReserved => 'Gereserveerd';

  @override
  String get stockReverse => 'Terugdraaien';

  @override
  String get stockReverseAnyway => 'Toch terugdraaien';

  @override
  String get stockReverseTitle => 'Deze beweging terugdraaien';

  @override
  String get stockReversed => 'teruggedraaid';

  @override
  String stockShortBy(String quantity) {
    return 'Tekort van $quantity';
  }

  @override
  String get stockStandardCost => 'Standaardkostprijs';

  @override
  String get stockStateAvailable => 'Op voorraad';

  @override
  String get stockStateNotStocked => 'Geen voorraadartikel';

  @override
  String get stockStatePartial => 'Gedeeltelijk op voorraad';

  @override
  String get stockStateReserved => 'Gereserveerd';

  @override
  String get stockStateShort => 'Niet op voorraad';

  @override
  String get stockTitle => 'Voorraad';

  @override
  String get stockTo => 'Naar';

  @override
  String get stockTrackingLot => 'lot';

  @override
  String get stockTransfer => 'Verplaatsen';

  @override
  String get stockWarehouse => 'Magazijn';

  @override
  String get stockWarehouses => 'Magazijnen';

  @override
  String get street => 'Straat';

  @override
  String get streetAddress => 'Straat en nummer';

  @override
  String structureRevision(int revision) {
    return 'Structuur (revisie $revision)';
  }

  @override
  String get subassembly => 'subassemblage';

  @override
  String get subject => 'Onderwerp';

  @override
  String get subjectContains => 'Onderwerp bevat';

  @override
  String get subjectOptional => 'Onderwerp (optioneel)';

  @override
  String suggested(String value) {
    return 'Voorstel: $value';
  }

  @override
  String get tag => 'Tag';

  @override
  String get suspendContract => 'Opschorten';

  @override
  String get tags => 'Labels';

  @override
  String get takePhoto => 'Foto nemen';

  @override
  String get tasks => 'Taken';

  @override
  String tasksProgress(String done, String total) {
    return '$done van $total klaar';
  }

  @override
  String get team => 'Team';

  @override
  String get teamLead => 'Teamleider';

  @override
  String get teamMembers => 'Leden';

  @override
  String get teamName => 'Teamnaam';

  @override
  String get teams => 'Teams';

  @override
  String get technicians => 'Technici';

  @override
  String get text => 'Tekst';

  @override
  String get ticket => 'Ticket';

  @override
  String get ticketClosed => 'Gesloten';

  @override
  String get ticketDetails => 'Ticketgegevens';

  @override
  String get ticketInProgress => 'In behandeling';

  @override
  String get ticketMerged => 'Tickets samengevoegd';

  @override
  String get ticketOpened => 'Ticket aangemaakt';

  @override
  String ticketSplit(String number) {
    return 'Ticket $number aangemaakt';
  }

  @override
  String get ticketStatusClosed => 'afgesloten';

  @override
  String get ticketStatusNew => 'nieuw';

  @override
  String get ticketStatusOpen => 'open';

  @override
  String get ticketStatusPendingCustomer => 'wacht op klant';

  @override
  String get ticketStatusPendingInternal => 'wacht op collega';

  @override
  String get ticketVolume => 'Tickets aangemaakt en gesloten';

  @override
  String get ticketWaitingForYou => 'Wacht op uw antwoord';

  @override
  String get tickets => 'Tickets';

  @override
  String get timeLogged => 'Geregistreerde tijd';

  @override
  String get timeNote => 'Notitie';

  @override
  String timeTotal(String total, String billable) {
    return 'Totaal $total, factureerbaar $billable';
  }

  @override
  String timeTotals(String work, String travel) {
    return 'Werk $work · Verplaatsing $travel';
  }

  @override
  String get timeTracking => 'Tijdsregistratie';

  @override
  String get timeZone => 'Tijdzone';

  @override
  String get title => 'Titel';

  @override
  String get titleCustomerValueRequired =>
      'Titel, klant en een geldige waarde zijn verplicht.';

  @override
  String get titleMr => 'Dhr.';

  @override
  String get titleMs => 'Mevr.';

  @override
  String get titleNone => 'Niet opgegeven';

  @override
  String get to => 'Aan';

  @override
  String get topCategories => 'Top categorieën';

  @override
  String get topTags => 'Top tags';

  @override
  String get total => 'Totaal';

  @override
  String productsTotalChange(String from, String to, String difference) {
    return 'Producten excl. verzending en btw: $from → $to ($difference)';
  }

  @override
  String get totalExclVat => 'Totaal excl. btw';

  @override
  String get totalInclVat => 'Totaal incl. btw';

  @override
  String get totalsToBuyOrMake => 'Totalen aan te kopen of te maken';

  @override
  String get tracking => 'Tracering';

  @override
  String get twoLetters => '2 letters';

  @override
  String get type => 'Type';

  @override
  String get unassigned => 'Niet toegewezen';

  @override
  String get unchanged => 'Ongewijzigd';

  @override
  String get unit => 'Eenheid';

  @override
  String get unitPrice => 'Eenheidsprijs';

  @override
  String get unitPriceExclVat => 'Eenheidsprijs (excl. btw)';

  @override
  String get unknownCaller => 'Onbekende beller';

  @override
  String get until => 'Tot';

  @override
  String get upcomingVisits => 'Geplande bezoeken';

  @override
  String get updateToCurrentPrices => 'Bijwerken naar huidige prijzen';

  @override
  String get updated => 'Bijgewerkt';

  @override
  String get uploadingFile => 'Uploaden…';

  @override
  String get uploadingPhotos => 'Uploaden…';

  @override
  String get useAnotherPriceListDate => 'Andere prijslijstdatum gebruiken';

  @override
  String get validFrom => 'Geldig vanaf';

  @override
  String validFromDate(String date) {
    return 'Geldig vanaf $date';
  }

  @override
  String validUntil(String date) {
    return 'geldig tot $date';
  }

  @override
  String get value => 'Waarde';

  @override
  String get vat => 'Btw';

  @override
  String get vatNumber => 'Btw-nummer';

  @override
  String vatOn(String rate, String base) {
    return 'Btw $rate % op $base';
  }

  @override
  String get vatPercent => 'Btw %';

  @override
  String get viaPortal => 'Via het klantenportaal';

  @override
  String get visitTemplates => 'Bezoeken';

  @override
  String get visitTitleRequired => 'Elk bezoek heeft een titel nodig';

  @override
  String get warranty => 'Garantie';

  @override
  String get warrantyExpired => 'Garantie verlopen';

  @override
  String get warrantyIn => 'Onder garantie';

  @override
  String get warrantyOut => 'Buiten garantie';

  @override
  String get warrantyUnknown => 'Onbekend';

  @override
  String get weekdayFriday => 'Vrijdag';

  @override
  String get weekdayMonday => 'Maandag';

  @override
  String get weekdaySaturday => 'Zaterdag';

  @override
  String get weekdaySunday => 'Zondag';

  @override
  String get weekdayThursday => 'Donderdag';

  @override
  String get weekdayTuesday => 'Dinsdag';

  @override
  String get weekdayWednesday => 'Woensdag';

  @override
  String warrantyUntilDate(String date) {
    return 'tot $date';
  }

  @override
  String get warrantyUntilLabel => 'Garantie tot';

  @override
  String weighted(String amount) {
    return 'gewogen $amount';
  }

  @override
  String get whatWasAsked => 'Wat werd er gevraagd?';

  @override
  String get whoIsCalling => 'Wie belt er?';

  @override
  String get won => 'Gewonnen';

  @override
  String get workFrom => 'Van';

  @override
  String get workKindTravel => 'Verplaatsing';

  @override
  String get workKindWork => 'Werk';

  @override
  String get workLogs => 'Geregistreerde tijd';

  @override
  String get workUntil => 'Tot';

  @override
  String writeIn(String language) {
    return 'Schrijf in het $language';
  }

  @override
  String get yes => 'Ja';

  @override
  String get yourMessage => 'Uw bericht';

  @override
  String get yourReference => 'Uw referentie (RMA of bestelling)';

  @override
  String get zone => 'Zone';

  @override
  String zoneAndRebate(String zone, String percent) {
    return 'Zone $zone · algemene korting $percent %';
  }

  @override
  String get zonesNoneAll => 'Zones (geen selectie = alle)';

  @override
  String get kbTitle => 'Kennisbank';

  @override
  String get kbNewArticle => 'Nieuw artikel';

  @override
  String get kbSearchHint => 'Artikels zoeken';

  @override
  String get kbAllCategories => 'Alle categorieën';

  @override
  String get kbAllStatuses => 'Alle statussen';

  @override
  String get kbAllAudiences => 'Alle doelgroepen';

  @override
  String get kbManageCategories => 'Categorieën';

  @override
  String get kbStatusPublished => 'Gepubliceerd';

  @override
  String get kbStatusArchived => 'Gearchiveerd';

  @override
  String get kbAudience => 'Doelgroep';

  @override
  String get kbAudienceInternal => 'Intern (alleen personeel)';

  @override
  String get kbAudiencePortal => 'Klantenportaal';

  @override
  String get kbAudiencePublic => 'Publiek';

  @override
  String get kbArticleTitle => 'Titel';

  @override
  String get kbSummary => 'Samenvatting';

  @override
  String get kbBody => 'Tekst (Markdown)';

  @override
  String get kbPreview => 'Voorbeeld';

  @override
  String get kbWriteTab => 'Schrijven';

  @override
  String get kbMarkdownHelp =>
      'Gebruik # voor titels, **vet**, *cursief*, - voor lijsten, [tekst](https://…) voor links en ![omschrijving](image:ID) voor afbeeldingen.';

  @override
  String get kbTagsLabel => 'Labels (gescheiden door komma)';

  @override
  String get kbRelated => 'Gerelateerde artikels';

  @override
  String get kbAddRelated => 'Gerelateerd artikel toevoegen';

  @override
  String get kbImages => 'Afbeeldingen';

  @override
  String get kbUploadImage => 'Afbeelding uploaden';

  @override
  String get kbInsertImage => 'In tekst invoegen';

  @override
  String get kbPublish => 'Publiceren';

  @override
  String get kbUnpublish => 'Depubliceren';

  @override
  String get kbArchive => 'Archiveren';

  @override
  String get kbHistory => 'Versiegeschiedenis';

  @override
  String kbVersionLine(int version, String name, String date) {
    return 'Versie $version · $name · $date';
  }

  @override
  String get kbRestore => 'Deze versie herstellen';

  @override
  String kbRestoredFrom(int version) {
    return 'hersteld van versie $version';
  }

  @override
  String kbFeedback(int yes, int no) {
    return '$yes vonden dit nuttig, $no niet';
  }

  @override
  String kbViews(int count) {
    return '$count weergaven';
  }

  @override
  String get kbNoArticles => 'Geen artikels gevonden.';

  @override
  String kbAppLanguage(String language) {
    return '$language (taal van de app)';
  }

  @override
  String get kbNoCategory => 'Geen categorie';

  @override
  String get kbMainCategory => 'Hoofdcategorie';

  @override
  String get kbSortOrder => 'Volgorde';

  @override
  String get kbNewCategory => 'Nieuwe categorie';

  @override
  String get kbCategoryNames => 'Naam per taal';

  @override
  String get kbDelete => 'Verwijderen';

  @override
  String get kbSuggestedArticles => 'Voorgestelde artikels';

  @override
  String get kbNoSuggestions => 'Geen passende artikels.';

  @override
  String get kbInsertText => 'Tekst invoegen';

  @override
  String get kbInsertLink => 'Link invoegen';

  @override
  String get kbInsertArticle => 'Artikel invoegen';

  @override
  String get kbNoPortalLink =>
      'Dit artikel is intern: enkel de tekst kan worden ingevoegd.';

  @override
  String get kbHelp => 'Hulp';

  @override
  String get kbHelpHeading => 'Hoe kunnen we helpen?';

  @override
  String get kbHelpSearch => 'Zoek in de hulpartikels';

  @override
  String get kbHelpEmpty =>
      'Geen artikels gevonden. U kunt in plaats daarvan een ticket openen.';

  @override
  String get kbWasHelpful => 'Was dit artikel nuttig?';

  @override
  String get kbYes => 'Ja';

  @override
  String get kbNo => 'Nee';

  @override
  String get kbThanks => 'Bedankt voor uw feedback.';

  @override
  String get kbStillNeedHelp => 'Nog hulp nodig? Open een ticket.';

  @override
  String get kbRelatedReading => 'Gerelateerde artikels';

  @override
  String get kbDeflectionTitle =>
      'Deze artikels beantwoorden uw vraag misschien al';

  @override
  String kbShownIn(String language) {
    return 'Niet beschikbaar in uw taal; getoond in $language.';
  }

  @override
  String kbUpdatedOn(String date) {
    return 'Bijgewerkt op $date';
  }

  @override
  String offlineWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count wijzigingen wachten op synchronisatie',
      one: '1 wijziging wacht op synchronisatie',
    );
    return '$_temp0';
  }

  @override
  String offlineFailedCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count vragen je aandacht',
      one: '1 vraagt je aandacht',
    );
    return '$_temp0';
  }

  @override
  String get offlineQueueTitle => 'Wijzigingen die wachten op synchronisatie';

  @override
  String get offlineSyncNow => 'Nu synchroniseren';

  @override
  String get offlineRetry => 'Opnieuw proberen';

  @override
  String get offlineDiscard => 'Weggooien';

  @override
  String get offlineDiscardQuestion =>
      'Deze wijziging weggooien? Ze wordt niet naar de server gestuurd.';

  @override
  String get offlineAllSynced => 'Alles is gesynchroniseerd.';

  @override
  String offlineAttempts(int count) {
    return 'Pogingen: $count';
  }

  @override
  String offlineLastError(String message) {
    return 'Laatste fout: $message';
  }

  @override
  String get offlineRejected =>
      'De server weigerde deze wijziging. De opdracht is misschien intussen herverdeeld, geannuleerd of aangepast.';

  @override
  String offlineDataFrom(String time) {
    return 'Offline: gegevens van $time';
  }

  @override
  String get offlinePendingSync => 'Wacht op synchronisatie';

  @override
  String get offlineQueuedMessage =>
      'Geen verbinding: bewaard op dit toestel, het wordt verstuurd zodra je weer online bent.';

  @override
  String offlinePhotosWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count foto\'s wachten om geüpload te worden',
      one: '1 foto wacht om geüpload te worden',
    );
    return '$_temp0';
  }

  @override
  String get offlineTooLarge =>
      'Te groot om offline te bewaren. Maak verbinding om het te versturen.';

  @override
  String get offlineReload => 'Herladen';

  @override
  String get offlineOpStart => 'Opdracht starten';

  @override
  String get offlineOpTaskDone => 'Taak afgevinkt';

  @override
  String get offlineOpTaskUndone => 'Vinkje bij taak weggehaald';

  @override
  String get offlineOpTaskAdd => 'Nieuwe taak';

  @override
  String get offlineOpWorkLog => 'Tijdregistratie';

  @override
  String get offlineOpPart => 'Gebruikt onderdeel';

  @override
  String get offlineOpComplete => 'Opdracht afronden';

  @override
  String get offlineOpDecline => 'Klant weigert te tekenen';

  @override
  String get offlineOpSignature => 'Handtekening klant';

  @override
  String get offlineOpPhoto => 'Foto';

  @override
  String get collabEscalate => 'Escaleren';

  @override
  String get collabEscalateTitle => 'Ticket escaleren';

  @override
  String get collabDelegate => 'Overdragen';

  @override
  String get collabDelegateTitle => 'Ticket overdragen';

  @override
  String get collabEscalateTo => 'Escaleren naar';

  @override
  String get collabNoTarget => 'Teamleiders van het ticketteam';

  @override
  String get collabPerson => 'Collega';

  @override
  String get collabTeam => 'Team';

  @override
  String get collabHandOverTo => 'Nieuwe eigenaar';

  @override
  String get collabReasonRequired => 'Reden (verplicht)';

  @override
  String get collabRaisePriority => 'Prioriteit één stap verhogen';

  @override
  String get collabCommentOptional =>
      'Opmerking voor de nieuwe eigenaar (optioneel)';

  @override
  String get collabInternalHint =>
      'Intern: wordt nooit naar de klant gestuurd.';

  @override
  String get collabEscalated => 'Ticket geëscaleerd';

  @override
  String get collabHandedOver => 'Ticket overgedragen';

  @override
  String get collabEscalatedBadge => 'Geëscaleerd';

  @override
  String collabEscalatedBy(String name) {
    return 'Geëscaleerd door $name';
  }

  @override
  String get collabWatch => 'Volgen';

  @override
  String get collabUnwatch => 'Niet meer volgen';

  @override
  String get collabWatchers => 'Volgers';

  @override
  String get collabNoWatchers => 'Niemand volgt dit ticket';

  @override
  String get collabAddWatcher => 'Volger toevoegen';

  @override
  String get collabActivity => 'Activiteit';

  @override
  String get collabNoActivity => 'Nog geen activiteit';

  @override
  String collabSeenBy(String readers) {
    return 'Gezien door $readers';
  }

  @override
  String get collabFilterUnread => 'Ongelezen';

  @override
  String get collabFilterWatching => 'Gevolgd';

  @override
  String get collabFilterEscalated => 'Geëscaleerd';

  @override
  String get collabUnreadTooltip => 'Ongelezen';

  @override
  String collabReplying(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names zijn aan het antwoorden',
      one: '$names is aan het antwoorden',
    );
    return '$_temp0 — stem af voor je verstuurt';
  }

  @override
  String collabViewing(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names bekijken dit ticket',
      one: '$names bekijkt dit ticket',
    );
    return '$_temp0';
  }

  @override
  String collabConfirmSend(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names zijn nu aan het antwoorden op dit ticket.',
      one: '$names is nu aan het antwoorden op dit ticket.',
    );
    return '$_temp0 Toch versturen?';
  }

  @override
  String get collabSendAnyway => 'Toch versturen';

  @override
  String get collabSystem => 'Systeem';

  @override
  String collabEventCreated(String actor) {
    return '$actor heeft het ticket aangemaakt';
  }

  @override
  String collabEventAssignedOwner(String actor, String owner) {
    return '$actor wees het ticket toe aan $owner';
  }

  @override
  String collabEventOwnerCleared(String actor) {
    return '$actor verwijderde de eigenaar';
  }

  @override
  String collabEventTeam(String actor, String team) {
    return '$actor verplaatste het ticket naar team $team';
  }

  @override
  String collabEventTeamCleared(String actor) {
    return '$actor verwijderde het team';
  }

  @override
  String collabEventDelegated(String actor, String owner) {
    return '$actor droeg het ticket over aan $owner';
  }

  @override
  String collabEventEscalated(String actor) {
    return '$actor escaleerde het ticket';
  }

  @override
  String collabEventStatus(String actor, String before, String after) {
    return '$actor wijzigde de status van $before naar $after';
  }

  @override
  String collabEventPriority(String actor, String before, String after) {
    return '$actor wijzigde de prioriteit van $before naar $after';
  }

  @override
  String collabEventMergedInto(String actor, String number) {
    return '$actor voegde dit ticket samen met $number';
  }

  @override
  String collabEventMergedFrom(String actor, String number) {
    return '$actor voegde $number samen met dit ticket';
  }

  @override
  String collabEventTagAdded(String actor, String tag) {
    return '$actor voegde de tag $tag toe';
  }

  @override
  String collabEventTagRemoved(String actor, String tag) {
    return '$actor verwijderde de tag $tag';
  }

  @override
  String collabMsgCustomer(String actor) {
    return '$actor (klant) schreef';
  }

  @override
  String collabMsgReply(String actor) {
    return '$actor antwoordde de klant';
  }

  @override
  String collabMsgNote(String actor) {
    return '$actor voegde een interne notitie toe';
  }

  @override
  String collabMsgCall(String actor) {
    return '$actor registreerde een gesprek';
  }

  @override
  String get planningTitle => 'Planning';

  @override
  String get planningDay => 'Dag';

  @override
  String get planningWeek => 'Week';

  @override
  String get planningToday => 'Vandaag';

  @override
  String get planningPrevious => 'Vorige';

  @override
  String get planningNext => 'Volgende';

  @override
  String get planningBacklog => 'In te plannen';

  @override
  String get planningBacklogEmpty => 'Niets meer te plannen.';

  @override
  String get planningSkillFilter => 'Vaardigheid';

  @override
  String get planningAllSkills => 'Alle vaardigheden';

  @override
  String get planningNoTechnicians =>
      'Geen technici om te tonen. Geef gebruikers de rol technicus.';

  @override
  String get planningPlan => 'Plan';

  @override
  String planningScheduleJob(String number) {
    return '$number plannen';
  }

  @override
  String get planningSuggestions => 'Suggesties';

  @override
  String get planningShowSuggestions => 'Toon suggesties';

  @override
  String get planningNoSuggestions =>
      'Geen vrij tijdslot gevonden in de komende twee weken.';

  @override
  String planningMissingSkills(int count) {
    return '$count vaardigheid/vaardigheden ontbreken';
  }

  @override
  String get planningRequiredSkills => 'Vereiste vaardigheden';

  @override
  String get planningChecking => 'Controleren…';

  @override
  String get planningNoConflicts => 'Geen conflicten.';

  @override
  String get planningConfirmTitle => 'Plannen met conflicten?';

  @override
  String get planningConfirmBody => 'Deze planning bevat fouten:';

  @override
  String get planningScheduleAnyway => 'Toch plannen';

  @override
  String get planningScheduled => 'Opdracht gepland.';

  @override
  String planningConflictDoubleBooked(String name) {
    return '$name heeft op dat moment een andere opdracht (inclusief reistijd).';
  }

  @override
  String planningConflictOutsideHours(String name) {
    return '$name valt buiten de werkuren.';
  }

  @override
  String planningConflictOnAbsence(String name) {
    return '$name is afwezig.';
  }

  @override
  String planningConflictMissingSkill(String name, String skill) {
    return '$name mist de vaardigheid $skill.';
  }

  @override
  String get planningConflictCrossesDays =>
      'De opdracht loopt over middernacht.';

  @override
  String get planningAbsenceVacation => 'Verlof';

  @override
  String get planningAbsenceSick => 'Ziek';

  @override
  String get planningAbsenceTraining => 'Opleiding';

  @override
  String get planningAbsenceOther => 'Andere afwezigheid';

  @override
  String get planningAgendaEmpty => 'Niets gepland.';

  @override
  String get planningSettingsTitle => 'Planningsinstellingen';

  @override
  String get planningAbsences => 'Afwezigheden';

  @override
  String get planningHours => 'Werkuren';

  @override
  String get planningSkills => 'Vaardigheden';

  @override
  String get planningGeneral => 'Algemeen';

  @override
  String get planningAddAbsence => 'Afwezigheid toevoegen';

  @override
  String get planningNoAbsences => 'Geen afwezigheden geregistreerd.';

  @override
  String get planningTechnician => 'Technicus';

  @override
  String get planningKind => 'Soort';

  @override
  String get planningDefaultHours => 'Standaard van het bedrijf';

  @override
  String get planningUsesDefault =>
      'Geen eigen uren: de standaard van het bedrijf geldt.';

  @override
  String get planningAddBlock => 'Blok toevoegen';

  @override
  String get planningAddSkill => 'Vaardigheid toevoegen';

  @override
  String get planningTechnicianSkills => 'Vaardigheden per technicus';

  @override
  String planningSkillLevel(int n) {
    return 'Niveau $n';
  }

  @override
  String get planningTravelBuffer => 'Reistijd tussen opdrachten (minuten)';

  @override
  String get planningTravelBufferHelp =>
      'Wordt vrijgehouden tussen twee opdrachten van een technicus op dezelfde dag.';

  @override
  String get planningDefaultJobMinutes =>
      'Standaardduur van een opdracht (minuten)';

  @override
  String get planningTimezone => 'Tijdzone';

  @override
  String get adminTitle => 'Beheer';

  @override
  String get adminUsers => 'Gebruikers';

  @override
  String get adminModules => 'Modules';

  @override
  String get newUser => 'Nieuwe gebruiker';

  @override
  String get editUser => 'Gebruiker bewerken';

  @override
  String get userDisabledModules => 'Uitgeschakelde modules';

  @override
  String get userNotSignedIn => 'Nog niet aangemeld';

  @override
  String get userResendInvitation => 'Uitnodiging opnieuw versturen';

  @override
  String get userInvitationSent => 'Uitnodiging verstuurd';

  @override
  String get userCreated => 'Gebruiker toegevoegd';

  @override
  String get userFilterAll => 'Alle leden';

  @override
  String get userFilterActive => 'Actieve leden';

  @override
  String get userFilterInactive => 'Gedeactiveerde leden';

  @override
  String get userActiveHelp =>
      'Een gedeactiveerd lid kan niet meer aanmelden bij dit bedrijf.';

  @override
  String get userCannotDeactivateSelf => 'U kunt uzelf niet deactiveren.';

  @override
  String get userCannotDropOwnAdmin =>
      'U kunt uw eigen beheerdersrol niet verwijderen.';

  @override
  String userRolePermissions(int count) {
    return '$count rechten';
  }

  @override
  String get userModulesHelp =>
      'Schakel modules uit voor deze persoon. Modules die het bedrijf heeft uitgeschakeld kunnen hier niet opnieuw worden ingeschakeld.';

  @override
  String get userModuleCompanyOff => 'Uitgeschakeld voor het hele bedrijf';

  @override
  String moduleRequires(String modules) {
    return 'Vereist $modules';
  }

  @override
  String get modulesIntro =>
      'Schakel de modules uit die dit bedrijf niet gebruikt. Mensen zien ze niet meer en de server weigert hun aanvragen.';

  @override
  String get modulesSaved => 'Modules opgeslagen';

  @override
  String moduleAlsoRequires(String modules) {
    return 'Heeft ook $modules nodig';
  }

  @override
  String moduleAlsoSwitchedOff(String modules) {
    return 'Zet ook uit: $modules';
  }

  @override
  String moduleAlsoSwitchedOn(String modules) {
    return 'Zet ook aan: $modules';
  }

  @override
  String moduleExpand(String module) {
    return '$module uitklappen';
  }

  @override
  String moduleCollapse(String module) {
    return '$module inklappen';
  }

  @override
  String get moduleOn => 'Aan';

  @override
  String get moduleOff => 'Uit';

  @override
  String moduleLevel(int level) {
    return 'Niveau $level';
  }

  @override
  String get userRoleAdmin => 'Beheerder';

  @override
  String get userRoleSalesManager => 'Verkoopverantwoordelijke';

  @override
  String get userRoleSales => 'Verkoop';

  @override
  String get userRoleSupport => 'Support';

  @override
  String get userRoleProduction => 'Productie';

  @override
  String get userRoleWarehouse => 'Magazijn';

  @override
  String get userRoleProductManager => 'Productbeheerder';

  @override
  String get userRoleWorkshop => 'Werkplaats';

  @override
  String get userRoleTechnician => 'Technicus';

  @override
  String get userRoleDispatcher => 'Planner';

  @override
  String get userRoleLogistics => 'Logistiek';

  @override
  String get userRoleViewer => 'Lezer';

  @override
  String get moduleCustomers => 'Klanten';

  @override
  String get moduleProducts => 'Producten';

  @override
  String get moduleSales => 'Verkoop';

  @override
  String get moduleEngineering => 'Engineering';

  @override
  String get moduleInventory => 'Voorraad';

  @override
  String get moduleHelpdesk => 'Helpdesk';

  @override
  String get moduleKb => 'Kennisbank';

  @override
  String get moduleRepairs => 'Herstellingen';

  @override
  String get moduleField => 'Buitendienst';

  @override
  String get purpose => 'Doel';

  @override
  String get purposeInstallation => 'Installatie';

  @override
  String get purposeStock => 'Voorraad';

  @override
  String get deliveryCountry => 'Leverland';

  @override
  String deliveryCountryDefault(String country) {
    return 'Standaard: $country';
  }

  @override
  String get deliveryCountryInvalid =>
      'Geef een landcode van twee letters in, bijvoorbeeld BE.';

  @override
  String get shippingNotRequired => 'niet nodig';

  @override
  String get shippingPending => 'in afwachting';

  @override
  String get shippingQuoted => 'geprijsd';

  @override
  String get shippingRequested => 'aangevraagd';

  @override
  String get shippingPendingBanner =>
      'Wacht op een verzendofferte van logistiek. De offerte kan pas verstuurd worden als de kost is ingevoerd.';

  @override
  String get shippingQuotedBanner =>
      'De verzendkost is geprijsd en staat als verzendlijn op de offerte.';

  @override
  String get shippingLineNote => 'Toegevoegd door logistiek';

  @override
  String get sendAnyway => 'Toch versturen';

  @override
  String sendAnywayHelp(String message) {
    return '$message\n\nAls logistiek mag u de offerte zonder verzendkost versturen. Toch versturen?';
  }

  @override
  String get shippingRequests => 'Verzendaanvragen';

  @override
  String get shippingQueue => 'Open en aangevraagd';

  @override
  String get markAsRequested => 'Markeer als aangevraagd';

  @override
  String get enterQuote => 'Prijs invoeren';

  @override
  String get carrier => 'Vervoerder';

  @override
  String get amount => 'Bedrag';

  @override
  String get currency => 'Munt';

  @override
  String get quotedAmount => 'Geprijsd bedrag';

  @override
  String get requestedAt => 'Aangevraagd op';

  @override
  String get amountRequired => 'Geef een geldig bedrag in.';

  @override
  String get carrierRequired => 'Geef de vervoerder in.';

  @override
  String get packagingCategory => 'Verpakkingscategorie';

  @override
  String get packagingCategories => 'Verpakkingscategorieën';

  @override
  String get newPackagingCategory => 'Nieuwe verpakkingscategorie';

  @override
  String get requiresShippingQuote => 'Vereist een verzendofferte';

  @override
  String get lengthMm => 'Lengte (mm)';

  @override
  String get widthMm => 'Breedte (mm)';

  @override
  String get heightMm => 'Hoogte (mm)';

  @override
  String get weightG => 'Gewicht (g)';

  @override
  String get dimensions => 'Afmetingen';

  @override
  String dimensionsValue(int length, int width, int height) {
    return '$length x $width x $height mm';
  }

  @override
  String get weight => 'Gewicht';

  @override
  String weightValue(int grams) {
    return '$grams g';
  }

  @override
  String get positiveWholeNumbers =>
      'Afmetingen en gewicht moeten positieve gehele getallen zijn, of leeg.';

  @override
  String get powerTab => 'Voeding';

  @override
  String get powerNotElectrical =>
      'Er zijn geen voedingen opgegeven: dit is geen elektrisch product en wordt nooit met een stroomnet vergeleken.';

  @override
  String get powerAddSupply => 'Voeding toevoegen';

  @override
  String get currentType => 'Stroomsoort';

  @override
  String get currentAc => 'AC';

  @override
  String get currentDc => 'DC';

  @override
  String get voltageV => 'Spanning (V)';

  @override
  String get phases => 'Fasen';

  @override
  String get frequencyHz => 'Frequentie (Hz)';

  @override
  String get frequencyBoth => '50 en 60 Hz';

  @override
  String get tolerancePct => 'Tolerantie (%)';

  @override
  String get powerVoltageInvalid =>
      'Geef de spanning in als positief geheel getal.';

  @override
  String get powerToleranceInvalid =>
      'De tolerantie moet een geheel getal van 0 tot 50 zijn.';

  @override
  String get powerSupplyDuplicate =>
      'Dezelfde voeding staat twee keer in de lijst.';

  @override
  String get powerCheckTitle => 'Controle netcompatibiliteit';

  @override
  String get powerCheckHelp =>
      'Vergelijkt de opgeslagen voedingen met de stroomnetten van een land.';

  @override
  String get powerGrid => 'Stroomnet';

  @override
  String get powerAnyGrid => 'Elk net in dit land';

  @override
  String get powerCheck => 'Controleren';

  @override
  String powerResultCompatible(String country) {
    return 'Compatibel met het stroomnet van $country.';
  }

  @override
  String powerResultIncompatible(
    String country,
    String supported,
    String available,
  ) {
    return 'Past niet op het net van $country. Ondersteund: $supported. Daar beschikbaar: $available.';
  }

  @override
  String get powerResultExternal =>
      'Werkt alleen op gelijkstroom en heeft een externe voeding nodig; er is geen netcontrole.';

  @override
  String get powerResultNotApplicable =>
      'Geen elektrisch product; er valt niets te controleren.';

  @override
  String powerResultUnknown(String country) {
    return 'Er zijn geen netgegevens voor $country: de compatibiliteit kan niet worden gecontroleerd.';
  }

  @override
  String get powerStatusCompatible => 'Compatibel';

  @override
  String get powerStatusIncompatible => 'Niet compatibel';

  @override
  String get powerStatusExternal => 'Externe voeding nodig';

  @override
  String get powerStatusNotApplicable => 'Niet van toepassing';

  @override
  String get powerStatusUnknown => 'Net onbekend';

  @override
  String get relatedTab => 'Gerelateerd';

  @override
  String get relationRules => 'Regels';

  @override
  String get relationSuggestions => 'Suggesties';

  @override
  String get relationNoRules => 'Er gelden geen regels voor dit product.';

  @override
  String get relationNoSuggestions => 'Nog geen suggesties.';

  @override
  String get relationKindCompatible => 'Compatibel';

  @override
  String get relationKindIncompatible => 'Niet compatibel';

  @override
  String get relationKindSuggested => 'Aanbevolen';

  @override
  String get relationAddRule => 'Regel toevoegen';

  @override
  String get relationEdit => 'Relatie bewerken';

  @override
  String get relationsTitle => 'Productrelaties';

  @override
  String get newRelation => 'Nieuwe relatie';

  @override
  String get relationKindLabel => 'Soort';

  @override
  String get relationSideA => 'Eerste zijde';

  @override
  String get relationSideB => 'Tweede zijde';

  @override
  String get relationBidirectional => 'Geldt in beide richtingen';

  @override
  String get relationStrength => 'Sterkte (1-100)';

  @override
  String get relationStrengthHelp =>
      'Wordt alleen gebruikt door aanbevelingsregels.';

  @override
  String get relationNeedSides =>
      'Kies aan beide zijden een product of een familie.';

  @override
  String get relationStrengthInvalid =>
      'De sterkte moet een geheel getal van 1 tot 100 zijn.';

  @override
  String get relationsEmpty => 'Geen relaties.';

  @override
  String relationFamilyValue(String code) {
    return 'Familie $code';
  }

  @override
  String get suggestionReasonRule => 'Regel';

  @override
  String get suggestionReasonOften => 'Vaak samen gekocht';

  @override
  String suggestionStrength(int n) {
    return 'Sterkte $n';
  }

  @override
  String suggestionConfidence(int pct) {
    return 'Betrouwbaarheid $pct %';
  }

  @override
  String suggestionBecause(String code) {
    return 'Vanwege $code';
  }

  @override
  String get powerGridsTitle => 'Stroomnetten';

  @override
  String get newPowerGrid => 'Nieuw stroomnet';

  @override
  String get powerGridInvalid =>
      'Geef een landcode van twee letters, een spanning, 1 of 3 fasen en 50 of 60 Hz op.';

  @override
  String get warningKindPowerGrid => 'Stroomnet';

  @override
  String get warningKindIncompatible => 'Niet-compatibele producten';

  @override
  String hintsPowerIncompatible(String code) {
    return '$code past niet op het stroomnet op de leverlocatie.';
  }

  @override
  String hintsSupported(String value) {
    return 'Ondersteund: $value';
  }

  @override
  String hintsAvailable(String value) {
    return 'Beschikbaar: $value';
  }

  @override
  String hintsPowerExternal(String code) {
    return '$code werkt op gelijkstroom en heeft een externe voeding nodig.';
  }

  @override
  String hintsPowerUnknown(String country, String code) {
    return 'Geen netgegevens voor $country, dus $code kon niet worden gecontroleerd. Voeg het net van het land toe onder Stroomnetten op de pagina Producten.';
  }

  @override
  String hintsIncompatibleProducts(String a, String b) {
    return '$a en $b zijn niet compatibel.';
  }

  @override
  String get suggestionsTitle => 'Voorgestelde toevoegingen';

  @override
  String get hintsTitle => 'Waarschuwingen en suggesties';

  @override
  String revisionShippingExisting(String amount) {
    return 'Bestaande verzendkost: $amount';
  }

  @override
  String get revisionShippingReset =>
      'Met huidige prijzen wordt deze verzendkost gewist. Er is een nieuwe verzendofferte van logistiek nodig voordat de herziene offerte verstuurd kan worden.';

  @override
  String revisionShippingKept(String amount) {
    return 'Met afgesproken prijzen wordt de geoffreerde verzending overgenomen in de herziene offerte (huidige kost: $amount).';
  }

  @override
  String get packagesReceiving => 'Goederenontvangst';

  @override
  String get packagesIntake => 'Reparatie-intake';

  @override
  String get registerParcel => 'Pakket registreren';

  @override
  String get registeredParcels => 'Geregistreerde pakketten';

  @override
  String get noParcels => 'Geen pakketten.';

  @override
  String get sender => 'Afzender';

  @override
  String get trackingNumber => 'Trackingnummer';

  @override
  String get parcelCount => 'Aantal pakketten';

  @override
  String get packageCondition => 'Staat van de doos';

  @override
  String get conditionIntact => 'Intact';

  @override
  String get conditionDamaged => 'Beschadigd';

  @override
  String get conditionOpened => 'Geopend';

  @override
  String get conditionWet => 'Nat';

  @override
  String get conditionNote => 'Opmerking over de staat';

  @override
  String get removePhoto => 'Foto verwijderen';

  @override
  String parcelRegistered(String number) {
    return 'Pakket $number geregistreerd';
  }

  @override
  String get pkgStatusRegistered => 'Geregistreerd';

  @override
  String get pkgStatusOpened => 'Geopend';

  @override
  String get pkgStatusLinked => 'Gekoppeld aan reparatie';

  @override
  String get pkgStatusClosed => 'Afgesloten';

  @override
  String get packageKindRepair => 'Reparatie';

  @override
  String get packageKindOther => 'Andere (geen reparatie)';

  @override
  String get packageKindReturn => 'Terugsturen naar afzender';

  @override
  String get toOpen => 'Te openen';

  @override
  String get toProcess => 'Te verwerken';

  @override
  String get toRoute => 'Te routeren';

  @override
  String get nothingHere => 'Hier is niets te doen.';

  @override
  String get openParcel => 'Pakket openen';

  @override
  String get parcelContents => 'Wat zit er in het pakket?';

  @override
  String get closeParcel => 'Pakket afsluiten';

  @override
  String get noteRequired => 'Een opmerking is verplicht.';

  @override
  String get linkToRepair => 'Koppelen aan een reparatie';

  @override
  String get repairSuggestions => 'Voorgestelde reparaties';

  @override
  String get noSuggestions => 'Geen aangekondigde reparatie komt overeen.';

  @override
  String suggestedCustomer(String name) {
    return 'Voorgestelde klant: $name';
  }

  @override
  String suggestionScore(String score) {
    return 'Score $score';
  }

  @override
  String get reasonSerial => 'Zelfde serienummer';

  @override
  String get reasonCustomer => 'Zelfde klant';

  @override
  String get reasonReference => 'Zelfde referentie';

  @override
  String get reasonTicket => 'Zelfde ticket';

  @override
  String get reasonProduct => 'Gelijkaardig product';

  @override
  String get reasonRecent => 'Recent aangekondigd';

  @override
  String get confirmLinkTitle => 'Koppeling bevestigen';

  @override
  String confirmLinkBody(String parcel, String repair) {
    return 'Pakket $parcel bevat reparatie $repair. Een aangekondigde reparatie wordt als ontvangen gemarkeerd.';
  }

  @override
  String get customerMismatchWarning =>
      'De klant van het pakket is niet de klant van de reparatie.';

  @override
  String get confirmCustomerMismatch =>
      'Ja, het is door iemand anders gestuurd (bv. een collega)';

  @override
  String get confirmLink => 'Bevestigen en koppelen';

  @override
  String get linkConflict =>
      'De reparatie is intussen gewijzigd. De lijst is vernieuwd; controleer en probeer opnieuw.';

  @override
  String get createNewRepair => 'Nieuwe reparatie aanmaken';

  @override
  String get parcelsSection => 'Pakketten';

  @override
  String get noParcelsLinked => 'Geen pakket gekoppeld.';

  @override
  String get unlinkParcel => 'Pakket ontkoppelen';

  @override
  String get parcelsToLink => 'Pakketten die op deze reparatie wachten';

  @override
  String get linkParcel => 'Pakket koppelen';

  @override
  String get parcelLinked => 'Pakket gekoppeld';

  @override
  String get parcelUnlinked => 'Pakket ontkoppeld';

  @override
  String get customerUnknown => 'Klant niet gekend';

  @override
  String get findingsSection => 'Bevindingen';

  @override
  String get findingsLabel => 'Wat werd vastgesteld';

  @override
  String get diagnosisLabel => 'Diagnose';

  @override
  String get saveFindings => 'Bevindingen opslaan';

  @override
  String get warrantySection => 'Garantie';

  @override
  String get warrantyVoid => 'Vervallen (misbruik)';

  @override
  String get warrantyAutomatic => 'Automatisch resultaat';

  @override
  String warrantyComparedWith(String date) {
    return 'Vergeleken met de aankomstdatum $date';
  }

  @override
  String get warrantyProvisional =>
      'Nog niet ontvangen: vergeleken met vandaag, dus voorlopig.';

  @override
  String serialUnitLabel(String unit) {
    return 'Serie-eenheid: $unit';
  }

  @override
  String get noSerialUnit => 'Geen serie-eenheid gekoppeld';

  @override
  String get linkSerialUnit => 'Serie-eenheid koppelen';

  @override
  String get unlinkSerialUnit => 'Serie-eenheid ontkoppelen';

  @override
  String get serialUnitSeveral =>
      'Meerdere serie-eenheden komen overeen. Kies de juiste.';

  @override
  String get serialUnitNoResults => 'Geen serie-eenheden gevonden';

  @override
  String get recheckWarranty => 'Garantie opnieuw controleren';

  @override
  String get markWarrantyVoid => 'Garantie laten vervallen (misbruik)';

  @override
  String get removeWarrantyOverride => 'Overschrijving verwijderen';

  @override
  String get warrantyVoidTitle => 'Garantie laten vervallen';

  @override
  String get warrantyRemoveTitle => 'Overschrijving \'vervallen\' verwijderen';

  @override
  String get warrantyReasonLabel => 'Reden (verplicht)';

  @override
  String warrantyOverriddenBy(String name, String date, String reason) {
    return 'Op vervallen gezet door $name op $date: $reason';
  }

  @override
  String get eventFindings => 'Bevindingen bijgewerkt';

  @override
  String get eventSerialUnit => 'Serie-eenheid';

  @override
  String get eventWarrantyAuto => 'Automatische garantie';

  @override
  String get eventWarrantyManual => 'Garantie handmatig ingesteld';

  @override
  String get eventWarrantyVoid => 'Garantie vervallen';

  @override
  String get eventWarrantyVoidRemoved => 'Garantie-overschrijving verwijderd';

  @override
  String get csvMenu => 'Importeren en exporteren';

  @override
  String get csvImport => 'Importeren uit bestand';

  @override
  String get csvImportWizard => 'Importeren…';

  @override
  String get csvImportWizardHint =>
      'Elk bestand: u koppelt de kolommen aan velden';

  @override
  String get csvReimport => 'Geëxporteerd bestand opnieuw importeren…';

  @override
  String get csvReimportHint =>
      'Alleen een bestand dat hier is geëxporteerd, met ongewijzigde kolommen';

  @override
  String get csvHeaderMismatch =>
      'De kolommen van dit bestand zijn niet die van een bestand dat hier is geëxporteerd.';

  @override
  String csvUnknownColumns(String columns) {
    return 'Onbekende kolommen: $columns.';
  }

  @override
  String get csvUseWizard =>
      'Gebruik de import met kolomkoppeling om uw eigen kolommen aan velden te koppelen.';

  @override
  String get csvAskWizard =>
      'Vraag een beheerder om uw eigen kolommen te koppelen via Beheer → Import.';

  @override
  String get csvOpenWizard => 'Import met kolomkoppeling openen';

  @override
  String csvExported(String name) {
    return '$name opgeslagen';
  }

  @override
  String csvExportFailed(String error) {
    return 'Exporteren mislukt: $error';
  }

  @override
  String csvImportTitle(String entity) {
    return 'Importeren: $entity';
  }

  @override
  String get csvImportHelp =>
      'Kies een CSV-, Excel- (XLSX) of OpenDocument-bestand (ODS). Rijen worden gekoppeld op code: een bestaande code wordt bijgewerkt, een nieuwe code wordt aangemaakt. Kolommen die niet in het bestand staan, blijven ongewijzigd en er wordt nooit iets verwijderd. Alles of niets: bij een fout in een rij wordt niets geïmporteerd. CSV: gescheiden door puntkomma of komma, UTF-8. Rekenbladen: het eerste werkblad wordt gelezen; voor een ander werkblad of kolommen met andere namen gebruik je Beheer, Import.';

  @override
  String get csvChooseFile => 'Bestand kiezen';

  @override
  String get csvChooseOther => 'Ander bestand kiezen';

  @override
  String get csvChecking => 'Bestand controleren...';

  @override
  String get csvImporting => 'Importeren...';

  @override
  String get csvPreview => 'Voorbeeld: er is nog niets geïmporteerd';

  @override
  String get csvDone => 'Import voltooid';

  @override
  String get csvToCreate => 'Aan te maken';

  @override
  String get csvToUpdate => 'Bij te werken';

  @override
  String get csvUnchanged => 'Ongewijzigd';

  @override
  String get csvCreated => 'Aangemaakt';

  @override
  String get csvUpdated => 'Bijgewerkt';

  @override
  String get csvImportAction => 'Importeren';

  @override
  String get csvEmptyFile => 'Het bestand is leeg.';

  @override
  String get csvReadFailed => 'Het bestand kon niet worden gelezen.';

  @override
  String csvErrorsFound(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemen gevonden',
      one: '1 probleem gevonden',
    );
    return '$_temp0. Er is niets geïmporteerd.';
  }

  @override
  String csvErrorRow(int row) {
    return 'Rij $row';
  }

  @override
  String csvErrorRowColumn(int row, String column) {
    return 'Rij $row, kolom $column';
  }

  @override
  String csvAndMore(int count) {
    return 'en nog $count';
  }

  @override
  String profileTooltip(String name) {
    return 'Profiel: $name';
  }

  @override
  String get tabTicket => 'Ticket';

  @override
  String get tabQuotation => 'Offerte';

  @override
  String get tabNewQuotation => 'Nieuwe offerte';

  @override
  String get tabOrder => 'Order';

  @override
  String get tabRepair => 'Reparatie';

  @override
  String get tabJob => 'Opdracht';

  @override
  String get tabProduct => 'Product';

  @override
  String get tabOpportunity => 'Kans';

  @override
  String get tabStock => 'Voorraad';

  @override
  String get tabArticle => 'Artikel';

  @override
  String get tabContract => 'Contract';

  @override
  String get tabCount => 'Telling';

  @override
  String get workspaceOverview => 'Overzicht';

  @override
  String get openTabs => 'Open tabbladen';

  @override
  String get closeTab => 'Tabblad sluiten';

  @override
  String get openInNewTab => 'Openen in nieuw tabblad';

  @override
  String get unsavedChangesTitle => 'Niet-opgeslagen wijzigingen';

  @override
  String get unsavedChangesBody =>
      'Dit tabblad heeft niet-opgeslagen wijzigingen. Sluiten en weggooien?';

  @override
  String get discardChanges => 'Wijzigingen weggooien';

  @override
  String get remarkProduction => 'Productieopmerking';

  @override
  String get remarkProductionHelp => 'Intern, wordt nooit aan de klant getoond';

  @override
  String get remarkCustomer => 'Klantopmerking';

  @override
  String get remarkCustomerHelp =>
      'Wordt afgedrukt op de offerte en de orderbevestiging';

  @override
  String get remarkHistory => 'Eerdere opmerkingen';

  @override
  String get remarkHistoryThisCustomer => 'Deze klant';

  @override
  String get remarkHistoryThisLanguage => 'Deze taal';

  @override
  String get remarkHistoryAll => 'Alle';

  @override
  String get remarkHistoryEmpty => 'Geen eerdere opmerkingen voor dit product.';

  @override
  String remarkHistoryUsed(int count, String quotation) {
    return '$count keer gebruikt, laatst op $quotation';
  }

  @override
  String get defaultProductionRemark => 'Standaard productieopmerking';

  @override
  String get optionsTab => 'Opties';

  @override
  String get optionsIntro =>
      'Producten die samen met dit product op een offerte worden aangeboden. Een verplichte optie wordt automatisch toegevoegd.';

  @override
  String get optionsNone => 'Dit product heeft geen opties.';

  @override
  String get optionAdd => 'Optie toevoegen';

  @override
  String get optionRequired => 'Verplicht';

  @override
  String get optionQuantity => 'Aantal per eenheid';

  @override
  String get optionRemove => 'Optie verwijderen';

  @override
  String get optionsSaved => 'Opties opgeslagen.';

  @override
  String get optionsInvalidQuantity =>
      'Geef voor elke optie een aantal groter dan 0 op.';

  @override
  String optionsChooseTitle(String product) {
    return 'Opties voor $product';
  }

  @override
  String get optionsChooseHelp =>
      'Verplichte opties worden automatisch toegevoegd. Vink de optionele opties aan die u wilt toevoegen.';

  @override
  String get optionsAddSelected => 'Toevoegen';

  @override
  String get optionsSkip => 'Zonder optionele opties';

  @override
  String get optionLine => 'Optie van de regel erboven';

  @override
  String get configurator => 'Configurator';

  @override
  String get configurators => 'Configuratoren';

  @override
  String get configure => 'Configureren';

  @override
  String get newConfiguration => 'Nieuwe configuratie';

  @override
  String get savedConfigurations => 'Bewaarde configuraties';

  @override
  String cfgAddRow(String item) {
    return '$item toevoegen';
  }

  @override
  String cfgAddRowToGroup(String group) {
    return 'Rij toevoegen aan $group';
  }

  @override
  String get cfgCalculated => 'Berekend';

  @override
  String get cfgChangeCustomer => 'Andere klant';

  @override
  String get cfgCreateQuotation => 'Offerte maken';

  @override
  String get cfgUpdateQuotation => 'Offerte bijwerken';

  @override
  String get cfgDeleteConfirm =>
      'Deze configuratie verwijderen? Offertes die ervan gemaakt zijn blijven bestaan.';

  @override
  String get cfgDeleteRow => 'Rij verwijderen';

  @override
  String get cfgDuplicateRow => 'Rij dupliceren';

  @override
  String get cfgDiscard => 'Verwerpen';

  @override
  String get cfgDiscardChanges => 'Niet-bewaarde wijzigingen verwerpen?';

  @override
  String cfgEach(String value) {
    return 'Per element: $value';
  }

  @override
  String get cfgErrors => 'Fouten';

  @override
  String get cfgWarnings => 'Waarschuwingen';

  @override
  String get cfgInfo => 'Informatie';

  @override
  String cfgEvalFailed(String message) {
    return 'Herberekenen mislukt: $message';
  }

  @override
  String get cfgInput => 'Invoer';

  @override
  String get cfgIssues => 'Meldingen';

  @override
  String get cfgSolutions => 'Oplossingen';

  @override
  String get cfgRecommended => 'aanbevolen';

  @override
  String get cfgSolutionNotApplicable => 'Past niet bij deze invoer.';

  @override
  String cfgSolutionErrors(int count) {
    return '$count fout(en) in deze oplossing.';
  }

  @override
  String cfgSolutionLines(int count) {
    return '$count regel(s)';
  }

  @override
  String get cfgLines => 'Lijnen';

  @override
  String get cfgWhy => 'Waarom?';

  @override
  String get cfgInvalidNumber => 'Geen geldig getal';

  @override
  String get cfgNewerRevision =>
      'Er is een nieuwere revisie van deze configurator.';

  @override
  String get cfgUpgrade => 'Bijwerken';

  @override
  String get cfgNoConfigurations => 'Nog geen bewaarde configuraties.';

  @override
  String get cfgNoModels => 'Er is nog geen configurator actief.';

  @override
  String get cfgNoCustomer => 'Geen klant';

  @override
  String get cfgNoIssues => 'Geen meldingen.';

  @override
  String get cfgNoLines => 'De configuratie levert nog geen lijnen op.';

  @override
  String get cfgNotInCatalogue => 'Niet in de productcatalogus';

  @override
  String get cfgPinned => 'Eigen waarde (vastgezet)';

  @override
  String get cfgPricesNeedCustomer => 'Kies een klant om prijzen te zien.';

  @override
  String get cfgQuoteBlocked => 'Los de fouten op voor je een offerte maakt.';

  @override
  String get cfgQuoteNeedsCustomer =>
      'Kies een klant voor je een offerte maakt.';

  @override
  String cfgQuoteCreated(String number) {
    return 'Offerte $number aangemaakt.';
  }

  @override
  String cfgQuoteUpdated(String number) {
    return 'Offerte $number bijgewerkt.';
  }

  @override
  String cfgQuoteRevised(String number) {
    return 'Offerte $number: er is een nieuwe revisie gemaakt.';
  }

  @override
  String cfgResetToCalculated(String value) {
    return 'Terug naar berekend ($value)';
  }

  @override
  String cfgStale(String value) {
    return 'De berekening geeft nu $value';
  }

  @override
  String cfgRevision(int revision) {
    return 'revisie $revision';
  }

  @override
  String cfgRule(String rule) {
    return 'Regel: $rule';
  }

  @override
  String get cfgSaved => 'Bewaard.';

  @override
  String get cfgSelectLine => 'Kies een lijn om te zien waar ze vandaan komt.';

  @override
  String get cfgSetForAll => 'Voor alle rijen instellen…';

  @override
  String cfgSetForAllTitle(String column) {
    return '$column voor alle rijen';
  }

  @override
  String get cfgStart => 'Starten';

  @override
  String get cfgUnsaved => 'Niet bewaard';

  @override
  String cfgNewerRevisionAvailable(int revision) {
    return 'revisie $revision beschikbaar';
  }

  @override
  String get cfgbActivate => 'Activeren';

  @override
  String get cfgbActivateConfirm =>
      'Dit ontwerp activeren? Verkopers gebruiken het voor nieuwe configuraties; de huidige actieve revisie vervalt.';

  @override
  String get cfgbActivated => 'Geactiveerd.';

  @override
  String cfgbActivatedOn(String date) {
    return 'geactiveerd op $date';
  }

  @override
  String get cfgbActivateModel => 'Beschikbaar maken';

  @override
  String cfgbActivateRefused(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemen',
      one: '1 probleem',
    );
    return 'Niet geactiveerd: $_temp0 op te lossen.';
  }

  @override
  String cfgbActiveRevision(int revision) {
    return 'actief: revisie $revision';
  }

  @override
  String get cfgbAddChild => 'Optieregel toevoegen';

  @override
  String get cfgbAddColumn => 'Kolom toevoegen';

  @override
  String get cfgbAddComputed => 'Berekende waarde toevoegen';

  @override
  String get cfgbAddField => 'Veld toevoegen';

  @override
  String get cfgbAddItemTable => 'Itemtabel toevoegen';

  @override
  String get cfgbAddOption => 'Optie toevoegen';

  @override
  String get cfgbAddRow => 'Rij toevoegen';

  @override
  String get cfgbAddRule => 'Uitvoerregel toevoegen';

  @override
  String get cfgbSolutions => 'Alternatieve oplossingen';

  @override
  String get cfgbSolutionsHelp =>
      'Elke oplossing is een volledige evaluatie van dezelfde invoer. Formules onderscheiden ze met de naam solution, bijvoorbeeld solution == \'premium\' in de voorwaarde van een uitvoerregel. Van de toepasbare oplossingen gaan die zonder fouten voor, dan de hoogste score, dan die zonder score; bij gelijke stand beslist de eerste in de lijst. De gebruiker kan een andere kiezen.';

  @override
  String get cfgbSolutionId => 'Id';

  @override
  String get cfgbSolutionWhenHelp =>
      'Of de oplossing bij deze invoer kan worden aangeboden. Leeg: altijd.';

  @override
  String get cfgbSolutionScore => 'Score';

  @override
  String get cfgbSolutionScoreHelp =>
      'Een getal; hoger is beter. Leeg: gerangschikt na elke oplossing met een score.';

  @override
  String get cfgbAddSolution => 'Oplossing toevoegen';

  @override
  String get cfgbAddSection => 'Sectie toevoegen';

  @override
  String get cfgbAddTable => 'Tabel toevoegen';

  @override
  String get cfgbAddValidation => 'Controle toevoegen';

  @override
  String get cfgbApply => 'Toepassen';

  @override
  String cfgbChildRuleTitle(String id) {
    return 'Optieregel $id';
  }

  @override
  String get cfgbCode => 'Productcode (formule)';

  @override
  String get cfgbCodeExpr => 'Formule';

  @override
  String get cfgbCodeHelp => 'bv. \'BELT-M\' of motor_code';

  @override
  String get cfgbCodeTemplate => 'Productcode (sjabloon)';

  @override
  String get cfgbCodeTemplateHelp =>
      'Tekst met formules tussen accolades, bv. DRV- en daarna motor_size tussen accolades';

  @override
  String get cfgbColumn => 'Kolom';

  @override
  String get cfgbColumnName => 'Kolom';

  @override
  String get cfgbCommentTemplate => 'Opmerking (sjabloon)';

  @override
  String cfgbComputedOf(String scope) {
    return 'Berekende waarden: $scope';
  }

  @override
  String cfgbComputedTitle(String name) {
    return 'Berekende waarde $name';
  }

  @override
  String get cfgbConditions => 'Voorwaarden';

  @override
  String get cfgbCreate => 'Aanmaken';

  @override
  String get cfgbCsvExport => 'CSV exporteren';

  @override
  String get cfgbCsvImport => 'CSV importeren';

  @override
  String cfgbCsvImported(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count rijen geïmporteerd.',
      one: '1 rij geïmporteerd.',
    );
    return '$_temp0';
  }

  @override
  String get cfgbCsvProblems => 'Het CSV-bestand werd niet geïmporteerd';

  @override
  String get cfgbDeactivateModel => 'Intrekken';

  @override
  String get cfgbDefault => 'Standaardwaarde';

  @override
  String get cfgbDefaultExpr => 'Standaardwaarde (formule)';

  @override
  String get cfgbDefaultExprHelp => 'In plaats van een vaste standaardwaarde';

  @override
  String get cfgbDescriptionTemplate => 'Omschrijving (sjabloon)';

  @override
  String get cfgbDesignTitle => 'Configuratoren ontwerpen';

  @override
  String get cfgbDimCurrent => 'Stroom';

  @override
  String get cfgbDimension => 'Grootheid';

  @override
  String get cfgbDimLength => 'Lengte';

  @override
  String get cfgbDimMass => 'Massa';

  @override
  String get cfgbDimPower => 'Vermogen';

  @override
  String get cfgbDimSpeed => 'Snelheid';

  @override
  String get cfgbDimVoltage => 'Spanning';

  @override
  String get cfgbDiscard => 'Verwerpen';

  @override
  String get cfgbDisplayUnits => 'Weergave-eenheden:';

  @override
  String cfgbDraftRevision(int revision) {
    return 'ontwerp: revisie $revision';
  }

  @override
  String get cfgbEditDraft => 'Ontwerp bewerken';

  @override
  String get cfgbEnabledIf => 'Ingeschakeld als';

  @override
  String cfgbExported(String name) {
    return '$name bewaard.';
  }

  @override
  String get cfgbExportJson => 'JSON exporteren';

  @override
  String get cfgbExpr => 'Formule';

  @override
  String get cfgbFamily => 'Productfamilie (code)';

  @override
  String cfgbFieldsOf(String scope) {
    return 'Velden: $scope';
  }

  @override
  String cfgbFieldTitle(String name) {
    return 'Veld $name';
  }

  @override
  String get cfgbForEach => 'Voor elk';

  @override
  String get cfgbForEachHelp =>
      'Een lijst: één regel per element, met each en each_index';

  @override
  String cfgbFormulaType(String type) {
    return 'Resultaat: $type';
  }

  @override
  String get cfgbGroupField => 'Groeperen op veld';

  @override
  String get cfgbGroupHelp =>
      'Een groep is een sectie rijen (bv. een hal): één per waarde van het groepeerveld van een itemtabel. Groepsvelden met de naam van een projectveld overschrijven dat binnen de groep.';

  @override
  String get cfgbGroupLabel => 'Naam van een groep';

  @override
  String get cfgbHelp => 'Helptekst';

  @override
  String get cfgbId => 'Id';

  @override
  String get cfgbImported =>
      'In de editor geïmporteerd; bewaar om het te behouden.';

  @override
  String cfgbImportFailed(String message) {
    return 'Niet geïmporteerd: $message';
  }

  @override
  String get cfgbImportJson => 'JSON importeren';

  @override
  String get cfgbImportNotExport => 'Dit bestand is geen configurator-export.';

  @override
  String cfgbImportReplace(String name) {
    return 'De hele definitie van dit ontwerp vervangen door $name?';
  }

  @override
  String get cfgbInactive => 'niet beschikbaar voor verkoop';

  @override
  String get cfgbItemLabel => 'Itemlabel (sjabloon)';

  @override
  String get cfgbItemLabelHelp =>
      'Benoemt één rij in opmerkingen en meldingen; formules tussen accolades, bv. group_name en index';

  @override
  String get cfgbItemTable => 'Itemtabel';

  @override
  String get cfgbKeys => 'Sleutelkolommen:';

  @override
  String get cfgbKindExact => 'Exact';

  @override
  String get cfgbKindRange => 'Bereik';

  @override
  String get cfgbLabel => 'Label';

  @override
  String get cfgbLayout => 'Opmaak';

  @override
  String get cfgbLayoutSections => 'Formuliersecties';

  @override
  String get cfgbLayoutSectionsHelp =>
      'Velden verwijzen in hun opmaak naar een sectie; het formulier toont ze onder die titel.';

  @override
  String get cfgbMax => 'Maximum';

  @override
  String get cfgbMaxLength => 'Maximale lengte';

  @override
  String get cfgbMaxRows => 'Maximum rijen';

  @override
  String get cfgbMergeIdentical => 'Identieke regels samenvoegen';

  @override
  String get cfgbMergeIdenticalHelp =>
      'Regels met dezelfde code worden één regel; de opmerking somt de items op';

  @override
  String get cfgbMessage => 'Melding (sjabloon)';

  @override
  String get cfgbMin => 'Minimum';

  @override
  String get cfgbMinRows => 'Minimum rijen';

  @override
  String get cfgbMoveDown => 'Omlaag';

  @override
  String get cfgbMoveUp => 'Omhoog';

  @override
  String get cfgbNewDraft => 'Nieuw ontwerp van de actieve revisie';

  @override
  String get cfgbNewDraftFromThis => 'Nieuw ontwerp van deze revisie';

  @override
  String get cfgbNewModel => 'Nieuwe configurator';

  @override
  String get cfgbNoProblems => 'Geen problemen';

  @override
  String get cfgbOnMissing => 'Als geen rij past';

  @override
  String get cfgbOnMissingClamp => 'Volgende hogere rij';

  @override
  String get cfgbOnMissingHelp =>
      'Volgende hogere rij: een waarde onder of tussen de bereiken neemt de rij met het volgende hogere bereik, een waarde boven alle bereiken de laatste rij; een offset voorbij een uiteinde stopt bij de eerste of laatste rij.';

  @override
  String get cfgbOnMissingError => 'Fout';

  @override
  String get cfgbOnMissingNull => 'Geen waarde';

  @override
  String get cfgbOptionsFamily => 'Productfamilie';

  @override
  String get cfgbOptionsFrom => 'Toegelaten alternatieven (formule)';

  @override
  String get cfgbOptionsFromHelp =>
      'Een lijst waaruit de gebruiker kan kiezen in plaats van de berekende waarde';

  @override
  String get cfgbOptionsStatic => 'Vaste lijst';

  @override
  String get cfgbOptionsTable => 'Tabelkolom';

  @override
  String get cfgbOrder => 'Volgorde';

  @override
  String get cfgbOutputRules => 'Uitvoerregels';

  @override
  String get cfgbOverridable => 'De gebruiker mag het overschrijven';

  @override
  String get cfgbOverridableHelp =>
      'Getoond als berekend, vastgezet of vastgezet maar verouderd';

  @override
  String get cfgbPattern => 'Patroon (reguliere expressie)';

  @override
  String get cfgbPercentBase => 'Percentage van';

  @override
  String get cfgbPercentBaseList => 'de lijstprijs van de hoofdregel';

  @override
  String get cfgbPercentBaseNet => 'de nettoprijs van de hoofdregel';

  @override
  String get cfgbPercentOfParent => 'Percentage van hoofdregel (formule)';

  @override
  String get cfgbPercentOfParentHelp =>
      'Prijst de regel als dit percentage van de hoofdregel, bv. 20';

  @override
  String cfgbProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemen',
      one: '1 probleem',
    );
    return '$_temp0';
  }

  @override
  String get cfgbProductFilter => 'Productfilter (formule op p)';

  @override
  String get cfgbProductFilterHelp => 'bv. p.attr(\'kw\') >= 1';

  @override
  String get cfgbQuantity => 'Aantal (formule)';

  @override
  String get cfgbQuantityHelp => 'Standaard 1; nul of minder laat de regel weg';

  @override
  String get cfgbRangeKey => 'Bereiksleutel';

  @override
  String get cfgbRangeKeyHelp => 'De opzoeksleutel met de waarde';

  @override
  String get cfgbRangeMax => 'Maximumkolom';

  @override
  String get cfgbRangeMin => 'Minimumkolom';

  @override
  String get cfgbPurchasePrices => 'Inkoopprijzen lezen';

  @override
  String get cfgbPurchasePricesHelp =>
      'Formules kunnen list_price, net_price en currency van het leveringsrecord (supply) van een product lezen. Iedereen die deze configurator gebruikt, ziet dan waarden die uit inkoopprijzen zijn berekend; opslaan en activeren vereist het leesrecht voor inkoop.';

  @override
  String get cfgbRawJson => 'Definitie als JSON';

  @override
  String get cfgbRemoveColumn => 'Kolom verwijderen';

  @override
  String get cfgbRemoveItemTable => 'Itemtabel verwijderen';

  @override
  String get cfgbRemoveRow => 'Rij verwijderen';

  @override
  String get cfgbReplace => 'Vervangen';

  @override
  String get cfgbRequired => 'Verplicht';

  @override
  String get cfgbRevisions => 'Revisies';

  @override
  String cfgbRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count rijen',
      one: '1 rij',
    );
    return '$_temp0';
  }

  @override
  String cfgbRuleTitle(String id) {
    return 'Uitvoerregel $id';
  }

  @override
  String get cfgbSavedValid => 'Bewaard. Het ontwerp kan geactiveerd worden.';

  @override
  String cfgbSavedWithProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemen',
      one: '1 probleem',
    );
    return 'Bewaard met $_temp0.';
  }

  @override
  String get cfgbScope => 'Niveau';

  @override
  String get cfgbScopeGroup => 'Groep';

  @override
  String get cfgbScopeItem => 'Item (rij)';

  @override
  String cfgbScopeItems(String table) {
    return 'Items: $table';
  }

  @override
  String get cfgbScopeProject => 'Project';

  @override
  String get cfgbScopes => 'Niveaus';

  @override
  String get cfgbSection => 'Sectie';

  @override
  String get cfgbSectionTemplate => 'Sectie (sjabloon)';

  @override
  String get cfgbSectionTemplateHelp =>
      'Standaard de groepsnaam bij groeps- en itemregels';

  @override
  String get cfgbSelectComputed =>
      'Kies een berekende waarde of voeg er een toe.';

  @override
  String get cfgbSelectField => 'Kies een veld of voeg er een toe.';

  @override
  String get cfgbSelectRule => 'Kies een uitvoerregel of voeg er een toe.';

  @override
  String get cfgbSelectTable => 'Kies een tabel of voeg er een toe.';

  @override
  String get cfgbSelectValidation => 'Kies een controle of voeg er een toe.';

  @override
  String get cfgbSeverity => 'Ernst';

  @override
  String get cfgbSeverityError => 'Fout';

  @override
  String get cfgbSeverityInfo => 'Informatie';

  @override
  String get cfgbSeverityWarning => 'Waarschuwing';

  @override
  String get cfgbShow => 'Zichtbaar voor de gebruiker';

  @override
  String get cfgbShownAt => 'Getoond bij veld';

  @override
  String get cfgbStatusActive => 'actief';

  @override
  String get cfgbStatusDraft => 'ontwerp';

  @override
  String get cfgbStatusObsolete => 'vervallen';

  @override
  String get cfgbStep => 'Stap';

  @override
  String get cfgbTabComputed => 'Berekende waarden';

  @override
  String get cfgbTabFields => 'Velden & opmaak';

  @override
  String get cfgbTabGeneral => 'Algemeen';

  @override
  String get cfgbTable => 'Tabel';

  @override
  String get cfgbTableKind => 'Soort';

  @override
  String get cfgbTables => 'Opzoektabellen';

  @override
  String cfgbTableTitle(String name) {
    return 'Tabel $name';
  }

  @override
  String get cfgbTabOutputs => 'Uitvoerregels';

  @override
  String get cfgbTabTables => 'Tabellen';

  @override
  String get cfgbTabTest => 'Testen';

  @override
  String get cfgbTabTransfer => 'Import/export';

  @override
  String get cfgbTabValidations => 'Controles';

  @override
  String get cfgbTestHelp =>
      'Probeer het bewaarde ontwerp zoals verkopers het zien. Er wordt niets bewaard; kies een regel om te zien waarom ze er staat.';

  @override
  String get cfgbTestNeedsValid =>
      'Het bewaarde ontwerp heeft problemen; de test kan mislukken tot ze opgelost zijn.';

  @override
  String get cfgbTestReset => 'Opnieuw beginnen';

  @override
  String get cfgbTestUnsaved =>
      'De test gebruikt het bewaarde ontwerp; bewaar om je laatste wijzigingen mee te nemen.';

  @override
  String get cfgbTranslations => 'Vertalingen';

  @override
  String get cfgbTypeBoolean => 'Ja/nee';

  @override
  String get cfgbTypeChoice => 'Keuze';

  @override
  String get cfgbTypeInteger => 'Geheel getal';

  @override
  String get cfgbTypeNumber => 'Getal';

  @override
  String get cfgbTypeProduct => 'Product';

  @override
  String get cfgbTypeText => 'Tekst';

  @override
  String get cfgbUnsavedText =>
      'Het ontwerp heeft wijzigingen die niet bewaard zijn.';

  @override
  String get cfgbUnsavedTitle => 'Niet-bewaarde wijzigingen';

  @override
  String get cfgbValidations => 'Controles';

  @override
  String cfgbValidationTitle(String id) {
    return 'Controle $id';
  }

  @override
  String get cfgbValidationWhenHelp =>
      'Als dit waar is, wordt de melding getoond';

  @override
  String get cfgbValue => 'Waarde';

  @override
  String get cfgbVisibleIf => 'Zichtbaar als';

  @override
  String get cfgbWhen => 'Als';

  @override
  String get cfgbWhenHelp => 'Regels worden enkel gemaakt als dit waar is';

  @override
  String get cfgbWidth => 'Breedte';

  @override
  String get tabProductionOrder => 'Productieorder';

  @override
  String get tabDeliveryNote => 'Pakbon';

  @override
  String get vatRegime => 'BTW-regime';

  @override
  String get vatRegimeDomestic => 'EU-klant, BTW aangerekend';

  @override
  String get vatRegimeIntraEu => 'EU-bedrijf, BTW verlegd';

  @override
  String get vatRegimeOutsideEu => 'Buiten de EU, geen BTW';

  @override
  String get addSubItem => 'Subitem toevoegen';

  @override
  String subItemsOptions(String product) {
    return 'Opties van $product';
  }

  @override
  String get subItemsNoOptions => 'Dit product heeft geen opties.';

  @override
  String get subItemsOtherProducts => 'Andere producten';

  @override
  String get crTitle => 'Rapporten';

  @override
  String get crNew => 'Nieuw rapport';

  @override
  String get crEmpty =>
      'Nog geen rapporten. Maak er een om je gegevens te groeperen en op te tellen.';

  @override
  String get crShared => 'Gedeeld';

  @override
  String get crPrivate => 'Privé';

  @override
  String get crShare => 'Delen met iedereen in het bedrijf';

  @override
  String crOwnedBy(String name) {
    return 'Door $name';
  }

  @override
  String get crObject => 'Rapport over';

  @override
  String get crJoin => 'Gerelateerde gegevens toevoegen';

  @override
  String get crGroupBy => 'Groeperen op';

  @override
  String get crAddGrouping => 'Groepering toevoegen';

  @override
  String get crColumns => 'Kolommen';

  @override
  String get crAddColumn => 'Kolom toevoegen';

  @override
  String get crField => 'Veld';

  @override
  String get crSummary => 'Samenvatting';

  @override
  String get crSummaryNone => 'Waarde tonen';

  @override
  String get crSumCount => 'Aantal';

  @override
  String get crSumSum => 'Som';

  @override
  String get crSumAvg => 'Gemiddelde';

  @override
  String get crSumMin => 'Minimum';

  @override
  String get crSumMax => 'Maximum';

  @override
  String get crFilters => 'Filters';

  @override
  String get crAddFilter => 'Filter toevoegen';

  @override
  String get crMatchAll => 'Alle filters moeten kloppen';

  @override
  String get crMatchAny => 'Minstens één filter moet kloppen';

  @override
  String get crOpEq => 'is gelijk aan';

  @override
  String get crOpNe => 'is niet gelijk aan';

  @override
  String get crOpGt => 'groter dan';

  @override
  String get crOpGte => 'minstens';

  @override
  String get crOpLt => 'kleiner dan';

  @override
  String get crOpLte => 'hoogstens';

  @override
  String get crOpContains => 'bevat';

  @override
  String get crOpStartsWith => 'begint met';

  @override
  String get crOpIn => 'is een van';

  @override
  String get crOpIsNull => 'is leeg';

  @override
  String get crOpNotNull => 'is niet leeg';

  @override
  String get crValue => 'Waarde';

  @override
  String get crValueListHint => 'Scheid waarden met komma\'s';

  @override
  String get crBucketNone => 'Exacte waarde';

  @override
  String get crBucketDay => 'Per dag';

  @override
  String get crBucketMonth => 'Per maand';

  @override
  String get crBucketYear => 'Per jaar';

  @override
  String get crSort => 'Sorteren';

  @override
  String get crAddSort => 'Sortering toevoegen';

  @override
  String get crDescending => 'Aflopend';

  @override
  String get crChart => 'Grafiek';

  @override
  String get crChartNone => 'Geen grafiek';

  @override
  String get crChartBar => 'Staaf';

  @override
  String get crChartLine => 'Lijn';

  @override
  String get crChartPie => 'Taart';

  @override
  String get crChartX => 'Categorieën';

  @override
  String get crChartY => 'Waarden';

  @override
  String crRows(int count) {
    return '$count rijen';
  }

  @override
  String crRowsShown(int shown, int total) {
    return '$shown van $total rijen getoond';
  }

  @override
  String crChartShareShown(int count) {
    return 'De aandelen gelden voor de $count getoonde groepen.';
  }

  @override
  String get crSaved => 'Rapport opgeslagen';

  @override
  String get crDeleted => 'Rapport verwijderd';

  @override
  String get crDelete => 'Verwijderen';

  @override
  String get crDeleteConfirm => 'Dit rapport verwijderen?';

  @override
  String get crExportCsv => 'CSV exporteren';

  @override
  String get crExportPdf => 'PDF exporteren';

  @override
  String get crNeedName => 'Geef het rapport een naam.';

  @override
  String get crNeedColumn => 'Voeg minstens één kolom toe.';

  @override
  String get crLoadMore => 'Meer rijen tonen';

  @override
  String get crNoRows => 'Geen rijen voor dit rapport.';

  @override
  String get crRun => 'Uitvoeren';

  @override
  String get crDateMode => 'Datum';

  @override
  String get crDateFixed => 'Vaste datum';

  @override
  String get crDateRelative => 'Relatief ten opzichte van vandaag';

  @override
  String get crRelativePeriod => 'Periode';

  @override
  String get crRelativeDays => 'Aantal dagen';

  @override
  String get crRelativeDaysInvalid =>
      'Vul een geheel aantal dagen in van 1 tot 3660.';

  @override
  String get crRelToday => 'Vandaag';

  @override
  String get crRelYesterday => 'Gisteren';

  @override
  String get crRelThisWeek => 'Deze week';

  @override
  String get crRelLastWeek => 'Vorige week';

  @override
  String get crRelThisMonth => 'Deze maand';

  @override
  String get crRelLastMonth => 'Vorige maand';

  @override
  String get crRelThisQuarter => 'Dit kwartaal';

  @override
  String get crRelLastQuarter => 'Vorig kwartaal';

  @override
  String get crRelThisYear => 'Dit jaar';

  @override
  String get crRelLastYear => 'Vorig jaar';

  @override
  String get crRelLastNDays => 'Laatste N dagen';

  @override
  String get crRelNextNDays => 'Komende N dagen';

  @override
  String get envLive => 'Live';

  @override
  String get envTest => 'Test';

  @override
  String get envTutorial => 'Tutorial';

  @override
  String envBannerSemantics(String name, String kind) {
    return 'Omgeving $name, $kind';
  }

  @override
  String get envSwitcherTitle => 'Omgevingen';

  @override
  String envSwitchMenu(String name) {
    return 'Omgeving: $name';
  }

  @override
  String get envSwitchTooltip => 'Omgeving wisselen';

  @override
  String get envActive => 'Actief';

  @override
  String get envAdd => 'Omgeving toevoegen';

  @override
  String get envName => 'Naam';

  @override
  String get envServerUrl => 'Serveradres';

  @override
  String get envCheck => 'Server controleren';

  @override
  String envDetected(String kind, String db) {
    return 'De server meldt: $kind-omgeving, database $db';
  }

  @override
  String get envInvalidUrl =>
      'Geef een volledig adres, zoals https://erp.example.com';

  @override
  String get envAlreadyListed => 'Deze server staat al in de lijst.';

  @override
  String envUnreachable(String error) {
    return 'De omgeving van deze server kon niet worden gelezen: $error';
  }

  @override
  String get envRemove => 'Verwijderen';

  @override
  String get envRemoveTitle => 'Omgeving verwijderen?';

  @override
  String envRemoveBody(String name) {
    return '$name wordt van dit toestel verwijderd, samen met de bewaarde aanmelding. Op de server verandert niets.';
  }

  @override
  String get envCannotRemoveActive => 'Wissel eerst naar een andere omgeving';

  @override
  String envUnsavedBody(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count open tabbladen hebben niet-opgeslagen wijzigingen',
      one: '1 open tabblad heeft niet-opgeslagen wijzigingen',
    );
    return '$_temp0. Bij het wisselen van omgeving worden alle tabbladen gesloten en gaan die wijzigingen verloren.';
  }

  @override
  String get envDiscardAndSwitch => 'Verwerpen en wisselen';

  @override
  String get adminPriceZones => 'Prijszones';

  @override
  String get newPriceZone => 'Nieuwe prijszone';

  @override
  String get editPriceZone => 'Prijszone bewerken';

  @override
  String get sortOrder => 'Sorteervolgorde';

  @override
  String get noPriceZones => 'Nog geen prijszones.';

  @override
  String get priceZoneDeleted => 'Prijszone verwijderd';

  @override
  String get delete => 'Verwijderen';

  @override
  String deletePriceZoneConfirm(String code) {
    return 'Prijszone $code verwijderen? Dit wordt geweigerd als prijzen of klanten ze gebruiken.';
  }

  @override
  String get sortOrderInvalid =>
      'De sorteervolgorde moet een geheel getal zijn.';

  @override
  String get envNotSaved =>
      'Gedaan, maar de lijst met omgevingen kon niet op dit toestel worden bewaard.';

  @override
  String get tutTitle => 'Tutorial';

  @override
  String get tutBack => 'Terug';

  @override
  String get tutNext => 'Volgende';

  @override
  String get tutAssist => 'Voer deze stap voor mij uit';

  @override
  String tutAssistFailed(String reason) {
    return 'Deze stap kon niet worden voltooid: $reason. Probeer het opnieuw.';
  }

  @override
  String get tutSkipStep => 'Stap overslaan';

  @override
  String get tutPause => 'Pauzeren';

  @override
  String get tutResume => 'Hervatten';

  @override
  String get tutPaused => 'Tutorial gepauzeerd';

  @override
  String tutMenuPath(String path) {
    return 'Menupad · $path';
  }

  @override
  String tutShortcut(String path) {
    return 'Snelkoppeling van de rondleiding · $path';
  }

  @override
  String get tutAssistManual => 'Zo voer je deze stap uit';

  @override
  String get tutAssistConfirm =>
      'De rondleiding voert deze wijzigingen voor je uit en controleert het resultaat.';

  @override
  String get tutAssistRun => 'Stap uitvoeren';

  @override
  String get tutAssistRunning => 'Stap wordt uitgevoerd en gecontroleerd…';

  @override
  String get tutShowControl => 'Bediening tonen';

  @override
  String get tutShowInstructions => 'Instructies tonen';

  @override
  String get tutControlUnavailable =>
      'De bediening is op dit scherm niet beschikbaar. Open het juiste onderdeel en probeer opnieuw.';

  @override
  String tutShortcutHelp(String keys) {
    return 'Druk op $keys om de sneltoetsen voor dit scherm te zien.';
  }

  @override
  String get tutTakeMe => 'Breng me erheen';

  @override
  String tutStepOf(int current, int total) {
    return 'Stap $current van $total';
  }

  @override
  String get tutOfferTitle => 'Welkom bij TradoCraft';

  @override
  String get tutOfferBody =>
      'Dit is een tutorialomgeving. Wil je een rondleiding die je stap voor stap de app leert, met oefendata?';

  @override
  String get tutOfferStart => 'Start het tutorial';

  @override
  String get tutOfferLater => 'Niet nu';

  @override
  String get tutLiveTitle => 'Het tutorial draait niet op live data';

  @override
  String get tutLiveBody =>
      'Het tutorial maakt records aan en draait daarom alleen in een test- of tutorialomgeving. Schakel over naar zo\'n omgeving, of voeg er een toe.';

  @override
  String get tutSwitchEnv => 'Omgeving wisselen';

  @override
  String get tutAddEnv => 'Omgeving toevoegen';

  @override
  String get tutMapIntro =>
      'Werk de hoofdstukken in volgorde af. Je kunt een hoofdstuk altijd pauzeren, opnieuw doen of overslaan.';

  @override
  String get tutStatusDone => 'Klaar';

  @override
  String get tutStatusCurrent => 'Aan de beurt';

  @override
  String get tutStatusLocked => 'Vergrendeld';

  @override
  String get tutStatusSkipped => 'Overgeslagen';

  @override
  String get tutStatusPaused => 'Bezig';

  @override
  String get tutStart => 'Starten';

  @override
  String get tutReplay => 'Opnieuw';

  @override
  String tutFinishedTitle(String name) {
    return 'Hoofdstuk $name voltooid';
  }

  @override
  String tutFinishedNext(String name) {
    return 'Goed gedaan. Hierna: $name. Start het nu, of kies het later op de hoofdstukkenkaart.';
  }

  @override
  String get tutFinishedLast =>
      'Dat was het laatste hoofdstuk. Goed gedaan. Je kunt elk hoofdstuk opnieuw doen vanaf de hoofdstukkenkaart.';

  @override
  String get tutStartNext => 'Volgend hoofdstuk starten';

  @override
  String get tutBackToMap => 'Terug naar hoofdstukkenkaart';

  @override
  String get tutSkipChapter => 'Hoofdstuk overslaan';

  @override
  String get tutWelcomeTitle => 'Welkom';

  @override
  String get tutWelcomeSummary =>
      'Wegwijs: de omgevingsbalk, de tabbladen en de bediening van het tutorial.';

  @override
  String get tutWelcomeBannerTitle => 'De balk bovenaan';

  @override
  String get tutWelcomeBannerBody =>
      'Deze balk toont altijd in welke omgeving je zit: de naam en het soort. Geel betekent test en groen tutorial. Een live omgeving, met echte data, heeft geen balk; in de lijst Omgevingen is ze blauw. Het tutorial draait alleen in test- en tutorialomgevingen, dus niets wat je hier doet raakt echte data.';

  @override
  String get tutWelcomeTabsTitle => 'Tabbladen en secties';

  @override
  String get tutWelcomeTabsBody =>
      'Kies een categorie via Van toepassing wisselen. De modules verschijnen links, of onderaan op een telefoon. Als je een record opent, zoals een product of offerte, verschijnt het in een werkruimtetabblad.';

  @override
  String get tutWelcomeControlsTitle => 'Deze kaart';

  @override
  String get tutWelcomeControlsBody =>
      'Ik ben je verteller. Met Volgende ga je verder als een stap alleen uitleg is. Stappen waarin je iets moet doen, zijn vanzelf klaar zodra je het gedaan hebt. Met Terug en Stap overslaan beweeg je vrij, en Pauzeren verbergt mij tot je op Hervatten drukt.';

  @override
  String get tutWelcomeMenuTitle => 'Waar je mij vindt';

  @override
  String get tutWelcomeMenuBody =>
      'Open het accountmenu voor het item Tutorial. Dat opent de hoofdstukkenkaart, waar je een hoofdstuk altijd kunt hervatten, opnieuw doen of overslaan.';

  @override
  String get tutWelcomeProductsTitle => 'Laten we beginnen';

  @override
  String get tutWelcomeProductsBody =>
      'Open de sectie Producten. Het volgende hoofdstuk begint daar.';

  @override
  String get purchasing => 'Inkoop';

  @override
  String get tabSupplier => 'Leverancier';

  @override
  String get purchSuppliers => 'Leveranciers';

  @override
  String get purchNewSupplier => 'Nieuwe leverancier';

  @override
  String get purchPaymentTerms => 'Betalingstermijn';

  @override
  String purchDays(int count) {
    return '$count dagen';
  }

  @override
  String get purchActiveOnly => 'Alleen actieve';

  @override
  String get purchNameRequired => 'De naam is verplicht.';

  @override
  String get purchCountryInvalid =>
      'Het land moet een code van 2 letters zijn.';

  @override
  String get purchCurrencyInvalid =>
      'De munt moet een code van 3 letters zijn.';

  @override
  String get purchTermsInvalid =>
      'De betalingstermijn moet een geheel aantal dagen zijn.';

  @override
  String get purchInactive => 'Inactief';

  @override
  String get purchPriceList => 'Prijslijst';

  @override
  String get purchAddProduct => 'Product toevoegen';

  @override
  String get purchEditPrice => 'Prijs wijzigen';

  @override
  String get purchNoPrices => 'Nog geen producten in deze prijslijst.';

  @override
  String get purchPickProduct => 'Kies een product.';

  @override
  String get purchPriceInvalid => 'Geef een geldige eenheidsprijs in.';

  @override
  String get purchMoqInvalid =>
      'Geef een geldige minimale bestelhoeveelheid in.';

  @override
  String get purchLeadInvalid =>
      'De levertijd moet een geheel aantal dagen zijn.';

  @override
  String get purchSupplierArticleCode => 'Artikelcode leverancier';

  @override
  String get purchSupplierArticleName => 'Artikelnaam leverancier';

  @override
  String get purchMoq => 'Min. bestelhoeveelheid';

  @override
  String get purchLeadTimeDays => 'Levertijd (dagen)';

  @override
  String get purchPreferred => 'Voorkeursleverancier';

  @override
  String get purchOrderMultiple => 'Bestelveelvoud';

  @override
  String get purchSupplierLink => 'Link naar de pagina van de leverancier';

  @override
  String get purchLinkInvalid => 'De link moet met https:// beginnen.';

  @override
  String get purchPriceOnRequest => 'Prijs op aanvraag';

  @override
  String get purchPriceIndicative => 'Richtprijs';

  @override
  String get purchNonDiscountable => 'Leverancierskorting geldt niet';

  @override
  String get purchListPriceHint =>
      'Gaat vandaag in bij wijziging; leeg laat de prijzen ongemoeid';

  @override
  String get purchPriceSets => 'Prijzen per datum';

  @override
  String purchPriceSetsTitle(String code) {
    return 'Prijzen van $code';
  }

  @override
  String get purchPriceSetsHelp =>
      'De prijzen die op een datum ingaan vervangen de vorige volledig. Geldende prijzen kunnen niet worden gewijzigd; voeg nieuwe prijzen toe vanaf vandaag of later.';

  @override
  String get purchNoPriceSets => 'Nog geen lijstprijzen.';

  @override
  String get zmOpen => 'Leveranciersopslagen';

  @override
  String zmTitle(String zone) {
    return 'Prijzen uit leverancierscatalogi: $zone';
  }

  @override
  String get zmHelp =>
      'Het percentage dat bij de nettoprijs van de voorkeursleverancier van elk product wordt opgeteld. De meest specifieke opslag telt: productfamilie bij een leverancier, productfamilie, leverancier, dan de opslag voor alle leveranciers. Prijzen veranderen pas wanneer een voorstel wordt opgeslagen.';

  @override
  String get zmDefault => 'Opslag voor alle leveranciers (%)';

  @override
  String get zmDefaultHelp =>
      'Leeg: alleen de leveranciers hieronder worden gebruikt.';

  @override
  String get zmMarkup => 'Opslag (%)';

  @override
  String get zmAddSupplier => 'Leverancier toevoegen';

  @override
  String get zmSave => 'Opslagen opslaan';

  @override
  String get zmSaved =>
      'Opslagen opgeslagen. Prijzen veranderen pas wanneer een voorstel wordt opgeslagen.';

  @override
  String get zmPickSupplier => 'Kies een leverancier voor elke opslag.';

  @override
  String get zmPercentInvalid =>
      'Een opslag is een percentage boven -100 en ten hoogste 10000.';

  @override
  String get zmDuplicateSupplier =>
      'Een leverancier kan maar één opslag hebben.';

  @override
  String get zmShowProposal => 'Voorstel tonen';

  @override
  String zmProposalHeader(String date, String step) {
    return 'Vanaf $date, afgerond op $step';
  }

  @override
  String get zmNoLines =>
      'Geen enkel product met een voorkeursleverancier heeft een opslag in deze zone.';

  @override
  String get zmNetPrice => 'Nettoprijs';

  @override
  String get zmCurrent => 'Huidig';

  @override
  String get zmProposed => 'Voorgesteld';

  @override
  String get zmIndicative => 'indicatief';

  @override
  String get zmIncludeIndicative =>
      'Ook indicatieve leveranciersprijzen gebruiken';

  @override
  String zmStore(int count) {
    return '$count zoneprijzen opslaan';
  }

  @override
  String zmStored(int written, String date, int skipped) {
    return '$written zoneprijzen opgeslagen vanaf $date; $skipped ongewijzigd gelaten.';
  }

  @override
  String get zmStatusNew => 'Nieuw';

  @override
  String get zmStatusChange => 'Wijziging';

  @override
  String get zmStatusUnchanged => 'Ongewijzigd';

  @override
  String get zmStatusFixed => 'Op deze datum is al een prijs ingegaan';

  @override
  String get zmStatusPriceOnRequest => 'Prijs op aanvraag';

  @override
  String get zmStatusNoPrice => 'Geen leveranciersprijs';

  @override
  String get zmStatusCurrency => 'Andere valuta';

  @override
  String get zmFamily => 'Productfamilie';

  @override
  String get zmEverySupplier => 'Alle leveranciers';

  @override
  String get zmAddFamily => 'Productfamilie toevoegen';

  @override
  String get zmPickFamily => 'Kies een productfamilie voor elke familieopslag.';

  @override
  String get zmDuplicateFamily =>
      'Een productfamilie kan per leverancier maar één opslag hebben.';

  @override
  String purchPriceSetFrom(String date) {
    return 'Vanaf $date';
  }

  @override
  String get purchPriceInEffect => 'Geldig';

  @override
  String get purchPricePlanned => 'Gepland';

  @override
  String get purchPriceEarlier => 'Eerder';

  @override
  String get purchNewPriceSet => 'Nieuwe prijzen vanaf een datum';

  @override
  String get purchPricesStartOn => 'Prijzen gaan in op';

  @override
  String get purchFromQuantity => 'Vanaf hoeveelheid';

  @override
  String get purchAddBreak => 'Hoeveelheidsstaffel toevoegen';

  @override
  String get purchPickStartDate => 'Kies de datum waarop de prijzen ingaan.';

  @override
  String get purchBreakInvalid =>
      'Vul in elke rij een hoeveelheid boven nul en een prijs in.';

  @override
  String get purchBreakDuplicate => 'Een hoeveelheid staat er twee keer in.';

  @override
  String purchDeletePriceSetConfirm(String date) {
    return 'De geplande prijzen vanaf $date verwijderen?';
  }

  @override
  String purchRemoveProductConfirm(String code) {
    return '$code uit deze prijslijst verwijderen?';
  }

  @override
  String purchMoqValue(String qty) {
    return 'MBH $qty';
  }

  @override
  String purchLeadValue(int days) {
    return 'levertijd $days d';
  }

  @override
  String get purchNoSuppliers => 'Geen leveranciers gevonden.';

  @override
  String get purchOrders => 'Inkooporders';

  @override
  String get purchNewOrder => 'Nieuwe inkooporder';

  @override
  String get purchNoOrders => 'Geen inkooporders gevonden.';

  @override
  String get purchOrderNumber => 'Nummer';

  @override
  String get purchSupplier => 'Leverancier';

  @override
  String get purchAllSuppliers => 'Alle leveranciers';

  @override
  String get purchOrderDate => 'Orderdatum';

  @override
  String get purchExpectedDate => 'Verwachte levering';

  @override
  String get purchStatusDraft => 'concept';

  @override
  String get purchStatusApproved => 'goedgekeurd';

  @override
  String get purchStatusSent => 'verzonden';

  @override
  String get purchStatusPartial => 'gedeeltelijk ontvangen';

  @override
  String get purchStatusReceived => 'ontvangen';

  @override
  String get purchStatusCancelled => 'geannuleerd';

  @override
  String get purchLines => 'Regels';

  @override
  String get purchAddLine => 'Regel toevoegen';

  @override
  String get purchGoodsPickSupplier =>
      'Kies een leverancier om zijn artikelen te zien.';

  @override
  String get purchGoodsEmpty =>
      'Deze leverancier heeft nog geen producten in zijn prijslijst. Gebruik hieronder \"Overige producten\" om producten aan deze order toe te voegen, of voeg ze later aan de prijslijst toe.';

  @override
  String get purchGoodsNoMatch => 'Geen artikel past bij het filter.';

  @override
  String get purchGoodsFilter => 'Artikelen filteren';

  @override
  String get purchGoodsHeader =>
      'Artikelen van deze leverancier: vink aan wat u wilt bestellen';

  @override
  String purchGoodsBelowMoq(String qty) {
    return 'Onder de minimale bestelhoeveelheid ($qty)';
  }

  @override
  String get purchGoodsCleared =>
      'De gekozen artikelen zijn gewist omdat de leverancier is gewijzigd.';

  @override
  String get purchGoodsOther => 'Overige producten (niet in de prijslijst)';

  @override
  String purchGoodsSummary(int count, String total) {
    return '$count regels, totaal $total';
  }

  @override
  String get purchGoodsLoadFailed =>
      'De artikelen van de leverancier konden niet worden geladen. U kunt nog steeds producten toevoegen onder \"Overige producten\", of opnieuw proberen.';

  @override
  String purchGoodsMixedCurrencies(int count, String currencies) {
    return '$count regels in verschillende valuta ($currencies): geen enkel totaal';
  }

  @override
  String get purchPickSupplier => 'Kies een leverancier.';

  @override
  String get purchLineQtyInvalid =>
      'Aantal moet groter zijn dan nul, met maximaal 4 decimalen.';

  @override
  String get purchLinePriceInvalid =>
      'Eenheidsprijs moet nul of meer zijn, met maximaal 4 decimalen.';

  @override
  String get purchNeedLine => 'Voeg minstens een regel toe.';

  @override
  String get purchApprove => 'Goedkeuren';

  @override
  String get purchCancelOrder => 'Order annuleren';

  @override
  String purchCancelOrderConfirm(String number) {
    return 'Inkooporder $number annuleren? Dit kan niet ongedaan worden gemaakt.';
  }

  @override
  String get purchKeepOrder => 'Order behouden';

  @override
  String get purchQtyReceived => 'Ontvangen';

  @override
  String get purchLineTotal => 'Regeltotaal';

  @override
  String get purchSubtotal => 'Subtotaal';

  @override
  String get purchTax => 'Btw';

  @override
  String get tabPurchaseOrder => 'Inkooporder';

  @override
  String get purchReceiveGoods => 'Goederen ontvangen';

  @override
  String purchReceiveTitle(String number) {
    return 'Goederen ontvangen voor $number';
  }

  @override
  String get purchReceiveDestination => 'Bestemmingslocatie';

  @override
  String get purchReceiveQty => 'Te ontvangen aantal';

  @override
  String purchReceiveRemaining(String qty) {
    return 'Resterend: $qty';
  }

  @override
  String get purchReceiveSerialsHelp => 'Eén serienummer per regel';

  @override
  String get purchDeliveryNote => 'Leveringsbon leverancier';

  @override
  String purchReceiveQtyInvalid(String product, String max) {
    return '$product: voer een aantal in tussen 0 en $max.';
  }

  @override
  String purchReceiveLotNeeded(String product) {
    return '$product: voer een lotnummer in.';
  }

  @override
  String purchReceiveSerialWhole(String product) {
    return '$product: het aantal moet een geheel getal zijn.';
  }

  @override
  String purchReceiveSerialCount(String product, int count) {
    return '$product: voer precies $count verschillende serienummers in.';
  }

  @override
  String get purchReceiveNothing =>
      'Voer een aantal in voor minstens één regel.';

  @override
  String get purchReceiveLocationNeeded => 'Kies een bestemmingslocatie.';

  @override
  String get purchReceiveUnsettled =>
      'De ontvangst is mogelijk al geboekt. Boek opnieuw om dezelfde ontvangst te versturen; ze wordt niet twee keer geboekt.';

  @override
  String purchReceiptBooked(String number) {
    return 'Goederenontvangst $number geboekt.';
  }

  @override
  String purchReceiptBookedAsFirstSent(String number) {
    return 'Goederenontvangst $number is geboekt zoals eerst verstuurd; de wijzigingen daarna zijn niet geboekt.';
  }

  @override
  String get purchOpenReceipt => 'Ontvangst openen';

  @override
  String get purchReceipts => 'Goederenontvangsten';

  @override
  String get purchReceivedDate => 'Ontvangen';

  @override
  String get purchOpenOrder => 'Inkooporder';

  @override
  String get tabGoodsReceipt => 'Goederenontvangst';

  @override
  String get setupTitle => 'Een nieuw bedrijf instellen';

  @override
  String get setupOffer => 'Een nieuw bedrijf instellen';

  @override
  String get setupOfferHint => 'Deze server heeft nog geen bedrijf.';

  @override
  String setupServer(String url) {
    return 'Server: $url';
  }

  @override
  String setupStepOf(int n, int total) {
    return 'Stap $n van $total';
  }

  @override
  String get setupStepCompany => 'Bedrijf';

  @override
  String get setupStepRegion => 'Land, valuta en taal';

  @override
  String get setupStepAdmin => 'Beheerder';

  @override
  String get setupStepToken => 'Installatietoken';

  @override
  String get setupStepReview => 'Controle';

  @override
  String get setupCompanyName => 'Bedrijfsnaam';

  @override
  String get setupLegalName => 'Juridische naam (optioneel)';

  @override
  String get setupVatNumber => 'Btw-nummer (optioneel)';

  @override
  String get setupCountry => 'Landcode (2 letters, bv. BE)';

  @override
  String get setupCurrency => 'Valuta (3 letters, bv. EUR)';

  @override
  String get setupLanguage => 'Standaardtaal';

  @override
  String get setupAdminEmail => 'E-mailadres van de beheerder';

  @override
  String get setupAdminName => 'Naam van de beheerder';

  @override
  String get setupToken => 'Installatietoken';

  @override
  String get setupTokenHelp => 'De waarde van BOOTSTRAP_TOKEN op de server.';

  @override
  String get setupErrName => 'Vul de bedrijfsnaam in.';

  @override
  String get setupErrVat => 'Een btw-nummer heeft 4 tot 20 letters en cijfers.';

  @override
  String get setupErrCountry => 'Vul een landcode van twee letters in.';

  @override
  String get setupErrCurrency => 'Vul een valutacode van drie letters in.';

  @override
  String get setupErrEmail => 'Vul een geldig e-mailadres in.';

  @override
  String get setupErrAdminName => 'Vul de naam van de beheerder in.';

  @override
  String get setupErrToken => 'Vul het installatietoken in.';

  @override
  String get setupNext => 'Volgende';

  @override
  String get setupBack => 'Terug';

  @override
  String get setupCreate => 'Bedrijf aanmaken';

  @override
  String get setupReviewHint =>
      'Controleer de gegevens. Op deze server kan maar één keer een bedrijf worden aangemaakt.';

  @override
  String get setupErr403 => 'Het installatietoken ontbreekt of is onjuist.';

  @override
  String get setupErr404 =>
      'Instellen is uitgeschakeld op deze server. Stel BOOTSTRAP_TOKEN in op de server en herstart die.';

  @override
  String get setupErr409 => 'Deze server heeft al een bedrijf.';

  @override
  String setupDone(String name) {
    return 'Bedrijf $name aangemaakt.';
  }

  @override
  String setupDoneDev(String email) {
    return 'Aanmelden als $email.';
  }

  @override
  String setupDoneOidc(String email) {
    return 'Meld u aan via uw identiteitsprovider met $email: dat account is de beheerder.';
  }

  @override
  String get setupToLogin => 'Naar aanmelden';

  @override
  String get setupAddOfferTitle => 'Deze server instellen?';

  @override
  String get setupAddOfferBody =>
      'Deze server heeft nog geen bedrijf. Nu een bedrijf instellen?';

  @override
  String get setupLater => 'Later';

  @override
  String get finMatchColumn => 'Match';

  @override
  String get finance => 'Financiën';

  @override
  String get finSupplierInvoices => 'Inkoopfacturen';

  @override
  String get finSettings => 'Instellingen';

  @override
  String get tabSupplierInvoice => 'Inkoopfactuur';

  @override
  String get finNewInvoice => 'Nieuwe inkoopfactuur';

  @override
  String get finNoInvoices => 'Geen inkoopfacturen gevonden.';

  @override
  String get finInvoiceNumber => 'Factuurnummer';

  @override
  String get finInternalNumber => 'Intern nummer';

  @override
  String get finInvoiceDate => 'Factuurdatum';

  @override
  String get finDueDate => 'Vervaldatum';

  @override
  String get finStatusDraft => 'concept';

  @override
  String get finStatusMatched => 'gematcht';

  @override
  String get finStatusDisputed => 'betwist';

  @override
  String get finStatusApproved => 'goedgekeurd';

  @override
  String get finPaymentPaid => 'betaald';

  @override
  String get finMatchOk => 'in orde';

  @override
  String get finMatchNotReceived => 'niet ontvangen';

  @override
  String get finMatchOverInvoiced => 'te veel gefactureerd';

  @override
  String get finMatchPriceVariance => 'prijsafwijking';

  @override
  String get finMatchNoPoLine => 'geen orderregel';

  @override
  String get finOrderOptional => 'Inkooporder (optioneel)';

  @override
  String get finNoOrder => 'Geen inkooporder';

  @override
  String get finOrderPrefillHint =>
      'De regels worden ingevuld met de ontvangen, nog niet gefactureerde goederen.';

  @override
  String get finNumberRequired =>
      'Het factuurnummer is verplicht (maximaal 64 tekens).';

  @override
  String get finLineDescriptionRequired =>
      'Een vrije regel heeft een omschrijving nodig.';

  @override
  String get finVatInvalid =>
      'Het btw-tarief moet tussen 0 en 100 liggen, met maximaal 2 decimalen.';

  @override
  String get finOrdered => 'Besteld';

  @override
  String get finInvoiced => 'Gefactureerd';

  @override
  String get finOrderPrice => 'Orderprijs';

  @override
  String get finInvoicePrice => 'Factuurprijs';

  @override
  String get finVariance => 'Afwijking';

  @override
  String get finMatches =>
      'De factuur komt overeen met de order en de ontvangsten.';

  @override
  String get finNotMatches =>
      'De factuur komt niet overeen met de order en de ontvangsten.';

  @override
  String finTolerances(String qty, String price) {
    return 'Toleranties: hoeveelheid $qty %, prijs $price %';
  }

  @override
  String get finSubmitMatch => 'Match controleren';

  @override
  String get finApprove => 'Goedkeuren';

  @override
  String get finOverrideTitle => 'Goedkeuren ondanks afwijking';

  @override
  String get finOverrideHelp =>
      'De factuur komt niet overeen. Geef de reden om toch goed te keuren; die wordt bij de goedkeuring bewaard.';

  @override
  String get finOverrideReason => 'Reden voor afwijking';

  @override
  String get finReasonRequired => 'Een reden is verplicht.';

  @override
  String get finDispute => 'Betwisten';

  @override
  String get finDisputeReason => 'Reden van betwisting';

  @override
  String get finReopen => 'Heropenen';

  @override
  String get finPaymentNotPaid => 'onbetaald';

  @override
  String get finPaymentPartial => 'deels betaald';

  @override
  String get finDeleteDraft => 'Concept verwijderen';

  @override
  String finDeleteConfirm(String number) {
    return 'Factuur $number verwijderen? Dit kan niet ongedaan worden gemaakt.';
  }

  @override
  String get finNetTotal => 'Netto';

  @override
  String get finGrossTotal => 'Totaal incl. btw';

  @override
  String get finDisputeReasonShown => 'Reden van betwisting';

  @override
  String get finOverrideShown => 'Reden voor afwijking';

  @override
  String get finAmountDue => 'Openstaand bedrag';

  @override
  String get finPurchaseOrder => 'Inkooporder';

  @override
  String get finQuantityTolerance => 'Hoeveelheidstolerantie (%)';

  @override
  String get finPriceTolerance => 'Prijstolerantie (%)';

  @override
  String get finToleranceInvalid => 'Geef een percentage tussen 0 en 100 op.';

  @override
  String get finSettingsSaved => 'Instellingen opgeslagen.';

  @override
  String get finSettingsHelp =>
      'Grootste toegestane verschil tussen order en factuur voordat een regel als afwijking telt.';

  @override
  String get custPeppolId => 'Peppol-adres';

  @override
  String get custPeppolHelp =>
      'Bijvoorbeeld 0208:0403170701. Laat leeg voor een Belgische onderneming: het volgt uit het btw-nummer.';

  @override
  String get custPeppolInvalid =>
      'Vier cijfers, een dubbelpunt en een nummer, zoals 0208:0403170701.';

  @override
  String get custInvoiceReference => 'Referentie op elektronische facturen';

  @override
  String get eiTitle => 'Elektronische factuur';

  @override
  String get eiSettings => 'E-facturatie';

  @override
  String eiReady(String recipient) {
    return 'Volledig. Ontvanger op Peppol: $recipient.';
  }

  @override
  String get eiNotApplicable =>
      'Niet nodig: een particuliere klant, of een klant zonder Peppol-adres.';

  @override
  String get eiFixFirst => 'Los dit op voor het boeken:';

  @override
  String get eiIncomplete =>
      'De elektronische factuur kan nog niet gemaakt worden:';

  @override
  String get eiRefresh => 'Huidige gegevens van klant en bedrijf overnemen';

  @override
  String get eiOpenCustomer => 'Klant openen';

  @override
  String get eiOpenSettings => 'Instellingen e-facturatie openen';

  @override
  String get eiRequiredToPost =>
      'Boeken weigeren als de factuur geen elektronische factuur kan worden';

  @override
  String get eiRequiredHelp =>
      'Voor facturen en creditnota\'s tussen twee Belgische ondernemingen.';

  @override
  String get eiIban => 'Rekening waarop klanten betalen (IBAN)';

  @override
  String get eiIbanHelp =>
      'Staat op facturen en in elektronische facturen. Geboekte facturen houden de rekening die ze hadden.';

  @override
  String get cbPaymentReference => 'Mededeling bij betaling';

  @override
  String get cbPayTo => 'Betalen op IBAN';

  @override
  String get cbPostedWithoutIban =>
      'Deze factuur is geboekt zonder IBAN: ze zegt niet waar te betalen.';

  @override
  String get cbNoIban =>
      'Er is geen geldige IBAN van het bedrijf ingesteld: de factuur zegt niet waar te betalen.';

  @override
  String get eiOwnAddress => 'Peppol-adres van het bedrijf';

  @override
  String eiAddressInUse(String address) {
    return 'In gebruik: $address';
  }

  @override
  String get eiAddressNone =>
      'Nog geen. Het volgt uit een Belgisch btw-nummer, of vul het hier in.';

  @override
  String get eiZeroVat => 'Binnenlandse lijnen aan 0 % btw';

  @override
  String get eiZeroUndecided => 'Niet bepaald';

  @override
  String get eiZeroRated => 'Belast aan het nultarief';

  @override
  String get eiZeroExempt => 'Vrijgesteld van btw';

  @override
  String get eiZeroReason =>
      'Reden van de vrijstelling, zoals de klant ze leest';

  @override
  String get eiUnits => 'Eenheidscodes';

  @override
  String get eiUnitsHelp =>
      'Elke eenheid op een elektronische factuur heeft een UN/ECE-code nodig, bijvoorbeeld H87 (stuk), KGM (kilogram), MTR (meter), HUR (uur) of XBX (doos). Gedeeld door alle bedrijven.';

  @override
  String eiProblemUnit(String value) {
    return 'De eenheid \"$value\" heeft geen UN/ECE-code.';
  }

  @override
  String get eiProblemZeroVat =>
      'De instellingen zeggen niet of binnenlandse lijnen aan 0 % onder het nultarief vallen of vrijgesteld zijn.';

  @override
  String get eiProblemExemption =>
      'De reden van de btw-vrijstelling ontbreekt.';

  @override
  String eiProblemRate(String value) {
    return 'Er is geen wisselkoers voor $value op de factuurdatum.';
  }

  @override
  String get eiProblemSellerVat =>
      'Het btw-nummer van het bedrijf ontbreekt of is ongeldig.';

  @override
  String get eiProblemSellerAddress =>
      'Het Peppol-adres van het bedrijf ontbreekt of is ongeldig.';

  @override
  String eiProblemIban(String value) {
    return 'De bankrekening \"$value\" van het bedrijf is geen geldige IBAN.';
  }

  @override
  String get eiProblemBuyerVat =>
      'Het btw-nummer van de klant ontbreekt op dit document of is ongeldig.';

  @override
  String get eiProblemBuyerAddress =>
      'Het Peppol-adres van de klant ontbreekt of is ongeldig.';

  @override
  String get eiProblemCountry =>
      'Het land van de klant of het bedrijf is ongeldig.';

  @override
  String get eiProblemDelivery =>
      'De leveringsdatum of het leveringsadres ontbreekt; een levering naar een ander EU-land heeft die nodig.';

  @override
  String get eiAttention => 'Vraagt aandacht';

  @override
  String get eiStatusNotSent => 'Niet verzonden';

  @override
  String get eiStatusQueued => 'Wacht op verzending';

  @override
  String get eiStatusSending => 'Wordt verzonden';

  @override
  String get eiStatusAccepted => 'Onderweg';

  @override
  String get eiStatusDelivered => 'Afgeleverd';

  @override
  String get eiStatusRejected => 'Niet aangekomen';

  @override
  String get eiStatusFailed => 'Verzenden mislukt';

  @override
  String get eiStatusUnknown => 'Niet bekend of ze verzonden is';

  @override
  String get eiStatusOther => 'Op een andere manier bezorgd';

  @override
  String get eiStatusWithdrawn => 'Niet verzonden, ingetrokken';

  @override
  String get eiSend => 'Verzenden via Peppol';

  @override
  String get eiSendAgain => 'Opnieuw verzenden';

  @override
  String get eiRetry => 'Nu nakijken';

  @override
  String get eiWithdraw => 'Niet verzenden';

  @override
  String get eiArrived => 'Ze is aangekomen';

  @override
  String get eiNotArrived => 'Ze is niet verzonden';

  @override
  String get eiUnknownHelp =>
      'Het toegangspunt gaf geen duidelijk antwoord. TradoCraft zoekt de factuur een dag lang zelf op. Zoek ze daarna op bij de provider of vraag het aan de klant. Kies “Ze is aangekomen” alleen als de provider ze als afgeleverd toont of de klant ze heeft. Heeft de provider ze wel maar is ze nog niet afgeleverd, klik dan op “Nu nakijken”. Als u zegt dat ze niet verzonden is terwijl dat wel zo is, kan de klant ze twee keer krijgen.';

  @override
  String get eiNotOnPeppol =>
      'De klant kan dit niet via Peppol ontvangen. Kijk het Peppol-adres na, of bezorg de factuur op een andere manier en leg dat vast.';

  @override
  String get eiNotConnected =>
      'Er is geen verbinding met een Peppol-toegangspunt, dus er wordt niets verzonden.';

  @override
  String eiNextTry(String time) {
    return 'Volgende poging: $time';
  }

  @override
  String get eiHistory => 'Geschiedenis';

  @override
  String get eiRecordOther => 'Andere bezorging vastleggen';

  @override
  String get eiMethodEmail => 'Per e-mail';

  @override
  String get eiMethodPost => 'Per post';

  @override
  String get eiMethodPortal => 'In het portaal van de klant';

  @override
  String get eiMethodOther => 'Op een andere manier';

  @override
  String get eiMethod => 'Hoe';

  @override
  String get eiDeliveredOn => 'Datum';

  @override
  String get eiNote => 'Notitie';

  @override
  String get eiConnection => 'Verbinding met Peppol';

  @override
  String get eiConnectionHelp =>
      'Facturen gaan via Recommand. De sleutel vult u hier niet in: een beheerder van de server geeft die aan de worker.';

  @override
  String get eiProviderCompany => 'Bedrijfs-id bij Recommand';

  @override
  String get eiSecretRef => 'Naam van de sleutel in de worker';

  @override
  String eiSecretHelp(String ref) {
    return 'De worker heeft EINVOICE_SECRET_$ref en EINVOICE_BIND_$ref nodig.';
  }

  @override
  String get eiConnectionActive => 'Verbinding staat aan';

  @override
  String get eiTestAccount => 'Dit is een testaccount';

  @override
  String get eiTestOnly =>
      'Deze omgeving verzendt alleen naar een testaccount van de provider.';

  @override
  String get eiAutoSend => 'Een factuur verzenden zodra ze geboekt is';

  @override
  String get eiAutoSendHelp =>
      'Stop eerst met het verzenden van deze facturen uit uw boekhoudprogramma, anders krijgen klanten ze twee keer.';

  @override
  String get eiChecking =>
      'De worker heeft dit account nog niet gecontroleerd.';

  @override
  String eiWorks(String time) {
    return 'Het account werkt. Laatst gecontroleerd: $time';
  }

  @override
  String get eiConnectionSave => 'Verbinding opslaan';

  @override
  String get finCreateInvoice => 'Inkoopfactuur aanmaken';

  @override
  String get userRoleFinance => 'Financiën';

  @override
  String get userRoleAccountant => 'Boekhouder';

  @override
  String get userRoleDeployer => 'Uitrol';

  @override
  String get moduleFinance => 'Financiën';

  @override
  String get productionDivisionMembers => 'Leden';

  @override
  String get productionDivisionNoMembers => 'Geen leden';

  @override
  String get productionScopeMine => 'Mijn afdelingen';

  @override
  String get productionScopeAll => 'Alle afdelingen';

  @override
  String get productionScopeEmpty =>
      'Geen orders in uw afdelingen. Orders zonder afdeling zijn inbegrepen.';

  @override
  String get productionShowAllDivisions => 'Alle afdelingen tonen';

  @override
  String get productionYourDivisions => 'Uw afdelingen';

  @override
  String get setupErrInsecure =>
      'Het installatietoken wordt niet via een onversleutelde verbinding naar een andere computer gestuurd. Gebruik een https://-adres (gewone http mag alleen voor localhost).';

  @override
  String get setupUnavailable =>
      'Instellen is niet beschikbaar op deze server: er is al een bedrijf, of instellen is uitgeschakeld.';

  @override
  String get setupErrRedirect =>
      'De server stuurde de aanvraag door, dus het installatietoken is niet verder gestuurd. Controleer het serveradres (gebruik het definitieve https://-adres).';

  @override
  String get tutSuppliersTitle => 'Leveranciers';

  @override
  String get tutSuppliersSummary =>
      'Hoed: inkoper. Maak twee leveranciers en geef ze een prijslijst voor je componenten.';

  @override
  String get tutSuppliersNeedsTitle =>
      'Eerst Hoofdstuk 1 (Transportbanden & motoren)';

  @override
  String get tutSuppliersNeedsBody =>
      'Dit hoofdstuk heeft de vier kernproducten nodig uit Hoofdstuk 1 (Transportbanden & motoren: MOT-3P-055, VFD-3P-055, CONV-BELT-1M) en Hoofdstuk 2 (PLC’s, parallelle licenties & netwerk: PLC-BASE) en kon ze niet vinden. Ga terug naar het overzicht en rond eerst die hoofdstukken af.';

  @override
  String get tutSuppliersOpenTitle => 'Zet de inkopershoed op';

  @override
  String get tutSuppliersOpenBody =>
      'Je componenten moeten ergens vandaan komen. Open Inkoop in het menu: de lijst Leveranciers is het eerste segment.';

  @override
  String get tutSuppliersSupplierATitle => 'De eerste leverancier';

  @override
  String get tutSuppliersSupplierABody =>
      'Maak een leverancier met code TUT-SUP-A en naam Voltaic Drives Ltd. Code en naam zijn de enige verplichte velden; betaaltermijn, btw-nummer en contactgegevens kunnen later.';

  @override
  String get tutSuppliersSupplierBTitle => 'Een tweede leverancier';

  @override
  String get tutSuppliersSupplierBBody =>
      'Een inkoper vergelijkt graag. Maak een tweede leverancier met code TUT-SUP-B en naam Ironbridge Frames.';

  @override
  String get tutSuppliersOpenATitle => 'Open de eerste leverancier';

  @override
  String get tutSuppliersOpenABody =>
      'Open Voltaic Drives Ltd uit de lijst. De prijslijst staat onderaan het leveranciersscherm.';

  @override
  String get tutSuppliersPriceMotorTitle => 'Een prijs voor de motor';

  @override
  String get tutSuppliersPriceMotorBody =>
      'Voeg MOT-3P-055 toe aan de prijslijst: stukprijs 120, levertijd 14 dagen, minimale bestelhoeveelheid 5. Inkooporders gebruiken deze waarden om hun regels voor te vullen.';

  @override
  String get tutSuppliersPriceMotorHint =>
      'Kies het product met het zoekveld in het dialoogvenster; typ MOT-3P-055.';

  @override
  String get tutSuppliersPriceFrameTitle => 'Een prijs voor de VFD';

  @override
  String get tutSuppliersPriceFrameBody =>
      'Hetzelfde voor VFD-3P-055: stukprijs 45, levertijd 10 dagen, minimale bestelhoeveelheid 5.';

  @override
  String get tutSuppliersPriceControllerTitle => 'Een prijs voor de controller';

  @override
  String get tutSuppliersPriceControllerBody =>
      'En PLC-BASE: stukprijs 30, levertijd 7 dagen, minimale bestelhoeveelheid 5. Deze leverancier dekt nu alle drie de componenten.';

  @override
  String get tutSuppliersOpenBTitle => 'Open de tweede leverancier';

  @override
  String get tutSuppliersOpenBBody =>
      'Ga terug naar de lijst en open Ironbridge Frames.';

  @override
  String get tutSuppliersPriceMotorBTitle => 'Een concurrerende prijs';

  @override
  String get tutSuppliersPriceMotorBBody =>
      'Geef ook deze leverancier een prijs voor MOT-3P-055: stukprijs 135, levertijd 5 dagen, minimale bestelhoeveelheid 1. Duurder maar sneller; precies zo\'n keuze helpt een prijslijst te maken.';

  @override
  String get tutSuppliersDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutSuppliersDoneBody =>
      'Een leverancier is een record met betaaltermijn en contactgegevens, en de prijslijst koppelt hem aan producten met prijs, levertijd en minimale bestelhoeveelheid. Volgende stap: de goederen bestellen.';

  @override
  String get tutBuyingTitle => 'Kopen en ontvangen';

  @override
  String get tutBuyingSummary =>
      'Hoeden: inkoper en goederenontvangst. Bestel de componenten, verstuur de order en ontvang de goederen in twee leveringen.';

  @override
  String get tutBuyingNeedsTitle =>
      'Eerst Hoofdstuk 1 (Transportbanden & motoren) en 5';

  @override
  String get tutBuyingNeedsBody =>
      'Dit hoofdstuk heeft de producten uit Hoofdstuk 1 (Transportbanden & motoren) en leverancier Voltaic Drives Ltd met prijslijst uit hoofdstuk 5 nodig, en vond de producten niet. Rond die hoofdstukken eerst af.';

  @override
  String get tutBuyingOpenTitle => 'De orderlijst';

  @override
  String get tutBuyingOpenBody =>
      'Open Inkoop. Naast Leveranciers staat een segment voor inkooporders; open dat.';

  @override
  String get tutBuyingOrderTitle => 'Bestel de componenten';

  @override
  String get tutBuyingOrderBody =>
      'Maak een inkooporder voor Voltaic Drives Ltd. Na het kiezen van de leverancier worden zijn artikelen getoond: vink MOT-3P-055, VFD-3P-055 en PLC-BASE aan, zet de hoeveelheid op 30 voor elk en sla op. De prijzen komen uit de prijslijst.';

  @override
  String get tutBuyingOrderHint =>
      'Kies eerst de leverancier. Aanvinken vult de minimale bestelhoeveelheid (of 1) in; typ liever 30 in het hoeveelheidsveld. Met het filterveld vindt u snel een product.';

  @override
  String get tutBuyingOpenOrderTitle => 'Het orderscherm';

  @override
  String get tutBuyingOpenOrderBody =>
      'Open de order die je net maakte. Een inkooporder is eerst een concept; de knoppen bovenaan volgen zijn leven: goedkeuren, versturen, ontvangen.';

  @override
  String get tutBuyingApproveTitle => 'Keur de order goed';

  @override
  String get tutBuyingApproveBody =>
      'Goedkeuren is een apart recht, zodat een inkoper orders kan voorbereiden die een manager vrijgeeft. Als admin draag je beide hoeden: druk op Goedkeuren.';

  @override
  String get tutBuyingSendTitle => 'Verstuur naar de leverancier';

  @override
  String get tutBuyingSendBody =>
      'Druk op Verzenden. De order wordt als verstuurd gemarkeerd en de leverancier krijgt hem. In test- en tutorialomgevingen wordt uitgaande e-mail alleen naar bestanden op de server geschreven; er verlaat niets het gebouw.';

  @override
  String get tutBuyingOpenWarehousesTitle => 'Waar gaan de goederen heen?';

  @override
  String get tutBuyingOpenWarehousesBody =>
      'Goederen hebben een plek nodig voordat ze ontvangen kunnen worden. Open Voorraad en druk op Magazijnen: hier staan de magazijnen en hun locaties.';

  @override
  String get tutBuyingWarehouseTitle => 'Maak het magazijn aan';

  @override
  String get tutBuyingWarehouseBody =>
      'Druk op Nieuw magazijn, geef het de code MAIN en de naam Hoofdmagazijn, en sla op. Een nieuw magazijn komt met zijn locatie MAIN, waar je de goederen straks ontvangt. Wordt opslaan geweigerd omdat de code MAIN al bestaat, dan heeft een inactief magazijn hem: zet het (en zijn locatie) weer aan onder Voorraad > Magazijnen, of geef het met de bewerkknop een andere code, en druk daarna op Volgende.';

  @override
  String get tutBuyingWarehouseHint =>
      'Code en naam zijn verplicht. Bestaat er al een magazijn met een locatie, dan wordt deze stap overgeslagen.';

  @override
  String get tutBuyingReceivePartTitle => 'De eerste levering komt aan';

  @override
  String get tutBuyingReceivePartBody =>
      'Zet de hoed van goederenontvangst op. Druk op Goederen ontvangen, kies de magazijnlocatie MAIN en boek van elke component 10 stuks, minder dan besteld. De order wordt gedeeltelijk ontvangen.';

  @override
  String get tutBuyingReceivePartHint =>
      'Pas in het dialoogvenster de hoeveelheid van elke regel aan; de resterende hoeveelheid staat ernaast. Een leverbonnummer is optioneel.';

  @override
  String get tutBuyingReceiveRestTitle => 'De rest komt aan';

  @override
  String get tutBuyingReceiveRestBody =>
      'Ontvang de resterende 20 stuks van elke component op dezelfde manier. Is alles binnen, dan is de order volledig ontvangen; elke levering houdt haar eigen ontvangstbon.';

  @override
  String get tutBuyingStockTitle => 'Kijk naar de voorraad';

  @override
  String get tutBuyingStockBody =>
      'Open Voorraad. De 30 motoren, VFD’s en PLC’s liggen in magazijn MAIN. Elke ontvangst maakte een voorraadbeweging, dus de hoeveelheid is altijd te herleiden.';

  @override
  String get tutBuyingDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutBuyingDoneBody =>
      'Een inkooporder gaat van concept naar goedgekeurd, verstuurd, ontvangen. Goederen mogen in meerdere leveringen komen en elke levering vult de voorraad aan. De factuur van de leverancier volgt.';

  @override
  String get tutInvoicesTitle => 'Facturen controleren';

  @override
  String get tutInvoicesSummary =>
      'Hoed: boekhouder. Registreer leveranciersfacturen, lees de driewegmatch, keur goed en betwist.';

  @override
  String get tutInvoicesNeedsTitle => 'Eerst hoofdstuk 6';

  @override
  String get tutInvoicesNeedsBody =>
      'Dit hoofdstuk heeft de volledig ontvangen inkooporder uit hoofdstuk 6 nodig en die is er (nog) niet. Rond eerst hoofdstuk 6 af.';

  @override
  String get tutInvoicesOpenOrderTitle => 'Terug naar de order';

  @override
  String get tutInvoicesOpenOrderBody =>
      'De factuur van de leverancier komt binnen. Open de inkooporder uit hoofdstuk 6 opnieuw: zodra er goederen ontvangen zijn, biedt hij een snelkoppeling om de factuur te registreren.';

  @override
  String get tutInvoicesCreateTitle => 'Registreer de factuur';

  @override
  String get tutInvoicesCreateBody =>
      'Druk op Inkoopfactuur aanmaken. Typ het eigen factuurnummer van de leverancier, bijvoorbeeld TUT-INV-001, en bewaar. De regels worden ingevuld vanuit wat besteld en ontvangen is, er valt niets te typen.';

  @override
  String get tutInvoicesCreateHint =>
      'Factuurdatum en vervaldatum staan standaard op vandaag en op de betaaltermijn van de leverancier.';

  @override
  String get tutInvoicesMatchTitle => 'De driewegmatch';

  @override
  String get tutInvoicesMatchBody =>
      'De banner vergelijkt drie documenten: wat besteld, wat ontvangen en wat gefactureerd is, regel voor regel. Groen betekent dat ze binnen de tolerantie overeenkomen; de tolerantie staat in de banner. Druk op Volgende als je gekeken hebt.';

  @override
  String get tutInvoicesApproveTitle => 'Keur de factuur goed';

  @override
  String get tutInvoicesApproveBody =>
      'De match is groen, dus druk op Goedkeuren. Een goedgekeurde factuur is klaar voor betaling.';

  @override
  String get tutInvoicesSecondTitle => 'Een verdachte factuur';

  @override
  String get tutInvoicesSecondBody =>
      'Nu komt een tweede factuur binnen van Voltaic Drives Ltd, deze keer zonder inkooporder: maak in Financiën een leveranciersfactuur voor die leverancier, nummer TUT-INV-002, laat de order leeg en voeg één regel toe met omschrijving Motoren, aantal 10, stukprijs 150.';

  @override
  String get tutInvoicesSecondHint =>
      'De echte motorprijs is 120 en deze regel heeft geen orderregel om mee te vergelijken. De app kan prijzen van een orderfactuur niet wijzigen, dus een vrije-tekstfactuur is hier de manier om een afwijking te zien.';

  @override
  String get tutInvoicesMismatchTitle => 'De match mislukt';

  @override
  String get tutInvoicesMismatchBody =>
      'De banner is oranje: een vrije-tekstregel heeft niets om mee te vergelijken en kan dus niet tegen een order of ontvangst gecontroleerd worden. De regel toont waarom. Druk op Volgende als je gekeken hebt.';

  @override
  String get tutInvoicesDisputeTitle => 'Betwist de factuur';

  @override
  String get tutInvoicesDisputeBody =>
      'Druk op Betwisten en geef een reden, bijvoorbeeld prijs komt niet overeen met de afspraak. Een betwiste factuur kan niet betaald worden tot ze heropend is. (Een goedkeurder kan een mislukte match ook goedkeuren met een afwijkingsreden, die op de factuur bewaard blijft.)';

  @override
  String get tutInvoicesTolerancesTitle => 'De toleranties';

  @override
  String get tutInvoicesTolerancesBody =>
      'Hoeveel een factuur mag afwijken is een instelling: open het segment Instellingen van Financiën om de hoeveelheids- en prijstolerantie in procenten te zien. Kijk en druk op Volgende; het wijzigen is aan jou.';

  @override
  String get tutInvoicesDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutInvoicesDoneBody =>
      'De driewegmatch vergelijkt order, ontvangst en factuur voordat er geld beweegt. Kloppende facturen worden goedgekeurd en zijn betaald zodra betalingen die er in Boekhouding mee gekoppeld zijn ze volledig dekken; twijfelachtige worden betwist. Volgende stap: de transportbanden zelf bouwen.';

  @override
  String get tutManufacturingTitle => 'Produceren';

  @override
  String get tutManufacturingSummary =>
      'Hoeden: productiebeheerder en productiemedewerker. Richt een afdeling in en bouw vijf transportbanden uit de componenten.';

  @override
  String get tutManufacturingNeedsTitle =>
      'Eerst Hoofdstuk 1 (Transportbanden & motoren) tot 6';

  @override
  String get tutManufacturingNeedsBody =>
      'Dit hoofdstuk heeft de transportband met stuklijst (Hoofdstuk 1 (Transportbanden & motoren)) en componenten op voorraad (hoofdstuk 6) nodig en vond de producten niet. Rond die hoofdstukken eerst af.';

  @override
  String get tutManufacturingOpenDivisionsTitle => 'Afdelingen';

  @override
  String get tutManufacturingOpenDivisionsBody =>
      'Productiewerk is georganiseerd in afdelingen, bijvoorbeeld een assemblagelijn. Alleen een beheerder definieert ze. Open Productie en gebruik de tandwielknop rechtsboven om bij de afdelingen te komen.';

  @override
  String get tutManufacturingDivisionTitle => 'Maak een afdeling';

  @override
  String get tutManufacturingDivisionBody =>
      'Voeg een afdeling toe met code TUT-ASM en naam Tutorial assembly, en vink jezelf aan in de ledenlijst: leden zijn de werknemers van de afdeling.';

  @override
  String get tutManufacturingDivisionHint =>
      'Het dialoogvenster toont de gebruikers van het bedrijf; vink het label met je eigen naam aan.';

  @override
  String get tutManufacturingQueueTitle => 'De productiewachtrij';

  @override
  String get tutManufacturingQueueBody =>
      'Ga terug naar Productie. Kies bovenaan de wachtrij Mijn afdelingen: dat toont de orders van je afdelingen plus orders zonder afdeling, zodat niets onbeheerds verborgen blijft. Je bent lid van een afdeling, dus dit is voor jou de standaard; kies Alle afdelingen om alles te zien.';

  @override
  String get tutManufacturingReleaseTitle => 'Geef een productieorder vrij';

  @override
  String get tutManufacturingReleaseBody =>
      'Druk op Voor voorraad maken, kies CONV-BELT-1M met hoeveelheid 5 en geef vrij. De stuklijst wordt bevroren en de componenten worden gereserveerd. Normaal start productie vanuit een verkooporderregel; dat zie je in hoofdstuk 12.';

  @override
  String get tutManufacturingReleaseHint =>
      'Alleen geproduceerde producten met een actieve stuklijst kunnen vrijgegeven worden.';

  @override
  String get tutManufacturingAssignTitle => 'Wijs het toe aan de afdeling';

  @override
  String get tutManufacturingAssignBody =>
      'De nieuwe order staat open. Kies de afdeling Tutorial assembly in het veld Afdeling en druk op Opslaan, zodat de order in de wachtrij van die afdeling verschijnt.';

  @override
  String get tutManufacturingStartTitle => 'Start het werk';

  @override
  String get tutManufacturingStartBody =>
      'Zet de werknemershoed op en druk op Starten. De order gaat van vrijgegeven naar in uitvoering.';

  @override
  String get tutManufacturingWarehouseTitle =>
      'Een plaats voor de transportbanden';

  @override
  String get tutManufacturingWarehouseBody =>
      'De afgewerkte transportbanden hebben een locatie nodig om in te komen, en er is nog geen magazijn (hoofdstuk 6 maakt het aan). Open Voorraad, druk op Magazijnen en maak het magazijn MAIN aan met de naam Hoofdmagazijn; ga daarna terug naar de productieorder. Wordt opslaan geweigerd omdat de code MAIN al bestaat, dan heeft een inactief magazijn hem: zet het (en zijn locatie) weer aan onder Voorraad > Magazijnen, of geef het met de bewerkknop een andere code, en druk daarna op Volgende.';

  @override
  String get tutManufacturingWarehouseHint =>
      'De locatie MAIN wordt samen met het magazijn aangemaakt. Bestaat er al een magazijn met een locatie, dan wordt deze stap overgeslagen.';

  @override
  String get tutManufacturingCompleteTitle => 'Rond de order af';

  @override
  String get tutManufacturingCompleteBody =>
      'Druk op Afronden. Het dialoogvenster toont de uitvoerhoeveelheid (5) en de verbruikte componenten. Kies de magazijnlocatie MAIN bij Opslaan in, zodat de afgewerkte transportbanden een plek hebben, en bevestig: de componenten verdwijnen uit de voorraad en vijf afgewerkte transportbanden komen erin.';

  @override
  String get tutManufacturingCompleteHint =>
      'Laat de geplande waarden staan; het dialoogvenster laat je uitval of extra verbruik vastleggen als de werkelijkheid afwijkt.';

  @override
  String get tutManufacturingStockTitle => 'Controleer de voorraad';

  @override
  String get tutManufacturingStockBody =>
      'Open Voorraad: CONV-BELT-1M heeft nu 5 stuks op voorraad, de stuklijstcomponenten (MOT-3P-055 en VFD-3P-055) zijn met 5 gedaald (nog 25 van elk), en PLC-BASE blijft op 30. Productie verbindt inkoop met verkoop.';

  @override
  String get tutManufacturingDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutManufacturingDoneBody =>
      'Afdelingen groeperen productiemedewerkers; een productieorder bevriest de stuklijst, reserveert componenten, wordt gestart en voltooid en maakt van componenten eindproducten. Volgende stap: prijzen.';

  @override
  String get tutPricesTitle => 'Prijzen en zones';

  @override
  String get tutPricesSummary =>
      'Hoed: verkoopbeheerder. Maak een prijszone en geef de transportband een prijs in twee zones.';

  @override
  String get tutPricesNeedsTitle =>
      'Eerst Hoofdstuk 1 (Transportbanden & motoren)';

  @override
  String get tutPricesNeedsBody =>
      'Dit hoofdstuk heeft de transportband uit Hoofdstuk 1 (Transportbanden & motoren) nodig en vond het niet. Rond eerst Hoofdstuk 1 (Transportbanden & motoren) af.';

  @override
  String get tutPricesOpenAdminTitle => 'Open het beheer';

  @override
  String get tutPricesOpenAdminBody =>
      'Een prijs hangt af van de zone van de klant: een land of markt met een eigen prijslijst. Zones beheer je onder Beheer. Open Beheer en kies het segment Prijszones; het bedrijf heeft al een paar zones, te beginnen met Z1.';

  @override
  String get tutPricesZoneTitle => 'Maak een zone';

  @override
  String get tutPricesZoneBody =>
      'Voeg een prijszone toe met code TUT-EXPORT en naam Exportzone. Klanten krijgen later een zone, wanneer je er een aanmaakt.';

  @override
  String get tutPricesZoneHint =>
      'Kies eerst het segment Prijszones bovenaan de pagina Beheer.';

  @override
  String get tutPricesOpenCartTitle => 'Open de transportband';

  @override
  String get tutPricesOpenCartBody =>
      'Open het product CONV-BELT-1M uit de lijst Producten. Het eerste tabblad, Prijzen, bevat de prijzen per zone.';

  @override
  String get tutPricesPriceExportTitle => 'Een prijs in de nieuwe zone';

  @override
  String get tutPricesPriceExportBody =>
      'Druk op Nieuwe prijs, kies zone TUT-EXPORT, voer stukprijs 1450 (excl. btw) in en bewaar.';

  @override
  String get tutPricesPriceExportHint =>
      'De geldig-vanafdatum staat standaard op vandaag; een latere datum plant een prijswijziging.';

  @override
  String get tutPricesPriceHomeTitle => 'Een prijs in een andere zone';

  @override
  String get tutPricesPriceHomeBody =>
      'Voeg een tweede prijs voor de transportband toe in een van de bestaande zones, bijvoorbeeld Z1 voor 1200. Hetzelfde product kan nu verschillend kosten afhankelijk van de zone van de klant.';

  @override
  String get tutPricesDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutPricesDoneBody =>
      'Een prijszone groepeert klanten met dezelfde prijslijst en een product heeft één prijs per zone en datum. Offertes nemen de prijs van de zone van de klant. Volgende stap: een nieuwe klant neemt contact op.';

  @override
  String get tutCustomerTitle => 'Een nieuwe klant neemt contact op';

  @override
  String get tutCustomerSummary =>
      'Hoeden: verkoop en helpdesk. Een e-mail van een klant wordt een ticket; de afzender is nieuw, dus je vraagt bedrijfsgegevens en maakt de klant aan.';

  @override
  String get tutCustomerNeedsTitle => 'Eerst hoofdstuk 9';

  @override
  String get tutCustomerNeedsBody =>
      'Dit hoofdstuk heeft de prijszone TUT-EXPORT uit hoofdstuk 9 nodig (de nieuwe klant krijgt die) en vond ze niet. Rond eerst de vorige hoofdstukken af.';

  @override
  String get tutCustomerMail1Title => 'Er komt een e-mail binnen';

  @override
  String get tutCustomerMail1Body =>
      'Iemand die je niet kent vraagt een offerte voor je transportband. Een echte mailbox levert het bericht zelf af; hier speelt de knop hieronder de klant en geeft een kant-en-klare e-mail (van Maya Okafor, example.test) aan de helpdesk, precies zoals de mailimporter doet.';

  @override
  String get tutCustomerMail1Action => 'Klant-e-mail simuleren';

  @override
  String get tutCustomerOpenHelpdeskTitle => 'Het ticket';

  @override
  String get tutCustomerOpenHelpdeskBody =>
      'Elk binnenkomend bericht wordt een ticket. Open Helpdesk: het ticket van Maya Okafor staat in de lijst.';

  @override
  String get tutCustomerOpenTicketTitle => 'Open het ticket';

  @override
  String get tutCustomerOpenTicketBody =>
      'Open het ticket. Links staat het gesprek, rechts de eigenschappen. Er is nog geen klant gekoppeld, want niemand met dit adres bestaat in het systeem.';

  @override
  String get tutCustomerReplyTitle => 'Vraag bedrijfsgegevens';

  @override
  String get tutCustomerReplyBody =>
      'Antwoord Maya: bedank haar en vraag naar bedrijfsnaam, btw-nummer en adres, en druk op Verzenden. Het antwoord komt in de wachtrij van de mailworker. In test- en tutorialomgevingen wordt uitgaande mail alleen naar bestanden op de server geschreven, dus Maya ontvangt niets.';

  @override
  String get tutCustomerReplyHint =>
      'Zorg dat het tabblad Antwoord (niet Interne notitie) boven het berichtvak is gekozen.';

  @override
  String get tutCustomerMail2Title => 'De klant antwoordt';

  @override
  String get tutCustomerMail2Body =>
      'Gebruik de knop om het antwoord van Maya te spelen. Het is een antwoord op haar eerste bericht, dus het komt als nieuw bericht in hetzelfde ticket, met bedrijfsnaam, btw-nummer en adres.';

  @override
  String get tutCustomerMail2Action => 'Klant-e-mail simuleren';

  @override
  String get tutCustomerReadDetailsTitle => 'Lees de gegevens';

  @override
  String get tutCustomerReadDetailsBody =>
      'Ga terug naar het ticket (open het opnieuw als het nieuwe bericht nog niet getoond wordt) en lees het antwoord van Maya: bedrijf Brightwheel Logistics BV, btw-nummer BE0123456749, Voorbeeldlaan 12, 9000 Gent, België. Druk op Volgende als je het hebt.';

  @override
  String get tutCustomerCreateCustomerTitle => 'Maak de klant aan';

  @override
  String get tutCustomerCreateCustomerBody =>
      'Druk in de ticketeigenschappen op Nieuwe klant. Vul naam Brightwheel Logistics BV in, een code zoals TUT-CUST, btw-nummer, het adres, en kies de prijszone TUT-EXPORT. Het ticket wordt aan de nieuwe klant gekoppeld als je bewaart.';

  @override
  String get tutCustomerCreateCustomerHint =>
      'Straat Voorbeeldlaan 12, postcode 9000, plaats Gent, land BE. Taal en betaaltermijn mogen blijven zoals ze zijn.';

  @override
  String get tutCustomerLinkedTitle => 'Koppel de klant';

  @override
  String get tutCustomerLinkedBody =>
      'Het ticket koppelt de nieuwe klant normaal automatisch. Gebeurt dat niet, selecteer dan Brightwheel Logistics BV in het veld Klant en druk op Wijzigingen opslaan. De tutorial gaat verder zodra de koppeling is opgeslagen.';

  @override
  String get tutCustomerDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutCustomerDoneBody =>
      'Binnenkomende mail wordt tickets, een antwoord vraagt de klant om wat ontbreekt, en vanuit het ticket kan een klant aangemaakt worden zodat alles gekoppeld blijft. Volgende stap: de offerte.';

  @override
  String get tutQuotationTitle => 'De offerte';

  @override
  String get tutQuotationSummary =>
      'Hoed: verkoper. Offreer 8 transportbanden aan de nieuwe klant, vraag productie naar de timing en verstuur.';

  @override
  String get tutQuotationNeedsTitle => 'Eerst hoofdstuk 10';

  @override
  String get tutQuotationNeedsBody =>
      'Dit hoofdstuk heeft klant Brightwheel Logistics BV uit hoofdstuk 10 nodig en vond die niet. Rond eerst hoofdstuk 10 af.';

  @override
  String get tutQuotationOpenQuotationsTitle => 'Offertes';

  @override
  String get tutQuotationOpenQuotationsBody =>
      'Open Offertes in het menu. Deze lijst bevat elke offerte met nummer, klant en status.';

  @override
  String get tutQuotationCreateTitle => 'Maak de offerte';

  @override
  String get tutQuotationCreateBody =>
      'Druk op Nieuwe offerte, kies Brightwheel Logistics BV, voeg CONV-BELT-1M toe met aantal 8 en bewaar het concept. De stukprijs komt uit de prijszone van de klant, TUT-EXPORT, dus de 1450 die je in hoofdstuk 9 invoerde.';

  @override
  String get tutQuotationCreateHint =>
      'Gebruik het productzoekveld bij de regels; typ CONV-BELT-1M. Als de klant niet vooraf gekozen is, zoek op Brightwheel.';

  @override
  String get tutQuotationLeadTitle => 'Hoe lang duurt het?';

  @override
  String get tutQuotationLeadBody =>
      'De klant vroeg om een levertijd. Eerlijk gezegd: de app berekent nog geen levertijden automatisch en een offerte heeft geen leverdatumveld. Vraag het dus aan productie (zet die hoed op, kijk naar de productiewachtrij en de componenten op voorraad) en schrijf het antwoord in de notities van de offerte, bijvoorbeeld: levering ongeveer 3 weken na bestelling. Bewaar het concept.';

  @override
  String get tutQuotationLeadHint =>
      'Bij een order kun je productie een vraag als ticket sturen (dat zie je in hoofdstuk 12); offertes hebben die knop nog niet.';

  @override
  String get tutQuotationSendTitle => 'Verstuur de offerte';

  @override
  String get tutQuotationSendBody =>
      'Druk op Markeren als verzonden. Vanaf nu ligt de offerte vast: ze kan alleen nog aanvaard, afgewezen of herzien worden. (Deze knop verstuurt geen mail; je stuurt de pdf zelf of antwoordt in het ticket.)';

  @override
  String get tutQuotationPdfTitle => 'De pdf';

  @override
  String get tutQuotationPdfBody =>
      'De pdf-knop toont de offerte zoals de klant ze zou zien. Ze wordt op de server gemaakt met een zetprogramma; op een server zonder dat krijg je een foutmelding, die verder niets beïnvloedt. Kijk gerust en druk op Volgende.';

  @override
  String get tutQuotationPdfHint =>
      'Er breekt niets als de pdf mislukt: de offerte is al verstuurd.';

  @override
  String get tutQuotationDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutQuotationDoneBody =>
      'Een offerte neemt de prijs van de zone van de klant, draagt notities en ligt vast zodra ze verstuurd is. Levertijden blijven je eigen inschatting, samen met productie. Volgende stap: de klant wil een wijziging.';

  @override
  String get tutChangeTitle => 'Wijziging, order, productie';

  @override
  String get tutChangeSummary =>
      'Hoeden: verkoop en productie. Herzie de offerte, maak er een order van, bouw de transportbanden en enkele extra voor voorraad.';

  @override
  String get tutChangeNeedsTitle => 'Eerst hoofdstuk 11';

  @override
  String get tutChangeNeedsBody =>
      'Dit hoofdstuk heeft de verstuurde offerte uit hoofdstuk 11 nodig en vond ze niet. Rond eerst hoofdstuk 11 af.';

  @override
  String get tutChangeMail3Title => 'De klant antwoordt opnieuw';

  @override
  String get tutChangeMail3Body =>
      'Maya is tevreden met de offerte maar wil 10 transportbanden in plaats van 8. Gebruik de knop om haar e-mail te spelen; ze komt in hetzelfde ticket.';

  @override
  String get tutChangeMail3Action => 'Klant-e-mail simuleren';

  @override
  String get tutChangeOpenQuoteTitle => 'Open de verstuurde offerte';

  @override
  String get tutChangeOpenQuoteBody =>
      'Een verstuurde offerte ligt vast, dus een wijziging betekent een nieuwe revisie. Open de offerte uit hoofdstuk 11.';

  @override
  String get tutChangeReviseTitle => 'Maak een revisie';

  @override
  String get tutChangeReviseBody =>
      'Druk op Nieuwe revisie en kies Afgesproken prijzen behouden. De oude revisie wordt vervangen en een nieuw concept met hetzelfde nummer opent.';

  @override
  String get tutChangeReviseHint =>
      'Bijwerken naar actuele prijzen zou herprijzen met de prijslijst van vandaag; hier behoudt de klant de afgesproken prijs.';

  @override
  String get tutChangeEditTitle => 'Wijzig het aantal';

  @override
  String get tutChangeEditBody =>
      'Zet het aantal van CONV-BELT-1M op 10 en bewaar het concept.';

  @override
  String get tutChangeEditHint =>
      'De notities van de eerste revisie zijn gekopieerd; pas ze aan als de levertijd verandert.';

  @override
  String get tutChangeSendTitle => 'Verstuur de revisie';

  @override
  String get tutChangeSendBody =>
      'Markeer de nieuwe revisie als verzonden, zoals eerder.';

  @override
  String get tutChangeAcceptTitle => 'De klant gaat akkoord';

  @override
  String get tutChangeAcceptBody =>
      'Maya gaat akkoord met de nieuwe revisie: druk op Aanvaard om dat vast te leggen.';

  @override
  String get tutChangeConvertTitle => 'Maak er een verkooporder van';

  @override
  String get tutChangeConvertBody =>
      'Druk op Omzetten naar order. Uit de aanvaarde revisie ontstaat een conceptverkooporder die opent.';

  @override
  String get tutChangeConvertHint =>
      'Het dialoogvenster vraagt de eigen referentie van de klant; typ bijvoorbeeld TUT-PO-1 of laat het leeg.';

  @override
  String get tutChangeOpenOrderTitle => 'De verkooporder';

  @override
  String get tutChangeOpenOrderBody =>
      'Is de order niet vanzelf geopend, open hem dan via Orders. Hij heeft de 10 transportbanden, de prijs en de klantreferentie. Orders gaan van concept naar verstuurd naar bevestigd.';

  @override
  String get tutChangeSendOrderTitle => 'Verstuur de orderbevestiging';

  @override
  String get tutChangeSendOrderBody =>
      'Druk op Orderbevestiging verzenden. De order wordt verstuurd: de klant kan hem nu bevestigen.';

  @override
  String get tutChangeSendOrderHint =>
      'Het bevestigingsdocument maken vraagt het zetprogramma van de server; ontbreekt dat, dan weigert de server deze stap en is een server met dat programma nodig om verder te gaan.';

  @override
  String get tutChangeConfirmTitle => 'Bevestig namens de klant';

  @override
  String get tutChangeConfirmBody =>
      'Maya zei al ja per e-mail, dus druk op Bevestigen namens de klant en voeg een notitie toe zoals per e-mail bevestigd. De order is nu bevestigd en kan naar productie.';

  @override
  String get tutChangeReleaseTitle => 'Vrij te geven';

  @override
  String get tutChangeReleaseBody =>
      'Zet de productiehoed op. Open Productie > Vrij te geven: de bevestigde orderregel met 10 transportbanden wacht. Druk op Vrijgeven aan productie om de productieorder voor precies die regel te maken.';

  @override
  String get tutChangeStartTitle => 'Start de productie';

  @override
  String get tutChangeStartBody =>
      'Druk op Starten bij de nieuwe productieorder.';

  @override
  String get tutChangeWarehouseTitle => 'Een plaats voor de transportbanden';

  @override
  String get tutChangeWarehouseBody =>
      'De afgewerkte transportbanden hebben een locatie nodig om in te komen, en er is nog geen magazijn (hoofdstuk 6 maakt het aan). Open Voorraad, druk op Magazijnen en maak het magazijn MAIN aan met de naam Hoofdmagazijn; ga daarna terug naar de productieorder. Wordt opslaan geweigerd omdat de code MAIN al bestaat, dan heeft een inactief magazijn hem: zet het (en zijn locatie) weer aan onder Voorraad > Magazijnen, of geef het met de bewerkknop een andere code, en druk daarna op Volgende.';

  @override
  String get tutChangeWarehouseHint =>
      'De locatie MAIN wordt samen met het magazijn aangemaakt. Bestaat er al een magazijn met een locatie, dan wordt deze stap overgeslagen.';

  @override
  String get tutChangeCompleteTitle => 'Rond de productie af';

  @override
  String get tutChangeCompleteBody =>
      'Druk op Afronden, kies de magazijnlocatie MAIN bij Opslaan in en bevestig de 10 transportbanden. De componenten worden verbruikt en de transportbanden gaan naar de order.';

  @override
  String get tutChangeReadyTitle => 'Klaar voor verzending';

  @override
  String get tutChangeReadyBody =>
      'Open de order opnieuw: met alle regels geproduceerd is hij klaar voor verzending. De levering en de factuur aan de klant volgen in hoofdstuk 15. Druk op Volgende.';

  @override
  String get tutChangeStockTitle => 'Enkele extra voor voorraad';

  @override
  String get tutChangeStockBody =>
      'Productie loopt vaak vooruit op orders. Open Productie, druk op Voor voorraad maken en geef nog 4 transportbanden CONV-BELT-1M vrij. Zonder order komen ze bij voltooiing gewoon op voorraad.';

  @override
  String get tutChangeStockHint =>
      'Je kunt die order starten en voltooien zoals in hoofdstuk 8, of hem vrijgegeven laten.';

  @override
  String get tutChangeDoneTitle => 'Goed gedaan: het hele verhaal';

  @override
  String get tutChangeDoneBody =>
      'Je ging van leveranciers naar inkoop, facturen, productie, prijzen, een ticket, een nieuwe klant, een herziene offerte, een order en productie voor de order en voor voorraad. Wat nu: hoofdstuk 15 levert en factureert deze order; herstellingen, buitendienst en rapporten hebben elk hun eigen menu-item. Elk hoofdstuk kan opnieuw gespeeld worden vanuit de hoofdstukkaart; stappen die al klaar zijn worden overgeslagen.';

  @override
  String get tutHelpdeskTitle => 'Een ticket afhandelen';

  @override
  String get tutHelpdeskSummary =>
      'Hoed: helpdeskmedewerker. Op het ticket uit hoofdstuk 10: een interne notitie, een label, bestede tijd en een escalatie.';

  @override
  String get tutHelpdeskNeedsTitle => 'Eerst hoofdstuk 10';

  @override
  String get tutHelpdeskNeedsBody =>
      'Dit hoofdstuk werkt op het ticket dat de e-mail van Maya in hoofdstuk 10 aanmaakte en vond het niet. Rond eerst hoofdstuk 10 af.';

  @override
  String get tutHelpdeskNoteTitle => 'Laat een interne notitie achter';

  @override
  String get tutHelpdeskNoteBody =>
      'Open het ticket, kies Interne notitie en schrijf wat een collega moet weten, bijvoorbeeld dat de klant een offerte voor 8 transportbanden wil. Druk op Notitie toevoegen. De klant ziet een notitie nooit.';

  @override
  String get tutHelpdeskNoteHint =>
      'Kies Interne notitie boven het berichtvak; bij Antwoord zou de tekst naar de klant gaan.';

  @override
  String get tutHelpdeskTagTitle => 'Voeg een label toe';

  @override
  String get tutHelpdeskTagBody =>
      'Labels groeperen tickets voor lijsten en rapporten. Voeg het label \"offerte\" toe aan dit ticket in het detailpaneel.';

  @override
  String get tutHelpdeskTimeTitle => 'Registreer je bestede tijd';

  @override
  String get tutHelpdeskTimeBody =>
      'Voeg een tijdsregistratie van 15 minuten toe met een korte opmerking. Markeer ze als factureerbaar als ze aan de klant doorgerekend zou worden.';

  @override
  String get tutHelpdeskEscalateTitle => 'Escaleer het ticket';

  @override
  String get tutHelpdeskEscalateBody =>
      'Sommige tickets vragen meer aandacht dan jij kunt geven. Escaleer dit ticket: geef een reden, kies een persoon of team en verhoog desgewenst de prioriteit met één stap. Zij worden meteen gewaarschuwd.';

  @override
  String get tutHelpdeskEscalateHint =>
      'Scrol in de ticketdetails naar Acties en kies Escaleren. Open op een smal scherm eerst de ticketdetails. Een reden is verplicht.';

  @override
  String get tutHelpdeskTourTitle => 'Kant-en-klare antwoorden';

  @override
  String get tutHelpdeskTourBody =>
      'Hier bewaart het team kant-en-klare antwoorden: herbruikbare antwoorden per team en taal die het ticket voorstelt terwijl je schrijft. Rapporten, automatiseringsregels en instellingen (kantooruren, SLA, mailboxen) staan ernaast. Kijk rond en druk op Volgende.';

  @override
  String get tutHelpdeskDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutHelpdeskDoneBody =>
      'Interne notities blijven intern, labels en tijdsregistraties maken het werk zichtbaar in lijsten en rapporten, en een escalatie brengt het ticket bij de juiste persoon.';

  @override
  String get tutInvoicesOpenSecondTitle => 'Open de verdachte factuur';

  @override
  String get tutInvoicesOpenSecondBody =>
      'Open factuur TUT-INV-002, die je net registreerde, vanuit de lijst in Financiën.';

  @override
  String get adminIdentityProviders => 'Identiteitsproviders';

  @override
  String get idpIntro =>
      'Identiteitsproviders bepalen wie zich kan aanmelden bij TradoCraft. Mensen worden nog steeds in de ERP aangemaakt; de provider bewijst alleen wie iemand is.';

  @override
  String idpPrimaryCompany(String name) {
    return 'Primair bedrijf: $name';
  }

  @override
  String get idpPrimaryNote =>
      'Alleen beheerders van het primaire bedrijf van de installatie kunnen deze instellingen wijzigen.';

  @override
  String get idpReadOnlyNotice =>
      'Je bent geen beheerder van het primaire bedrijf van de installatie, dus deze instellingen zijn niet beschikbaar voor jou. Vraag het aan een beheerder van dat bedrijf.';

  @override
  String get idpAdd => 'Provider toevoegen';

  @override
  String get idpNone => 'Nog geen identiteitsproviders ingesteld.';

  @override
  String get idpEnabled => 'Actief';

  @override
  String get idpDisabled => 'Uitgeschakeld';

  @override
  String get idpSourceEnv => 'Serveromgeving';

  @override
  String get idpSourceDatabase => 'Opgeslagen in de app';

  @override
  String get idpEnvExplain =>
      'Ingesteld door OIDC_ISSUER / OIDC_AUDIENCE van de server. Kan hier niet gewijzigd worden; blijft beschikbaar als noodoplossing.';

  @override
  String idpRuleVerified(String claim) {
    return 'Koppelt mensen via e-mail als de claim $claim waar is';
  }

  @override
  String get idpRuleTrust =>
      'Koppelt mensen via e-mail en vertrouwt het adres van de provider';

  @override
  String get idpRuleSubject =>
      'Alleen bestaande subjects: geen koppeling via e-mail';

  @override
  String idpRuleDomains(String domains) {
    return 'alleen voor $domains';
  }

  @override
  String get idpAddTitle => 'Identiteitsprovider toevoegen';

  @override
  String get idpEditTitle => 'Identiteitsprovider bewerken';

  @override
  String get idpPreset => 'Begin met';

  @override
  String get idpPresetEntra => 'Microsoft Entra ID';

  @override
  String get idpPresetGoogle => 'Google';

  @override
  String get idpPresetGeneric => 'Generieke OpenID Connect';

  @override
  String get idpTenantId => 'Tenant-id (directory-id)';

  @override
  String get idpAudienceEntraHint =>
      'De toepassings-id (client-id) van je Entra-appregistratie';

  @override
  String get idpFieldName => 'Naam';

  @override
  String get idpFieldIssuer => 'Issuer-URL';

  @override
  String get idpFieldAudience => 'Audience';

  @override
  String get idpFieldClientId => 'Client-id (publieke client, geen secret)';

  @override
  String get idpFieldScopes => 'Scopes';

  @override
  String get idpFieldTokenUse =>
      'Te verzenden token (nog niet gebruikt voor aanmelden)';

  @override
  String get idpTokenUseIdTitle => 'ID-token';

  @override
  String get idpTokenUseIdBody =>
      'Standaard. Werkt met Keycloak en de meeste OpenID Connect-providers: de audience is de client-id.';

  @override
  String get idpTokenUseAccessTitle => 'Toegangstoken';

  @override
  String get idpTokenUseAccessBody =>
      'Voor Microsoft Entra ID: het toegangstoken van de eigen API (scope api://<client-id>/access_as_user).';

  @override
  String get idpFieldEmailClaim => 'E-mailclaim';

  @override
  String get idpFieldVerifiedClaim => 'Verificatieclaim';

  @override
  String get idpFieldDomains => 'Toegelaten e-maildomeinen';

  @override
  String get idpDomainsHint =>
      'Typ een domein en druk op Enter, bijvoorbeeld example.com';

  @override
  String get idpAdvanced => 'Geavanceerd';

  @override
  String get idpAlgorithms => 'Aanvaarde handtekeningalgoritmes';

  @override
  String get idpEmailRuleTitle =>
      'Hoe mag een e-mailadres gebruikt worden om iemand te koppelen?';

  @override
  String get idpRuleVerifiedTitle =>
      'Een geverifieerde claim eisen (aanbevolen)';

  @override
  String get idpRuleVerifiedBody =>
      'De eerste aanmelding wordt pas gekoppeld aan de ERP-gebruiker met hetzelfde e-mailadres als het token een claim bevat, zoals email_verified, die zegt dat de provider dat adres gecontroleerd heeft. Risico: controleert de provider adressen niet echt, dan is de claim waardeloos en kan een vreemde een gebruiker overnemen.';

  @override
  String get idpRuleTrustTitle => 'Het e-mailadres van de provider vertrouwen';

  @override
  String get idpRuleTrustBody =>
      'Het adres in het token wordt aanvaard zonder verificatieclaim. Gebruik dit alleen voor een directory waar je bedrijf elk adres beheert, zoals één Entra-tenant, en voeg toegelaten domeinen toe. Risico: kunnen mensen hun adres zelf instellen bij de provider, dan kunnen ze zich als eender welke gebruiker aanmelden.';

  @override
  String get idpRuleSubjectTitle => 'Alleen bestaande subjects';

  @override
  String get idpRuleSubjectBody =>
      'Niemand wordt via e-mail gekoppeld. Een beheerder koppelt elke gebruiker aan een identiteit bij de provider (Gebruikers, Identiteit koppelen). Het veiligst, maar meer werk.';

  @override
  String get idpEntraAdvice =>
      'Entra ID: vertrouw ofwel het e-mailadres van de provider en geef je toegelaten domeinen op (een tenant bevat enkel je eigen mensen), of eis de claim xms_edov, die Entra alleen meestuurt als je hem als optionele claim in de appregistratie toevoegt.';

  @override
  String get idpErrName => 'Een naam is verplicht.';

  @override
  String get idpErrIssuer => 'De issuer moet een https://-URL zijn.';

  @override
  String get idpErrAudience => 'De audience is verplicht.';

  @override
  String idpErrDomain(String domain) {
    return '$domain lijkt geen domein.';
  }

  @override
  String get idpErrAlgorithms => 'Kies minstens één algoritme.';

  @override
  String idpSaveRefused(String reason) {
    return 'De server weigerde deze instellingen: $reason';
  }

  @override
  String get idpSaved => 'Identiteitsprovider opgeslagen';

  @override
  String get idpDeleted => 'Identiteitsprovider verwijderd';

  @override
  String idpDeleteConfirm(String name) {
    return 'Identiteitsprovider $name verwijderen? Mensen die er via aanmelden kunnen dat dan niet meer.';
  }

  @override
  String get idpLockoutTitle => 'Dit kan mensen buitensluiten';

  @override
  String get idpLockoutLast =>
      'Dit is de laatste actieve identiteitsprovider en de server heeft geen OIDC_ISSUER-noodoplossing. Als je doorgaat, kan niemand zich aanmelden tot de serverconfiguratie hersteld is.';

  @override
  String get idpLockoutOwn =>
      'Je bent via deze provider aangemeld. Als je doorgaat, word je afgemeld en kun je pas opnieuw aanmelden als een andere provider je aanvaardt.';

  @override
  String get idpLockoutContinue => 'Toch doorgaan';

  @override
  String get idpTest => 'Testen';

  @override
  String get idpTestSampleToken => 'Voorbeeldtoken (optioneel)';

  @override
  String get idpTestSampleHint =>
      'Plak een toegangstoken van iemand bij deze provider om te zien hoe het behandeld zou worden.';

  @override
  String get idpTestNothing =>
      'Testen leest alleen de provider en controleert het token. Er wordt niets gekoppeld of opgeslagen.';

  @override
  String idpTestFailed(String error) {
    return 'De provider kon niet gelezen worden: $error';
  }

  @override
  String get idpTestDiscovery => 'Discovery-document bereikbaar';

  @override
  String get idpTestIssuerMatch =>
      'Issuer komt overeen met het discovery-document';

  @override
  String idpTestKeys(int count, String algorithms) {
    return '$count ondertekeningssleutels, algoritmes: $algorithms';
  }

  @override
  String idpTestClaims(String claims) {
    return 'Claims die de provider zegt te ondersteunen: $claims';
  }

  @override
  String get idpTestToken => 'Voorbeeldtoken';

  @override
  String get idpTestSignature => 'Handtekening';

  @override
  String get idpTestAudience => 'Audience';

  @override
  String get idpTestExpiry => 'Niet verlopen';

  @override
  String get idpTestOk => 'OK';

  @override
  String get idpTestNotOk => 'Mislukt';

  @override
  String idpTestEmail(String email) {
    return 'Gevonden e-mailadres: $email';
  }

  @override
  String get idpTestNoEmail => 'Geen e-mailadres gevonden in het token';

  @override
  String get idpTestVerified =>
      'De provider markeert het adres als geverifieerd';

  @override
  String get idpTestNotVerified =>
      'Het adres is niet als geverifieerd gemarkeerd';

  @override
  String idpBindWould(String email) {
    return 'Zou aanmelden als $email';
  }

  @override
  String idpBindExisting(String email) {
    return 'Al gekoppeld aan $email';
  }

  @override
  String idpBindRefused(String reason) {
    return 'Zou geweigerd worden: $reason';
  }

  @override
  String get idpLinkIdentity => 'Identiteit koppelen';

  @override
  String idpLinkTitle(String name) {
    return 'Identiteit koppelen van $name';
  }

  @override
  String get idpLinkExplain =>
      'Alleen nodig voor providers met de regel \'Alleen bestaande subjects\'. Kies de provider en geef het subject (de sub-claim) van deze persoon daar op. Laat leeg om de koppeling te verwijderen.';

  @override
  String get idpLinkProvider => 'Provider';

  @override
  String get idpLinkSubject => 'Subject (sub)';

  @override
  String get idpLinkNoProviders =>
      'Er zijn nog geen identiteitsproviders in de app opgeslagen.';

  @override
  String get idpLinkSaved => 'Identiteitskoppeling opgeslagen';

  @override
  String get idpLinkCleared => 'Identiteitskoppeling verwijderd';

  @override
  String tutActionFailed(String reason) {
    return 'Het gesimuleerde e-mailbericht kon niet verstuurd worden: $reason. Probeer het opnieuw.';
  }

  @override
  String get tutActionForbidden =>
      'Je mag geen e-mail in de helpdesk importeren (daarvoor is het schrijfrecht voor de helpdesk nodig). Vraag het aan een beheerder of meld je als beheerder aan en probeer opnieuw.';

  @override
  String workerDownBanner(String since) {
    return 'De achtergrondverwerking draait niet meer sinds $since: e-mail wordt niet verstuurd of opgehaald en SLA-overschrijdingen worden niet geëscaleerd.';
  }

  @override
  String get workerNeverSeenBanner =>
      'De achtergrondverwerking heeft nog nooit gedraaid: e-mail wordt niet verstuurd of opgehaald en SLA-overschrijdingen worden niet geëscaleerd.';

  @override
  String get workerBannerSemantics => 'Achtergrondverwerking';

  @override
  String get vatLookup => 'Opzoeken in VIES';

  @override
  String get vatValid =>
      'De notatie en de controlecijfers kloppen. Dat bewijst niet dat het nummer geregistreerd is.';

  @override
  String get vatFormatOk =>
      'De notatie klopt. De controlecijfers van dit land worden hier niet gecontroleerd.';

  @override
  String get vatBadFormat =>
      'Dit heeft niet de vorm van een btw-nummer van dit land.';

  @override
  String get vatBadChecksum =>
      'De controlecijfers kloppen niet: controleer op een tikfout.';

  @override
  String get vatNotChecked => 'Geen EU-btw-nummer, dus niet gecontroleerd.';

  @override
  String vatDuplicates(String records) {
    return 'Ook in gebruik bij: $records';
  }

  @override
  String vatInactive(String record) {
    return '$record (inactief)';
  }

  @override
  String get viesValid => 'Geregistreerd en actief in VIES.';

  @override
  String get viesInvalid => 'VIES kent dit nummer niet.';

  @override
  String viesUnavailable(String reason) {
    return 'VIES kon niet antwoorden ($reason). Vul de gegevens zelf in.';
  }

  @override
  String get viesDisabled => 'De VIES-opzoeking staat uit op deze server.';

  @override
  String get viesFilled => 'Lege velden ingevuld vanuit VIES.';

  @override
  String get viesNoDetails => 'De lidstaat maakt geen naam of adres bekend.';

  @override
  String get adminAuditTrail => 'Auditlog';

  @override
  String get auditRecordType => 'Soort gegeven';

  @override
  String get auditAllRecords => 'Alle';

  @override
  String get auditAction => 'Actie';

  @override
  String get auditFrom => 'Van';

  @override
  String get auditTo => 'Tot';

  @override
  String get auditClearDates => 'Datumfilter wissen';

  @override
  String get auditSystem => 'Systeem';

  @override
  String get auditNoEvents => 'Geen gebeurtenissen gevonden.';

  @override
  String get auditLoadMore => 'Oudere gebeurtenissen laden';

  @override
  String get auditHistory => 'Geschiedenis';

  @override
  String auditHistoryTitle(String name) {
    return 'Geschiedenis van $name';
  }

  @override
  String get auditNoDetails => 'Er zijn geen details vastgelegd.';

  @override
  String get mailboxes => 'Mailboxen';

  @override
  String get newMailbox => 'Nieuwe mailbox';

  @override
  String get mailboxesEmpty =>
      'Nog geen mailboxen. E-mail wordt opgehaald en verstuurd met de instellingen van de achtergrondverwerking.';

  @override
  String get mailboxRefresh => 'Status vernieuwen';

  @override
  String get mailboxAddress => 'E-mailadres';

  @override
  String get mailboxKind => 'Verbinding';

  @override
  String get mailboxKindGraph => 'Microsoft 365 (Exchange Online)';

  @override
  String get mailboxKindImap => 'IMAP en SMTP';

  @override
  String get mailboxTenantId => 'Tenant-ID';

  @override
  String get mailboxClientId => 'Toepassings-ID (client)';

  @override
  String get mailboxUsername => 'Gebruikersnaam';

  @override
  String get mailboxImapHost => 'IMAP-server';

  @override
  String get mailboxImapPort => 'IMAP-poort';

  @override
  String get mailboxImapFolder => 'Map';

  @override
  String get mailboxImapTls => 'Versleutelde IMAP-verbinding (TLS)';

  @override
  String get mailboxSmtpHost => 'SMTP-server';

  @override
  String get mailboxSmtpPort => 'SMTP-poort';

  @override
  String get mailboxSmtpSecurity => 'SMTP-versleuteling';

  @override
  String get mailboxSmtpNone => 'Geen';

  @override
  String get mailboxSecretRef => 'Naam van het geheim';

  @override
  String mailboxSecretHelp(String variable) {
    return 'Het wachtwoord of clientgeheim wordt hier niet bewaard. Stel het op de server in als de variabele $variable van de achtergrondverwerking.';
  }

  @override
  String get mailboxTeam => 'Team voor nieuwe tickets';

  @override
  String get mailboxTeamDefault => 'Het standaardteam';

  @override
  String get mailboxInbound => 'Inkomende e-mail ophalen';

  @override
  String get mailboxDefault =>
      'Standaardmailbox: voor systeemmail en tickets zonder mailbox';

  @override
  String get mailboxDefaultBadge => 'standaard';

  @override
  String get mailboxSendOnly => 'Verstuurt alleen';

  @override
  String get mailboxNeverPolled => 'Nog geen e-mail opgehaald';

  @override
  String mailboxLastOk(String when) {
    return 'E-mail laatst opgehaald op $when';
  }

  @override
  String mailboxError(String error) {
    return 'Probleem bij het ophalen van e-mail: $error';
  }

  @override
  String mailboxDeleteConfirm(String name) {
    return 'De mailbox $name verwijderen? De tickets blijven bestaan. Antwoorden daarop vertrekken dan via de standaardmailbox.';
  }

  @override
  String get productionWorkCentres => 'Werkplekken';

  @override
  String get productionWorkCentreAdd => 'Werkplek toevoegen';

  @override
  String get productionWorkCentreEdit => 'Werkplek bewerken';

  @override
  String get productionWorkCentreCapacity =>
      'Capaciteit (eenheden tegelijk aan het werk)';

  @override
  String get productionWorkCentreCost => 'Kost per uur';

  @override
  String productionWorkCentreOpenOps(String count) {
    return '$count openstaande bewerkingen';
  }

  @override
  String get productionWorkCentreEmpty =>
      'Nog geen werkplekken. Voeg de machines en werkbanken toe waarop uw bewerkingen draaien.';

  @override
  String get productionWorkingHours => 'Werkuren';

  @override
  String get productionHoursDefault =>
      'Geen eigen uren: maandag tot vrijdag 08:00–12:00 en 13:00–17:00.';

  @override
  String get productionHoursAddBlock => 'Blok toevoegen';

  @override
  String get productionClosures => 'Sluitingen';

  @override
  String get productionClosureAdd => 'Sluiting toevoegen';

  @override
  String get productionClosureWholePlant => 'Hele bedrijf';

  @override
  String get productionClosureKind => 'Soort';

  @override
  String get productionClosureMaintenance => 'Onderhoud';

  @override
  String get productionClosureHoliday => 'Feestdag';

  @override
  String get productionClosureOther => 'Andere';

  @override
  String get productionClosureEmpty => 'Geen sluitingen.';

  @override
  String get productionCapacity => 'Capaciteit';

  @override
  String get productionCapacityLegend =>
      'Belasting door de openstaande bewerkingen tegenover wat elke werkplek kan werken. Rood: overbelast.';

  @override
  String get productionCapacityOverloaded => 'Overbelast';

  @override
  String get productionCapacityEmpty => 'Geen werkplekken om te tonen.';

  @override
  String get mrpTitle => 'Planningsvoorstellen';

  @override
  String get mrpRun => 'Planning uitvoeren';

  @override
  String mrpRunDone(String count) {
    return 'Planning klaar: $count voorstellen.';
  }

  @override
  String mrpHorizon(String days) {
    return '$days dagen';
  }

  @override
  String get mrpEmpty => 'Niets te kopen of te maken.';

  @override
  String get mrpKindPurchase => 'Kopen';

  @override
  String get mrpKindProduction => 'Maken';

  @override
  String get mrpReasonDemand => 'Nodig';

  @override
  String get mrpReasonSafety => 'Veiligheidsvoorraad';

  @override
  String mrpOrderBy(String date) {
    return 'Bestellen tegen $date';
  }

  @override
  String mrpNeededOn(String date) {
    return 'Nodig op $date';
  }

  @override
  String get mrpLate => 'Te laat';

  @override
  String get mrpConvert => 'Bestelling maken';

  @override
  String get mrpReschedule => 'Verzetten';

  @override
  String get mrpDismiss => 'Verwerpen';

  @override
  String mrpConverted(String number) {
    return 'Bestelling $number gemaakt.';
  }

  @override
  String mrpRescheduled(String number) {
    return 'Bestelling $number verzet.';
  }

  @override
  String get mrpDismissed => 'Voorstel verworpen.';

  @override
  String get mrpChooseSupplier => 'Kies een leverancier';

  @override
  String get mrpNoSupplier => 'Dit product heeft geen voorkeursleverancier.';

  @override
  String get mrpStatusOpen => 'Open';

  @override
  String get mrpStatusConverted => 'Omgezet';

  @override
  String get mrpStatusDismissed => 'Verworpen';

  @override
  String get mrpStatusAll => 'Alle';

  @override
  String get mrpStatusSuperseded => 'Vervangen';

  @override
  String get mrpLoadMore => 'Meer tonen';

  @override
  String mrpPegSales(String number) {
    return 'Bestelling $number';
  }

  @override
  String mrpPegProduction(String number) {
    return 'Productieorder $number';
  }

  @override
  String mrpPegPlanned(String number) {
    return 'Voor het maken van $number';
  }

  @override
  String mrpPegPurchase(String number) {
    return 'Inkooporder $number';
  }

  @override
  String get productSafetyStock => 'Veiligheidsvoorraad';

  @override
  String get productOrderMultiple => 'Bestelveelvoud';

  @override
  String mrpLastRun(String number) {
    return 'Laatste run: $number';
  }

  @override
  String get mrpForecasts => 'Verkoopprognoses';

  @override
  String get mrpForecastsHelp =>
      'Hoeveel u van een product verwacht te verkopen in een periode. Bevestigde orders voor die periode gaan eraf; de planning rekent met de rest, nodig op de eerste dag van de periode. Onderdelen volgen vanzelf.';

  @override
  String get mrpForecastNew => 'Nieuwe prognose';

  @override
  String get mrpForecastEmpty => 'Nog geen prognoses.';

  @override
  String get mrpForecastPast => 'Ook voorbije periodes';

  @override
  String get mrpForecastMonths => 'Per maand';

  @override
  String get mrpForecastWeeks => 'Per week';

  @override
  String get mrpForecastFirst => 'Eerste periode';

  @override
  String get mrpForecastCount => 'Aantal periodes';

  @override
  String get mrpForecastQuantity => 'Verwacht per periode';

  @override
  String mrpForecastSold(String quantity) {
    return 'Besteld: $quantity';
  }

  @override
  String mrpForecastRemaining(String quantity) {
    return 'Nog verwacht: $quantity';
  }

  @override
  String mrpForecastInvalid(int max) {
    return 'Kies een product, een aantal boven 0 en 1 tot $max periodes.';
  }

  @override
  String get mrpForecastInvalidQuantity => 'Vul een aantal boven 0 in.';

  @override
  String mrpPegForecast(String period) {
    return 'Prognose $period';
  }

  @override
  String get mrpAutomatic => 'Automatische planning';

  @override
  String get mrpAutomaticHelp =>
      'De planning wordt dan vanzelf uitgevoerd op deze tijdstippen. Openstaande voorstellen voor producten waar iets veranderde, worden vervangen; de eerste run van een dag vervangt ze allemaal. Er wordt niets besteld.';

  @override
  String get mrpAutomaticActive => 'Automatisch plannen';

  @override
  String get mrpAutomaticDays => 'Dagen';

  @override
  String mrpAutomaticTimes(String zone) {
    return 'Tijdstippen ($zone)';
  }

  @override
  String get mrpAutomaticAddTime => 'Tijdstip toevoegen';

  @override
  String get mrpAutomaticAhead => 'Hoe ver vooruit';

  @override
  String get mrpAutomaticInvalid => 'Kies minstens één dag en één tijdstip.';

  @override
  String mrpAutomaticNext(String when) {
    return 'Volgende automatische run: $when';
  }

  @override
  String mrpAutomaticFailed(String when, String error) {
    return 'De automatische run van $when is mislukt: $error';
  }

  @override
  String mrpLastRunAutomatic(String number, String when) {
    return 'Laatste run: $number (automatisch, $when)';
  }

  @override
  String get mrpNoRun => 'De planning is nog niet uitgevoerd.';

  @override
  String get productionBoardTitle => 'Werkplekplanning';

  @override
  String get productionBoardLate => 'Achterstallige bewerkingen';

  @override
  String get productionBoardNoLate => 'Niets is achterstallig.';

  @override
  String productionBoardUtilisation(String percent) {
    return '$percent% belast';
  }

  @override
  String get productionBoardMoved => 'Bewerking verplaatst.';

  @override
  String get productionBoardConfirmTitle => 'Verplaatsen met conflicten?';

  @override
  String get productionBoardConfirmBody => 'Deze verplaatsing heeft fouten:';

  @override
  String get productionBoardMoveAnyway => 'Toch verplaatsen';

  @override
  String get productionBoardRefusedTitle =>
      'Deze bewerking kan niet verplaatst worden';

  @override
  String get productionSlotFind => 'Vrije plaats zoeken';

  @override
  String productionSlotNotBefore(String day) {
    return 'Niet vóór $day';
  }

  @override
  String get productionSlotHelp =>
      'De eerste vrije dagen op de werkplekken van dezelfde afdeling, rond het werk dat daar gepland is.';

  @override
  String get productionSlotMove => 'Hierheen verplaatsen';

  @override
  String get productionSlotCurrent => 'Nu hier gepland';

  @override
  String get productionSlotNone =>
      'Op deze werkplekken is binnen twee jaar geen plaats gevonden.';

  @override
  String get productionQueue => 'Volgorde van het werk';

  @override
  String get productionQueueHelp =>
      'Sleep het werk dat op deze dag begint in de volgorde waarin het gedaan moet worden.';

  @override
  String get productionQueueEmpty => 'Hier is deze week niets gepland.';

  @override
  String productionQueueSince(String day) {
    return 'sinds $day';
  }

  @override
  String get productionConflictInactiveWorkCentre =>
      'De werkplek is niet actief.';

  @override
  String get productionConflictOperationStarted =>
      'De bewerking is gestart en kan niet verplaatst worden.';

  @override
  String productionConflictOnClosure(String day) {
    return 'De werkplek werkt niet op $day.';
  }

  @override
  String productionConflictOverload(String day) {
    return '$day zou overbelast zijn.';
  }

  @override
  String productionConflictBeforePredecessor(String day) {
    return 'Ze zou beginnen vóór de vorige bewerking eindigt ($day).';
  }

  @override
  String productionConflictAfterSuccessor(String day) {
    return 'Ze zou eindigen nadat de volgende bewerking begint ($day).';
  }

  @override
  String productionConflictLaterThanReady(String day) {
    return 'Ze zou eindigen na de geplande gereeddatum ($day).';
  }

  @override
  String get productionCapacityEarlier => 'Eerder';

  @override
  String get productionCapacityLater => 'Later';

  @override
  String get productionCapacityToday => 'Vandaag';

  @override
  String productionWorkCentreUnits(String count) {
    return '$count eenheden';
  }

  @override
  String get productionOperations => 'Bewerkingen';

  @override
  String get productionOperationPending => 'Niet gestart';

  @override
  String get productionOperationDone => 'Klaar';

  @override
  String get productionOperationSkipped => 'Overgeslagen';

  @override
  String get productionOperationStart => 'Bewerking starten';

  @override
  String get productionOperationFinish => 'Bewerking afronden';

  @override
  String get productionOperationReopen => 'Bewerking heropenen';

  @override
  String get productionOperationMove => 'Bewerking verplaatsen';

  @override
  String get productionOperationMinutes => 'Gewerkte minuten';

  @override
  String get productionOperationPlanned => 'Gepland';

  @override
  String get productionOperationWorked => 'Gewerkt';

  @override
  String productionOperationBy(String name) {
    return 'door $name';
  }

  @override
  String get productionScheduleAgain => 'Opnieuw inplannen';

  @override
  String get productionStartFrom => 'Starten vanaf';

  @override
  String productionBehindSchedule(String date) {
    return 'Achter op schema: de laatste bewerking is gepland op $date, na de geplande klaar-datum.';
  }

  @override
  String get productionBehindScheduleShort => 'Achter op schema';

  @override
  String productionUseScheduledEnd(String date) {
    return '$date als geplande klaar-datum nemen';
  }

  @override
  String get productionRemark => 'Opmerking voor productie (intern)';

  @override
  String get productionSubOrders => 'Orders voor onderdelen';

  @override
  String productionSubassemblyOf(String number) {
    return 'Onderdeel van $number';
  }

  @override
  String get productionCost => 'Kost';

  @override
  String get productionCostPlanned => 'Gepland';

  @override
  String get productionCostActual => 'Werkelijk';

  @override
  String get productionCostMaterial => 'Materiaal';

  @override
  String get productionCostLabour => 'Arbeid';

  @override
  String get productionCostIncomplete =>
      'Sommige kosten ontbreken en zijn weggelaten.';

  @override
  String productionOperationsOpenWarning(String count) {
    return '$count bewerkingen staan nog open. Vul de gewerkte minuten in om ze af te ronden; laat het veld leeg om er een over te slaan.';
  }

  @override
  String get productionAutoRelease =>
      'Ook de onderdelen vrijgeven die niet uit voorraad komen';

  @override
  String get productionRouting => 'Routing';

  @override
  String get productionRoutingNone =>
      'Geen routing: productieorders voor dit product hebben geen bewerkingen.';

  @override
  String get productionRoutingAddOperation => 'Bewerking toevoegen';

  @override
  String get productionRoutingOperation => 'Bewerking';

  @override
  String get productionRoutingSetup => 'Opstellen (min)';

  @override
  String get productionRoutingRun => 'Looptijd per eenheid (min)';

  @override
  String get productionRoutingNoWorkCentres =>
      'Voeg eerst werkplekken toe (Productie, werkplekken).';

  @override
  String get productionCostRollup => 'Kostprijsberekening';

  @override
  String get productionCostRollupHint =>
      'Materiaal tegen standaardkost en arbeid tegen de kost per uur van de werkplekken, over alle niveaus.';

  @override
  String get productionCostPerUnit => 'Kost per eenheid';

  @override
  String productionCostGapProduct(String code) {
    return 'Geen standaardkost: $code';
  }

  @override
  String productionCostGapWorkCentre(String code) {
    return 'Geen kost per uur: $code';
  }

  @override
  String get productionCostCalculate => 'Berekenen';

  @override
  String get productionOperationMinutesInvalid =>
      'Geef de minuten als een geheel getal op.';

  @override
  String get productionRoutingLoadFailed =>
      'De routing kon niet worden geladen en kan nu niet worden gewijzigd.';

  @override
  String get productionRoutingChangedWhileSaving =>
      'De routing is gewijzigd terwijl ze werd opgeslagen. Sla opnieuw op om de laatste wijzigingen mee te nemen.';

  @override
  String get shortcutBack => 'Terug';

  @override
  String get shortcutCreate => 'Aanmaken';

  @override
  String get shortcutHome => 'Startpagina';

  @override
  String get shortcutDiscard => 'Wijzigingen verwerpen';

  @override
  String get shortcutSave => 'Opslaan';

  @override
  String get shortcutNextPage => 'Meer laden';

  @override
  String get shortcutSearch => 'Zoeken';

  @override
  String get shortcutNewTodo => 'Nieuwe taak';

  @override
  String get shortcutKbSearch => 'Artikelen zoeken';

  @override
  String get shortcutKbShare => 'Artikel delen';

  @override
  String get shortcutPalette => 'Opdrachtenpalet';

  @override
  String get shortcutHelp => 'Sneltoetsen';

  @override
  String shortcutMenuItem(int n) {
    return 'Menu-item $n';
  }

  @override
  String shortcutHint(String keys) {
    return 'Sneltoets: $keys';
  }

  @override
  String get shortcutConfirm => 'Bevestigen';

  @override
  String get shortcutCancel => 'Annuleren of verlaten';

  @override
  String get shortcutFind => 'Zoeken';

  @override
  String get shortcutAddLine => 'Regel toevoegen';

  @override
  String get shortcutHelpStandard => 'Standaardtoetsen';

  @override
  String get shortcutHelpNavigation => 'Navigatie';

  @override
  String shortcutHelpAltKeys(String modifier) {
    return 'Houd $modifier ingedrukt om bij elke knop een toets te zien; druk erop om de knop te gebruiken.';
  }

  @override
  String get shortcutHelpEnter =>
      'Enter gaat naar het volgende veld. Omhoog en omlaag wisselen van rij, Ctrl met een pijl springt naar het uiteinde.';

  @override
  String get moduleTodo => 'Taken';

  @override
  String get todoTitle => 'Taken';

  @override
  String get todoAdd => 'Taak toevoegen';

  @override
  String get todoAddSub => 'Subtaak toevoegen';

  @override
  String get todoWhat => 'Wat moet er gebeuren?';

  @override
  String get todoNotes => 'Notities';

  @override
  String get todoDueDate => 'Vervaldatum';

  @override
  String get todoSetDue => 'Vervaldatum instellen';

  @override
  String get todoClearDue => 'Vervaldatum wissen';

  @override
  String todoDue(String date) {
    return 'Vervalt $date';
  }

  @override
  String get todoOverdue => 'Te laat';

  @override
  String get todoFilterOpen => 'Open';

  @override
  String get todoFilterDone => 'Afgerond';

  @override
  String get todoFilterAll => 'Alle';

  @override
  String get todoEmpty => 'Niets te doen. Voeg je eerste taak toe.';

  @override
  String get todoEmptyDone => 'Geen afgeronde taken.';

  @override
  String get todoComplete => 'Als afgerond markeren';

  @override
  String get todoReopen => 'Heropenen';

  @override
  String todoDeleteConfirm(String title) {
    return '\"$title\" verwijderen? De subtaken worden ook verwijderd.';
  }

  @override
  String get todoCompleteAllTitle => 'Ook de subtaken afronden?';

  @override
  String todoCompleteAllBody(String title) {
    return '\"$title\" heeft nog open subtaken. Afronden rondt ze ook af.';
  }

  @override
  String get todoCompleteAll => 'Alles afronden';

  @override
  String get todoLinkedItem => 'Gekoppeld item';

  @override
  String todoFromOwner(String name) {
    return 'Van $name';
  }

  @override
  String todoSubProgress(int done, int total) {
    return '$done van $total subtaken afgerond';
  }

  @override
  String get todoReorder => 'Slepen om te ordenen';

  @override
  String get changeProduct => 'Product wijzigen';

  @override
  String changeProductOf(String product) {
    return 'Nieuw hoofdproduct voor $product';
  }

  @override
  String get changeProductNew => 'Nieuw product';

  @override
  String changeProductNetNote(String product) {
    return '$product heeft een nettoprijs: de regelkorting is gewist.';
  }

  @override
  String changeProductOnRequestNote(String product) {
    return '$product heeft een prijs op aanvraag: geef de prijs in voor het verzenden.';
  }

  @override
  String optionsNotApplicable(int count, String product) {
    return '$count optie(s) gelden niet voor $product: verwijder ze.';
  }

  @override
  String removeNamedLine(String code) {
    return '$code verwijderen';
  }

  @override
  String optionNotOffered(String product) {
    return 'Niet aangeboden bij $product';
  }

  @override
  String sentWithNotApplicable(int count) {
    return 'Verzonden met $count optie(s) die niet bij hun hoofdproduct horen.';
  }

  @override
  String get tabCustomer => 'Klant';

  @override
  String get todoAdded => 'Taak toegevoegd';

  @override
  String get todoLinkToScreen => 'Koppelen aan huidig scherm';

  @override
  String get todoLinkNotAvailable =>
      'Dit scherm heeft geen record om aan te koppelen.';

  @override
  String get todoOpenLink => 'Gekoppeld record openen';

  @override
  String get todoRemoveLink => 'Koppeling uit mijn taken verwijderen';

  @override
  String get recordNotFound =>
      'Dit record is niet gevonden. Het is misschien verwijderd, of je hebt er geen toegang toe.';

  @override
  String get todoForObject => 'Taken voor dit record';

  @override
  String todoForObjectCount(int count) {
    return 'Taken voor dit record ($count open)';
  }

  @override
  String get todoForObjectEmpty => 'Geen openstaande taken voor dit record.';

  @override
  String get todoEmailReminders => 'E-mailherinneringen';

  @override
  String get csvExportCsv => 'Exporteren als CSV';

  @override
  String get csvExportXlsx => 'Exporteren als Excel (XLSX)';

  @override
  String get csvExportOds => 'Exporteren als OpenDocument (ODS)';

  @override
  String get adminImport => 'Import';

  @override
  String get impNew => 'Nieuwe import';

  @override
  String get impHistory => 'Geschiedenis';

  @override
  String get impStepFile => 'Bestand';

  @override
  String get impStepWhat => 'Wat en waarheen';

  @override
  String get impStepColumns => 'Kolommen';

  @override
  String get impStepCheck => 'Controle';

  @override
  String get impStepApply => 'Importeren';

  @override
  String get impFileHelp =>
      'CSV-, Excel- (XLSX) of OpenDocument-bestand (ODS), maximaal 50 MiB. Het bestand wordt een week bewaard.';

  @override
  String get impChooseFile => 'Bestand kiezen';

  @override
  String get impChooseOther => 'Ander bestand kiezen';

  @override
  String get impUploading => 'Uploaden...';

  @override
  String get impFileTooLarge =>
      'Het bestand is groter dan de limiet van 50 MiB.';

  @override
  String impFileFormatSize(String format, String size) {
    return 'Indeling: $format, grootte: $size';
  }

  @override
  String get impEntity => 'Wat importeer je?';

  @override
  String get impNoEntities =>
      'Je hebt het recht nodig om een entiteit te schrijven, bijvoorbeeld klanten of producten, om die hier te importeren.';

  @override
  String get impSheet => 'Werkblad';

  @override
  String get impPreview => 'Voorbeeld';

  @override
  String impRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count gegevensrijen',
      one: '1 gegevensrij',
    );
    return '$_temp0';
  }

  @override
  String impFirstRows(int count) {
    return 'De eerste $count rijen worden getoond.';
  }

  @override
  String get impNoHeader => 'Het bestand heeft geen koprij.';

  @override
  String get impColFile => 'Kolom in bestand';

  @override
  String get impColSample => 'Voorbeeld';

  @override
  String get impColField => 'Veld';

  @override
  String get impIgnore => 'Negeren';

  @override
  String get impRequiredNew => 'Verplicht voor nieuwe records';

  @override
  String get impKeyBadge => 'Sleutel';

  @override
  String impKeyMissing(String field) {
    return 'Sleutelveld zonder kolom of vaste waarde: $field. Rijen worden erop gekoppeld: kies een kolom uit het bestand of voeg hieronder een vaste waarde toe.';
  }

  @override
  String impDuplicateField(String field) {
    return 'Het veld $field is voor meer dan één kolom gekozen.';
  }

  @override
  String impUnmapped(String fields) {
    return 'Velden zonder kolom: $fields';
  }

  @override
  String impUnmappedRequired(String fields) {
    return 'Nodig om nieuwe records aan te maken: $fields';
  }

  @override
  String get impAllMapped => 'Elk veld heeft een kolom.';

  @override
  String get impFixedValues => 'Vaste waarden';

  @override
  String get impFixedHelp =>
      'Een vaste waarde vult een veld in elke rij, gelezen als een cel van het bestand (een datum als 2027-01-01).';

  @override
  String get impAddFixed => 'Vaste waarde toevoegen';

  @override
  String get impFixedValue => 'Waarde';

  @override
  String impRemoveFixed(String field) {
    return 'Vaste waarde van $field verwijderen';
  }

  @override
  String impWaitStep(int step) {
    return 'Werk eerst stap $step af.';
  }

  @override
  String impWaitKeys(String fields) {
    return 'Ontbreekt voor de sleutel: $fields (kies een kolom of voeg een vaste waarde toe).';
  }

  @override
  String get impWaitCheck => 'Voer eerst de controle van stap 4 uit.';

  @override
  String get impFixedDateHint => 'JJJJ-MM-DD, of kies een datum';

  @override
  String get impFixedDateInvalid => 'Geef een datum in als JJJJ-MM-DD.';

  @override
  String get impPickDate => 'Kies een datum';

  @override
  String get impSkipRows => 'Rijen overslaan';

  @override
  String get impSkipHelp =>
      'Rijen waarvoor een van de voorwaarden geldt, blijven buiten de controle en de import.';

  @override
  String get impAddCondition => 'Voorwaarde toevoegen';

  @override
  String get impConditionColumn => 'Kolom van het bestand';

  @override
  String get impConditionOp => 'Voorwaarde';

  @override
  String get impOpEquals => 'is';

  @override
  String get impOpNotEquals => 'is niet';

  @override
  String get impOpEmpty => 'is leeg';

  @override
  String get impOpNotEmpty => 'is niet leeg';

  @override
  String impRemoveCondition(String column) {
    return 'Voorwaarde op $column verwijderen';
  }

  @override
  String impConditionColumnMissing(String column) {
    return 'Het bestand heeft hier geen kolom $column: verwijder deze voorwaarde voor de controle.';
  }

  @override
  String get impDuplicateKeys => 'Dubbele sleutels';

  @override
  String get impDuplicateKeysHelp =>
      'Wat te doen als meerdere rijen dezelfde sleutel hebben.';

  @override
  String get impDupError => 'Als fout melden';

  @override
  String get impDupFirst => 'De eerste rij gebruiken';

  @override
  String get impDupLast => 'De laatste rij gebruiken';

  @override
  String get impSkippedRows => 'Rijen overgeslagen';

  @override
  String impNeedOneOf(String fields) {
    return 'Nodig om nieuwe records te maken: één van $fields (een kolom of een vaste waarde)';
  }

  @override
  String get impZonesTruncated =>
      'Het bestand heeft meer dan 500 verschillende zonecodes: alleen de eerste 500 zijn vergeleken, en de controle meldt de andere die niet bestaan.';

  @override
  String get impEntityZonePrices => 'Prijzen per zone';

  @override
  String get impEntityPriceListItems =>
      'Prijslijstregels (posities en groepstitels)';

  @override
  String get impEntityStockOpeningBalances => 'Beginvoorraden';

  @override
  String get impEntityLotOpeningBalances => 'Beginvoorraden per partij';

  @override
  String get impEntityOpenHelpdeskTickets => 'Open helpdesktickets';

  @override
  String get impEntityOpenQuotations => 'Open offertes';

  @override
  String get impEntityOpenSalesOrders => 'Open verkooporders';

  @override
  String get impEntitySerialOpeningBalances => 'Beginvoorraden per serienummer';

  @override
  String get impEntityExchangeRates => 'Wisselkoersen';

  @override
  String get impExtRefsHint =>
      'Dit soort record bewaart de id\'s van een ander systeem: koppel de oude id aan external_id en geef external_source een vaste waarde die het systeem benoemt (bijvoorbeeld legacy). Latere imports vinden de records alleen via deze id\'s terug als bij Rijen koppelen op voor Externe id gekozen is.';

  @override
  String get impExtSourceMissing =>
      'external_id heeft external_source nodig: koppel er een kolom aan of geef het een vaste waarde.';

  @override
  String get impMatchOn => 'Rijen koppelen op';

  @override
  String get impMatchOnKey => 'Sleutel';

  @override
  String get impMatchOnExternalId => 'Externe id';

  @override
  String get impMatchOnHelp =>
      'Een rij waarvan de externe id al gekend is, werkt dat record bij, ook als de code in het bestand verschilt (het record houdt zijn eigen code). Andere rijen worden op de sleutel gekoppeld en krijgen de id.';

  @override
  String get extRefsTitle => 'Externe referenties';

  @override
  String extRefsDelete(String id) {
    return 'Referentie $id verwijderen';
  }

  @override
  String extRefsDeleteConfirm(String id, String source) {
    return 'De referentie $id ($source) verwijderen? Imports vinden dit record er dan niet meer mee terug.';
  }

  @override
  String get extRefsDeleted => 'Referentie verwijderd';

  @override
  String get impQueuedNote =>
      'Wacht op de achtergrondverwerking: bestanden boven 5 MB of 20.000 rijen worden daar gecontroleerd en geïmporteerd, kleinere meteen.';

  @override
  String get impNoWorker =>
      'Er draait geen achtergrondverwerking, dus deze taak start pas wanneer die draait.';

  @override
  String impZonesMissing(String codes) {
    return 'Prijszones in het bestand die nog niet bestaan: $codes. Rijen met die zones vallen bij de controle uit.';
  }

  @override
  String get impZonesCreate => 'Prijszones aanmaken…';

  @override
  String get impZonesNoPermission =>
      'Iemand met het recht om prijzen te wijzigen kan ze aanmaken onder Beheer → Prijszones.';

  @override
  String get impZonesDialogTitle => 'Prijszones aanmaken';

  @override
  String get impZonesNameColumn => 'Namen uit kolom';

  @override
  String get impZonesNoNameColumn => 'Geen: typ de namen';

  @override
  String impZonesCreated(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count prijszones aangemaakt',
      one: '1 prijszone aangemaakt',
    );
    return '$_temp0';
  }

  @override
  String get impMappingsMenu => 'Opgeslagen koppelingen';

  @override
  String get impNoMappings =>
      'Nog geen opgeslagen koppelingen voor deze entiteit.';

  @override
  String get impSaveMapping => 'Koppeling opslaan';

  @override
  String get impMappingName => 'Naam van de koppeling';

  @override
  String get impOverwriteTitle => 'Koppeling vervangen?';

  @override
  String impOverwriteBody(String name) {
    return 'Er bestaat al een koppeling met de naam $name. Vervangen door de huidige?';
  }

  @override
  String get impOverwriteAction => 'Vervangen';

  @override
  String impMappingSaved(String name) {
    return 'Koppeling $name opgeslagen';
  }

  @override
  String impDeleteMapping(String name) {
    return 'Koppeling $name verwijderen';
  }

  @override
  String impDeleteMappingConfirm(String name) {
    return 'De opgeslagen koppeling $name verwijderen?';
  }

  @override
  String impMappingDeleted(String name) {
    return 'Koppeling $name verwijderd';
  }

  @override
  String impProposalSaved(String name) {
    return 'Kolommen overgenomen uit de opgeslagen koppeling $name.';
  }

  @override
  String get impProposalByName =>
      'Kolommen gekoppeld aan velden met dezelfde naam. Controleer ze voor je verdergaat.';

  @override
  String get impRunCheck => 'Bestand controleren';

  @override
  String get impChecking => 'Bestand controleren...';

  @override
  String get impBackgroundNote =>
      'Grote bestanden draaien op de achtergrond. Je kunt deze pagina verlaten: de taak verschijnt in de geschiedenis.';

  @override
  String get impOutdated =>
      'Het bestand, de entiteit, het werkblad of de kolommen zijn gewijzigd na deze controle. Voer de controle opnieuw uit.';

  @override
  String get impCheckClean =>
      'Geen problemen gevonden. Er is nog niets geïmporteerd.';

  @override
  String get impStatusQueued => 'In wachtrij';

  @override
  String get impStatusRunning => 'Bezig';

  @override
  String get impStatusDone => 'Klaar';

  @override
  String impStatusDoneErrors(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Klaar met $count fouten',
      one: 'Klaar met 1 fout',
    );
    return '$_temp0';
  }

  @override
  String get impStatusFailed => 'Mislukt';

  @override
  String get impStatusCancelled => 'Geannuleerd';

  @override
  String get impPhaseReading => 'Bestand lezen';

  @override
  String get impPhaseValidating => 'Rijen valideren';

  @override
  String get impPhaseWriting => 'Records schrijven';

  @override
  String impProgress(int done, int total) {
    return '$done van $total rijen';
  }

  @override
  String get impCancelJob => 'Taak annuleren';

  @override
  String get impDownloadErrors => 'Foutenrapport downloaden';

  @override
  String impErrorsTotal(int shown, int total) {
    return 'De eerste $shown van $total problemen worden getoond. Het foutenrapport toont dezelfde problemen. Bij een bestand met heel veel problemen worden alleen de eerste getoond: los deze op en controleer opnieuw.';
  }

  @override
  String get impApplyHint => 'Importeren kan na een controle zonder problemen.';

  @override
  String get impApplyAction => 'Nu importeren';

  @override
  String impApplyConfirmTitle(String entity) {
    return '$entity importeren?';
  }

  @override
  String impApplyConfirmBody(int created, int updated) {
    return '$created worden aangemaakt en $updated bijgewerkt. Dit wijzigt gegevens.';
  }

  @override
  String get impImportAnother => 'Nog een bestand importeren';

  @override
  String get impHistoryEmpty => 'Nog geen imports.';

  @override
  String get impDryRun => 'Alleen controle';

  @override
  String get impApplied => 'Geïmporteerd';

  @override
  String impCountsPlanned(int created, int updated, int unchanged) {
    return '$created aan te maken, $updated bij te werken, $unchanged ongewijzigd';
  }

  @override
  String impCountsDone(int created, int updated, int unchanged) {
    return '$created aangemaakt, $updated bijgewerkt, $unchanged ongewijzigd';
  }

  @override
  String impJobBy(String name) {
    return 'Door $name';
  }

  @override
  String get impJobDetails => 'Details van de import';

  @override
  String get impJobMessage => 'Melding';

  @override
  String impJobSheet(String sheet) {
    return 'Werkblad $sheet';
  }

  @override
  String get impRefresh => 'Verversen';

  @override
  String get actionSendEmail => 'E-mail versturen';

  @override
  String get mailRecipient => 'Ontvanger';

  @override
  String get mailRecipientCustomer => 'De klant';

  @override
  String get mailRecipientAssignee => 'De behandelaar';

  @override
  String get mailRecipientTeam => 'Een team';

  @override
  String get mailRecipientAddress => 'Een vast adres';

  @override
  String get mailAddress => 'E-mailadres';

  @override
  String get mailBody => 'Bericht';

  @override
  String get mailPeriodHours => 'Hoogstens één mail per ticket binnen (uren)';

  @override
  String get mailPeriodInvalid =>
      'De periode moet een geheel aantal uren zijn.';

  @override
  String mailPlaceholdersHint(String placeholders) {
    return 'Tijdelijke aanduidingen: $placeholders';
  }

  @override
  String actionSendEmailSummary(String recipient, String subject) {
    return '$recipient: $subject';
  }

  @override
  String get slaNotices => 'Berichten aan de klant';

  @override
  String get slaNoticesHelp =>
      'Stuur de klant een ontvangstbevestiging met het ticketnummer en de streeftermijn voor een antwoord wanneer een aanvraag per e-mail of via het portaal binnenkomt, en eventueel een bericht wanneer de termijn voor het eerste antwoord verstreken is (alleen tijdens de openingsuren). De meest specifieke regel wint: team en prioriteit, dan team, dan prioriteit, dan alles. Zonder regel wordt niets verstuurd. De mails zijn in de taal van de klant.';

  @override
  String get slaNoticesNone =>
      'Er worden geen berichten naar klanten gestuurd.';

  @override
  String get slaNoticesAllTeams => 'Alle teams';

  @override
  String get slaNoticesAllPriorities => 'Alle prioriteiten';

  @override
  String get slaNoticeAck => 'Ontvangstbevestiging';

  @override
  String get slaNoticeBreach => 'Bericht bij te laat';

  @override
  String get slaNoticesAdd => 'Regel toevoegen';

  @override
  String get rsTitle => 'Geplande rapportmails';

  @override
  String get rsOpen => 'Geplande mails';

  @override
  String get rsHelp =>
      'Mail een opgeslagen rapport, een helpdeskrapport of een financieel rapport volgens een schema, als bestand, naar collega\'s en andere adressen. Elke mail wordt opgebouwd met de rechten die de eigenaar van het schema op dat moment heeft.';

  @override
  String get rsNew => 'Nieuw schema';

  @override
  String get rsEdit => 'Schema';

  @override
  String get rsEmpty => 'Er zijn geen rapporten gepland.';

  @override
  String get rsSource => 'Soort rapport';

  @override
  String get rsSourceCustom => 'Opgeslagen rapport';

  @override
  String get rsSourceHelpdesk => 'Helpdeskrapport';

  @override
  String get rsReport => 'Rapport';

  @override
  String get rsTable => 'Tabel';

  @override
  String get rsPeriod => 'Periode';

  @override
  String get rsPeriodYesterday => 'Gisteren';

  @override
  String get rsPeriodLast7 => 'De laatste 7 dagen';

  @override
  String get rsPeriodLastWeek => 'Vorige week (maandag tot zondag)';

  @override
  String get rsPeriodLast30 => 'De laatste 30 dagen';

  @override
  String get rsPeriodLastMonth => 'Vorige kalendermaand';

  @override
  String get rsFrequency => 'Frequentie';

  @override
  String get rsDaily => 'Dagelijks';

  @override
  String get rsWeekly => 'Wekelijks';

  @override
  String get rsMonthly => 'Maandelijks';

  @override
  String get rsWeekday => 'Weekdag';

  @override
  String get rsDayOfMonth => 'Dag van de maand (1-28)';

  @override
  String get rsTime => 'Uur (UU:MM)';

  @override
  String get rsFormat => 'Formaat';

  @override
  String get rsColleagues => 'Collega\'s';

  @override
  String get rsAddresses => 'Andere e-mailadressen (gescheiden door komma\'s)';

  @override
  String get rsMon => 'Maandag';

  @override
  String get rsTue => 'Dinsdag';

  @override
  String get rsWed => 'Woensdag';

  @override
  String get rsThu => 'Donderdag';

  @override
  String get rsFri => 'Vrijdag';

  @override
  String get rsSat => 'Zaterdag';

  @override
  String get rsSun => 'Zondag';

  @override
  String rsSummary(String when, String format, int recipients) {
    return '$when · $format · $recipients ontvangers';
  }

  @override
  String rsNextRun(String when) {
    return 'Volgende mail: $when';
  }

  @override
  String rsLastSent(String when) {
    return 'Laatste keer: in de wachtrij gezet $when';
  }

  @override
  String rsLastFailed(String when, String reason) {
    return 'Laatste keer mislukt ($when): $reason';
  }

  @override
  String get rsSendNow => 'Nu versturen';

  @override
  String rsQueued(int count) {
    return '$count mails in de wachtrij gezet.';
  }

  @override
  String get rsPaused => 'Gepauzeerd';

  @override
  String get rsNeedsRecipient => 'Kies minstens één ontvanger.';

  @override
  String get powerVoltageMin => 'Min. spanning (V)';

  @override
  String get powerVoltageMax => 'Max. spanning (V)';

  @override
  String get powerBoundsHint =>
      'Optioneel spanningsbereik. Laat beide leeg om de nominale spanning ± tolerantie te gebruiken.';

  @override
  String get powerBoundsIncomplete =>
      'Vul zowel de minimale als de maximale spanning in, of geen van beide.';

  @override
  String get powerBoundsInvalid =>
      'Spanningsgrenzen moeten gehele getallen van 1 tot 100000 zijn.';

  @override
  String get powerBoundsOrder =>
      'De minimale spanning mag de maximale niet overschrijden.';

  @override
  String get powerBoundsNominal =>
      'De nominale spanning moet binnen het minimum en maximum liggen.';

  @override
  String get suitabilityTab => 'Geschiktheid';

  @override
  String get suitabilityHelp =>
      'Waarvoor dit product geschikt is. Lege velden worden niet opgeslagen.';

  @override
  String get suitabilityEmpty =>
      'Er zijn nog geen productkenmerken gedefinieerd. Een beheerder kan ze toevoegen onder Beheer, Kenmerken.';

  @override
  String get attrMin => 'Min.';

  @override
  String get attrMax => 'Max.';

  @override
  String get attrEnterNumber => 'Vul een getal in.';

  @override
  String get attrRangeIncomplete =>
      'Vul zowel het minimum als het maximum in, of geen van beide.';

  @override
  String get attrRangeOrder =>
      'Het minimum mag het maximum niet overschrijden.';

  @override
  String get attrNotInOptions => 'Kies een van de opties in de lijst.';

  @override
  String get adminAttributes => 'Kenmerken';

  @override
  String get attrDefsTitle => 'Kenmerkdefinities';

  @override
  String get attrDefsEmpty => 'Nog geen kenmerkdefinities.';

  @override
  String get newAttrDef => 'Nieuw kenmerk';

  @override
  String get editAttrDef => 'Kenmerk bewerken';

  @override
  String get attrKey => 'Sleutel';

  @override
  String get attrLabel => 'Label';

  @override
  String get attrScope => 'Bereik';

  @override
  String get attrKindNumber => 'Getal';

  @override
  String get attrKindRange => 'Bereik';

  @override
  String get attrKindSelect => 'Keuzelijst';

  @override
  String get attrKindText => 'Tekst';

  @override
  String get attrKindBoolean => 'Ja/Nee';

  @override
  String get attrOptions => 'Opties';

  @override
  String get attrOptionValue => 'Waarde';

  @override
  String get attrOptionLabel => 'Optielabel';

  @override
  String get attrAddOption => 'Optie toevoegen';

  @override
  String get attrKeyInvalid =>
      'De sleutel moet uit kleine letters, cijfers en underscores bestaan, met een letter beginnen en maximaal 64 tekens hebben.';

  @override
  String get attrLabelRequired => 'Een label is verplicht.';

  @override
  String get attrSelectNeedsOptions =>
      'Een keuzelijst heeft minstens één optie nodig.';

  @override
  String get attrOptionBlank =>
      'Elke optie heeft een waarde en een label nodig.';

  @override
  String get attrOptionDuplicate => 'Optiewaarden moeten uniek zijn.';

  @override
  String attrDefDeleteConfirm(String key) {
    return 'Kenmerk $key verwijderen? Is het in gebruik, deactiveer het dan.';
  }

  @override
  String get attrDefDeleted => 'Kenmerk verwijderd.';

  @override
  String get baselineTitle => 'Uitgangssituatie ter plaatse';

  @override
  String get baselineEmpty =>
      'Nog niets vastgelegd. Voeg de wijzerplaten en klokken ter plaatse toe, zodat geschikte producten gevonden kunnen worden.';

  @override
  String get baselineAdd => 'Item toevoegen';

  @override
  String get baselineNewItem => 'Nieuw item';

  @override
  String get baselineEditItem => 'Item bewerken';

  @override
  String get baselineParent => 'Geplaatst onder';

  @override
  String get baselineTopLevel => 'Hoogste niveau';

  @override
  String get baselineNoTypes =>
      'Er zijn geen itemtypes beschikbaar. Een beheerder kan ze toevoegen onder Beheer, Types uitgangssituatie.';

  @override
  String get baselineNoFields =>
      'Voor dit type zijn geen kenmerken gedefinieerd.';

  @override
  String get baselineTypeRequired => 'Kies een itemtype.';

  @override
  String get baselineParentRequired => 'Kies het item waaronder dit hoort.';

  @override
  String get baselineQuantityInvalid =>
      'Het aantal moet een geheel getal van minimaal 1 zijn.';

  @override
  String baselineQty(int count) {
    return 'Aantal $count';
  }

  @override
  String baselineDeleteConfirm(String name) {
    return '$name verwijderen?';
  }

  @override
  String get baselineDeleted => 'Item verwijderd.';

  @override
  String get adminBaselineTypes => 'Types uitgangssituatie';

  @override
  String get baselineTypesTitle => 'Itemtypes van de uitgangssituatie';

  @override
  String get baselineTypesEmpty => 'Nog geen itemtypes.';

  @override
  String get newBaselineType => 'Nieuw itemtype';

  @override
  String get editBaselineType => 'Itemtype bewerken';

  @override
  String get baselineTypeParents => 'Toegestane bovenliggende types';

  @override
  String get baselineTypeTopLevel => 'Mag op het hoogste niveau staan';

  @override
  String get baselineTypeCodeInvalid =>
      'De code moet uit kleine letters, cijfers en underscores bestaan, met een letter beginnen en maximaal 64 tekens hebben.';

  @override
  String get baselineTypeCodeReserved =>
      'De code product is gereserveerd voor de productkenmerken; kies een andere code.';

  @override
  String get baselineTypeNameRequired => 'Een naam is verplicht.';

  @override
  String get baselineTypePlacement =>
      'Kies minstens één bovenliggend type of sta het hoogste niveau toe, anders kunnen items van dit type nooit geplaatst worden.';

  @override
  String baselineTypeDeleteConfirm(String code) {
    return 'Type $code verwijderen? Is het in gebruik, deactiveer het dan.';
  }

  @override
  String get baselineTypeDeleted => 'Itemtype verwijderd.';

  @override
  String get attrScopeProduct => 'Product';

  @override
  String get matchesTitle => 'Productmatches';

  @override
  String get matchesEmpty => 'Geen producten om te tonen.';

  @override
  String matchesShowing(int shown, int total) {
    return '$shown van $total producten getoond';
  }

  @override
  String get matchesSuggest => 'Producten voorstellen';

  @override
  String matchesForItem(String name) {
    return 'Producten voor $name';
  }

  @override
  String get matchesSuitable => 'Geschikt';

  @override
  String get matchesUnknown => 'Onbekend';

  @override
  String get matchesUnsuitable => 'Niet geschikt';

  @override
  String get matchesNoReason => 'Kon niet worden beoordeeld.';

  @override
  String baselineUnknownSet(String label) {
    return '$label: onbekend — invullen';
  }

  @override
  String get baselineImportTower => 'Importeren uit torenconfigurator';

  @override
  String get baselineImportTitle => 'Voorbeeld van de import';

  @override
  String baselineImportCreates(int groups, int bells, int dials) {
    return 'Maakt $groups klokkengroep(en), $bells klok(ken) en $dials wijzerplaat/-platen aan.';
  }

  @override
  String baselineImportReplaces(int count) {
    return 'Dit vervangt $count item(s) van een eerdere import van dezelfde bron; met de hand ingevoerde items blijven behouden.';
  }

  @override
  String get baselineImportFresh =>
      'Er is geen eerdere import om te vervangen.';

  @override
  String get baselineImportWarnings => 'Waarschuwingen';

  @override
  String baselineImportWarning(String bell, String field, String message) {
    return '$bell, $field: $message';
  }

  @override
  String get baselineImportUnmapped =>
      'Niet gekoppelde velden (bewaard bij het geïmporteerde item)';

  @override
  String baselineImportUnmappedRow(String field, int count) {
    return '$field ($count)';
  }

  @override
  String get baselineImportConfirm => 'Importeren';

  @override
  String get baselineImportDone => 'Uitgangssituatie geïmporteerd.';

  @override
  String get baselineImportBadFile => 'Dit bestand is geen geldige JSON.';

  @override
  String get baselineImportReadFailed => 'Het bestand kon niet worden gelezen.';

  @override
  String get baselineImported => 'geïmporteerd';

  @override
  String get plTitle => 'Prijslijsten';

  @override
  String get plNew => 'Nieuwe prijslijst';

  @override
  String get plEdit => 'Prijslijst bewerken';

  @override
  String get plNone => 'Nog geen prijslijsten.';

  @override
  String plDeleteConfirm(String code) {
    return 'Prijslijst $code met alle groepen en producten erin verwijderen? De producten en prijzen zelf blijven ongewijzigd.';
  }

  @override
  String get plDeleted => 'Prijslijst verwijderd';

  @override
  String get plShowLogo => 'Bedrijfslogo afdrukken';

  @override
  String get plImportSettings => 'Import';

  @override
  String get plImportSettingsHelp =>
      'Hoe een import van prijslijstartikelen posities en groepstitels leest.';

  @override
  String get plImportLevels => 'Groepsniveaus in een positie';

  @override
  String get plImportTitles => 'Als rijen een groep verschillende titels geven';

  @override
  String get plImportTitlesLowest => 'De rij met de laagste positie wint';

  @override
  String get plImportTitlesFirst => 'De eerste rij van het bestand wint';

  @override
  String get plImportTitlesError => 'Een fout melden';

  @override
  String get plImportShort => 'Een positie met minder groepsniveaus';

  @override
  String get plImportShortShallower =>
      'Het artikel in de genoemde groep plaatsen';

  @override
  String get plImportShortError => 'Een fout melden';

  @override
  String plProductCount(int count) {
    return '$count producten';
  }

  @override
  String get plOpen => 'Opmaak bewerken';

  @override
  String get plBack => 'Prijslijsten';

  @override
  String get plGroups => 'Groepen';

  @override
  String get plAddGroup => 'Groep toevoegen';

  @override
  String get plAddSubgroup => 'Subgroep toevoegen';

  @override
  String get plGroupTitle => 'Titel van de groep';

  @override
  String get plGroupTitleRequired => 'Geef een titel in minstens één taal.';

  @override
  String get plPageBreak => 'Nieuwe pagina voor deze groep';

  @override
  String get plShowTitle => 'Titel afdrukken';

  @override
  String get plGapMm => 'Witruimte (mm)';

  @override
  String get plGapInvalid => 'De witruimte moet een getal van 0 tot 50 zijn.';

  @override
  String get plIndent => 'Subgroep maken van de groep erboven';

  @override
  String get plOutdent => 'Een niveau hoger plaatsen';

  @override
  String get plDepthMax =>
      'Groepen kunnen maximaal vier niveaus diep genest worden.';

  @override
  String plDeleteGroupConfirm(String title) {
    return 'Groep \"$title\" verwijderen? Alleen lege groepen kunnen verwijderd worden.';
  }

  @override
  String get plNoGroups => 'Voeg eerst een groep toe en daarna producten.';

  @override
  String get plTitleHidden => 'titel niet afgedrukt';

  @override
  String get plItems => 'Producten';

  @override
  String get plAddProduct => 'Product toevoegen';

  @override
  String get plSortKey => 'Sorteersleutel';

  @override
  String get plSortKeyInvalid =>
      'Gebruik cijfers en letters gescheiden door punten, bv. 2.10.3.';

  @override
  String get plGroup => 'Groep';

  @override
  String get plPriceOnRequest => 'Prijs op aanvraag';

  @override
  String get plNet => 'Netto';

  @override
  String get plIndicative => 'Indicatief';

  @override
  String get plHidden => 'Verborgen';

  @override
  String get plDescriptionOverride => 'Omschrijving (vervangt de productnaam)';

  @override
  String get plNoItems => 'Nog geen producten in deze lijst.';

  @override
  String get plNotPrintedNote =>
      'Verborgen producten en producten zonder zoneprijs die niet \"prijs op aanvraag\" zijn, worden niet afgedrukt.';

  @override
  String get plNotPrinted => 'niet afgedrukt';

  @override
  String get plGenerate => 'Genereren';

  @override
  String get plGeneratePdf => 'PDF';

  @override
  String get plGenerateXlsx => 'Excel';

  @override
  String get adminCompany => 'Bedrijf';

  @override
  String get logoTitle => 'Bedrijfslogo';

  @override
  String get logoHint =>
      'PNG, JPEG of SVG, maximaal 512 KB. Wordt afgedrukt in de hoofding van prijslijsten.';

  @override
  String get logoNone => 'Geen logo opgeladen.';

  @override
  String get logoChoose => 'Bestand kiezen';

  @override
  String get logoRemove => 'Logo verwijderen';

  @override
  String get logoRemoveConfirm => 'Het bedrijfslogo verwijderen?';

  @override
  String get logoTooBig => 'Het bestand is groter dan 512 KB.';

  @override
  String get logoBadType =>
      'Alleen PNG-, JPEG- of SVG-bestanden zijn toegelaten.';

  @override
  String get logoSaved => 'Logo bewaard';

  @override
  String get logoRemoved => 'Logo verwijderd';

  @override
  String get open => 'Openen';

  @override
  String fileSavedTo(String path) {
    return 'Bewaard in $path';
  }

  @override
  String get plZones => 'Zones en talen';

  @override
  String get plZonesHint =>
      'De prijslijst wordt voor deze zones gepubliceerd, in deze volgorde, elk in zijn eigen talen. De eerste taal van een zone is de standaardtaal.';

  @override
  String get plNoZones =>
      'Nog geen zones. Voeg een zone toe om bestanden te kunnen genereren.';

  @override
  String get plAddZone => 'Zone toevoegen';

  @override
  String get plExports => 'Exportprofielen';

  @override
  String get plExportsHint =>
      'Elk profiel geeft één bestand per zone en taal, met de gekozen hoofdstukken. De volledige lijst wordt altijd ook gegenereerd.';

  @override
  String get plNoExports => 'Nog geen exportprofielen.';

  @override
  String get plAddExport => 'Profiel toevoegen';

  @override
  String get plEditExport => 'Exportprofiel bewerken';

  @override
  String get plPerChapter => 'Eén profiel per hoofdstuk';

  @override
  String get plPerLevelTitle => 'Eén profiel per niveau';

  @override
  String get plPerLevelHint =>
      'Kies het niveau van de groepen die elk een profiel krijgen (niveau 1 = bovenste niveau). Groepen die al een eigen profiel hebben, worden overgeslagen.';

  @override
  String plLevelN(int n) {
    return 'Niveau $n';
  }

  @override
  String get plWholeList => 'Volledige lijst';

  @override
  String plExportDeleteConfirm(String name) {
    return 'Exportprofiel \"$name\" verwijderen?';
  }

  @override
  String get plExportCodeLength => 'De code mag maximaal 32 tekens hebben.';

  @override
  String get plChapters => 'Hoofdstukken';

  @override
  String get plChaptersHint =>
      'Vink de groepen aan die in dit bestand komen, op elk niveau. Alles onder een aangevinkte groep wordt automatisch meegenomen. Niets aangevinkt betekent de volledige lijst.';

  @override
  String get plFileName => 'Sjabloon voor bestandsnaam (optioneel)';

  @override
  String plFileNameHint(String placeholders) {
    return 'Plaatshouders: $placeholders. Zonder sjabloon wordt de profielnaam gebruikt.';
  }

  @override
  String get plGroupInUseTitle => 'Groep is in gebruik';

  @override
  String plGenSummary(int written, int total) {
    return '$written van $total bestanden opgeslagen';
  }

  @override
  String plGenTargetFolder(String folder) {
    return 'Map: $folder';
  }

  @override
  String get plGenSentToBrowser =>
      'De bestanden werden aan de browser of het deelmenu doorgegeven.';

  @override
  String get plGenDownloads => 'Map: Downloads';

  @override
  String get plGenChooseFolder => 'Map kiezen';

  @override
  String get plGenNothing =>
      'Niets te genereren: voeg eerst zones en hoofdstukken toe.';

  @override
  String plGenProgress(int current, int total, String file) {
    return 'Bestand $current van $total: $file';
  }

  @override
  String get plGenOpenFolder => 'Map openen';

  @override
  String get plGenBack => 'Terug naar het plan';

  @override
  String get vatRegimeDomesticReverseCharge =>
      'Medecontractant (werken in onroerende staat)';

  @override
  String get vatRegimeOverride => 'BTW-regime overschrijven';

  @override
  String get vatRegimeAuto => 'Automatisch (standaard)';

  @override
  String get domesticReverseChargeNotice =>
      'BTW verlegd — werken in onroerende staat';

  @override
  String get buildingConstructionYear => 'Bouwjaar gebouw';

  @override
  String get buildingConstructionYearHint =>
      'Optioneel (800–2200) voor renovatie-BTW';

  @override
  String get buildingConstructionYearError =>
      'Geef een jaartal tussen 800 en 2200 in';

  @override
  String get vatCategory => 'BTW-categorie';

  @override
  String get vatCategoryStandard => 'Standaard';

  @override
  String get vatCategoryIntermediate => 'Tussentarief';

  @override
  String get vatCategoryReduced => 'Verlaagd';

  @override
  String get vatCategoryZero => 'Nultarief';

  @override
  String get vatCategoryConstruction => 'Bouw (renovatie)';

  @override
  String get vatRateOverride => 'Afwijkend BTW-percentage (%)';

  @override
  String get vatRateOverrideHint =>
      'Laat leeg om het standaardtarief van het bedrijfsland te gebruiken';

  @override
  String get adminVatRates => 'BTW-tarieven';

  @override
  String get vatRatesTitle => 'BTW-tarieven per land';

  @override
  String get vatRateAdd => 'BTW-tarief toevoegen';

  @override
  String get vatRateEdit => 'BTW-tarief bewerken';

  @override
  String get vatRateCountry => 'Landcode';

  @override
  String get vatRateCategory => 'Categorie';

  @override
  String get vatRatePercent => 'Tarief (%)';

  @override
  String get vatRateMinBuildingAge => 'Min. ouderdom gebouw (jaar)';

  @override
  String get vatRateStartDate => 'Startdatum (JJJJ-MM-DD)';

  @override
  String get vatRateEndDate => 'Einddatum (optioneel)';

  @override
  String get vatRateNotes => 'Opmerkingen';

  @override
  String get vatRateClosePrevious => 'Vorige open regel automatisch afsluiten';

  @override
  String get vatRateOverlapError =>
      'Datums overlappen met een bestaande regel voor dit land en deze categorie';

  @override
  String vatRateDeleteConfirm(String country, String category) {
    return 'BTW-regel voor $country ($category) verwijderen?';
  }

  @override
  String get vatRateOngoing => 'Lopend';

  @override
  String get reloadRecord => 'Herladen';

  @override
  String recordUpdatedBy(String name) {
    return 'Bijgewerkt door $name. Herlaad om de laatste wijzigingen te zien.';
  }

  @override
  String get recordConflictMessage =>
      'Iemand anders heeft wijzigingen aan dit record opgeslagen. Herlaad om die wijzigingen te zien voordat u opnieuw opslaat.';

  @override
  String ticketLiveChange(String kind, String name) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'note': '$name heeft een bericht toegevoegd.',
      'escalated': '$name heeft dit ticket geëscaleerd.',
      'delegated': '$name heeft dit ticket overgedragen.',
      'tag': '$name heeft de labels gewijzigd.',
      'timeEntry': '$name heeft tijd geboekt.',
      'merge': '$name heeft tickets samengevoegd.',
      'split': '$name heeft dit ticket gesplitst.',
      'attachment': '$name heeft een bijlage toegevoegd.',
      'checklist': '$name heeft de checklist gewijzigd.',
      'links': '$name heeft de gekoppelde tickets gewijzigd.',
      'other': '$name heeft dit ticket gewijzigd.',
    });
    return '$_temp0';
  }

  @override
  String ticketLiveUnsaved(String name) {
    return '$name heeft dit ticket gewijzigd terwijl u niet-opgeslagen wijzigingen hebt. Vergelijk voordat u opslaat.';
  }

  @override
  String ticketLiveMerged(String name) {
    return '$name heeft dit ticket gewijzigd. Die wijzigingen zijn in uw formulier samengevoegd.';
  }

  @override
  String get ticketMergeSomeone => 'Iemand';

  @override
  String get linksTitle => 'Gekoppelde tickets';

  @override
  String get linksNone => 'Geen gekoppelde tickets.';

  @override
  String get linksAdd => 'Koppeling toevoegen…';

  @override
  String get linksAddAction => 'Koppelen';

  @override
  String get linksParent => 'Onderdeel van de bundel van';

  @override
  String get linksChildren => 'Bundel';

  @override
  String linksBundleProgress(int open, int total) {
    return '$open van $total nog open';
  }

  @override
  String get linksRelated => 'Gerelateerd';

  @override
  String get linksDuplicateOf => 'Duplicaat van';

  @override
  String get linksDuplicates => 'Duplicaten';

  @override
  String get linksMerged => 'Samengevoegd';

  @override
  String get linksRemove => 'Koppeling verwijderen';

  @override
  String get linksSearch => 'Tickets zoeken';

  @override
  String get linksNoMatches => 'Geen tickets gevonden.';

  @override
  String get linksRelationChild =>
      'Het andere ticket aan deze bundel toevoegen';

  @override
  String get linksRelationParent =>
      'Aansluiten bij de bundel van het andere ticket';

  @override
  String get linksRelationRelated => 'Gerelateerd aan het andere ticket';

  @override
  String get linksRelationDuplicateOf =>
      'Dit ticket is een duplicaat van het andere';

  @override
  String get linksRelationDuplicatedBy =>
      'Het andere ticket is een duplicaat van dit ticket';

  @override
  String get bundleFilter => 'Gebundelde tickets';

  @override
  String get bundleCloseTitle => 'Hoofdticket sluiten';

  @override
  String get bundleCloseHelp =>
      'Sluit alleen het hoofdticket of bekijk welke onderliggende tickets ook kunnen worden gesloten.';

  @override
  String get bundleCloseParentOnly => 'Alleen hoofdticket sluiten';

  @override
  String get bundleCloseSelected =>
      'Hoofdticket en geselecteerde tickets sluiten';

  @override
  String get bundleParentClosed => 'Hoofdticket gesloten.';

  @override
  String get bundleUpdate => 'Bundel bijwerken…';

  @override
  String get bundleUpdateTitle => 'De bundel bijwerken';

  @override
  String get bundleUpdateHelp =>
      'Stuur hetzelfde antwoord, dezelfde notitie of status naar elk ticket in de bundel. U ziet eerst wat er zou gebeuren; er verandert niets tot u toepast.';

  @override
  String get bundleActionReply => 'Klanten antwoorden';

  @override
  String get bundleActionNote => 'Interne notitie';

  @override
  String get bundleActionStatus => 'Status wijzigen';

  @override
  String get bundleStatusAfter => 'Status daarna';

  @override
  String get bundleStatusUnchanged => 'Ongewijzigd';

  @override
  String get bundlePreview => 'Voorbeeld';

  @override
  String get bundleEdit => 'Bewerken';

  @override
  String bundleApply(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Op $count tickets toepassen',
      one: 'Op 1 ticket toepassen',
    );
    return '$_temp0';
  }

  @override
  String bundleDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tickets bijgewerkt.',
      one: '1 ticket bijgewerkt.',
    );
    return '$_temp0';
  }

  @override
  String get bundleOutcomeWouldApply => 'Wordt bijgewerkt';

  @override
  String get bundleOutcomeApplied => 'Bijgewerkt';

  @override
  String get bundleOutcomeSkipped => 'Overgeslagen';

  @override
  String get bundleOutcomeFailed => 'Geweigerd';

  @override
  String bundleRecipient(String email) {
    return 'naar $email';
  }

  @override
  String get ticketMergeCompare => 'Vergelijken';

  @override
  String get ticketMergeTitle => 'Uw wijzigingen en die van de ander';

  @override
  String ticketMergeIntro(String name) {
    return '$name heeft wijzigingen opgeslagen in velden die u ook hebt bewerkt. Kies per veld welke waarde u behoudt.';
  }

  @override
  String get ticketMergeMine => 'Mijn waarde';

  @override
  String ticketMergeTheirs(String name) {
    return 'Waarde van $name';
  }

  @override
  String get ticketMergeApply => 'Toepassen';

  @override
  String get ticketMergeEmpty => '(leeg)';

  @override
  String ticketMergeTakenOver(String fields) {
    return 'Ook overgenomen uit hun wijziging: $fields';
  }

  @override
  String get checklistTitle => 'Checklist';

  @override
  String checklistProgress(int done, int total) {
    return '$done/$total';
  }

  @override
  String get checklistAddItem => 'Checklistpunt toevoegen';

  @override
  String get checklistApplyTemplate => 'Sjabloon toepassen';

  @override
  String get checklistNoTemplates => 'Geen checklistsjablonen beschikbaar';

  @override
  String get checklistEmpty => 'Nog geen checklistpunten';

  @override
  String get checklistTemplatesTitle => 'Checklistsjablonen';

  @override
  String get checklistTemplateNew => 'Nieuw checklistsjabloon';

  @override
  String get checklistTemplateName => 'Sjabloonnaam';

  @override
  String get checklistTemplateItemsHint => 'Punten (één per regel)';

  @override
  String get teamRequireChecklistDone =>
      'Checklist verplicht voltooien voor sluiten';

  @override
  String get ticketCloseBlockedChecklist =>
      'Voltooi alle checklistpunten voordat u dit ticket sluit';

  @override
  String get automationActionApplyChecklist => 'Checklist toepassen';

  @override
  String get automationTemplateLabel => 'Checklistsjabloon';

  @override
  String get answerUnavailable => 'Niet beschikbaar';

  @override
  String get themeMenu => 'Thema';

  @override
  String get themeSystem => 'Systeem';

  @override
  String get themeLight => 'Licht';

  @override
  String get themeDark => 'Donker';

  @override
  String get appSwitcherTitle => 'Toepassingen';

  @override
  String get appSwitcherTooltip => 'Van toepassing wisselen';

  @override
  String get breadcrumbLabel => 'Kruimelpad';

  @override
  String get appGroupSales => 'Verkoop';

  @override
  String get appGroupService => 'Service';

  @override
  String get appGroupOperations => 'Operatie';

  @override
  String get appGroupMasterData => 'Stamgegevens';

  @override
  String get appGroupBackOffice => 'Backoffice';

  @override
  String get appGroupInsight => 'Inzicht';

  @override
  String globalSearchTooltip(String shortcut) {
    return 'Zoeken ($shortcut)';
  }

  @override
  String get globalSearchHint => 'Zoek records en onderdelen';

  @override
  String get globalSearchGoTo => 'Ga naar';

  @override
  String get globalSearchStart =>
      'Typ om klanten, orders, tickets en meer te zoeken.';

  @override
  String globalSearchEmpty(String query) {
    return 'Geen resultaten voor \"$query\"';
  }

  @override
  String globalSearchFailed(String entity) {
    return '$entity kon niet worden doorzocht';
  }

  @override
  String get globalSearchSuppliers => 'Leveranciers';

  @override
  String get globalSearchSupplierInvoices => 'Leveranciersfacturen';

  @override
  String get notificationsTooltip => 'Meldingen';

  @override
  String get notificationsEmpty => 'Niets vraagt uw aandacht';

  @override
  String notificationsOverdueTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count achterstallige taken',
      one: '1 achterstallige taak',
    );
    return '$_temp0';
  }

  @override
  String notificationsOpenTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count openstaande taken',
      one: '1 openstaande taak',
    );
    return '$_temp0';
  }

  @override
  String notificationsTodosDueToday(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count vandaag te doen',
      one: '1 vandaag te doen',
    );
    return '$_temp0';
  }

  @override
  String get notificationsWorkerDown => 'De achtergronddienst ligt stil';

  @override
  String get notificationsWorkerNeverSeen =>
      'De achtergronddienst heeft zich nog nooit gemeld';

  @override
  String get notificationsWorkerSubtitle =>
      'E-mail wordt noch verzonden noch opgehaald';

  @override
  String get listColumns => 'Kolommen';

  @override
  String get listResetLayout => 'Indeling herstellen';

  @override
  String listSortBy(String column) {
    return 'Sorteren op $column';
  }

  @override
  String get listSortedAscending => 'oplopend gesorteerd';

  @override
  String get listSortedDescending => 'aflopend gesorteerd';

  @override
  String get listNotSorted => 'niet gesorteerd';

  @override
  String listResizeColumn(String column) {
    return 'Breedte van kolom $column aanpassen';
  }

  @override
  String get listSelectAll => 'Alle geladen rijen selecteren';

  @override
  String listSelectRow(String name) {
    return '$name selecteren';
  }

  @override
  String listSelectedCount(int count) {
    return '$count geselecteerd';
  }

  @override
  String get listClearSelection => 'Selectie wissen';

  @override
  String get listConfirm => 'Bevestigen';

  @override
  String get listFilters => 'Filters';

  @override
  String get listClearFilters => 'Filters wissen';

  @override
  String get listOr => 'of';

  @override
  String listRemoveFilter(String filter) {
    return 'Filter $filter verwijderen';
  }

  @override
  String listFiltersActive(int count) {
    return '$count actief';
  }

  @override
  String get listFavourites => 'Favorieten';

  @override
  String get listSaveFavourite => 'Huidige weergave als favoriet opslaan';

  @override
  String get listFavouriteName => 'Naam van de favoriet';

  @override
  String get listNoFavourites => 'Nog geen favorieten';

  @override
  String listDeleteFavourite(String name) {
    return 'Favoriet $name verwijderen';
  }

  @override
  String listApplyFavourite(String name) {
    return 'Favoriet $name toepassen';
  }

  @override
  String get formChooseFromList => 'Kies een item uit de lijst';

  @override
  String get formClearValue => 'Wissen';

  @override
  String formOpenRecord(String name) {
    return '$name openen';
  }

  @override
  String formStatusCurrent(String status) {
    return 'Status: $status';
  }

  @override
  String get formUnsavedChanges => 'Niet-opgeslagen wijzigingen';

  @override
  String get chatterTitle => 'Chatter';

  @override
  String get chatterNoteHint => 'Schrijf een notitie…';

  @override
  String get chatterPost => 'Plaatsen';

  @override
  String get chatterEmpty => 'Nog geen berichten.';

  @override
  String get chatterEdited => 'bewerkt';

  @override
  String get chatterEditNote => 'Bewerken';

  @override
  String get chatterDeleteNote => 'Verwijderen';

  @override
  String get chatterSaveNote => 'Opslaan';

  @override
  String get chatterLoadOlder => 'Oudere tonen';

  @override
  String get chatterFollow => 'Volgen';

  @override
  String get chatterFollowing => 'Volgend';

  @override
  String chatterFollowers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count volgers',
      one: '1 volger',
      zero: 'Geen volgers',
    );
    return '$_temp0';
  }

  @override
  String get chatterActivities => 'Activiteiten';

  @override
  String get chatterSchedule => 'Activiteit plannen';

  @override
  String get chatterKindTodo => 'Taak';

  @override
  String get chatterKindCall => 'Bellen';

  @override
  String get chatterKindEmail => 'E-mail';

  @override
  String get chatterKindMeeting => 'Vergadering';

  @override
  String get chatterSummary => 'Samenvatting';

  @override
  String get chatterAssignee => 'Toegewezen aan';

  @override
  String get chatterDueDate => 'Vervalt';

  @override
  String get chatterNote => 'Notitie';

  @override
  String get chatterMarkDone => 'Afronden';

  @override
  String get chatterDoneNote => 'Wat is ervan gekomen? (optioneel)';

  @override
  String get chatterOverdue => 'Te laat';

  @override
  String chatterDueOn(String date) {
    return 'Vervalt op $date';
  }

  @override
  String get chatterSystemActor => 'Systeem';

  @override
  String chatterChanged(String who, String field, String from, String to) {
    return '$who wijzigde $field: $from → $to';
  }

  @override
  String chatterActivityDone(String who, String kind, String summary) {
    return '$who rondde $kind af: $summary';
  }

  @override
  String get chatterFieldName => 'Naam';

  @override
  String get chatterFieldVatNumber => 'BTW-nummer';

  @override
  String get chatterFieldVatRegime => 'BTW-regime';

  @override
  String get chatterFieldEmail => 'E-mail';

  @override
  String get chatterFieldPhone => 'Telefoon';

  @override
  String get chatterFieldLanguage => 'Taal';

  @override
  String get chatterFieldActive => 'Actief';

  @override
  String get chatterFieldDiscount => 'Korting %';

  @override
  String get chatterFieldStatus => 'Status';

  @override
  String get chatterFieldStage => 'Fase';

  @override
  String get chatterFieldRevision => 'Revisie';

  @override
  String get chatterFieldOrderSent => 'Order verzonden';

  @override
  String get chatterFieldOrderConfirmed => 'Order bevestigd';

  @override
  String get chatterLoadFailed => 'De berichten konden niet geladen worden.';

  @override
  String get chatterRetry => 'Opnieuw proberen';

  @override
  String notificationsChatterUnread(int count, String label) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count nieuwe berichten bij $label',
      one: '1 nieuw bericht bij $label',
    );
    return '$_temp0';
  }

  @override
  String notificationsActivityDue(String kind, String summary) {
    return '$kind: $summary';
  }

  @override
  String get kanbanMoveTo => 'Verplaatsen naar…';

  @override
  String kanbanMoveToColumn(String column) {
    return 'Verplaats naar $column';
  }

  @override
  String get kanbanEmpty => 'Niets hier';

  @override
  String kanbanMore(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Toon nog $count',
      one: 'Toon nog 1',
    );
    return '$_temp0';
  }

  @override
  String get kanbanColumnFailed => 'Deze kolom kon niet geladen worden.';

  @override
  String kanbanAdd(String column) {
    return 'Toevoegen aan $column';
  }

  @override
  String get kanbanViewList => 'Lijst';

  @override
  String get kanbanViewBoard => 'Bord';

  @override
  String get kanbanLostCancelled =>
      'Teruggezet: voor een verloren kans is een reden nodig.';

  @override
  String get ticketsBoardCloseTitle => 'Dit ticket sluiten?';

  @override
  String ticketsBoardCloseBody(String number) {
    return 'Door $number te sluiten kan de klant een tevredenheidsenquête krijgen; dat kan niet ongedaan gemaakt worden.';
  }

  @override
  String get ticketsBoardClose => 'Ticket sluiten';

  @override
  String get documentLibrary => 'Documenten';

  @override
  String get documentNew => 'Nieuw document';

  @override
  String get documentTitle => 'Documenttitel';

  @override
  String get documentMemo => 'Technische nota';

  @override
  String get documentPresentation => 'Productpresentatie';

  @override
  String get documentKeywords => 'Trefwoorden (gescheiden door komma’s)';

  @override
  String get documentProductCodes => 'Productcodes (gescheiden door komma’s)';

  @override
  String get documentUpload => 'Pdf uploaden';

  @override
  String get documentPublish => 'Revisie publiceren';

  @override
  String get documentShareInHelpdesk => 'Toestaan in antwoorden aan klanten';

  @override
  String documentRevision(int revision) {
    return 'Revisie $revision';
  }

  @override
  String get documentDraft => 'Concept';

  @override
  String get documentDownload => 'Pdf downloaden';

  @override
  String get documentPreview => 'Pdf bekijken';

  @override
  String get attachFromDocuments => 'Bijvoegen uit Documenten';

  @override
  String get noLibraryPdfs => 'Geen gepubliceerde pdf’s gevonden.';

  @override
  String get libraryLanguageUnavailable =>
      'Geen pdf in de taal van het ticket. Kies een beschikbare taal.';

  @override
  String get mailMerge => 'Mailmerge';

  @override
  String get mergeRevision => 'Gepubliceerde revisie';

  @override
  String get mergeSavePreview => 'Opslaan en bekijken';

  @override
  String get mergePreviewStale => 'Sla op om het voorbeeld te vernieuwen.';

  @override
  String get mergeAudience => 'Ontvangers bekijken';

  @override
  String get mergeSelectContact => 'Kies een contact';

  @override
  String get mergeMissingAddress => 'E-mailadres ontbreekt';

  @override
  String get mergeMissingTranslation =>
      'Vertaling van onderwerp of bericht ontbreekt';

  @override
  String get mergeMissingPdf => 'Pdf in deze taal ontbreekt';

  @override
  String get mergeDuplicateAddress => 'Dubbel e-mailadres';

  @override
  String get mergeConfirm => 'Mailing bevestigen';

  @override
  String mergeConfirmBody(int count) {
    return 'Een e-mail klaarzetten voor elk van de $count geschikte ontvangers in dit overzicht?';
  }

  @override
  String get mergeQueue => 'Mailing klaarzetten';

  @override
  String get mergeHistory => 'Verzendgeschiedenis';

  @override
  String get mergeRefresh => 'Status vernieuwen';

  @override
  String get mergeQueued => 'In wachtrij';

  @override
  String get mergeSent => 'Verzonden';

  @override
  String get mergeFailed => 'Mislukt';

  @override
  String get mergeOptedOut => 'Uitgeschreven voor mailings';

  @override
  String get mergeOptOuts => 'Uitgeschreven adressen';

  @override
  String get mergeOptOutsHelp =>
      'Deze adressen krijgen geen mailings van dit bedrijf. Voeg een adres toe wanneer iemand vraagt geen mailings meer te krijgen; verwijder het alleen wanneer die persoon ze opnieuw wil ontvangen.';

  @override
  String get mergeOptOutsEmpty => 'Geen uitgeschreven adressen.';

  @override
  String get mergeOptOutViaLink => 'Via de uitschrijflink';

  @override
  String mergeOptOutViaStaff(String name) {
    return 'Toegevoegd door $name';
  }

  @override
  String get mergeUnsubscribeFooter =>
      'Elke e-mail eindigt met een uitschrijflink in de taal van de ontvanger.';

  @override
  String get unsubscribeTitle => 'Uitschrijven voor mailings';

  @override
  String unsubscribeQuestion(String company, String email) {
    return 'Wilt u geen mailings van $company meer ontvangen op $email?';
  }

  @override
  String get unsubscribeAction => 'Uitschrijven';

  @override
  String get unsubscribeDone =>
      'U bent uitgeschreven. U ontvangt deze mailings niet meer.';

  @override
  String get unsubscribeAlready => 'Dit adres is al uitgeschreven.';

  @override
  String get unsubscribeInvalid => 'Deze uitschrijflink is niet geldig.';

  @override
  String get productMedia => 'Foto\'s en video\'s';

  @override
  String get addPictureOrVideo => 'Foto\'s of video\'s toevoegen';

  @override
  String get noMedia => 'Nog geen foto\'s of video\'s.';

  @override
  String get makeDefault => 'Standaard maken';

  @override
  String get defaultMedia => 'Standaard';

  @override
  String get tutAttributesTitle => 'Aangepaste producteigenschappen';

  @override
  String get tutAttributesSummary =>
      'Definieer bedrijfsspecifieke productattributen in Beheer en vul ze in op een product.';

  @override
  String get tutAttributesNeedsTitle => 'Tutorialcontroller vereist';

  @override
  String get tutAttributesNeedsBody =>
      'Dit hoofdstuk legt technische eigenschappen vast op PLC-BASE (Standaard PLC). Maak PLC-BASE aan in Hoofdstuk 2 (PLC’s, parallelle licenties & netwerk) of gebruik Hulp om hem nu aan te maken.';

  @override
  String get tutAttributesIntroTitle => 'Waarom generieke producteigenschappen';

  @override
  String get tutAttributesIntroBody =>
      'Elk bedrijf heeft eigenschappen die specifiek zijn voor zijn productlijnen—zoals het aantal relais, FETs, digitale ingangen of 4-20 mA analoge ingangen, RS-485-poorten, I2C-bus of gelicentieerde uitgangen—die voor andere bedrijven niet relevant zijn. Een beheerder definieert ze eenmalig onder Beheer → Kenmerken, waarna ze direct op elk product verschijnen.';

  @override
  String get tutAttributesOpenAdminTitle => 'Open Beheer → Kenmerken';

  @override
  String get tutAttributesOpenAdminBody =>
      'Open Beheer in de navigatiebalk en kies het tabblad Kenmerken.';

  @override
  String get tutAttributesRelaysTitle => 'Definieer het aantal relais';

  @override
  String get tutAttributesRelaysBody =>
      'Klik op Nieuw kenmerk en maak een Getal-eigenschap aan met sleutel relay_count, label Relays, type Getal en bereik Product.';

  @override
  String get tutAttributesRelaysHint =>
      'Sleutels gebruiken snake_case (kleine letters, cijfers en underscores) zodat configurators en matchregels ernaar kunnen verwijzen.';

  @override
  String get tutAttributesFetsTitle => 'Definieer het aantal FETs';

  @override
  String get tutAttributesFetsBody =>
      'Klik op Nieuw kenmerk en maak een Getal-eigenschap aan met sleutel fet_count, label FETs, type Getal en bereik Product.';

  @override
  String get tutAttributesDigitalInputsTitle =>
      'Definieer de digitale ingangen';

  @override
  String get tutAttributesDigitalInputsBody =>
      'Klik op Nieuw kenmerk en maak een Getal-eigenschap aan met sleutel digital_inputs, label Digital inputs, type Getal en bereik Product.';

  @override
  String get tutAttributesOpenControllerTitle => 'Open het product Controller';

  @override
  String get tutAttributesOpenControllerBody =>
      'Open Producten en selecteer PLC-BASE (Controller).';

  @override
  String get tutAttributesSuitabilityTabTitle =>
      'Open het tabblad Geschiktheid';

  @override
  String get tutAttributesSuitabilityTabBody =>
      'Ga naar het tabblad Geschiktheid. Alle actieve productattributen uit Beheer verschijnen hier als getypeerde invoervelden.';

  @override
  String get tutAttributesFillPropertiesTitle =>
      'Vul de eigenschappen van de controller in';

  @override
  String get tutAttributesFillPropertiesBody =>
      'Vul de velden in voor de sleutels relay_count = 4, fet_count = 6, digital_inputs = 8 en analog_4_20ma_inputs = 2, rs485_ports = 2, i2c_bus = Ja, licensed_outputs_tier = 10 (als een weergegeven label afwijkt, gebruik het bestaande veld met die sleutel), en klik op Opslaan.';

  @override
  String get tutAttributesFillPropertiesHint =>
      'Laat velden leeg als een eigenschap niet van toepassing is op een product; alleen ingevulde waarden worden opgeslagen.';

  @override
  String get tutAttributesDoneTitle =>
      'Bedrijfsspecifieke eigenschappen opgeslagen';

  @override
  String get tutAttributesDoneBody =>
      'PLC-BASE bevat nu getypeerde, gevalideerde eigenschappen voor uw productlijn. Configurators en CRM-matchregels kunnen ze direct gebruiken zonder het databaseschema te wijzigen.';

  @override
  String get tutDeliveringTitle => 'Leveren en factureren';

  @override
  String get tutDeliveringSummary =>
      'Hoeden: magazijn en boekhouding. Reserveer de transportbanden, verzend ze naar Brightwheel en factureer wat verzonden is.';

  @override
  String get tutDeliveringNeedsTitle => 'Eerst hoofdstuk 12';

  @override
  String get tutDeliveringNeedsBody =>
      'Dit hoofdstuk heeft de order van Brightwheel uit hoofdstuk 12 nodig, met klantreferentie TUT-PO-1 en volledig geproduceerd, en vond ze niet. Rond eerst hoofdstuk 12 af.';

  @override
  String get tutDeliveringOpenOrderTitle =>
      'Terug naar de order van Brightwheel';

  @override
  String get tutDeliveringOpenOrderBody =>
      'Tien transportbanden zijn gebouwd en staan klaar in het magazijn. Open de order: de status zegt dat ze klaar is voor verzending.';

  @override
  String get tutDeliveringReserveTitle => 'Reserveer de voorraad';

  @override
  String get tutDeliveringReserveBody =>
      'Bij Voorraadbeschikbaarheid zie je wat er ligt en wat nog vrij is. Druk op Reserveren: vanaf nu worden deze tien transportbanden voor Brightwheel bewaard en kan niemand ze nog aan een andere klant beloven.';

  @override
  String get tutDeliveringReserveHint =>
      'Een levering stelt voor wat voor de order gereserveerd is. Zonder reservering is de pickinglijst leeg.';

  @override
  String get tutDeliveringPlanTitle => 'Plan de levering';

  @override
  String get tutDeliveringPlanBody =>
      'Druk bij Leveringen op Nieuwe levering. Er opent een leverbon met het adres van de klant en een pickinglijst: wat je pakt, hoeveel, en van welke locatie.';

  @override
  String get tutDeliveringShipTitle => 'Verzend ze';

  @override
  String get tutDeliveringShipBody =>
      'Controleer de pickinglijst en druk op Verzenden. De transportbanden gaan uit de voorraad, de reservering is opgebruikt en de order wordt verzonden.';

  @override
  String get tutDeliveringShipHint =>
      'Een vervoerder en een trackingnummer zijn niet verplicht. Een fout in het aantal verbeter je hier, voordat je verzendt.';

  @override
  String get tutDeliveringTurnoverTitle => 'Eén vraag voor de eerste factuur';

  @override
  String get tutDeliveringTurnoverBody =>
      'Klanten kunnen korting krijgen op wat ze in een jaar kopen. Daarom moet elk product zeggen of het meetelt. Open CONV-BELT-1M, druk op Bewerken, zet Telt mee voor de omzetkorting op Ja en sla op.';

  @override
  String get tutDeliveringTurnoverHint =>
      'Je stelt dit één keer per product in. Een factuur met een product waarvoor het niet is ingesteld, kan niet worden geboekt.';

  @override
  String get tutDeliveringDraftTitle => 'Maak de factuur in concept';

  @override
  String get tutDeliveringDraftBody =>
      'Kies in Financiën Klantfacturen en druk op Nieuwe klantfactuur. Kies de verzonden levering van Brightwheel en druk op Concept opslaan. De regels en prijzen komen uit de levering en de order.';

  @override
  String get tutDeliveringDraftHint =>
      'Typ Brightwheel in het vak Verzonden levering om ze te vinden. Je factureert wat verzonden is, niet wat besteld is.';

  @override
  String get tutDeliveringPostTitle => 'Boek de factuur';

  @override
  String get tutDeliveringPostBody =>
      'Open het concept in de lijst, controleer het en druk op Document boeken. De factuur krijgt haar nummer en een mededeling bij betaling: die zet de klant op de betaling, en je hebt ze nodig in hoofdstuk 17.';

  @override
  String get tutDeliveringPostHint =>
      'Een geboekte factuur kan niet meer gewijzigd worden. Een fout corrigeer je met een creditnota.';

  @override
  String get tutDeliveringDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutDeliveringDoneBody =>
      'Reserveren houdt de goederen vast voor één klant, een levering haalt ze uit de voorraad, en de factuur volgt wat verzonden is. Volgende stap: de boekhouding starten.';

  @override
  String get tutBooksTitle => 'De boekhouding starten';

  @override
  String get tutBooksSummary =>
      'Hoed: boekhouding. Zet een rekeningschema klaar, laat documenten vanzelf boeken en lees de boeking van je factuur.';

  @override
  String get tutBooksNeedsTitle => 'Eerst hoofdstuk 15';

  @override
  String get tutBooksNeedsBody =>
      'Dit hoofdstuk heeft de geboekte factuur aan Brightwheel uit hoofdstuk 15 nodig en vond ze niet. Rond eerst hoofdstuk 15 af.';

  @override
  String get tutBooksOpenTitle => 'Open Boekhouding';

  @override
  String get tutBooksOpenBody =>
      'Je hebt gekocht, geproduceerd, verzonden en gefactureerd. Het grootboek zet dat allemaal om in euro\'s. Het is nog leeg: open Boekhouding, onder Backoffice.';

  @override
  String get tutBooksSetupTitle => 'Zet de rekeningen klaar';

  @override
  String get tutBooksSetupBody =>
      'Kies Boeken en druk op Boekhouding instellen. Je krijgt een rekeningschema, de dagboeken en voor elk soort verrichting de rekening waarop ze terechtkomt.';

  @override
  String get tutBooksSetupHint =>
      'Dit is een algemene start. Laat in je eigen bedrijf je boekhouder de rekeningen nakijken voordat je ze gebruikt.';

  @override
  String get tutBooksAutomaticTitle => 'Laat documenten vanzelf boeken';

  @override
  String get tutBooksAutomaticBody =>
      'Zet Automatisch boeken aan. Vanaf nu maakt een factuur, een goederenontvangst of een levering zelf haar boeking, en hoeft niemand ze over te typen.';

  @override
  String get tutBooksEarlierTitle => 'Boek wat er al was';

  @override
  String get tutBooksEarlierBody =>
      'De documenten van de vorige hoofdstukken staan nog niet in de boeken. Druk bij Eerdere documenten boeken op Boeken. Je ziet eerst wat er geboekt zou worden; druk nog eens op Boeken om het te doen.';

  @override
  String get tutBooksEarlierHint =>
      'Elk document wordt op zijn eigen datum geboekt. Een concept of een betwiste factuur blijft erbuiten.';

  @override
  String get tutBooksEntryTitle => 'Open de boeking van je factuur';

  @override
  String get tutBooksEntryBody =>
      'Kies Boekingen. Daar staan ze: de goederenontvangsten, de leveranciersfactuur, de levering en je klantfactuur. Open die van het verkoopdagboek, waarvan het nummer met SAL begint.';

  @override
  String get tutBooksEntryHint =>
      'De eerste letters zijn het dagboek: PUR voor aankopen, SAL voor verkopen, STK voor voorraad.';

  @override
  String get tutBooksReadTitle => 'Lees de boeking';

  @override
  String get tutBooksReadBody =>
      'Elke boeking heeft twee kanten die gelijk zijn. Hier zegt debet dat Brightwheel je het geld verschuldigd is, en credit dat je het met een verkoop hebt verdiend. Met een verschil kun je een boeking niet maken. Druk op Volgende.';

  @override
  String get tutBooksDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutBooksDoneBody =>
      'De instelling geeft je de rekeningen, automatisch boeken houdt de boeken bij terwijl anderen hun werk doen, en elke boeking leidt terug naar haar document. Volgende stap: betaald worden.';

  @override
  String get tutBankTitle => 'Betaald worden';

  @override
  String get tutBankSummary =>
      'Hoed: boekhouding. Voeg je bankrekening toe, ontvang een afschrift en koppel de betaling aan de factuur.';

  @override
  String get tutBankNeedsTitle => 'Eerst hoofdstuk 16';

  @override
  String get tutBankNeedsBody =>
      'Dit hoofdstuk heeft de factuur aan Brightwheel in de boeken nodig, en ze staat er (nog) niet in. Rond eerst hoofdstuk 16 af.';

  @override
  String get tutBankAccountTitle => 'Voeg je bankrekening toe';

  @override
  String get tutBankAccountBody =>
      'Kies in Boekhouding Bank en druk op Bankrekeningen, daarna op Nieuwe bankrekening. Typ IBAN BE68 5390 0754 7034 en sla op. Het bankdagboek is al ingevuld.';

  @override
  String get tutBankAccountHint =>
      'Dit is een voorbeeldnummer. Een afschrift van een rekening die je niet hebt toegevoegd, wordt geweigerd.';

  @override
  String get tutBankStatementTitle => 'De bank stuurt een afschrift';

  @override
  String get tutBankStatementBody =>
      'Sluit het venster met de rekeningen. Normaal download je een afschrift bij je bank (CODA of CAMT.053) en druk je op Afschrift importeren. Hier doet de knop hieronder het voor je: Brightwheel heeft betaald.';

  @override
  String get tutBankStatementAction => 'Bankafschrift simuleren';

  @override
  String get tutBankConfirmTitle => 'Bevestig de koppeling';

  @override
  String get tutBankConfirmBody =>
      'Open het afschrift onder Bank. De betaling draagt de mededeling van je factuur en precies het juiste bedrag, dus TradoCraft weet zeker waarvoor ze is. Druk op 1 zekere bevestigen.';

  @override
  String get tutBankConfirmHint =>
      'Er wordt niets geboekt voordat iemand het bevestigt. Ontbreekt de mededeling, dan wijs je de betaling zelf toe.';

  @override
  String get tutBankPaidTitle => 'De factuur is betaald';

  @override
  String get tutBankPaidBody =>
      'Bekijk in Financiën opnieuw Klantfacturen. Bij de factuur van Brightwheel staat nu betaald. Niemand heeft dat met de hand ingesteld: het volgt uit de betaling. Druk op Volgende.';

  @override
  String get tutBankDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutBankDoneBody =>
      'De mededeling op de factuur komt terug op het afschrift, en zo vinden die twee elkaar. Van Maya\'s eerste e-mail tot het geld op de bank heb je één order helemaal gevolgd. Hierna: leveranciers betalen.';

  @override
  String get tutPayingTitle => 'Leveranciers betalen';

  @override
  String get tutPayingSummary =>
      'Hoed: boekhouding. Leg de bankrekening van je leverancier vast, laat ze nakijken en bereid een betaalronde voor met de facturen die vervallen.';

  @override
  String get tutPayingNeedsTitle => 'Eerst hoofdstukken 7 en 16';

  @override
  String get tutPayingNeedsBody =>
      'Dit hoofdstuk heeft de goedgekeurde factuur TUT-INV-001 van Voltaic Drives in de boeken nodig, en ze staat er (nog) niet in. Rond eerst hoofdstukken 7 en 16 af.';

  @override
  String get tutPayingAccountTitle => 'Waar gaat het geld naartoe?';

  @override
  String get tutPayingAccountBody =>
      'Je moet Voltaic Drives nog betalen voor de onderdelen. Kies in Financiën Bankrekeningen van leveranciers en druk op Bankrekening toevoegen. Zoek Voltaic, typ de IBAN DE89 3704 0044 0532 0130 00 en bewaar.';

  @override
  String get tutPayingAccountHint =>
      'Dit is een voorbeeldnummer. Neem een nieuw rekeningnummer nooit zomaar over uit een e-mail: precies zo werken valse facturen.';

  @override
  String get tutPayingAloneTitle => 'Met twee, of alleen';

  @override
  String get tutPayingAloneBody =>
      'De rekening wacht nu op bevestiging. Normaal doet een collega dat: wie een rekening invoert, kan ze niet zelf bevestigen. Hier ben je alleen. Kies dus Instellingen in Financiën, zet Eén persoon mag alleen betalen aan en bewaar.';

  @override
  String get tutPayingAloneHint =>
      'Dit is alleen voor een bedrijf met één persoon in financiën. Zijn jullie met twee, laat het dan uit: het beschermt het bedrijf, en jullie allebei.';

  @override
  String get tutPayingCheckTitle => 'Bevestig de rekening';

  @override
  String get tutPayingCheckBody =>
      'Ga terug naar Bankrekeningen van leveranciers en druk op Bevestigen bij Voltaic Drives. Vergelijk het nummer in je eigen bedrijf eerst met een andere bron, bijvoorbeeld door te bellen naar een telefoonnummer dat je al had.';

  @override
  String get tutPayingPrepareTitle => 'Bereid de betaalronde voor';

  @override
  String get tutPayingPrepareBody =>
      'Kies Betaalrondes en druk op Nieuwe betaalronde. De factuur van Voltaic vervalt 30 dagen na haar datum. Zet Facturen vervallen tegen dus op een dag over meer dan een maand. Druk dan op Voorbereiden.';

  @override
  String get tutPayingPrepareHint =>
      'Elke goedgekeurde factuur die tegen die dag vervalt, komt erin, min de creditnota\'s, met één overschrijving per leverancier. De betwiste factuur TUT-INV-002 blijft erbuiten. Geen rekening om van te betalen? Voeg ze eerst toe in hoofdstuk 17.';

  @override
  String get tutPayingApproveTitle => 'Keur de betaalronde goed';

  @override
  String get tutPayingApproveBody =>
      'Bekijk de leverancier, de rekening en het bedrag, en druk op Goedkeuren. Ook dit is normaal het werk van een tweede persoon.';

  @override
  String get tutPayingFileTitle => 'Het bestand voor de bank';

  @override
  String get tutPayingFileBody =>
      'In je eigen bedrijf druk je nu op Bestand maken en laad je dat bestand op bij je bank. Eén bestand betaalt alle leveranciers tegelijk. Dit is een oefenomgeving, en daar weigert TradoCraft het te maken, zodat een oefening nooit bij een bank kan terechtkomen. Druk op Volgende.';

  @override
  String get tutPayingFileHint =>
      'Als de bank betaald heeft, staat de betaalronde als één bedrag op je afschrift. Bevestig het, en alle facturen ervan zijn betaald.';

  @override
  String get tutPayingStateTitle => 'De factuur is in betaling';

  @override
  String get tutPayingStateBody =>
      'Kies Inkoopfacturen. Bij TUT-INV-001 staat nu In betaling, dus een tweede betaalronde kan ze niet nog eens betalen. Er staat betaald zodra je de betaling op het bankafschrift bevestigt. Druk op Volgende.';

  @override
  String get tutPayingDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutPayingDoneBody =>
      'De ene voert een rekening in, de andere bevestigt ze. De ene bereidt een betaalronde voor, de andere keurt ze goed. Zo betaal je veel facturen tegelijk, en alleen de juiste. Hierna: de cijfers lezen.';

  @override
  String get tutFiguresTitle => 'De cijfers lezen';

  @override
  String get tutFiguresSummary =>
      'Hoed: zaakvoerder. Bekijk wat je verdiend hebt, wat er achter een bedrag zit, wat je bezit en verschuldigd bent, en waar het geld naartoe ging.';

  @override
  String get tutFiguresNeedsTitle => 'Eerst hoofdstuk 16';

  @override
  String get tutFiguresNeedsBody =>
      'Dit hoofdstuk leest de boeken, en er staat (nog) geen klantfactuur in. Rond eerst hoofdstuk 16 af.';

  @override
  String get tutFiguresProfitTitle => 'Hebben we iets verdiend?';

  @override
  String get tutFiguresProfitBody =>
      'Kies in Boekhouding Financiële rapporten. De Resultatenrekening zie je als eerste.';

  @override
  String get tutFiguresMarginTitle => 'Lees van boven naar beneden';

  @override
  String get tutFiguresMarginBody =>
      'De omzet is wat je aan Brightwheel gefactureerd hebt. Daaronder staan de kosten van de transportbanden die het magazijn verlaten hebben. Wat overblijft, is je brutomarge. Druk op Volgende.';

  @override
  String get tutFiguresMarginHint =>
      'Lonen, huur en elektriciteit staan nog niet in deze boeken. Daarom ziet het resultaat er zo goed uit.';

  @override
  String get tutFiguresBehindTitle => 'Wat zit er achter een bedrag?';

  @override
  String get tutFiguresBehindBody =>
      'Klik op het bedrag van rekening 5000, Cost of goods sold (de kostprijs van wat verkocht is). Je ziet de boekingen waaruit het bestaat.';

  @override
  String get tutFiguresBehindHint =>
      'Dit kan bij elk bedrag van een rekening. Elke boeking leidt naar haar document, dus op een vraag over een cijfer is er altijd een antwoord.';

  @override
  String get tutFiguresBalanceTitle =>
      'Wat bezitten we, en wat zijn we verschuldigd?';

  @override
  String get tutFiguresBalanceBody =>
      'Ga terug naar Financiële rapporten en kies Balans.';

  @override
  String get tutFiguresSidesTitle => 'Twee kanten, één totaal';

  @override
  String get tutFiguresSidesBody =>
      'Bovenaan staat wat het bedrijf bezit, zoals voorraad en geld op de bank. Daaronder staat waar dat vandaan komt: de winst die je maakte, en wat je Voltaic nog verschuldigd bent. Beide kanten hebben hetzelfde totaal. Druk op Volgende.';

  @override
  String get tutFiguresSidesHint =>
      'Voltaic staat er nog, ook al is de factuur in betaling. Dat verdwijnt als de bank echt betaald heeft.';

  @override
  String get tutFiguresCashTitle => 'Waar ging het geld naartoe?';

  @override
  String get tutFiguresCashBody =>
      'Winst is niet hetzelfde als geld op de bank. Kies Kasstroom om het verschil te zien.';

  @override
  String get tutFiguresMovedTitle => 'Van winst naar geld';

  @override
  String get tutFiguresMovedBody =>
      'Het begint met je resultaat en eindigt bij je bankrekening. Voorraad die je kocht, kost geld. Van een factuur die je nog niet betaald hebt, heb je het geld nog. Zo kan een bedrijf winst maken en toch zonder geld vallen. Druk op Volgende.';

  @override
  String get tutFiguresAgedTitle => 'Wat moeten we betalen, en wanneer?';

  @override
  String get tutFiguresAgedBody =>
      'Kies Ouderdomsanalyse en dan Leveranciers. Voltaic Drives staat onder Niet vervallen. Wacht je te lang, dan schuift het bedrag naar de kolommen rechts.';

  @override
  String get tutFiguresAgedHint =>
      'Dezelfde lijst voor Klanten toont wie jou nog moet betalen. Selecteer daar een klant om een overzicht te sturen.';

  @override
  String get tutFiguresDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutFiguresDoneBody =>
      'De resultatenrekening toont wat je verdiend hebt, de balans waar je staat, en de kasstroom waar het geld naartoe ging. Met PDF of Excel krijg je hetzelfde rapport als bestand, bijvoorbeeld voor je accountant. Van Maya\'s eerste e-mail tot de cijfers van het bedrijf: dit is het hele verhaal. Hierna: het dagelijkse werk, om te beginnen met de scanner in het magazijn.';

  @override
  String get tutScanningTitle => 'Barcodes en tellen';

  @override
  String get tutScanningSummary =>
      'Hoed: magazijn. Geef de transportband een barcode en tel ze met een scanner.';

  @override
  String get tutScanningNeedsTitle => 'Eerst hoofdstukken 1 tot 15';

  @override
  String get tutScanningNeedsBody =>
      'Dit hoofdstuk telt CONV-BELT-1M en vond dat product niet. Rond eerst hoofdstukken 1 tot 15 af.';

  @override
  String get tutScanningBarcodeTitle => 'Geef de transportband een barcode';

  @override
  String get tutScanningBarcodeBody =>
      'Open CONV-BELT-1M en druk op Bewerken. Typ onder Barcodes 2000000000015 bij Barcode toevoegen en druk op Enter. Druk dan op Opslaan.';

  @override
  String get tutScanningBarcodeHint =>
      'Geen scanner bij de hand? Die heb je niet nodig: een scanner typt de code en drukt op Enter, en dat kun jij ook. Dit nummer is bedoeld voor gebruik binnen een bedrijf. Bij je eigen producten scan je de code die op de doos staat.';

  @override
  String get tutScanningCountTitle => 'Start een inventarisatie';

  @override
  String get tutScanningCountBody =>
      'Ligt de voorraad op het scherm ook echt in het rek? Open Voorraad, kies Inventarisaties en druk op Nieuwe inventarisatie. Kies het magazijn MAIN en, bij Slechts één product, CONV-BELT-1M. Druk dan op Inventarisatie starten.';

  @override
  String get tutScanningCountHint =>
      'Zonder product tel je het hele magazijn, of één locatie.';

  @override
  String get tutScanningScanTitle => 'Tel met de scanner';

  @override
  String get tutScanningScanBody =>
      'Loop naar het rek: er staat één transportband minder dan het scherm zegt. Scan elke transportband die je ziet: typ 2000000000015 in het veld Scannen en druk op Enter, één keer per transportband. Staat er bij Geteld één minder dan bij Verwacht, druk dan op Inventarisatie boeken en bevestig.';

  @override
  String get tutScanningScanHint =>
      'Liever niet scannen? Typ het aantal bij Geteld. Niets in het rek? Typ dan 0. Verplaats geen goederen terwijl je telt: zodra de inventarisatie geboekt is, is wat je geteld hebt de voorraad.';

  @override
  String get tutScanningDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutScanningDoneBody =>
      'Een barcode vindt het product en een inventarisatie zet de voorraad recht. Scannen gaat sneller dan typen, en je maakt geen typfouten. Hierna: met de scanner langs de rekken, voor twee orders tegelijk.';

  @override
  String get tutPickingTitle => 'Picken, inpakken en verzenden';

  @override
  String get tutPickingSummary =>
      'Hoed: magazijn. Haal de goederen van twee orders in één ronde op, pak ze in en stuur ze op weg.';

  @override
  String get tutPickingOrdersTitle => 'Twee orders tegelijk';

  @override
  String get tutPickingOrdersBody =>
      'In hoofdstuk 15 verzond je één order meteen. In een druk magazijn haal je de goederen van meerdere orders in één ronde op. De knop hieronder zet twee orders met onderdelen klaar: rollen voor Alpha Installaties, en lagers en riemen voor Bêta Industrie.';

  @override
  String get tutPickingOrdersHint =>
      'De knop maakt het magazijn TUT met drie plaatsen, legt de onderdelen daar en reserveert ze voor twee bevestigde orders. Elke order krijgt een levering met vervoerder Demo Express.';

  @override
  String get tutPickingOrdersAction => 'Twee orders klaarzetten';

  @override
  String get tutPickingPlanTitle => 'Plan de ronde';

  @override
  String get tutPickingPlanBody =>
      'Open Leveringen, druk op Picklijsten en dan op Picken plannen. Selecteer de twee leveringen van Demo Express, druk op Picklijsten maken en druk er in het venster nog eens op. Laat Eén lijst per zone uit.';

  @override
  String get tutPickingPlanHint =>
      'Je hebt één lijst nodig met beide leveringen erop. Heb je een andere gemaakt? Open ze, druk op Lijst sluiten en plan opnieuw.';

  @override
  String get tutPickingOpenTitle => 'Open de picklijst';

  @override
  String get tutPickingOpenBody =>
      'Open de nieuwe picklijst. Ze toont één pick tegelijk, in looproute: eerst A-01, dan A-02, dan B-01. Op een telefoon of handscanner zie je hetzelfde scherm.';

  @override
  String get tutPickingPlaceTitle => 'Scan de plaats';

  @override
  String get tutPickingPlaceBody =>
      'Je staat voor A-01. Scan het etiket van de plaats, zodat TradoCraft weet dat je juist staat. Geen scanner? Typ TUT-A-01 in het scanveld en druk op Enter.';

  @override
  String get tutPickingPlaceHint =>
      'Een scanner doet precies hetzelfde: hij typt de code en drukt op Enter. Scan je een andere plaats, dan zegt het scherm dat.';

  @override
  String get tutPickingGoodsTitle => 'Scan de goederen';

  @override
  String get tutPickingGoodsBody =>
      'Neem twee rollen en scan ze allebei: typ TUT-ROLLER en druk op Enter, twee keer. Na de tweede is de pick bevestigd en verschijnt de volgende.';

  @override
  String get tutPickingGoodsHint =>
      'Elke scan telt één stuk. Een verkeerd product wordt geweigerd, zodat er nooit verkeerde goederen in de doos belanden.';

  @override
  String get tutPickingButtonTitle => 'Of gebruik de knop';

  @override
  String get tutPickingButtonBody =>
      'Het etiket van de lagers op A-02 is beschadigd. Dat gebeurt. Tel vier lagers en druk op de grote knop die zegt dat ze gepickt zijn.';

  @override
  String get tutPickingButtonHint =>
      'Alles kan zonder te scannen. Een scan is veiliger, want die controleert de plaats en het product.';

  @override
  String get tutPickingShortTitle => 'Eén riem te weinig';

  @override
  String get tutPickingShortBody =>
      'Op B-01 moet je drie aandrijfriemen nemen, maar er liggen er maar twee. Druk op Minder gevonden, vul 2 in, laat Te weinig aanwezig en Later leveren staan en druk op Bevestigen.';

  @override
  String get tutPickingShortHint =>
      'Met Elders zoeken zoekt TradoCraft de ontbrekende riem op een andere plaats en voegt die toe aan je ronde. Deze riemen liggen maar op één plaats.';

  @override
  String get tutPickingPackTitle => 'Pak de eerste levering in';

  @override
  String get tutPickingPackBody =>
      'Alle goederen liggen op je kar. Druk op Inpakken bij de levering van Alpha Installaties, die met de rollen. Scan TUT-ROLLER, of druk op Rest in colli 1, tot beide rollen ingepakt zijn.';

  @override
  String get tutPickingPackHint =>
      'De eerste scan maakt colli 1. Voor een tweede doos druk je op Nieuw colli. Breng me erheen opent de juiste levering.';

  @override
  String get tutPickingWeightTitle => 'Weeg het colli';

  @override
  String get tutPickingWeightBody =>
      'Druk op Bewerken bij colli 1, vul het gewicht in, bijvoorbeeld 3,5 kg, en sla op.';

  @override
  String get tutPickingWeightHint =>
      'De vervoerder vraagt vaak het gewicht en de afmetingen. De SSCC is een nummer dat één colli wereldwijd herkenbaar maakt. Je mag het leeg laten.';

  @override
  String get tutPickingPapersTitle => 'De papieren';

  @override
  String get tutPickingPapersBody =>
      'Rechtsboven maak je de paklijsten en de colli-etiketten als PDF. De paklijst gaat in de doos en het etiket erop. Kijk gerust even en druk op Volgende.';

  @override
  String get tutPickingShipTitle => 'Verzend de levering';

  @override
  String get tutPickingShipBody =>
      'Alles is ingepakt. Druk op Verzenden, vul het trackingnummer van de vervoerder in, bijvoorbeeld DEMO-0001, en druk nog eens op Verzenden. Nu gaan de rollen uit de voorraad.';

  @override
  String get tutPickingShipHint =>
      'Verzenden blijft uit zolang iets niet ingepakt is, of zolang een colli leeg is.';

  @override
  String get tutPickingSecondTitle => 'Nu jij alleen';

  @override
  String get tutPickingSecondBody =>
      'Doe hetzelfde voor Bêta Industrie: pak de vier lagers en de twee riemen in en verzend de levering. Breng me erheen opent ze.';

  @override
  String get tutPickingSecondHint =>
      'Scan TUT-BEARING en TUT-BELT, of gebruik de knop die de rest in colli 1 stopt. Beide producten mogen in één colli.';

  @override
  String get tutPickingRestTitle => 'De derde riem';

  @override
  String get tutPickingRestBody =>
      'Open de order van Bêta Industrie. Hij is gedeeltelijk verzonden: er moet nog één riem komen. Heb je die, dan plant Nieuwe levering de rest. Je hoeft niets opnieuw in te typen. Druk op Volgende.';

  @override
  String get tutPickingRestHint =>
      'De voorraad telt de ontbrekende riem op B-01 nog mee, want een onvolledige pick corrigeert de voorraad niet. Tel de plaats om dat recht te zetten.';

  @override
  String get tutPickingDoneTitle => 'Wat je leerde';

  @override
  String get tutPickingDoneBody =>
      'Eén ronde voor meerdere orders, een controle bij elke scan, een reden als er iets ontbreekt, en een levering met wat echt in de doos zat. De rest blijft op de order staan tot je die levert. Hierna: een afspraak met Maya.';

  @override
  String get tutCalendarTitle => 'De agenda';

  @override
  String get tutCalendarSummary =>
      'Hoed: helpdesk. Plan een afspraak vanuit het ticket van Maya, op een moment dat iedereen past, en reserveer er een zaal voor.';

  @override
  String get tutCalendarNeedsTitle => 'Eerst hoofdstuk 10';

  @override
  String get tutCalendarNeedsBody =>
      'Dit hoofdstuk plant een afspraak vanuit het ticket van Maya\'s e-mail en vond dat ticket niet. Rond eerst hoofdstuk 10 af.';

  @override
  String get tutCalendarOpenTitle => 'Wie doet wat, en wanneer?';

  @override
  String get tutCalendarOpenBody =>
      'Maya wil praten over de installatie van haar transportbanden. Open de Agenda in het menu.';

  @override
  String get tutCalendarRoomTitle => 'Een zaal om af te spreken';

  @override
  String get tutCalendarRoomBody =>
      'Druk op het tandwiel, Agenda-instellingen. Typ onder Zalen en middelen de naam Vergaderzaal en 8 plaatsen, en druk op Toevoegen. Sla de instellingen daarna op.';

  @override
  String get tutCalendarRoomHint =>
      'Dit doe je één keer. Een bestelwagen of een projector werkt net zo: wat in de lijst staat, kan maar door één afspraak tegelijk gereserveerd worden.';

  @override
  String get tutCalendarPlanTitle => 'Plan de afspraak vanuit het ticket';

  @override
  String get tutCalendarPlanBody =>
      'Open het ticket van Maya en druk bovenaan op de knop met de agenda. Typ een titel, zoals Installatie bij Brightwheel. Druk op Collega toevoegen en kies iemand. Vink de Vergaderzaal of een andere zaal aan. Druk dan op Zoek een moment, kies een van de tijden en druk op Opslaan.';

  @override
  String get tutCalendarPlanHint =>
      'Zoek een moment zoekt tijden waarop jij, je collega\'s en de zaal allemaal vrij zijn, binnen de werkuren. Geen collega\'s in deze omgeving? Voeg dan een e-mailadres toe.';

  @override
  String get tutCalendarLookTitle => 'Daar staat ze';

  @override
  String get tutCalendarLookBody =>
      'Ga terug naar de Agenda. De afspraak staat op haar dag. Klik erop om te zien wie uitgenodigd is en over welk ticket ze gaat. Druk op Volgende.';

  @override
  String get tutCalendarLookHint =>
      'Niet op het scherm? Druk op de pijl voor de volgende week, of kies Maand. In het echt krijgt iedereen die uitgenodigd is een bericht, tenzij dat uitgezet is, en kan antwoorden.';

  @override
  String get tutCalendarMoveTitle => 'Maya belt: kan het later?';

  @override
  String get tutCalendarMoveBody =>
      'Open de afspraak, druk op Wijzigen, kies een andere tijd met Zoek een moment en druk op Opslaan. In het echt krijgt iedereen die uitgenodigd is vanzelf bericht, tenzij dat uitgezet is.';

  @override
  String get tutCalendarMoveHint =>
      'Je kunt een afspraak ook naar een andere tijd slepen: houd ze ingedrukt en verplaats ze.';

  @override
  String get tutCalendarPeopleTitle => 'Is je collega vrij?';

  @override
  String get tutCalendarPeopleBody =>
      'Druk op Alleen ik en vink de collega aan die je uitgenodigd hebt. Druk op Tonen: je ziet nu beide agenda\'s in één. Druk op Volgende.';

  @override
  String get tutCalendarPeopleHint =>
      'Heb je alleen een e-mailadres uitgenodigd? Druk dan gewoon op Volgende. Je ziet dat iemand bezet is met een privéafspraak, maar niet waarmee. In Agenda-instellingen kun je deze agenda ook op je telefoon zetten.';

  @override
  String get tutCalendarDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutCalendarDoneBody =>
      'Je hebt een afspraak gepland vanuit een ticket, dus iedereen die het ticket leest, weet ervan. TradoCraft vond het moment en hield de zaal vrij. Hierna: inkopen voor de juiste prijs.';

  @override
  String get tutOffersTitle => 'Inkopen voor de juiste prijs';

  @override
  String get tutOffersSummary =>
      'Hoed: inkoop. Leg vast wat een leverancier vraagt per hoeveelheid en vanaf welke datum, en bestel tegen de prijs die geldt.';

  @override
  String get tutOffersNeedsTitle => 'Eerst hoofdstuk 5';

  @override
  String get tutOffersNeedsBody =>
      'Dit hoofdstuk koopt bij de leverancier Ironbridge Frames, TUT-SUP-B, en vond die niet. Rond eerst hoofdstuk 5 af.';

  @override
  String get tutOffersProductTitle => 'Een tweede aanbod voor de aandrijvingen';

  @override
  String get tutOffersProductBody =>
      'Je koopt je aandrijvingen bij Voltaic voor 45 euro. Nu biedt Ironbridge ze ook aan. Open Ironbridge Frames en druk op Product toevoegen. Kies VFD-3P-055, laat de eenheidsprijs leeg, en typ 5 dagen als levertijd en 1 als minimale bestelhoeveelheid. Druk dan op Opslaan.';

  @override
  String get tutOffersProductHint =>
      'De prijs blijft leeg omdat Ironbridge er twee heeft, naargelang hoeveel je koopt. Die vul je in de volgende stap in.';

  @override
  String get tutOffersBreaksTitle => 'Hoe meer je koopt, hoe goedkoper';

  @override
  String get tutOffersBreaksBody =>
      'Druk bij VFD-3P-055 op de knop met de kalender, Prijzen per datum, en dan op Nieuwe prijzen vanaf een datum. Kies vandaag. Vul 46 in vanaf hoeveelheid 1, druk op Hoeveelheidsstaffel toevoegen en vul 41 in vanaf hoeveelheid 25. Druk dan op Opslaan.';

  @override
  String get tutOffersBreaksHint =>
      'Staat er Gepland bij de prijzen? Dan gaan ze pas later in. Voeg dezelfde prijzen toe met vandaag als begindatum.';

  @override
  String get tutOffersLaterTitle => 'De prijzen van volgende maand';

  @override
  String get tutOffersLaterBody =>
      'Ironbridge heeft nieuwe prijzen aangekondigd. Druk weer op Nieuwe prijzen vanaf een datum en kies een dag in de volgende maand. Vul 48 in vanaf hoeveelheid 1 en 43 vanaf hoeveelheid 25, en druk op Opslaan.';

  @override
  String get tutOffersLaterHint =>
      'Deze prijzen zijn Gepland: ze gaan vanzelf in op hun dag. Tot dan kun je ze nog wijzigen. De oude prijzen blijven in de lijst staan, zo zie je altijd wat je betaald hebt.';

  @override
  String get tutOffersOrderTitle => 'Bestel voor de juiste prijs';

  @override
  String get tutOffersOrderBody =>
      'Sluit het venster, open Inkooporders en druk op Nieuwe inkooporder. Kies Ironbridge, vink VFD-3P-055 aan en typ 25 als aantal. De prijs gaat van 46 naar 41. Druk dan op Opslaan.';

  @override
  String get tutOffersOrderHint =>
      'Voor 24 aandrijvingen betaal je 1.104 euro, voor 25 maar 1.025. Met die ene extra bespaar je dus geld. Zijn de prijzen van volgende maand al ingegaan? Dan zie je 48 en 43.';

  @override
  String get tutOffersReadTitle => 'Bekijk de order';

  @override
  String get tutOffersReadBody =>
      'Op de order staan 25 aandrijvingen, tegen de prijs vanaf 25 stuks. TradoCraft koos de prijs van vandaag voor dit aantal, en jij hoefde niets op te zoeken. Druk op Volgende.';

  @override
  String get tutOffersReadHint =>
      'Vanaf hier gaat het verder zoals in hoofdstuk 6: goedkeuren, verzenden, ontvangen.';

  @override
  String get tutOffersDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutOffersDoneBody =>
      'Prijzen veranderen op hun eigen dag, en een order neemt de prijs die geldt. Hierna: een eigen machine.';

  @override
  String get tutAssetsTitle => 'Een eigen machine';

  @override
  String get tutAssetsSummary =>
      'Hoed: boekhouding. Koop een machine, maak er een vast activum van en spreid de prijs over de jaren dat je ze gebruikt.';

  @override
  String get tutAssetsNeedsTitle => 'Eerst hoofdstuk 16';

  @override
  String get tutAssetsNeedsBody =>
      'Dit hoofdstuk heeft de boekhouding van hoofdstuk 16 nodig, met automatisch boeken aan. Rond eerst hoofdstuk 16 af.';

  @override
  String get tutAssetsCategoryTitle => 'Wat voor iets is het?';

  @override
  String get tutAssetsCategoryBody =>
      'Een machine gebruik je jaren, dus ze is geen kost van één maand. Kies in Boekhouding Vaste activa, druk op Categorieën van activa en dan op Nieuwe categorie. Noem ze Machines. Kies 1500 als Activarekening, 1510 als Rekening van de geboekte afschrijvingen en 6100 als Kostenrekening. Laat 60 maanden staan en sla op.';

  @override
  String get tutAssetsCategoryHint =>
      '60 maanden is vijf jaar. In je eigen bedrijf weet je boekhouder hoelang je rekent voor een machine, een auto of een computer. De twee rekeningen voor winst en verlies zijn voor de dag dat je iets verkoopt.';

  @override
  String get tutAssetsInvoiceTitle => 'De factuur van de machine';

  @override
  String get tutAssetsInvoiceBody =>
      'Ironbridge Frames heeft een montagemachine geleverd. Maak in Financiën een inkoopfactuur voor Ironbridge, nummer TUT-INV-003, laat de order leeg en voeg één regel toe: omschrijving Montagemachine, aantal 1, eenheidsprijs 12000, en Bedrijfsmiddelen als Soort aankoop. Sla dan op.';

  @override
  String get tutAssetsInvoiceHint =>
      'Waarom geen inkooporder? Wat je bestelt, gaat naar de voorraad, en deze machine is niet te koop. De soort aankoop zet de machine op de juiste plaats in de btw-aangifte.';

  @override
  String get tutAssetsApproveTitle => 'Goedkeuren met een reden';

  @override
  String get tutAssetsApproveBody =>
      'Net als in hoofdstuk 7 mislukt de match, want er is geen order om mee te vergelijken. Deze keer weet je dat de factuur klopt: druk op Goedkeuren en geef een reden, bijvoorbeeld machine afgesproken met Ironbridge.';

  @override
  String get tutAssetsApproveHint =>
      'De reden blijft bij de factuur, zodat iedereen later kan zien wie ze goedkeurde en waarom.';

  @override
  String get tutAssetsCreateTitle => 'Maak er een vast activum van';

  @override
  String get tutAssetsCreateBody =>
      'De hele 12.000 is nu een kost van deze maand. Dat klopt niet: de machine werkt vijf jaar. Druk op Activum maken bij de regel, kies Machines als categorie en druk op Activum maken.';

  @override
  String get tutAssetsCreateHint =>
      'De knop is er zodra de factuur goedgekeurd en geboekt is.';

  @override
  String get tutAssetsActivateTitle => 'Activeer het';

  @override
  String get tutAssetsActivateBody =>
      'Het activum is een concept, dus je kunt het nog nakijken. Klopt alles? Druk op Activeren en bevestig. De 12.000 gaat van je kosten naar wat het bedrijf bezit.';

  @override
  String get tutAssetsPlanTitle => 'Elke maand een stukje';

  @override
  String get tutAssetsPlanBody =>
      'Hieronder zie je het plan: 200 per maand, 60 maanden lang. De boekwaarde is wat de machine in je boeken nog waard is. Druk op Volgende.';

  @override
  String get tutAssetsPlanHint =>
      '12.000 gedeeld door 60 is 200. De maand waarin ze begint, telt volledig mee.';

  @override
  String get tutAssetsMonthTitle => 'Boek de eerste maand';

  @override
  String get tutAssetsMonthBody =>
      'Ga terug naar Vaste activa en druk op Afschrijving. De laatste maand die voorbij is staat er al, maar de machine is nieuw. Druk op de datum, kies een dag van deze maand en druk dan op Boeken.';

  @override
  String get tutAssetsMonthHint =>
      'Met Elke maand automatisch boeken doet TradoCraft dit zelf als een maand voorbij is.';

  @override
  String get tutAssetsProfitTitle => 'Wat doet dat met de winst?';

  @override
  String get tutAssetsProfitBody =>
      'Sluit het venster. Kies Financiële rapporten en kijk naar de Resultatenrekening.';

  @override
  String get tutAssetsReadTitle => '200 in plaats van 12.000';

  @override
  String get tutAssetsReadBody =>
      'Zoek rekening 6100, Depreciation: 200. De andere 11.800 staat op de balans, want de machine is nog van jou. Druk op Volgende.';

  @override
  String get tutAssetsReadHint =>
      'Volgende maand komt er weer 200 bij, enzovoort, tot de machine in de boeken niets meer waard is.';

  @override
  String get tutAssetsDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutAssetsDoneBody =>
      'Wat je jaren gebruikt, betaal je één keer en reken je in stukjes. Verkoop je de machine ooit, of gaat ze stuk, druk dan op Verkopen of afvoeren bij het activum. Hierna: een plan voor het geld.';

  @override
  String get tutBudgetsTitle => 'Een plan voor het geld';

  @override
  String get tutBudgetsSummary =>
      'Hoed: boekhouding. Maak een budget voor het jaar, zie een order erover gaan, en pas het plan aan.';

  @override
  String get tutBudgetsNeedsTitle => 'Eerst hoofdstuk 16';

  @override
  String get tutBudgetsNeedsBody =>
      'Dit hoofdstuk heeft de boekhouding van hoofdstuk 16 nodig, met automatisch boeken aan. Rond eerst hoofdstuk 16 af.';

  @override
  String get tutBudgetsCentreTitle => 'Wie geeft het geld uit?';

  @override
  String get tutBudgetsCentreBody =>
      'De werkplaats krijgt een eigen budget, dus TradoCraft moet de werkplaats kennen. Kies in Boekhouding Kostenplaatsen en druk op Nieuwe kostenplaats of project. Kies Cost centre als soort, WORK als code en Werkplaats als naam. Druk dan op Opslaan.';

  @override
  String get tutBudgetsCentreHint =>
      'Een kostenplaats is een deel van het bedrijf dat geld uitgeeft. Een project werkt net zo, maar houdt ooit op.';

  @override
  String get tutBudgetsBudgetTitle => 'Maak een budget';

  @override
  String get tutBudgetsBudgetBody =>
      'Kies Budgetten en druk op Nieuw budget. Noem het Plan, laat dit jaar staan en druk op Opslaan.';

  @override
  String get tutBudgetsBudgetHint =>
      'Een budget is wat je in een jaar verwacht te verdienen en uit te geven.';

  @override
  String get tutBudgetsYearTitle => 'Wat je al weet';

  @override
  String get tutBudgetsYearBody =>
      'De machine kost 200 per maand: 2.400 in een heel jaar. Druk op Lijn toevoegen, kies rekening 6100 en typ 2400 als bedrag van het jaar. Druk dan op Opslaan.';

  @override
  String get tutBudgetsYearHint =>
      'TradoCraft spreidt het bedrag over de twaalf maanden. Met Per periode vul je elke maand zelf in. Geen hoofdstuk 24 gedaan? De lijn werkt ook zonder de machine.';

  @override
  String get tutBudgetsWorkshopTitle => 'Geld voor de werkplaats';

  @override
  String get tutBudgetsWorkshopBody =>
      'Druk nog eens op Lijn toevoegen. Kies rekening 6000, kies de kostenplaats Werkplaats en typ 500 als bedrag van het jaar. Druk dan op Opslaan.';

  @override
  String get tutBudgetsApproveTitle => 'Keur het budget goed';

  @override
  String get tutBudgetsApproveBody =>
      'Klopt het plan? Druk op Goedkeuren en bevestig. Vanaf nu vergelijken de rapporten met dit budget.';

  @override
  String get tutBudgetsApproveHint =>
      'Een goedgekeurd budget kan niet meer veranderen, dus iedereen kijkt naar hetzelfde plan.';

  @override
  String get tutBudgetsCompareTitle => 'Plan en werkelijkheid';

  @override
  String get tutBudgetsCompareBody =>
      'Ga terug naar Boekhouding, kies Financiële rapporten en dan Budget tegenover werkelijk.';

  @override
  String get tutBudgetsReadTitle => '200 van 2.400';

  @override
  String get tutBudgetsReadBody =>
      'Zoek rekening 6100: gepland 2.400, geboekt 200. Het verschil is wat dit jaar nog komt. Druk op Volgende.';

  @override
  String get tutBudgetsReadHint =>
      'Rekeningen zonder plan staan ook in de lijst, met een leeg budget.';

  @override
  String get tutBudgetsOrderTitle => 'De werkplaats wil reserveregelaars';

  @override
  String get tutBudgetsOrderBody =>
      'Open in Inkoop de Inkooporders en druk op Nieuwe inkooporder. Kies Ironbridge, kies de kostenplaats Werkplaats, vink VFD-3P-055 aan en typ 15 als aantal. Druk dan op Opslaan.';

  @override
  String get tutBudgetsOrderHint =>
      'De kostenplaats zegt voor wie de order is. Zonder kostenplaats kan TradoCraft de order niet met het budget van de werkplaats vergelijken.';

  @override
  String get tutBudgetsWarningTitle => 'Te veel voor het plan';

  @override
  String get tutBudgetsWarningBody =>
      'De order zegt in het rood dat de werkplaats over haar budget gaat: 500 is gepland, en de order is meer. Je ziet dit voor je koopt, niet pas als de factuur komt. Druk op Volgende.';

  @override
  String get tutBudgetsWarningHint =>
      '15 regelaars van 46 zijn 690, dus 190 te veel. Is de volgende prijs van hoofdstuk 23 al begonnen? Dan is het 220.';

  @override
  String get tutBudgetsCopyTitle => 'Een tweede plan';

  @override
  String get tutBudgetsCopyBody =>
      'De regelaars zijn echt nodig, dus het plan moet anders. Open het budget Plan en druk op Kopiëren. Noem de kopie Plan 2, laat het percentage leeg en druk op Opslaan.';

  @override
  String get tutBudgetsCopyHint =>
      'Met een percentage gaan alle bedragen in één keer omhoog. Dat is handig voor het budget van volgend jaar.';

  @override
  String get tutBudgetsRaiseTitle => 'Meer voor de werkplaats';

  @override
  String get tutBudgetsRaiseBody =>
      'Klik op de lijn van de werkplaats. Kies Per jaar, typ 1000 en druk op Opslaan.';

  @override
  String get tutBudgetsRaiseHint =>
      'De lijn opent met een bedrag per maand. Met Per jaar krijg je weer één bedrag.';

  @override
  String get tutBudgetsAgainTitle => 'Keur het tweede plan goed';

  @override
  String get tutBudgetsAgainBody =>
      'Druk op Goedkeuren en bevestig. Het budget dat het laatst is goedgekeurd, telt.';

  @override
  String get tutBudgetsAgainHint =>
      'Het eerste plan blijft staan, dus je kunt altijd zien wat je eerder verwachtte.';

  @override
  String get tutBudgetsBuyTitle => 'Nu past het';

  @override
  String get tutBudgetsBuyBody =>
      'Ga terug naar de order en druk op Goedkeuren. TradoCraft kijkt opnieuw naar het budget en vraagt deze keer niets.';

  @override
  String get tutBudgetsDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutBudgetsDoneBody =>
      'Je maakt een plan, je ziet op tijd wanneer iets niet past, en dan beslis jij. De waarschuwing is een advies: met een goede reden kun je een te dure order toch goedkeuren. Hierna: wat hebben we nodig voor een heel grote order?';

  @override
  String get tutPlanningTitle => 'Wat hebben we nodig?';

  @override
  String get tutPlanningSummary =>
      'Hoed: planner. Er komt een grote order binnen. Laat TradoCraft uitrekenen wat je moet maken, wat je moet kopen en wat eerder moet komen.';

  @override
  String get tutPlanningOrderTitle => 'Een heel grote order';

  @override
  String get tutPlanningOrderBody =>
      'Brightwheel opent een tweede magazijn en bestelt 32 transportbanden tegelijk. Zijn er genoeg? En zijn er genoeg motoren? De knop hieronder zet de order in TradoCraft.';

  @override
  String get tutPlanningOrderHint =>
      'De knop maakt een offerte, zet die om in een order en bevestigt die. Dat deed je zelf in hoofdstuk 11 en 12.';

  @override
  String get tutPlanningOrderAction => 'De grote order aannemen';

  @override
  String get tutPlanningRunTitle => 'Laat TradoCraft rekenen';

  @override
  String get tutPlanningRunBody =>
      'Open Productie en druk bovenaan op de knop Planningsvoorstellen, die met het lijstje. Druk dan op Planning uitvoeren.';

  @override
  String get tutPlanningRunHint =>
      'De knop staat ook bij de lijst met inkooporders. 90 dagen betekent: kijk naar alles wat de komende 90 dagen nodig is.';

  @override
  String get tutPlanningReadTitle => 'Drie voorstellen';

  @override
  String get tutPlanningReadBody =>
      'Maak 24 transportbanden: er zijn er 32 besteld, en 8 liggen klaar of worden al gemaakt. Koop 13 motoren: TradoCraft kijkt in de stuklijst en telt ook de onderdelen. En 15 regelaars zijn onderweg, maar komen te laat. Druk op Volgende.';

  @override
  String get tutPlanningReadHint =>
      'Zie je andere aantallen? Dan heb je meer gemaakt, gekocht of gebruikt dan het verhaal. Dat is niet erg. Een voorstel is alleen een advies: met het kruisje leg je het opzij.';

  @override
  String get tutPlanningBuildTitle => 'Maak de transportbanden';

  @override
  String get tutPlanningBuildBody =>
      'Zoek de regel CONV-BELT-1M en druk op Bestelling maken. De werkplaats krijgt een productieorder voor 24 transportbanden.';

  @override
  String get tutPlanningBuildHint =>
      'De productieorder is meteen vrijgegeven en houdt de onderdelen voor zichzelf. Je vindt hem in Productie.';

  @override
  String get tutPlanningBuyTitle => 'Koop de motoren';

  @override
  String get tutPlanningBuyBody =>
      'Zoek de regel MOT-3P-055 en druk op Bestelling maken. TradoCraft vraagt bij wie je koopt. Kies Voltaic Drives Ltd en druk nog eens op Bestelling maken.';

  @override
  String get tutPlanningBuyHint =>
      'Geef een product een voorkeursleverancier, dan vraagt TradoCraft het niet meer. De prijs komt uit de prijslijst van die leverancier.';

  @override
  String get tutPlanningApproveTitle => 'Kijk voor je koopt';

  @override
  String get tutPlanningApproveBody =>
      'De planning maakte een inkooporder in concept: 13 motoren bij Voltaic. Kijk hem na en druk op Goedkeuren.';

  @override
  String get tutPlanningApproveHint =>
      'Een concept telt nog niet mee. Voer je de planning opnieuw uit voor je goedkeurt, dan vraagt ze weer om dezelfde motoren.';

  @override
  String get tutPlanningSoonerTitle => 'De regelaars moeten eerder komen';

  @override
  String get tutPlanningSoonerBody =>
      'Ga terug naar de planningsvoorstellen. De regel VFD-3P-055 toont een order die te laat komt. Druk op Verzetten.';

  @override
  String get tutPlanningSoonerHint =>
      'Dit verandert de verwachte datum van de order in TradoCraft. In het echt bel je ook de leverancier. Het zijn de regelaars van hoofdstuk 25.';

  @override
  String get tutPlanningAgainTitle => 'Is alles geregeld?';

  @override
  String get tutPlanningAgainBody =>
      'Druk nog eens op Planning uitvoeren. Niets te kopen of te maken: voor elke transportband van de grote order is gezorgd.';

  @override
  String get tutPlanningAgainHint =>
      'Staat er toch nog een regel? Dan ontbreekt er nog iets. Maak de bestelling, of leg de regel opzij met het kruisje.';

  @override
  String get tutPlanningDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutPlanningDoneBody =>
      'TradoCraft rekent, en jij beslist. Voer de planning elke dag of elke week uit, en je merkt nooit te laat dat er een onderdeel ontbreekt. Hierna: een transportband komt terug.';

  @override
  String get tutRepairsTitle => 'Een transportband komt terug';

  @override
  String get tutRepairsSummary =>
      'Hoed: herstellingen. Een transportband werkt niet meer. Neem het pakket aan, stuur het naar de werkplaats, en stuur het hersteld terug.';

  @override
  String get tutRepairsAnnounceTitle => 'Maya belt';

  @override
  String get tutRepairsAnnounceBody =>
      'Eén transportband bij Brightwheel stopt na tien minuten. Maya stuurt hem naar je terug. De knop hieronder kondigt de herstelling aan in TradoCraft.';

  @override
  String get tutRepairsAnnounceHint =>
      'Een aangekondigde herstelling wacht op haar product. Je ziet ze bij Herstellingen, in de toepassing Service.';

  @override
  String get tutRepairsAnnounceAction => 'De herstelling aankondigen';

  @override
  String get tutRepairsRegisterTitle => 'Het pakket komt aan';

  @override
  String get tutRepairsRegisterBody =>
      'Een paar dagen later staat het pakket aan de deur. Wissel naar Service en open Goederenontvangst. Kies Brightwheel als klant, kies een vervoerder, en druk op Pakket registreren.';

  @override
  String get tutRepairsRegisterHint =>
      'Aan de deur schrijf je alleen op wat je aan de doos ziet. Met een scanner scan je het trackingnummer. Is de doos beschadigd? Zeg het hier, met een foto.';

  @override
  String get tutRepairsOpenTitle => 'Wat zit er in de doos?';

  @override
  String get tutRepairsOpenBody =>
      'Nu doe jij de intake. Open Reparatie-intake en druk op Pakket openen. Het is een herstelling, dus druk nog eens op Pakket openen.';

  @override
  String get tutRepairsOpenHint =>
      'Is het iets anders? Kies dat dan en schrijf een notitie. Dan is het pakket meteen klaar.';

  @override
  String get tutRepairsMatchTitle => 'Zoek de herstelling';

  @override
  String get tutRepairsMatchBody =>
      'Kies het tabblad Te verwerken en druk op Koppelen aan een reparatie. TradoCraft stelt de herstelling voor die Maya aankondigde. Druk daar op Koppelen aan een reparatie, en dan op Bevestigen en koppelen.';

  @override
  String get tutRepairsMatchHint =>
      'De score zegt hoe goed het past: de klant, het serienummer, het product. Is er niets aangekondigd? Maak dan een nieuwe reparatie van het pakket.';

  @override
  String get tutRepairsRouteTitle => 'Naar de juiste mensen';

  @override
  String get tutRepairsRouteBody =>
      'Kies het tabblad Te routeren en druk op Doorsturen naar afdeling. Kies Mechanical workshop, en druk nog eens op Doorsturen naar afdeling.';

  @override
  String get tutRepairsRouteHint =>
      'Je kunt ook een collega kiezen en een opmerking schrijven. Alleen mensen van een afdeling kunnen aan haar herstellingen werken. Een beheerder maakt de afdelingen.';

  @override
  String get tutRepairsStartTitle => 'Begin eraan';

  @override
  String get tutRepairsStartBody =>
      'Nu ben jij de technicus. Open de herstelling en druk op Start werk.';

  @override
  String get tutRepairsStartHint =>
      'Je vindt ze ook bij Herstellingen. De geschiedenis onderaan zegt wie wat deed, en wanneer.';

  @override
  String get tutRepairsFindingsTitle => 'Wat was er mis?';

  @override
  String get tutRepairsFindingsBody =>
      'Typ bij Bevindingen wat je vond, bijvoorbeeld: de band is versleten. Typ bij Diagnose wat je eraan deed. Druk dan op Bevindingen opslaan.';

  @override
  String get tutRepairsFindingsHint =>
      'Komt deze transportband nog eens terug, dan kan iedereen lezen wat er gebeurd is.';

  @override
  String get tutRepairsReadyTitle => 'Hij draait weer';

  @override
  String get tutRepairsReadyBody =>
      'Druk op Markeer als afgewerkt. Je mag een notitie typen. Druk dan op OK.';

  @override
  String get tutRepairsReadyHint =>
      'Heb je een onderdeel nodig, of een antwoord van de klant? Zet de herstelling dan op wachten, en ga later verder.';

  @override
  String get tutRepairsShipTitle => 'Terug naar Brightwheel';

  @override
  String get tutRepairsShipBody =>
      'Stop de transportband in een doos en druk op Markeer als teruggestuurd.';

  @override
  String get tutRepairsDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutRepairsDoneBody =>
      'Elke herstelling heeft één plaats, van het eerste telefoontje tot de weg terug. Bij Garantie zie je of de klant moet betalen, als het product een serienummer heeft. Hierna: Tom zet de transportband weer op zijn plaats.';

  @override
  String get tutServiceTitle => 'Tom gaat naar Brightwheel';

  @override
  String get tutServiceSummary =>
      'Hoed: technicus. Plan een opdracht bij de klant, doe het werk, en laat de klant ervoor tekenen.';

  @override
  String get tutServicePlanTitle => 'Plan de opdracht';

  @override
  String get tutServicePlanBody =>
      'De herstelde transportband is terug bij Brightwheel. Iemand moet hem op zijn plaats zetten. Wissel naar Service, open Opdrachten en druk op Nieuwe opdracht. Typ een titel, kies Brightwheel als klant, en druk op Tom Technician. Typ bij Taken twee regels: Transportband plaatsen, en Testen. Druk dan op Opslaan.';

  @override
  String get tutServicePlanHint =>
      'Elke regel bij Taken is één taak om later af te vinken. Je mag ook een begin en een einde kiezen. Anders staat er Niet gepland, en kun je de opdracht later op het planbord plannen.';

  @override
  String get tutServiceStartTitle => 'Tom is er';

  @override
  String get tutServiceStartBody =>
      'Nu ben jij Tom. Tom is naar Brightwheel gereden. Druk op Start opdracht.';

  @override
  String get tutServiceStartHint =>
      'Tom ziet alleen de opdrachten die voor Tom zijn. Het werkt ook op een telefoon, zelfs zonder verbinding: TradoCraft stuurt alles later door.';

  @override
  String get tutServiceTasksTitle => 'Doe het werk';

  @override
  String get tutServiceTasksBody =>
      'Zet de transportband op zijn plaats, en test hem. Vink de twee taken bij Taken af.';

  @override
  String get tutServiceTimeTitle => 'Hoe lang duurde het?';

  @override
  String get tutServiceTimeBody =>
      'Druk op Werk registreren. TradoCraft vult het laatste uur in. Druk op Opslaan.';

  @override
  String get tutServiceTimeHint =>
      'Kies Verplaatsing voor de tijd in de bestelwagen. De pagina telt werk en verplaatsing voor je op.';

  @override
  String get tutServicePartTitle => 'Wat heb je gebruikt?';

  @override
  String get tutServicePartBody =>
      'Druk bij Gebruikte onderdelen op Onderdeel toevoegen. Typ vloerbouten als omschrijving en 4 als aantal, en druk op Opslaan.';

  @override
  String get tutServicePartHint =>
      'Je kunt ook een van je producten kiezen. Deze lijst is alleen voor de werkbon: er gaat niets uit je voorraad.';

  @override
  String get tutServiceSignTitle => 'De klant tekent';

  @override
  String get tutServiceSignBody =>
      'Druk bij Handtekening klant op Handtekening vastleggen. Typ de naam Maya Okafor, teken een handtekening met de muis of een vinger, en druk op Opslaan.';

  @override
  String get tutServiceSignHint =>
      'Wil de klant niet tekenen? Kies dat dan, en schrijf op waarom. Dat telt ook.';

  @override
  String get tutServiceCompleteTitle => 'De opdracht is klaar';

  @override
  String get tutServiceCompleteBody =>
      'Druk bovenaan op Opdracht afronden. Schrijf wat je gedaan hebt, bijvoorbeeld: transportband staat, werkt goed. Druk dan nog eens op Opdracht afronden.';

  @override
  String get tutServiceCompleteHint =>
      'Staat er nog een taak open? Je kunt de opdracht afronden, maar TradoCraft toont het, dus schrijf op waarom.';

  @override
  String get tutServiceReportTitle => 'De werkbon';

  @override
  String get tutServiceReportBody =>
      'Druk bij Werkbon op Werkbon bekijken. Je krijgt een pdf met de taken, de tijd, de onderdelen en de handtekening.';

  @override
  String get tutServiceReportHint =>
      'Werkbon per e-mail versturen stuurt hem naar de klant. Daarna kan niemand de handtekening nog veranderen.';

  @override
  String get tutServiceDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutServiceDoneBody =>
      'Eén opdracht bevat alles: wie er ging, wat er gedaan is, hoe lang het duurde, en wie ervoor tekende. Hierna: 200 euro terug voor een verloren dag.';

  @override
  String get tutCreditTitle => 'Sorry zeggen met een creditnota';

  @override
  String get tutCreditSummary =>
      'Hoed: boekhouding. Brightwheel verloor een dag door de kapotte transportband. Geef 200 euro terug, met de juiste papieren.';

  @override
  String get tutCreditOpenTitle => 'Zoek de factuur';

  @override
  String get tutCreditOpenBody =>
      'Brightwheel kon een dag niet werken, en je wilt 200 euro teruggeven. Wissel naar Backoffice, open Financiën en kies Klantfacturen. Open de betaalde factuur van Brightwheel.';

  @override
  String get tutCreditOpenHint =>
      'Een geboekte factuur kun je niet wijzigen of verwijderen, ook jij niet. Daarom bestaat de creditnota: een tweede document dat een deel terugneemt.';

  @override
  String get tutCreditDraftTitle => 'Maak de creditnota';

  @override
  String get tutCreditDraftBody =>
      'Druk op Nieuwe creditnota. Typ een reden: een dag zonder transportband. Verander het aantal van 10 in 1, en typ 200 bij Exclusief btw. Druk dan op Concept opslaan.';

  @override
  String get tutCreditDraftHint =>
      'Laat je Exclusief btw leeg? Dan crediteer je de volle prijs van dat aantal. Je kunt nooit meer crediteren dan er op de factuur stond.';

  @override
  String get tutCreditPostTitle => 'Boek ze';

  @override
  String get tutCreditPostBody =>
      'Sluit de factuur. Het concept staat bovenaan in de lijst. Open het, controleer het, en druk op Document boeken.';

  @override
  String get tutCreditPostHint =>
      'Pas nu krijgt ze een nummer, en een boeking in het grootboek. Klopt er iets niet? Druk dan op Concept verwijderen en maak een nieuw.';

  @override
  String get tutCreditOwedTitle => 'Wie moet wie betalen?';

  @override
  String get tutCreditOwedBody =>
      'Open Boekhouding en kies Ouderdomsanalyse, en dan Klanten. Brightwheel staat op min 200 euro: deze keer moet jij de klant betalen.';

  @override
  String get tutCreditOwedHint =>
      'Een min in de lijst van klanten is geld dat de klant nog moet krijgen. Klik op de klant om de documenten erachter te zien.';

  @override
  String get tutCreditSettleTitle => 'Reken het af';

  @override
  String get tutCreditSettleBody =>
      'Er zijn twee manieren. Brightwheel betaalt 200 euro minder op de volgende factuur, of je betaalt het geld terug via je bank. Bekijk de lijst, en druk op Volgende.';

  @override
  String get tutCreditSettleHint =>
      'Kies bij de volgende factuur Openstaande posten en koppel de factuur aan de creditnota. Tot dan blijft het bedrag in deze lijst staan, zodat niemand het vergeet.';

  @override
  String get tutCreditDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutCreditDoneBody =>
      'De factuur is nog altijd dezelfde, de creditnota zegt waarom, en de boekhouding klopt. Hierna: de btw-aangifte.';

  @override
  String get tutVatTitle => 'Wat krijgt de fiscus van ons?';

  @override
  String get tutVatSummary =>
      'Hoed: boekhouding. Alles wat je gekocht en verkocht hebt, op één pagina voor de btw-administratie.';

  @override
  String get tutVatNeedsTitle => 'Alleen voor België';

  @override
  String get tutVatNeedsBody =>
      'Dit rapport is er voor bedrijven in België met geboekte facturen in de boeken. Rond eerst hoofdstuk 16 af. Zit je bedrijf in een ander land? Sla dit hoofdstuk dan over.';

  @override
  String get tutVatOpenTitle => 'Open de btw-aangifte';

  @override
  String get tutVatOpenBody =>
      'Kies in Boekhouding Financiële rapporten, en dan Btw-aangifte (België).';

  @override
  String get tutVatOpenHint =>
      'Je hebt niets ingetypt voor dit rapport. TradoCraft heeft de btw bewaard van elke factuur die je geboekt hebt.';

  @override
  String get tutVatMonthTitle => 'Kies de maand';

  @override
  String get tutVatMonthBody =>
      'Bovenaan staat een waarschuwing: een aangifte gaat over één maand of één kwartaal. Kies de maand van de factuur aan Brightwheel, eerst bij Vanaf periode en dan bij Tot en met periode.';

  @override
  String get tutVatMonthHint =>
      'Staan je facturen in twee maanden van hetzelfde kwartaal? Kies dan de eerste en de laatste maand ervan. Is de factuur van vorig jaar? Kies dan eerst dat Boekjaar.';

  @override
  String get tutVatSalesTitle => 'Wat je verkocht hebt';

  @override
  String get tutVatSalesBody =>
      'Rooster 45 is de factuur van Brightwheel: 14.500 euro. Rooster 49 is je creditnota. Bekijk ze, en druk op Volgende.';

  @override
  String get tutVatSalesHint =>
      'Er staat geen btw op. Je deed werk bij een bedrijf in België, en dan geeft de klant de btw aan. Dat heet btw verlegd. Geen rooster 49? Dan heb je de creditnota in een andere maand gemaakt.';

  @override
  String get tutVatBehindTitle => 'Wat zit erachter?';

  @override
  String get tutVatBehindBody =>
      'Rooster 59 is de btw die je mag aftrekken. Klik op die rij om te zien waar ze vandaan komt.';

  @override
  String get tutVatBehindHint =>
      'Je ziet de facturen van Voltaic Drives en van Ironbridge Frames. Geen rooster 59, of maar één factuur? Dan staan de andere aankopen in een andere maand.';

  @override
  String get tutVatResultTitle => 'Het resultaat';

  @override
  String get tutVatResultBody =>
      'Sluit het venster. De laatste rij is rooster 72: deze btw krijg je terug. De fiscus moet jou betalen! Druk op Volgende.';

  @override
  String get tutVatResultHint =>
      'Staat er rooster 71? Dan moet je betalen. TradoCraft verstuurt de aangifte niet: Bestand voor Intervat maakt het bestand dat je daar oplaadt. Laat je boekhouder de eerste nakijken.';

  @override
  String get tutVatClientsTitle => 'De klantenlisting';

  @override
  String get tutVatClientsBody =>
      'Eén keer per jaar wil de btw-administratie ook je klanten in België kennen. Kies Klantenlisting (België), en bij Kalenderjaar het jaar van de factuur aan Brightwheel.';

  @override
  String get tutVatClientsHint =>
      'Je ziet eerst vorig jaar, want dat is het jaar dat je normaal indient. Een klant staat erop vanaf meer dan 250 euro in een jaar.';

  @override
  String get tutVatListingTitle => 'Brightwheel staat erop';

  @override
  String get tutVatListingBody =>
      'Er is één regel: Brightwheel, voor 14.300 euro. Dat is de factuur van 14.500 min de creditnota van 200. Druk op Volgende.';

  @override
  String get tutVatListingHint =>
      'Staat er een waarschuwing bovenaan? Dan is het jaar nog niet voorbij. Je dient de listing uiterlijk op 31 maart van het volgende jaar in. Staat er 14.500? Dan heb je de creditnota in het volgende jaar gemaakt.';

  @override
  String get tutVatDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutVatDoneBody =>
      'Je hebt hiervoor geen enkel btw-bedrag ingetypt: dat deden de facturen. Hierna: het jaar afsluiten.';

  @override
  String get tutYearEndTitle => 'Hoe was het jaar?';

  @override
  String get tutYearEndSummary =>
      'Hoed: boekhouding. Maak het jaar klaar om af te sluiten, en bekijk de winst.';

  @override
  String get tutYearEndNeedsTitle => 'Eerst hoofdstuk 16';

  @override
  String get tutYearEndNeedsBody =>
      'Dit hoofdstuk leest de boeken, en er staat (nog) geen klantfactuur in. Rond eerst hoofdstuk 16 af.';

  @override
  String get tutYearEndOpenTitle => 'Open de boekjaren';

  @override
  String get tutYearEndOpenBody =>
      'Kies in Boekhouding Boekjaren. Een boekjaar is het jaar van je boekhouding.';

  @override
  String get tutYearEndOpenHint =>
      'Vaak loopt het van januari tot december, maar het kan ook in een andere maand beginnen.';

  @override
  String get tutYearEndNextTitle => 'Voeg het volgende jaar toe';

  @override
  String get tutYearEndNextBody =>
      'Druk op Nieuw boekjaar. TradoCraft stelt de eerste dag na het laatste jaar voor. Druk op OK.';

  @override
  String get tutYearEndNextHint =>
      'Zonder volgend jaar kun je na de laatste dag van dit jaar geen factuur meer boeken.';

  @override
  String get tutYearEndOfficialTitle => 'Je officiële boekhouding';

  @override
  String get tutYearEndOfficialBody =>
      'Zet TradoCraft is onze officiële boekhouding aan, en druk op Opslaan.';

  @override
  String get tutYearEndOfficialHint =>
      'Vraag het in je eigen bedrijf eerst aan je boekhouder. Staat je officiële boekhouding in een ander pakket, dan sluit je het jaar daar af.';

  @override
  String get tutYearEndCloseTitle => 'Sluit het jaar af';

  @override
  String get tutYearEndCloseBody =>
      'Klik op het jaar van je facturen om het te openen, en druk op Jaar afsluiten. Er gebeurt nog niets: je ziet eerst wat het zal doen.';

  @override
  String get tutYearEndCloseHint =>
      'Weet je niet welk jaar? Het andere heeft geen opbrengsten.';

  @override
  String get tutYearEndResultTitle => 'De winst';

  @override
  String get tutYearEndResultBody =>
      'Je ziet wat er binnenkwam, wat het kostte, en de winst die overblijft: meer dan 12.000 euro. Die gaat naar Retained earnings, de winst die in het bedrijf blijft. Druk op Annuleren, en dan op Volgende.';

  @override
  String get tutYearEndResultHint =>
      'Is het jaar nog niet voorbij? Dan kun je het nu niet afsluiten, en dat is juist. Druk na de laatste dag op dezelfde knop: je maanden gaan dicht, en niemand verandert ze nog per ongeluk.';

  @override
  String get tutYearEndDoneTitle => 'Wat je geleerd hebt';

  @override
  String get tutYearEndDoneBody =>
      'Eén knop, en het jaar is klaar voor je boekhouder. Hierna: wat je goederen echt kosten.';

  @override
  String get tutLandedTitle => 'Wat kostte het echt?';

  @override
  String get tutLandedSummary =>
      'Hoed: inkoper. Maak de rekening van het transport een deel van wat je goederen kosten, en bekijk wat je voorraad waard is.';

  @override
  String get tutLandedNeedsTitle => 'Eerst hoofdstuk 6';

  @override
  String get tutLandedNeedsBody =>
      'Dit hoofdstuk heeft de goederen uit hoofdstuk 6 in je magazijn nodig, en die zijn er (nog) niet. Rond eerst hoofdstuk 6 af.';

  @override
  String get tutLandedInvoiceTitle => 'Een rekening voor het transport';

  @override
  String get tutLandedInvoiceBody =>
      'Voltaic Drives stuurt een rekening voor het transport van je order. Maak in Financiën een inkoopfactuur voor Voltaic, nummer TUT-INV-004, laat de order leeg en voeg één regel toe: omschrijving Transport, aantal 1, eenheidsprijs 180. Sla dan op.';

  @override
  String get tutLandedInvoiceHint =>
      'Stuurt de vervoerder je een rekening, of de douane? Dat werkt net zo: de factuur kan van elke leverancier komen.';

  @override
  String get tutLandedApproveTitle => 'Goedkeuren met een reden';

  @override
  String get tutLandedApproveBody =>
      'Ook nu is er geen order om mee te vergelijken. Druk op Goedkeuren en geef een reden, bijvoorbeeld transport van onze order.';

  @override
  String get tutLandedChooseTitle => 'Welke goederen bracht het?';

  @override
  String get tutLandedChooseBody =>
      'Druk op de regel van de factuur op Verdelen over ontvangsten. Vink beide leveringen aan, kies Aantal en druk op Toon de verdeling.';

  @override
  String get tutLandedChooseHint =>
      'Waarde geeft het meeste aan dure goederen, en Gewicht aan zware goederen. Voor Gewicht heeft elk product een gewicht nodig. Al anders verdeeld? Druk dan eerst op Terugnemen bij de factuur.';

  @override
  String get tutLandedBookTitle => 'Twee euro per stuk';

  @override
  String get tutLandedBookBody =>
      '180 euro voor 90 stuks: elk stuk draagt 2 euro. Bekijk de kolommen en druk op Verdelen over ontvangsten.';

  @override
  String get tutLandedBookHint =>
      'Geen 2 euro per stuk? Druk op Terug, vink beide leveringen aan en kies Aantal. Al geboekt? Druk bij de factuur op Terugnemen, en verdeel opnieuw.';

  @override
  String get tutLandedResultTitle => 'Nog in voorraad, of al weg?';

  @override
  String get tutLandedResultBody =>
      'De goederen die nog in je magazijn liggen, zijn nu meer waard. Voor de goederen die al weg zijn, is het bedrag een prijsverschil: een kost, want hun voorraad is weg. Druk op Volgende.';

  @override
  String get tutLandedResultHint =>
      'Verkeerde leveringen? Druk op Terugnemen. Het bedrag is dan weer een kost, en je kunt het anders verdelen.';

  @override
  String get tutLandedValueTitle => 'Wat is je voorraad waard?';

  @override
  String get tutLandedValueBody =>
      'Ga naar Voorraad en druk op Voorraadwaarde. Deze pagina toont wat de goederen in je magazijn gekost hebben, per product en in totaal.';

  @override
  String get tutLandedValueHint =>
      'Zie je die knop niet? Dan mag je geen kostprijzen zien. Een beheerder kan dat aanpassen.';

  @override
  String get tutLandedMotorTitle => 'Een motor kost 122 euro';

  @override
  String get tutLandedMotorBody =>
      'Bovenaan staat de totale waarde van je voorraad. Zoek daaronder de 3-Phase AC Motor: de gemiddelde kostprijs is nu 122 euro, niet de 120 van de order. Druk erop om te zien waarom.';

  @override
  String get tutLandedMotorHint =>
      'Vraagt je boekhouder de voorraadwaarde op het einde van het jaar? Druk bovenaan op de datum en kies de laatste dag van vorig jaar. Kies daarna weer vandaag: de motor was er toen nog niet.';

  @override
  String get tutLandedWhyTitle => 'Wat veranderde de kostprijs?';

  @override
  String get tutLandedWhyBody =>
      'Onder Kostprijs zie je alles wat de kostprijs veranderd heeft, het nieuwste eerst. Bijkomende kosten, van je factuur TUT-INV-004, brachten de gemiddelde kostprijs van 120 naar 122 euro. Druk op Volgende.';

  @override
  String get tutLandedDoneTitle => 'De hele prijs';

  @override
  String get tutLandedDoneBody =>
      'De prijs op de order is niet de hele prijs, en nu weet je waar je de rest ziet. Nu is het magazijn aan de beurt: de motoren die je in hoofdstuk 26 bestelde, zijn onderweg.';

  @override
  String get tutPutAwayTitle => 'Waar gaan de goederen heen?';

  @override
  String get tutPutAwaySummary =>
      'Hoed: magazijn. Ontvang de motoren aan de deur en laat een regel zeggen in welk rek ze horen.';

  @override
  String get tutPutAwayNeedsTitle => 'Eerst hoofdstuk 26';

  @override
  String get tutPutAwayNeedsBody =>
      'Dit hoofdstuk heeft de motoren nodig die je in hoofdstuk 26 bestelde, en daar is (nog) geen goedgekeurde order voor. Rond eerst hoofdstuk 26 af.';

  @override
  String get tutPutAwayPlacesTitle => 'Een deur en een rek';

  @override
  String get tutPutAwayPlacesBody =>
      'Tot nu toe lag alles op één grote plaats: MAIN. Ga naar Voorraad en druk op Magazijnen. Druk bij het magazijn MAIN op het icoon Nieuwe locatie en maak de locatie IN. Doe dat nog eens voor M-01, het rek voor de motoren.';

  @override
  String get tutPutAwayPlacesHint =>
      'De code moet precies IN en M-01 zijn: de volgende stappen gebruiken ze. Elke locatie krijgt haar eigen barcode, die je als etiket kunt afdrukken.';

  @override
  String get tutPutAwayReceivingTitle => 'Hier komen goederen binnen';

  @override
  String get tutPutAwayReceivingBody =>
      'Druk op de locatie IN. Kies Ontvangst als Type en sla op. TradoCraft weet nu dat goederen daar binnenkomen en nog ingeslagen moeten worden.';

  @override
  String get tutPutAwayReceivingHint =>
      'M-01 blijft Opslag: daar bewaar je goederen. Heb je van M-01 ook een ontvangstlocatie gemaakt? Druk erop, kies Opslag en sla op.';

  @override
  String get tutPutAwayRuleTitle => 'Motoren gaan naar M-01';

  @override
  String get tutPutAwayRuleBody =>
      'Ga terug naar Voorraad, druk op Inslag en dan op Inslagregels. Druk op Nieuwe regel. Kies Product bij Voor, zoek MOT-3P-055 op, kies M-01 bij Naar en sla op.';

  @override
  String get tutPutAwayRuleHint =>
      'Een regel kan ook voor een hele productfamilie gelden, of voor alles. De regel voor het product gaat voor. Zie je een ander magazijn? Kies bovenaan MAIN.';

  @override
  String get tutPutAwayReceiveTitle => 'De motoren zijn er';

  @override
  String get tutPutAwayReceiveBody =>
      'De vrachtwagen staat aan de deur met de 13 motoren van hoofdstuk 26. Open de inkooporder, druk op Goederen ontvangen en kijk naar de bestemming: TradoCraft koos al IN. Druk nog eens op Goederen ontvangen.';

  @override
  String get tutPutAwayReceiveHint =>
      'Is de bestemming leeg, kies dan MAIN/IN. TradoCraft kiest ze alleen zelf als er één ontvangstlocatie is.';

  @override
  String get tutPutAwayListTitle => 'Wat moet nog ingeslagen worden?';

  @override
  String get tutPutAwayListBody =>
      'Ga naar Voorraad en druk op Inslag. Daar zijn de motoren: ze staan in IN, en de regel zegt dat ze naar M-01 gaan.';

  @override
  String get tutPutAwayListHint =>
      'Staat er niets? Dan zijn de motoren op een andere locatie ontvangen. Zet ze met Verplaatsen op de voorraadpagina van de motor in IN, en open Inslag opnieuw.';

  @override
  String get tutPutAwayGoodsTitle => 'Scan de motoren';

  @override
  String get tutPutAwayGoodsBody =>
      'Neem de motoren en scan er één: typ MOT-3P-055 in het scanveld en druk op Enter. TradoCraft zegt waar je heen moet.';

  @override
  String get tutPutAwayGoodsHint =>
      'Je kunt de motoren ook in de lijst aanklikken. Sla je er minder in, pas dan het aantal aan.';

  @override
  String get tutPutAwayRackTitle => 'Scan het rek';

  @override
  String get tutPutAwayRackBody =>
      'Je staat voor M-01. Scan het etiket: typ MAIN-M-01 en druk op Enter. Daarmee is de verplaatsing geboekt, je hoeft verder niets in te drukken.';

  @override
  String get tutPutAwayRackHint =>
      'Is het rek vol? Scan een ander. TradoCraft toont het eerst, en boekt als je het een tweede keer scant.';

  @override
  String get tutPutAwayStockTitle => 'Iedereen vindt ze terug';

  @override
  String get tutPutAwayStockBody =>
      'Dit is de voorraadpagina van de motor. Bij Voorraad per locatie zie je welke motoren in M-01 liggen, en welke nog in MAIN. Druk op Volgende.';

  @override
  String get tutPutAwayDoneTitle => 'Alles op zijn plaats';

  @override
  String get tutPutAwayDoneBody =>
      'Niemand hoeft te onthouden waar de motoren heen gaan: de regel weet het. Maar het rek is ver van de productie, en dat kost veel stappen. Het volgende hoofdstuk doet daar iets aan.';

  @override
  String get tutReplenishTitle => 'De plank is bijna leeg';

  @override
  String get tutReplenishSummary =>
      'Hoed: magazijn. Maak een plank met motoren dicht bij de productie, en vul ze aan uit het rek voor ze leeg is.';

  @override
  String get tutReplenishNeedsTitle => 'Eerst hoofdstuk 33';

  @override
  String get tutReplenishNeedsBody =>
      'Dit hoofdstuk heeft motoren nodig die vrij zijn in een opslaglocatie van het magazijn MAIN, en die zijn er (nog) niet. Rond eerst hoofdstuk 33 af.';

  @override
  String get tutReplenishShelfTitle => 'Een plank dichtbij';

  @override
  String get tutReplenishShelfBody =>
      'Het rek M-01 is ver weg, en de productie heeft de hele dag motoren nodig. Een kleine plank dichtbij spaart veel stappen uit. Ga naar Voorraad en druk op Magazijnen. Druk bij het magazijn MAIN op het icoon Nieuwe locatie en maak de locatie P-01.';

  @override
  String get tutReplenishShelfHint =>
      'De code moet precies P-01 zijn: de volgende stappen gebruiken ze.';

  @override
  String get tutReplenishPickingTitle => 'Een plaats om van te picken';

  @override
  String get tutReplenishPickingBody =>
      'Druk op de locatie P-01. Kies Picken als Type en sla op. Orders nemen hun goederen nu eerst van deze plank.';

  @override
  String get tutReplenishPickingHint =>
      'Tenminste bij goederen met dezelfde houdbaarheidsdatum: wat het eerst vervalt, gaat nog altijd eerst.';

  @override
  String get tutReplenishLevelTitle => 'Minstens 4, hoogstens 10';

  @override
  String get tutReplenishLevelBody =>
      'Ga terug naar Voorraad, druk op Picklocaties aanvullen en dan op Minimum en maximum. Druk op Product toevoegen. Zoek MOT-3P-055 op, kies P-01 als picklocatie, 4 als minimum en 10 als maximum, en sla op.';

  @override
  String get tutReplenishLevelHint =>
      'Onder het minimum stelt TradoCraft voor om de plank aan te vullen tot het maximum. Zo loopt niemand voor één motor. Zie je een ander magazijn? Kies bovenaan MAIN.';

  @override
  String get tutReplenishListTitle => 'Wat moet aangevuld worden?';

  @override
  String get tutReplenishListBody =>
      'Ga naar Voorraad en druk op Picklocaties aanvullen. De plank is leeg, dus ze staat op de lijst: 10 motoren, van M-01 naar P-01.';

  @override
  String get tutReplenishListHint =>
      'Staat er dat er niet genoeg vrij is in opslag? Dan zijn de motoren gereserveerd voor orders, of moeten ze nog ingeslagen worden.';

  @override
  String get tutReplenishGoodsTitle => 'Neem de motoren';

  @override
  String get tutReplenishGoodsBody =>
      'Ga naar het rek en scan een motor: typ MOT-3P-055 in het scanveld en druk op Enter. TradoCraft zegt waar je hem haalt en waar je hem heen brengt.';

  @override
  String get tutReplenishGoodsHint =>
      'Sta je bij een rek en wil je weten wat je daar moet nemen? Scan het rek: TradoCraft toont het. Je kunt de motoren ook in de lijst aanklikken.';

  @override
  String get tutReplenishFillTitle => 'Vul de plank';

  @override
  String get tutReplenishFillBody =>
      'Breng ze naar de plank en scan het etiket: typ MAIN-P-01 en druk op Enter. Daarmee is de verplaatsing geboekt.';

  @override
  String get tutReplenishFillHint =>
      'Neem je er meer of minder? Pas het aantal aan voor je de plank scant. Zolang er minder dan 4 liggen, blijft ze op de lijst staan.';

  @override
  String get tutReplenishStockTitle => 'Binnen handbereik';

  @override
  String get tutReplenishStockBody =>
      'Dit is de voorraadpagina van de motor. Bij Voorraad per locatie zie je de motoren in P-01. Het totaal is niet veranderd: ze zijn alleen verhuisd. Druk op Volgende.';

  @override
  String get tutReplenishDoneTitle => 'Nooit een lege plank';

  @override
  String get tutReplenishDoneBody =>
      'Bekijk de lijst Picklocaties aanvullen één keer per dag, en de plank is gevuld voor iemand er voor niets staat. Maar niet alleen hier zijn motoren nodig: ook het andere magazijn vraagt er. Dat is het volgende hoofdstuk.';

  @override
  String get tutTransferTitle => 'Onderweg';

  @override
  String get tutTransferSummary =>
      'Hoed: magazijn. Stuur motoren naar het andere magazijn, en ontvang ze daar in twee keer.';

  @override
  String get tutTransferNeedsTitle => 'Motoren en twee magazijnen';

  @override
  String get tutTransferNeedsBody =>
      'Dit hoofdstuk heeft zes motoren nodig die vrij zijn op één plaats in het magazijn MAIN, en het magazijn met wisselstukken TUT van hoofdstuk 21. Een van de twee is er (nog) niet. Rond eerst hoofdstuk 21 en 33 af.';

  @override
  String get tutTransferCreateTitle => 'Van MAIN naar TUT';

  @override
  String get tutTransferCreateBody =>
      'Het magazijn met wisselstukken, TUT, vraagt zes motoren. Ga naar Voorraad, druk op Transfers tussen magazijnen en dan op Nieuwe transfer. Kies MAIN bij Van en TUT bij Naar, en druk op Nieuwe transfer.';

  @override
  String get tutTransferCreateHint =>
      'Een transfer is een lijst van goederen die samen reizen. Verwacht op hoeft niet, maar met een datum toont TradoCraft welke goederen te laat zijn.';

  @override
  String get tutTransferGoodsTitle => 'Zes motoren';

  @override
  String get tutTransferGoodsBody =>
      'Druk op Goederen toevoegen en zoek MOT-3P-055 op. Kies bij Genomen uit een plaats waar er minstens 6 liggen, vul 6 in en druk op Goederen toevoegen.';

  @override
  String get tutTransferGoodsHint =>
      'Scannen kan ook: eerst de locatie, dan elke motor. Is het een ander aantal dan 6? Verwijder de regel met de vuilnisbak en voeg de motoren opnieuw toe.';

  @override
  String get tutTransferSendTitle => 'De bestelwagen vertrekt';

  @override
  String get tutTransferSendBody =>
      'Druk op Verzenden, en nog eens op Verzenden. De motoren verlaten nu het magazijn.';

  @override
  String get tutTransferSendHint =>
      'Zolang je niet verzendt, kun je alles nog wijzigen, of de transfer annuleren.';

  @override
  String get tutTransferUnderwayTitle => 'Niet hier en niet daar';

  @override
  String get tutTransferUnderwayBody =>
      'Dit is de voorraadpagina van de motor. De motoren die je verstuurde liggen niet meer in MAIN, en nog niet in TUT. Bovenaan, bij Onderweg, zie je ze. Zo raakt er niets kwijt tussen twee gebouwen. Druk op Volgende.';

  @override
  String get tutTransferPartTitle => 'Maar vijf in de doos';

  @override
  String get tutTransferPartBody =>
      'De bestelwagen komt aan, en je telt vijf motoren. Open de transfer, vul 5 in bij de motoren, kies MAIN bij Ontvangen in, en druk op Ontvangen.';

  @override
  String get tutTransferPartHint =>
      'MAIN is ook de naam van een plaats in het magazijn TUT. Je kunt ook elke motor scannen: TradoCraft telt mee.';

  @override
  String get tutTransferRestTitle => 'De laatste';

  @override
  String get tutTransferRestBody =>
      'De zesde motor is nog onderweg: TradoCraft onthoudt dat. Een dag later komt hij aan. Druk op Alles is aangekomen en dan op Ontvangen.';

  @override
  String get tutTransferRestHint =>
      'Komt iets nooit aan? Dan schrijf je het af als verloren, met de reden. En met Terugsturen gaat het terug naar de plaats waar het vandaan kwam.';

  @override
  String get tutTransferStockTitle => 'Veilig aangekomen';

  @override
  String get tutTransferStockBody =>
      'Op de voorraadpagina zie je de motoren die aankwamen nu in TUT/MAIN, en er is niets meer onderweg. Druk op Volgende.';

  @override
  String get tutTransferDoneTitle => 'Niets kwijt onderweg';

  @override
  String get tutTransferDoneBody =>
      'Tussen vertrek en aankomst hebben goederen ook een plaats: onderweg. Wie ze zoekt, vindt ze. Maar ligt wat het systeem zegt ook echt in het rek? Dat zie je in het volgende hoofdstuk.';

  @override
  String get tutCycleTitle => 'Elke dag een beetje tellen';

  @override
  String get tutCycleSummary =>
      'Laat TradoCraft de tellingen plannen, tel een fout aantal twee keer, en zie hoe nauwkeurig de voorraad is.';

  @override
  String get tutCycleNeedsTitle => 'Eerst: motoren in MAIN';

  @override
  String get tutCycleNeedsBody =>
      'Dit hoofdstuk heeft motoren nodig in het magazijn MAIN. Die zijn er (nog) niet. Werk eerst hoofdstuk 33 af.';

  @override
  String get tutCyclePlanTitle => 'Geen teldag meer';

  @override
  String get tutCyclePlanBody =>
      'Eén keer per jaar het hele magazijn tellen legt al het werk stil. Elke dag een beetje is beter. Ga naar Voorraad en druk op Inventarisaties, dan op Geplande tellingen en Instellingen. Kijk of de schakelaar bovenaan aan staat en of er 5 staat bij % van de voorraad, en sla op.';

  @override
  String get tutCyclePlanHint =>
      'Zie je een ander magazijn? Kies dan eerst bovenaan MAIN. De instellingen zeggen hoe vaak elke klasse geteld wordt, en vanaf welk verschil iets opnieuw geteld wordt.';

  @override
  String get tutCycleClassesTitle => 'A, B en C';

  @override
  String get tutCycleClassesBody =>
      'TradoCraft maakte drie klassen, volgens de waarde van wat verbruikt werd. In klasse A zitten de motoren en de transportbanden: het meeste geld, dus elke 30 dagen geteld. De aandrijvingen zijn B. De PLC is C: één keer per jaar is genoeg. Druk op Volgende.';

  @override
  String get tutCycleClassesHint =>
      'Je kunt de klasse van een product ook zelf kiezen, in de lijst op deze pagina.';

  @override
  String get tutCycleNowTitle => 'De telling van vandaag';

  @override
  String get tutCycleNowBody =>
      'Vanaf nu kijkt TradoCraft elke werkdag wat er geteld moet worden, en maakt daar een telling van. Je hoeft daar niet op te wachten: druk op Nu een telling maken.';

  @override
  String get tutCycleNowHint =>
      'Op de lijst staat iets van elke klasse die aan de beurt is. De volgende geplande telling komt pas als deze geboekt is.';

  @override
  String get tutCycleFirstTitle => 'Twee motoren?';

  @override
  String get tutCycleFirstBody =>
      'In het rek zie je maar 2 motoren. Vul 2 in bij de motoren. Vul bij de andere producten het aantal onder Verwacht in. Druk dan op Nakijken.';

  @override
  String get tutCycleFirstHint =>
      'Verschillen 2 motoren niet van wat verwacht wordt? Vul dan een aantal in dat duidelijk te laag is. Collega\'s die geen voorraadbeheerder zijn, zien niet wat er verwacht wordt, dus zij moeten echt tellen.';

  @override
  String get tutCycleSecondTitle => 'Opnieuw tellen';

  @override
  String get tutCycleSecondBody =>
      'Dat verschilt te veel, dus TradoCraft vraagt een tweede telling. Je kijkt achter de doos, en daar staat de derde motor. Vul bij de motoren het verwachte aantal in, druk op Inventarisatie boeken en bevestig.';

  @override
  String get tutCycleSecondHint =>
      'De tweede telling geldt. Is er nog altijd een verschil? Dan corrigeert het boeken de voorraad.';

  @override
  String get tutCycleAccuracyTitle => 'Hoe nauwkeurig is de voorraad?';

  @override
  String get tutCycleAccuracyBody =>
      'Ga terug naar Inventarisaties en druk op Nauwkeurigheid van de voorraad. Hier zie je hoeveel van de getelde lijnen juist waren. De motoren tellen als juist, dankzij de tweede telling. Onderaan staat de transportband die in hoofdstuk 20 ontbrak. Druk op Volgende.';

  @override
  String get tutCycleDoneTitle => 'Voorraad waar je op kunt rekenen';

  @override
  String get tutCycleDoneBody =>
      'Elke dag een beetje tellen, en het vaakst waar het geld zit: zo blijft de voorraad het hele jaar juist. In het volgende hoofdstuk belt een leverancier met slecht nieuws over goederen die je al verkocht hebt.';

  @override
  String get tutRecallTitle => 'Een slecht lot terugroepen';

  @override
  String get tutRecallSummary =>
      'Een lot blijkt slecht te zijn: blokkeer het, bekijk welke klanten het hebben, en bereik ze allemaal.';

  @override
  String get tutRecallGoodsTitle => 'Slecht nieuws over een lot';

  @override
  String get tutRecallGoodsBody =>
      'Voltaic belt. De lichtsensoren van lot LS-2024-07 vallen uit als ze warm worden. Een deel is al verkocht. De knop hieronder zet die sensoren in TradoCraft: er kwamen er 20 binnen, 6 gingen naar Brightwheel en 4 naar Alpha Installaties.';

  @override
  String get tutRecallGoodsHint =>
      'De knop maakt het product TUT-SENSOR, dat per lot wordt bijgehouden, en legt er een lot van in het magazijn TUT. Een lot is een groep goederen die samen gemaakt zijn en één nummer delen. Daarna verzendt de knop twee orders.';

  @override
  String get tutRecallGoodsAction => 'Zet de sensoren klaar';

  @override
  String get tutRecallOpenTitle => 'Zoek het lot';

  @override
  String get tutRecallOpenBody =>
      'Ga naar Voorraad en druk op Loten. Open het lot LS-2024-07. Je ziet dat er nog 10 sensoren zijn.';

  @override
  String get tutRecallOpenHint =>
      'Zie je het niet? Typ LS-2024 in het zoekveld.';

  @override
  String get tutRecallBlockTitle => 'Eerst tegenhouden';

  @override
  String get tutRecallBlockBody =>
      'Niemand mag de 10 sensoren die er nog zijn verzenden. Druk op Blokkeren, typ Valt uit bij warmte als reden, en druk nog eens op Blokkeren.';

  @override
  String get tutRecallBlockHint =>
      'Een geblokkeerd lot kan niet gereserveerd, verzonden of gebruikt worden, waar het ook ligt. Alleen een voorraadbeheerder kan het weer vrijgeven.';

  @override
  String get tutRecallTraceTitle => 'Wie heeft de andere?';

  @override
  String get tutRecallTraceBody =>
      'Druk op Herkomst en bestemming. TradoCraft volgt het lot: wat er binnenkwam, wat er buitenging, en welke klanten het kregen. Je ziet Alpha Installaties en Brightwheel. Druk op Volgende.';

  @override
  String get tutRecallTraceHint =>
      'Zijn de sensoren ingebouwd in iets met een eigen lot- of serienummer? Dan gaat het spoor vanaf daar verder, tot bij wie dat heeft. Als er iemand kan ontbreken, staat dat erbij.';

  @override
  String get tutRecallCallTitle => 'Roep ze terug';

  @override
  String get tutRecallCallBody =>
      'Druk op deze pagina op Terugroepen. Typ Valt uit bij warmte als reden en druk nog eens op Terugroepen. TradoCraft maakt een terugroeping, met beide klanten en wat elk van hen kreeg.';

  @override
  String get tutRecallCallHint =>
      'Een terugroeping bewaart deze lijst, zodat niemand vergeten wordt. Eén serienummer roep je op dezelfde manier terug.';

  @override
  String get tutRecallPhoneTitle => 'Alpha aan de telefoon';

  @override
  String get tutRecallPhoneBody =>
      'Je belt Alpha Installaties, en zij sturen hun 4 sensoren vandaag terug. Druk op het potlood naast Alpha Installaties. Typ Gebeld, stuurt ze terug als opmerking, zet Afgehandeld aan, en sla op.';

  @override
  String get tutRecallPhoneHint =>
      'Heb je per ongeluk Brightwheel gekozen? Druk op het potlood naast Brightwheel en zet Afgehandeld weer uit.';

  @override
  String get tutRecallWriteTitle => 'Een mail naar de anderen';

  @override
  String tutRecallWriteBody(String goods) {
    return 'Brightwheel neemt de telefoon niet op. Druk op De klanten schrijven. Typ als onderwerp Please send back your sensors. Typ als bericht You received: $goods en druk op Opslaan en bekijken.';
  }

  @override
  String tutRecallWriteHint(String goods) {
    return 'TradoCraft vervangt $goods door wat elke klant kreeg. Zegt het voorbeeld dat er iets ontbreekt? Brightwheel krijgt de tekst in de eigen taal, dus kies die eerst bij Taal.';
  }

  @override
  String get tutRecallSendTitle => 'Eerst lezen, dan versturen';

  @override
  String get tutRecallSendBody =>
      'Open Brightwheel in het voorbeeld: daar staan de 6 sensoren, met hun lot en leveringsbon. Alpha staat er niet bij, want die is afgehandeld. Druk op Mailing bevestigen en dan op Mailing klaarzetten.';

  @override
  String get tutRecallSendHint =>
      'Er gaat niets echt weg uit deze oefenomgeving. Een terugroeping gaat ook naar klanten die zich voor mailings hebben uitgeschreven, want zij moeten het weten.';

  @override
  String get tutRecallAnswerTitle => 'Brightwheel antwoordt';

  @override
  String get tutRecallAnswerBody =>
      'Ook Brightwheel stuurt de sensoren terug. Een verstuurde mail zegt dat niet, dus dat doe jij. Ga terug naar de terugroeping, druk op het potlood naast Brightwheel, zet Afgehandeld aan, en sla op.';

  @override
  String get tutRecallAnswerHint =>
      'De terugroeping toont voor elke klant of de mail verstuurd is, en wat er is afgesproken.';

  @override
  String get tutRecallCloseTitle => 'Iedereen is bereikt';

  @override
  String get tutRecallCloseBody =>
      '2 van 2 afgehandeld. Pas nu kun je op Terugroeping afsluiten drukken.';

  @override
  String get tutRecallCloseHint =>
      'Zolang er één klant wacht, kan de terugroeping niet afgesloten worden. Staat er dat de mail naar Brightwheel niet verstuurd is? Deze oefenomgeving verstuurt zelf geen mails, en TradoCraft houdt een wachtende mail tegen als de klant al is afgehandeld.';

  @override
  String get tutRecallDoneTitle => 'Niemand is vergeten';

  @override
  String get tutRecallDoneBody =>
      'Van een telefoontje naar twee klanten die weten wat ze moeten doen, in een paar minuten. Hierna: vooruitkijken naar wat je gaat verkopen.';

  @override
  String get tutAheadTitle => 'Vooruitkijken';

  @override
  String get tutAheadSummary =>
      'Hoed: planner. Er is nog niets besteld, maar je weet dat het komt. Koop en maak op tijd, ook als de leverancier gesloten is.';

  @override
  String get tutAheadForecastTitle => 'Wat ga je verkopen?';

  @override
  String get tutAheadForecastBody =>
      'Brightwheel blijft groeien. Je verwacht over twee maanden 20 transportbanden te verkopen. Open Planningsvoorstellen, druk op Verkoopprognoses en dan op Nieuwe prognose. Kies CONV-BELT-1M, neem als eerste periode de maand na de volgende maand, typ 20 en sla op.';

  @override
  String get tutAheadForecastHint =>
      'Een prognose is wat je verwacht, geen order. Heb je een andere maand of een ander aantal gekozen? Verwijder de prognose met de prullenbak en voeg een nieuwe toe.';

  @override
  String get tutAheadRunTitle => 'Laat TradoCraft rekenen';

  @override
  String get tutAheadRunBody =>
      'Ga terug naar de planningsvoorstellen en druk op Planning uitvoeren. TradoCraft telt nu ook mee wat je verwacht te verkopen.';

  @override
  String get tutAheadRunHint =>
      'De planning kijkt 90 dagen vooruit, en de maand van je prognose valt daarbinnen.';

  @override
  String get tutAheadReadTitle => 'Nog voor iemand bestelt';

  @override
  String get tutAheadReadBody =>
      'Maak 20 transportbanden, en koop 20 motoren en 18 regelaars: er liggen er nog 2 in voorraad. Maar kijk naar de motoren. Bestellen tegen en Nodig tonen dezelfde dag, want TradoCraft weet nog niet wie ze levert. Druk op Volgende.';

  @override
  String get tutAheadReadHint =>
      'Zie je andere aantallen? Dan heb je iets meer gemaakt, gekocht of gebruikt dan in het verhaal. Dat is prima.';

  @override
  String get tutAheadSupplierTitle => 'Wie levert de motoren?';

  @override
  String get tutAheadSupplierBody =>
      'Je koopt de motoren bij Voltaic. Open Inkoop, dan Leveranciers, en kies Voltaic Drives Ltd.';

  @override
  String get tutAheadSupplierHint =>
      'Twee leveranciers verkopen deze motor. Voltaic is goedkoper, en Ironbridge is sneller.';

  @override
  String get tutAheadPreferredTitle => 'Altijd Voltaic';

  @override
  String get tutAheadPreferredBody =>
      'Druk in de prijslijst op het potlood naast MOT-3P-055. De levertijd is 14 dagen. Zet Voorkeursleverancier aan en sla op.';

  @override
  String get tutAheadPreferredHint =>
      'Een product heeft één voorkeursleverancier. De planning neemt daar de levertijd en de prijs van over, en vraagt niet meer bij wie je koopt.';

  @override
  String get tutAheadAgainTitle => 'Reken opnieuw';

  @override
  String get tutAheadAgainBody =>
      'Ga terug naar de planningsvoorstellen en druk nog eens op Planning uitvoeren. Let op de datum op de regel van de motoren.';

  @override
  String get tutAheadAgainHint =>
      'De levertijd telt de dagen waarop de leverancier werkt, dus 14 dagen zijn bijna drie weken.';

  @override
  String get tutAheadClosedTitle => 'Voltaic sluit een week';

  @override
  String get tutAheadClosedBody =>
      'Bij de motoren staat nu Bestellen tegen een dag die ongeveer drie weken eerder valt. Maar Voltaic schrijft dat het die maand gesloten is, van de 10e tot en met de 16e. Open Voltaic, druk op Sluiting toevoegen, kies die dagen in de maand voor je prognose, en sla op.';

  @override
  String get tutAheadClosedHint =>
      'Heb je andere dagen opgeslagen? Verwijder de sluiting met de prullenbak en voeg ze opnieuw toe.';

  @override
  String get tutAheadEarlierTitle => 'Om de gesloten week heen';

  @override
  String get tutAheadEarlierBody =>
      'Voer de planning opnieuw uit. Een gesloten week telt niet mee, dus de motoren moeten een week eerder besteld worden.';

  @override
  String get tutAheadEarlierHint =>
      'Bij de leverancier kun je ook de dagen kiezen waarop hij bestellingen aanneemt. De planning stelt nooit voor om op een andere dag te bestellen.';

  @override
  String get tutAheadOrderTitle => 'De eerste echte order';

  @override
  String get tutAheadOrderBody =>
      'De motoren zijn een week naar voren geschoven, en je weet het op tijd. En daar is Brightwheel al, met een order voor 5 transportbanden in de maand van je prognose. De knop hieronder zet ze in TradoCraft.';

  @override
  String get tutAheadOrderHint =>
      'De knop maakt een offerte, zet die om in een order en bevestigt die. De transportbanden moeten er zijn op de 10e van die maand.';

  @override
  String get tutAheadOrderAction => 'Neem de order aan';

  @override
  String get tutAheadSoldTitle => 'Niets telt dubbel';

  @override
  String get tutAheadSoldBody =>
      'Open Verkoopprognoses opnieuw. Besteld: 5, nog verwacht: 15. De order gebruikt een deel van de prognose, dus je maakt er nog altijd 20 en geen 25. Druk op Volgende.';

  @override
  String get tutAheadSoldHint =>
      'Een order telt mee in de periode waarin hij geleverd moet worden.';

  @override
  String get tutAheadAutomaticTitle => 'Elke ochtend vanzelf';

  @override
  String get tutAheadAutomaticBody =>
      'Open Planningsvoorstellen en druk op Automatische planning. Zet Automatisch plannen aan en sla op. Vanaf nu rekent TradoCraft elke werkdag, nog voor je binnenkomt.';

  @override
  String get tutAheadAutomaticHint =>
      'De pagina toont wanneer de volgende keer is. In deze oefenomgeving gebeurt er op dat moment misschien niets, omdat het programma dat het doet hier meestal niet draait.';

  @override
  String get tutAheadDoneTitle => 'Je bent voor';

  @override
  String get tutAheadDoneBody =>
      'Wat je verwacht, wat er besteld is en wanneer een leverancier gesloten is: TradoCraft weegt het allemaal af, en jij beslist. Hierna: wie maakt het allemaal, en wat kost dat werk?';

  @override
  String get tutBenchesTitle => 'Werkbanken en werkstappen';

  @override
  String get tutBenchesSummary =>
      'Hoed: productieplanner. Vertel TradoCraft waar een transportband gemaakt wordt, in welke stappen en hoe lang dat duurt. Dan weet je wat het werk kost.';

  @override
  String get tutBenchesNeedsTitle => 'Eerst hoofdstuk 1';

  @override
  String get tutBenchesNeedsBody =>
      'Dit hoofdstuk heeft de transportband CONV-BELT-1M met zijn stuklijst nodig en vond die niet. Rond eerst hoofdstuk 1 (Transportbanden & motoren) af.';

  @override
  String get tutBenchesFirstTitle => 'De eerste werkbank';

  @override
  String get tutBenchesFirstBody =>
      'De onderdelen van een transportband kosten geld, maar het werk ook. Open Productie, dan Werkplekken, en druk op Werkplek toevoegen. Code BENCH-1, naam Montagebank 1, kost per uur 45. Sla op.';

  @override
  String get tutBenchesFirstHint =>
      'Een werkplek is een plaats waar gewerkt wordt: een werkbank, een machine of een ploeg. Heb je een andere code of kost opgeslagen? Verbeter die met het potlood.';

  @override
  String get tutBenchesSecondTitle => 'En een tweede';

  @override
  String get tutBenchesSecondBody =>
      'Er staan twee werkbanken in de werkplaats. Voeg de andere op dezelfde manier toe: code BENCH-2, naam Montagebank 2, kost per uur 45.';

  @override
  String get tutBenchesSecondHint =>
      'Zonder eigen uren werkt een werkbank van maandag tot vrijdag, acht uur per dag. Met de klok op de regel verander je dat.';

  @override
  String get tutBenchesRevisionTitle => 'Een nieuwe revisie';

  @override
  String get tutBenchesRevisionBody =>
      'Open CONV-BELT-1M, ga naar Stuklijst en druk op Nieuwe revisie. Ze begint met dezelfde motor en regelaar.';

  @override
  String get tutBenchesRevisionHint =>
      'Een revisie die in gebruik is, kun je niet veranderen. Zo toont een order altijd hoe hij echt gemaakt is. Je werkt daarom in een concept.';

  @override
  String get tutBenchesStepsTitle => 'Hoe maak je er een?';

  @override
  String get tutBenchesStepsBody =>
      'Druk onder Routing twee keer op Bewerking toevoegen. Eerst Monteren: opstellen 60, looptijd per eenheid 60. Dan Proefdraaien: opstellen 0, looptijd per eenheid 15. Allebei op BENCH-1. Druk op Concept opslaan.';

  @override
  String get tutBenchesStepsHint =>
      'Opstellen is de tijd om de werkbank klaar te zetten, één keer per order. Looptijd per eenheid is de tijd voor elke transportband. De stap is klaar als deze getallen en de werkbank kloppen.';

  @override
  String get tutBenchesActivateTitle => 'Vanaf nu';

  @override
  String get tutBenchesActivateBody =>
      'Druk op Activeren. Elke nieuwe productieorder voor deze transportband krijgt deze twee stappen.';

  @override
  String get tutBenchesActivateHint =>
      'Orders die al vrijgegeven waren, houden de revisie waarmee ze begonnen zijn.';

  @override
  String get tutBenchesCostTitle => 'Wat kost het werk?';

  @override
  String get tutBenchesCostBody =>
      'Druk op Kostprijsberekening. De arbeid voor één transportband kost 101,25 euro. Typ nu 10 als hoeveelheid en druk op Berekenen: nog maar 60,75 euro arbeid per stuk, want je stelt de werkbank maar één keer op. Sluit het venster en druk op Volgende.';

  @override
  String get tutBenchesCostHint =>
      'De motor en de regelaar tellen pas mee als ze een standaardkost hebben. Anders is het materiaal 0 en staat dat in de lijst onderaan.';

  @override
  String get tutBenchesBuildTitle => 'Maak er een';

  @override
  String get tutBenchesBuildBody =>
      'Open Productie en druk op Voor voorraad maken. Kies CONV-BELT-1M, laat de hoeveelheid op 1 staan en geef vrij.';

  @override
  String get tutBenchesBuildHint =>
      'Dit hoofdstuk rekent met één transportband. Heb je een andere hoeveelheid vrijgegeven? Geef dan nog een order vrij, voor 1.';

  @override
  String get tutBenchesStartTitle => 'Start de eerste stap';

  @override
  String get tutBenchesStartBody =>
      'De order toont nu twee bewerkingen, elk met de werkbank, de minuten en de dag. Druk op de startknop van Monteren.';

  @override
  String get tutBenchesStartHint =>
      'De eerste stap die begint, start ook de order.';

  @override
  String get tutBenchesFinishTitle => 'Het duurde langer';

  @override
  String get tutBenchesFinishBody =>
      'Er waren twee uur gepland, maar er zat een bout vast. Druk op het vinkje van Monteren, verander de minuten in 150 en rond af.';

  @override
  String get tutBenchesFinishHint =>
      'Heb je afgerond met andere minuten? Druk op het pijltje om de stap te heropenen, en rond ze opnieuw af.';

  @override
  String get tutBenchesCompareTitle => 'Gepland en echt';

  @override
  String get tutBenchesCompareBody =>
      'Kijk bij Kost, lager op de pagina. Gepland: 101,25 euro arbeid voor de hele transportband. Werkelijk: nu al 112,50, en het proefdraaien moet nog komen. Druk op Volgende.';

  @override
  String get tutBenchesCompareHint =>
      'Eén stap die uitloopt zegt weinig. Gebeurt het telkens weer, dan is de tijd in de routing te kort, en je prijs dus te laag.';

  @override
  String get tutBenchesDoneTitle => 'Nu telt het werk ook mee';

  @override
  String get tutBenchesDoneBody =>
      'De werkbanken, de stappen en de minuten: TradoCraft weet nu wat er nodig is om een transportband te maken. Hierna: wat doe je als een werkbank te veel werk heeft?';

  @override
  String get tutFullBenchTitle => 'Een volle werkbank';

  @override
  String get tutFullBenchSummary =>
      'Hoed: productieplanner. Eén werkbank krijgt meer werk dan er in een dag past. Zoek plaats op de andere, en beslis wat eerst gebeurt.';

  @override
  String get tutFullBenchNeedsTitle => 'Eerst hoofdstuk 39';

  @override
  String get tutFullBenchNeedsBody =>
      'Dit hoofdstuk heeft de werkbanken BENCH-1 en BENCH-2 nodig, allebei actief en in dezelfde afdeling, en vond die niet. Rond eerst hoofdstuk 39 (Werkbanken en werkstappen) af, of verbeter de werkbanken met het potlood bij Werkplekken.';

  @override
  String get tutFullBenchRoutingTitle => 'Eerst hoofdstuk 39';

  @override
  String get tutFullBenchRoutingBody =>
      'De transportband CONV-BELT-1M heeft niet de twee werkstappen van hoofdstuk 39 op BENCH-1: Monteren (opstellen 60, looptijd per eenheid 60) en Proefdraaien (opstellen 0, looptijd per eenheid 15). Maak een nieuwe revisie met deze stappen en activeer die.';

  @override
  String get tutFullBenchOrdersTitle => 'Twee orders voor één maandag';

  @override
  String get tutFullBenchOrdersBody =>
      'Twee klanten willen transportbanden in dezelfde week. Druk op de knop hieronder: die geeft een order voor 5 transportbanden vrij en een voor 2, allebei vanaf de eerste vrije maandag.';

  @override
  String get tutFullBenchOrdersHint =>
      'TradoCraft plant de stappen op de werkbank van de stuklijst. Het verschuift zelf geen werk als een dag te vol wordt: dat beslis jij.';

  @override
  String get tutFullBenchOrdersAction => 'Geef de twee orders vrij';

  @override
  String get tutFullBenchNoFreeDay =>
      'In de komende acht weken is er geen maandag waarop beide werkbanken 8 uur vrij zijn. Er is niets vrijgegeven. Controleer onder Productie › Werkplekken of BENCH-1 en BENCH-2 op maandag 8 uur open zijn met een capaciteit van 1, of werk eerst af wat daar gepland staat.';

  @override
  String get tutFullBenchOpenTitle => 'Open de planning';

  @override
  String get tutFullBenchOpenBody =>
      'Open Productie, dan Capaciteit, dan Werkplekplanning. Druk op de pijl naar rechts tot je de week van die maandag ziet.';

  @override
  String get tutFullBenchOpenHint =>
      'Breng me erheen opent meteen de juiste week.';

  @override
  String get tutFullBenchFullTitle => 'Te veel voor één dag';

  @override
  String get tutFullBenchFullBody =>
      'Achter de blokken van BENCH-1 is maandag rood: te veel werk. De twee orders samen vragen daar 645 minuten, en een dag heeft er 480. BENCH-2 heeft niets te doen. Bekijk de vier blokken en druk op Volgende.';

  @override
  String get tutFullBenchFullHint =>
      'Het percentage naast een werkbank gaat over de hele week. Het kan dus laag zijn terwijl één dag te vol is.';

  @override
  String get tutFullBenchMoveTitle => 'Zoek een vrije plaats';

  @override
  String get tutFullBenchMoveBody =>
      'Druk op de genummerde lijst naast BENCH-1. Zoek het Monteren van 3 uur en druk op het vergrootglas ernaast. Druk op Niet vóór en kies die maandag. BENCH-2 is dezelfde dag vrij, BENCH-1 pas later: druk bij BENCH-2 op Hierheen verplaatsen.';

  @override
  String get tutFullBenchMoveHint =>
      'Je kunt het blok ook op de planning naar de rij van BENCH-2 slepen. Geeft dat een probleem, dan zegt TradoCraft het voordat je loslaat.';

  @override
  String get tutFullBenchQueueTitle => 'Wat gebeurt eerst?';

  @override
  String get tutFullBenchQueueBody =>
      'Maandag past weer in één dag. De 2 transportbanden zijn om 11 uur klaar op BENCH-2, terwijl BENCH-1 nog bezig is, dus test die eerst. Sleep in de lijst van BENCH-1 het Proefdraaien van 30 minuten boven dat van 75 minuten. Druk dan op Sluiten.';

  @override
  String get tutFullBenchQueueHint =>
      'Lijst gesloten? Druk weer op de genummerde lijst naast BENCH-1. Proefdraaien kan niet vóór het monteren van dezelfde order op dezelfde werkbank: dat weigert TradoCraft.';

  @override
  String get tutFullBenchDoneTitle => 'De dag past';

  @override
  String get tutFullBenchDoneBody =>
      'Geen werkbank is te vol, en iedereen weet wat eerst komt. Hierna: wat gebeurt er vóór een klant een offerte vraagt?';

  @override
  String get tutFullBenchDoneHint =>
      'Werk dat vóór deze week klaar had moeten zijn, staat rechts van de planning, onder Achterstallige bewerkingen. Misschien zie je daar het proefdraaien van hoofdstuk 39.';

  @override
  String get tutChancesTitle => 'Gaan ze kopen?';

  @override
  String get tutChancesSummary =>
      'Hoed: verkoper. Brightwheel wil misschien een tweede hal vol transportbanden, maar niets is zeker. Volg de kans tot ze ja zeggen.';

  @override
  String get tutChancesNeedsTitle => 'Eerst vroegere hoofdstukken';

  @override
  String get tutChancesNeedsBody =>
      'Dit hoofdstuk heeft de klant Brightwheel Logistics BV (hoofdstuk 10) en de transportband CONV-BELT-1M (hoofdstuk 1) nodig, en vond ze niet allebei. Rond eerst die hoofdstukken af.';

  @override
  String get tutChancesOpenTitle => 'Verkopen die misschien komen';

  @override
  String get tutChancesOpenBody =>
      'Een verkoop begint lang vóór de offerte. Een mogelijke verkoop heet in TradoCraft een opportuniteit. Open Opportuniteiten en kies rechtsboven Bord.';

  @override
  String get tutChancesAddTitle => 'Een tweede hal';

  @override
  String get tutChancesAddBody =>
      'Brightwheel denkt aan een tweede hal. Druk op de + van de kolom “lead”. Titel: Transportbanden voor de tweede hal. Klant: Brightwheel Logistics BV. Verwachte waarde: 29000. Laat de rest zoals het is en druk op Opslaan.';

  @override
  String get tutChancesAddHint =>
      'Een lead heeft 10% kans. Die 29.000 euro telt dus voor 2.900 mee in het gewogen bedrag boven de kolom: wat je echt mag verwachten.';

  @override
  String get tutChancesCallTitle => 'Vergeet niet te bellen';

  @override
  String get tutChancesCallBody =>
      'Open de kaart die je net maakte. De activiteiten staan helemaal onderaan: met Bediening tonen ga je erheen. Druk op Activiteit plannen. Kies Bellen, met als samenvatting: Hoeveel transportbanden hebben ze nodig? De datum staat al op morgen. Druk op Activiteit plannen.';

  @override
  String get tutChancesCallHint =>
      'Elke collega die deze opportuniteit mag zien, ziet dit ook staan. Je kunt het ook aan iemand anders geven.';

  @override
  String get tutChancesCalledTitle => 'Je hebt gebeld';

  @override
  String get tutChancesCalledBody =>
      'Een dag later heb je gebeld. Druk op het vinkje naast de activiteit. Schrijf wat ervan gekomen is, bijvoorbeeld: Twintig, over twee maanden. Druk dan op Afronden.';

  @override
  String get tutChancesCalledHint =>
      'De notitie blijft in de geschiedenis van deze opportuniteit. Een collega die overneemt, leest wat er gezegd is.';

  @override
  String get tutChancesQualifyTitle => 'Ze menen het';

  @override
  String get tutChancesQualifyBody =>
      'Twintig transportbanden: dit is een echt plan. Ga terug naar het bord. Houd de kaart even vast en sleep ze naar de kolom “gekwalificeerd”.';

  @override
  String get tutChancesQualifyHint =>
      'Geen muis? Gebruik de drie puntjes op de kaart. De kans is nu 25%. Met Bewerken op de opportuniteit kun je een ander percentage invullen.';

  @override
  String get tutChancesQuoteTitle => 'Nu een offerte';

  @override
  String get tutChancesQuoteBody =>
      'Open de kaart opnieuw en druk bovenaan op Nieuwe offerte. De klant is al ingevuld. Voeg 20 keer CONV-BELT-1M toe en druk op Concept opslaan.';

  @override
  String get tutChancesQuoteHint =>
      'Begin de offerte hier, niet bij Offertes: dan hoort ze bij deze opportuniteit.';

  @override
  String get tutChancesProposalTitle => 'Vanzelf verplaatst';

  @override
  String get tutChancesProposalBody =>
      'Ga terug naar het bord. De kaart staat nu in “voorstel”, en jij hebt ze niet verplaatst: dat deed de offerte. De kans is 50%, dus ze telt mee voor 14.500 euro. Druk op Volgende.';

  @override
  String get tutChancesProposalHint =>
      'De volgende kolom, “onderhandeling”, is voor als je nog over de prijs praat. Je mag kolommen overslaan.';

  @override
  String get tutChancesLostTitle => 'Niet elke kans lukt';

  @override
  String get tutChancesLostBody =>
      'Bêta Industrie kocht zijn pompen ergens anders. Verplaats de kaart Pump retrofit naar “verloren”. TradoCraft vraagt de reden, bijvoorbeeld: Koos een goedkopere leverancier.';

  @override
  String get tutChancesLostHint =>
      '“Verloren” is de laatste kolom: schuif het bord naar rechts, of gebruik de drie puntjes op de kaart. Zie je Pump retrofit niet? Neem dan een andere kaart, maar niet die van Brightwheel.';

  @override
  String get tutChancesAcceptTitle => 'Ze zeggen ja';

  @override
  String get tutChancesAcceptBody =>
      'Open de offerte voor Brightwheel. Druk op Markeren als verzonden. Een week later zijn ze akkoord: druk op Aanvaard.';

  @override
  String get tutChancesAcceptHint =>
      'Omzetten naar order doet hetzelfde en maakt ook de order. Wij stoppen bij de ja: hoofdstukken 12 en 15 lieten zien wat daarna komt.';

  @override
  String get tutChancesDoneTitle => 'Gewonnen!';

  @override
  String get tutChancesDoneBody =>
      'Kijk op het bord: de kaart staat in “gewonnen”, opnieuw vanzelf. Hierna: wie zijn je beste klanten?';

  @override
  String get tutChancesDoneHint =>
      'Gewonnen en verloren opportuniteiten blijven op het bord staan. De redenen bij de verloren kansen tonen wat de volgende keer beter kan.';

  @override
  String get tutReportTitle => 'Wie koopt het meest?';

  @override
  String get tutReportSummary =>
      'Hoed: manager. Je hebt een vraag, en geen enkele pagina geeft er een antwoord op. Bouw je eigen rapport en krijg het elke maandag per mail.';

  @override
  String get tutReportNeedsTitle => 'Eerst vroegere hoofdstukken';

  @override
  String get tutReportNeedsBody =>
      'Dit hoofdstuk vergelijkt klanten en heeft dus orders van minstens twee klanten nodig. Rond eerst hoofdstukken 12 en 21 af.';

  @override
  String get tutReportOpenTitle => 'Je eigen vraag';

  @override
  String get tutReportOpenBody =>
      'Wie zijn je beste klanten? Open Rapporten, in de groep Inzicht, en druk op Nieuw rapport.';

  @override
  String get tutReportCountTitle => 'Hoeveel orders per klant?';

  @override
  String get tutReportCountBody =>
      'Kies Orders bij Rapport over. Druk op Groepering toevoegen en kies Klant. Druk dan op Kolom toevoegen: Aantal records is al gekozen. Druk onderaan op Uitvoeren.';

  @override
  String get tutReportCountHint =>
      'Groeperen zet alle orders van één klant samen op één regel. Zonder groepering zie je elke order apart.';

  @override
  String get tutReportTotalTitle => 'Hoeveel geld?';

  @override
  String get tutReportTotalBody =>
      'Het aantal orders zegt niet alles. Druk opnieuw op Kolom toevoegen. Veld: Totaal. Samenvatting: Som. Druk dan op Sortering toevoegen, kies Totaal (som) en zet Aflopend aan. Druk op Uitvoeren.';

  @override
  String get tutReportTotalHint =>
      'Aflopend betekent: het hoogste bedrag eerst. Pagina gesloten vóór je opgeslagen had? Begin dan opnieuw aan het rapport.';

  @override
  String get tutReportChartTitle => 'In één oogopslag';

  @override
  String get tutReportChartBody =>
      'Kies Taart bij Grafiek. Categorieën blijft Klant. Kies bij Waarden Totaal (som). Druk op Uitvoeren. Brightwheel brengt bijna alles binnen.';

  @override
  String get tutReportChartHint =>
      'TradoCraft tekent de aandelen als balken, met het percentage ernaast. Eén heel grote klant is fijn, maar ook een risico: wat als die vertrekt?';

  @override
  String get tutReportSaveTitle => 'Bewaar het';

  @override
  String get tutReportSaveBody =>
      'Ga naar de bovenkant van de pagina. Naam: Wie koopt het meest? Zet Delen met iedereen in het bedrijf aan. Druk dan op Opslaan.';

  @override
  String get tutReportSaveHint =>
      'TradoCraft bewaart de vraag, niet het antwoord. Telkens als je het rapport opent, telt het opnieuw. Een collega die geen orders mag zien, ziet dit rapport ook niet.';

  @override
  String get tutReportPdfTitle => 'Op papier';

  @override
  String get tutReportPdfBody =>
      'Dit is je rapport. Druk op PDF exporteren om het mee te nemen naar een vergadering.';

  @override
  String get tutReportPdfHint =>
      'CSV exporteren geeft een bestand voor een rekenblad, zoals Excel.';

  @override
  String get tutReportMailTitle => 'Elke maandag in je mailbox';

  @override
  String get tutReportMailBody =>
      'Ga terug naar Rapporten en druk op Geplande mails, dan op Nieuw schema. Naam: Beste klanten. Rapport: Wie koopt het meest? Wekelijks, maandag, 07:00 en PDF staan al ingevuld. Kies wie het krijgt, bijvoorbeeld jezelf, en druk op Opslaan.';

  @override
  String get tutReportMailHint =>
      'Het bestand wordt op maandagochtend gemaakt, met de cijfers van dat moment.';

  @override
  String get tutReportDoneTitle => 'Jij vroeg, TradoCraft antwoordde';

  @override
  String get tutReportDoneBody =>
      'Je hebt een rapport gemaakt zonder iemand om hulp te vragen, en het komt elke maandag naar je toe. Diezelfde maandag loopt de mailbox van de helpdesk vol. Hierna: wat komt eerst?';

  @override
  String get tutReportDoneHint =>
      'Probeer een andere vraag, bijvoorbeeld: hoeveel offertes maakte je per maand? Kies Offertes en groepeer op Offertedatum, Per maand.';

  @override
  String get tutUrgentTitle => 'Het dringendste eerst';

  @override
  String get tutUrgentSummary =>
      'Hoed: hoofd van de helpdesk. Op maandagochtend loopt de mailbox vol. Maak een regel die de dringende mail vanzelf bovenaan zet.';

  @override
  String get tutUrgentNoRule =>
      'Er is nog geen regel die deze mails sorteert, dus er is niets verstuurd. Ga naar Automatiseringsregels en controleer je regel: hij staat aan, bij Onderwerp bevat staat gestopt, de andere voorwaarden zijn leeg, en er zijn drie acties: prioriteit dringend, een tag en een mail naar de klant.';

  @override
  String get tutUrgentNeedsTitle => 'Eerst hoofdstuk 10';

  @override
  String get tutUrgentNeedsBody =>
      'Je test je regel op het ticket uit hoofdstuk 10, en dat ticket is er niet. Rond eerst hoofdstuk 10 af.';

  @override
  String get tutUrgentOpenTitle => 'Laat de helpdesk zijn eigen mail sorteren';

  @override
  String get tutUrgentOpenBody =>
      'Een klant met een stilstaande transportband mag niet wachten achter een vraag over openingsuren. Open Helpdesk, in de groep Service. Druk op Helpdesk-instellingen, dan op Automatiseringsregels.';

  @override
  String get tutUrgentOpenHint =>
      'Een regel doet wat jij bij elk nieuw ticket met de hand zou doen, maar dan meteen, en ook \'s nachts.';

  @override
  String get tutUrgentRuleTitle => 'Wanneer geldt de regel?';

  @override
  String get tutUrgentRuleBody =>
      'Druk op Nieuwe regel. Naam: Staat stil. Bij Wanneer is Een ticket wordt aangemaakt al gekozen. Scrol naar Onderwerp bevat en typ: gestopt. Laat het venster open en druk hier op Volgende.';

  @override
  String get tutUrgentRuleHint =>
      'Alle voorwaarden die je invult moeten kloppen. Laat de andere leeg. Hoofdletters maken niet uit.';

  @override
  String get tutUrgentActionsTitle => 'Wat moet er gebeuren?';

  @override
  String get tutUrgentActionsBody =>
      'Scrol naar beneden en druk op Actie toevoegen. Prioriteit instellen is al gekozen: kies ernaast dringend. Druk opnieuw op Actie toevoegen, kies Tag toevoegen en typ: storing. Laat het venster open en druk hier op Volgende.';

  @override
  String get tutUrgentActionsHint =>
      'Eén regel kan meer dingen doen. Ze gebeuren van boven naar beneden.';

  @override
  String get tutUrgentMailTitle => 'Laat het de klant weten';

  @override
  String tutUrgentMailBody(String code) {
    return 'Druk nog eens op Actie toevoegen en kies E-mail versturen. De klant is al gekozen. Onderwerp: We zijn ermee bezig: $code. Bericht: We bellen u binnen het uur. Druk dan op Opslaan.';
  }

  @override
  String tutUrgentMailHint(String code) {
    return 'TradoCraft vervangt $code door het echte nummer. Heb je opgeslagen en blijft deze stap staan? Druk op het potlood naast je regel en kijk hem na: één voorwaarde en drie acties.';
  }

  @override
  String get tutUrgentDryRunTitle => 'Probeer het eerst uit';

  @override
  String get tutUrgentDryRunBody =>
      'Druk op Testen op een ticket. Typ CONV bij Ticket en kies het ticket uit hoofdstuk 10. Druk dan op Test uitvoeren. Die mail ging over een offerte, dus je ziet: past niet.';

  @override
  String get tutUrgentDryRunHint =>
      'Een test wijzigt niets en verstuurt niets. Zo zie je veilig wat een regel zou doen.';

  @override
  String get tutUrgentMondayTitle => 'Maandagochtend, 8 uur';

  @override
  String get tutUrgentMondayBody =>
      'Je regel is klaar. Sluit het testvenster. Druk op de knop: drie klanten schrijven je, de een na de ander. De tweede is Maya.';

  @override
  String get tutUrgentMondayHint =>
      'De knop speelt de klanten. Met een echte mailbox komen mails vanzelf binnen.';

  @override
  String get tutUrgentMondayAction => 'Drie mails laten binnenkomen';

  @override
  String get tutUrgentListTitle => 'Wat staat bovenaan?';

  @override
  String tutUrgentListBody(String subject) {
    return 'Open Helpdesk en druk op Alle. $subject staat boven de twee andere nieuwe mails, hoewel hij niet als laatste binnenkwam. Open dat ticket.';
  }

  @override
  String get tutUrgentListHint =>
      'De lijst toont dringende tickets eerst. Zonder je regel stond de nieuwste mail bovenaan.';

  @override
  String get tutUrgentReadTitle => 'Gesorteerd voor je keek';

  @override
  String get tutUrgentReadBody =>
      'Kijk naar de eigenschappen: de prioriteit is dringend en de tag staat erbij. Bij Eerste reactie heb je 1 uur, niet de gewone 8. Ook het antwoord aan Maya is klaar. Kijk rond en druk op Volgende.';

  @override
  String get tutUrgentReadHint =>
      'Het antwoord wacht om verstuurd te worden. In deze tutorial vertrekt er geen echte mail.';

  @override
  String get tutUrgentDoneTitle => 'De helpdesk sorteert zijn eigen mail';

  @override
  String get tutUrgentDoneBody =>
      'Niemand moest drie mails lezen om die ene te vinden die niet kon wachten. Maar Maya wacht nog op een antwoord. In het volgende hoofdstuk schrijf je het, eens en voor altijd.';

  @override
  String get tutUrgentDoneHint =>
      'Probeer een tweede regel, bijvoorbeeld: als het onderwerp factuur bevat, voeg dan de tag boekhouding toe.';

  @override
  String get tutOnceTitle => 'Schrijf het één keer';

  @override
  String get tutOnceSummary =>
      'Hoed: helpdeskmedewerker. Maya wacht nog op een antwoord. Schrijf het één keer op, en de helpdesk biedt het opnieuw aan voor de volgende klant, in de eigen taal.';

  @override
  String get tutOnceNoArticle =>
      'Er past nog geen artikel, dus er is niets verstuurd. Open Kennisbank en controleer je artikel: het gaat over een transportband, in twee talen, de doelgroep is Klantenportaal, en het is gepubliceerd.';

  @override
  String get tutOnceNeedsTitle => 'Eerst hoofdstuk 43';

  @override
  String get tutOnceNeedsBody =>
      'Maya\'s mail over de stilstaande transportband komt uit hoofdstuk 43, en die is er niet. Rond eerst hoofdstuk 43 af.';

  @override
  String get tutOnceLanguagesTitle => 'Twee talen';

  @override
  String get tutOnceLanguagesBody =>
      'Je schrijft een artikel in het Nederlands en in het Engels, en je bedrijf gebruikt ze niet allebei. Open Beheer, tabblad Bedrijf. Druk bij Inhoudstalen op Taal toevoegen, kies de taal die ontbreekt en druk op Opslaan.';

  @override
  String get tutOnceLanguagesHint =>
      'Na het opslaan gaat deze stap vanzelf verder.';

  @override
  String get tutOnceOpenTitle => 'Maya wacht nog';

  @override
  String get tutOnceOpenBody =>
      'Maya\'s transportband staat stil, en het antwoord is drie eenvoudige controles. Anderen zullen hetzelfde vragen, dus schrijf het één keer op. Open Kennisbank, in de groep Service, en druk op Nieuw artikel.';

  @override
  String get tutOnceOpenHint =>
      'Een artikel is een antwoord dat de hele helpdesk kan vinden.';

  @override
  String get tutOnceWriteTitle => 'Schrijf het antwoord';

  @override
  String get tutOnceWriteBody =>
      'Doelgroep: Klantenportaal. Titel: Mijn transportband staat stil. Tekst: Draai de rode knop los. Haal weg wat klem zit. Zet hem uit en weer aan. Druk dan op Opslaan.';

  @override
  String get tutOnceWriteHint =>
      'Laat de rest leeg. Heb je opgeslagen en blijft deze stap staan? Het woord transportband moet in de titel staan, en de doelgroep mag niet Intern zijn.';

  @override
  String get tutOnceTranslateTitle => 'Voeg een tweede taal toe';

  @override
  String get tutOnceTranslateBody =>
      'Boven de titel staat een tabblad voor elke taal. Druk op English. Title: My conveyor has stopped. Text: Release the red button. Remove what is stuck. Switch it off and on again. Druk dan op Opslaan.';

  @override
  String get tutOnceTranslateHint =>
      'Het is nog altijd één artikel, nu in twee talen.';

  @override
  String get tutOncePublishTitle => 'Publiceer het';

  @override
  String get tutOncePublishBody =>
      'Je artikel is nog een concept, dus de helpdesk biedt het nog niet aan. Druk op Publiceren.';

  @override
  String get tutOncePublishHint =>
      'Je kunt het later nog wijzigen. TradoCraft bewaart de vorige versies.';

  @override
  String get tutOnceInsertTitle => 'Voor jou gevonden';

  @override
  String tutOnceInsertBody(String subject) {
    return 'Open het ticket van Maya: $subject. Je artikel staat nu bij Voorgestelde artikels, onder de berichten. Druk op Tekst invoegen.';
  }

  @override
  String get tutOnceInsertHint =>
      'TradoCraft vergelijkt de woorden van de mail met je artikels. Staat het jouwe er niet? Druk op Artikel invoegen en kies het zelf.';

  @override
  String get tutOnceSendTitle => 'Verstuur het antwoord';

  @override
  String get tutOnceSendBody =>
      'De drie controles staan in je antwoord, en je hoefde ze niet opnieuw te typen. Heeft je bedrijf een portaaladres, dan leidt een link eronder naar het artikel in het klantenportaal. Pas aan wat je wilt en druk op Verzenden.';

  @override
  String get tutOnceSendHint =>
      'In deze tutorial werkt de link niet, en er vertrekt geen echte mail.';

  @override
  String get tutOnceNextTitle => 'De volgende klant';

  @override
  String get tutOnceNextBody =>
      'Een week later heeft Robin Claes hetzelfde probleem, en schrijft in een andere taal. Druk op de knop.';

  @override
  String get tutOnceNextHint =>
      'De knop speelt de klant. Met een echte mailbox komen mails vanzelf binnen.';

  @override
  String get tutOnceNextAction => 'De mail laten binnenkomen';

  @override
  String get tutOnceFindTitle => 'Terug naar de helpdesk';

  @override
  String tutOnceFindBody(String subject) {
    return 'Open Helpdesk en druk op Alle. Er is een nieuw ticket: $subject. Open het.';
  }

  @override
  String get tutOnceFindHint =>
      'Staat het niet in de lijst? Druk op Breng me erheen.';

  @override
  String get tutOnceAgainTitle => 'Zelfde antwoord, andere taal';

  @override
  String get tutOnceAgainBody =>
      'Je artikel wordt opnieuw voorgesteld, nu in de taal van deze klant. Druk op Tekst invoegen en bekijk het antwoord.';

  @override
  String get tutOnceAgainHint =>
      'TradoCraft herkent de taal van de mail. Is er geen tekst in die taal, dan krijg je de Engelse, of een andere als er geen Engelse is.';

  @override
  String get tutOnceDoneTitle => 'Eén keer geschreven, altijd gebruikt';

  @override
  String get tutOnceDoneBody =>
      'Twee klanten, twee talen, één artikel. De klanten zijn geholpen. Maar hebben ze ook allemaal betaald? Dat zie je in het volgende hoofdstuk.';

  @override
  String get tutOnceDoneHint =>
      'Schrijf een tweede artikel, bijvoorbeeld over je openingsuren. In hoofdstuk 43 vroeg Tom naar de zaterdag.';

  @override
  String get tutLateTitle => 'Wie moet er nog betalen?';

  @override
  String get tutLateSummary =>
      'Hoed: boekhouding. Twee klanten zijn te laat. Zie wie, stuur een vriendelijke herinnering, en boek wat ze betalen.';

  @override
  String get tutLateNeedsTitle => 'Eerst hoofdstuk 17';

  @override
  String get tutLateNeedsBody =>
      'Dit hoofdstuk heeft een bankrekening in euro nodig om een betaling te ontvangen, en die is er nog niet. Rond eerst hoofdstuk 17 af.';

  @override
  String get tutLateOldTitle => 'Oude facturen komen mee';

  @override
  String get tutLateOldBody =>
      'Een factuur versturen is nog niet betaald worden. Toen je met TradoCraft begon, stonden er nog twee facturen uit je oude programma open. Druk op de knop om ze in de boeken te zetten.';

  @override
  String get tutLateOldHint =>
      'In een echt bedrijf voer je die één keer in, als openingssaldo.';

  @override
  String get tutLateOldAction => 'Oude facturen invoeren';

  @override
  String get tutLateAgedTitle => 'Wie is je nog geld schuldig?';

  @override
  String get tutLateAgedBody =>
      'Open Boekhouding, onder Backoffice, en kies Ouderdomsanalyse.';

  @override
  String get tutLateAgedHint =>
      'Staat de lijst al open, zonder Bêta? Kies een ander tabblad, en dan opnieuw Ouderdomsanalyse.';

  @override
  String get tutLateReadTitle => 'Verder naar rechts is later';

  @override
  String get tutLateReadBody =>
      'Bêta is 45 dagen te laat met 1.240 euro. Alpha is 5 dagen te laat met 310 euro. Elke kolom verder naar rechts is een maand later. Begin dus met Bêta.';

  @override
  String get tutLateReadHint =>
      'Staat er een min bij Brightwheel? Dat zijn de 200 euro van de creditnota uit hoofdstuk 29. Deze keer ben jij hun geld schuldig.';

  @override
  String get tutLatePdfTitle => 'Alles op één pagina';

  @override
  String get tutLatePdfBody =>
      'Klik op Bêta. Je ziet wat er nog openstaat. Druk dan op Overzicht als pdf, en bekijk de pagina die je klant krijgt.';

  @override
  String get tutLatePdfHint =>
      'Ze is in het Frans, de taal van Bêta, met de dagen te laat en je bankrekening. De eerste datum is de dag waarop je de factuur in TradoCraft zette.';

  @override
  String get tutLateMailTitle => 'Stuur een herinnering';

  @override
  String get tutLateMailBody =>
      'Druk op Overzicht mailen. Het adres van Bêta staat er al. Druk op Verzenden.';

  @override
  String get tutLateMailHint => 'In deze tutorial vertrekt er geen echte mail.';

  @override
  String get tutLatePaysTitle => 'Bêta betaalt een deel';

  @override
  String get tutLatePaysBody =>
      'Sluit het venster. Een paar dagen later komt er 500 euro binnen bij je bank. Druk op de knop om het bankafschrift te krijgen.';

  @override
  String get tutLatePaysHint =>
      'De knop speelt de bank. Normaal druk je op Afschrift importeren.';

  @override
  String get tutLatePaysAction => 'De betaling ontvangen';

  @override
  String get tutLateBookTitle => 'Nakijken en bevestigen';

  @override
  String get tutLateBookBody =>
      'Kies Bank en open het bovenste afschrift. Bêta typte het nummer van de factuur, maar het bedrag is anders. Daarom doet TradoCraft een voorstel, en vraagt je om het na te kijken. Klopt het? Druk op Bevestigen.';

  @override
  String get tutLateBookHint =>
      'TradoCraft zegt alleen dat het zeker is als je gestructureerde mededeling en het bedrag allebei kloppen.';

  @override
  String get tutLateAgainTitle => 'Wat blijft er over?';

  @override
  String get tutLateAgainBody =>
      'Kies opnieuw Ouderdomsanalyse, en kijk naar Bêta.';

  @override
  String get tutLateAgainHint =>
      'Alles wat je boekt, staat meteen in deze lijst.';

  @override
  String get tutLateDoneTitle => 'Je weet wie er nog moet betalen';

  @override
  String get tutLateDoneBody =>
      'Bêta moet nog 740 euro betalen, en dat weet je zonder te zoeken. Van het eerste idee tot de laatste bout, en tot de laatste euro: je hebt nu het hele bedrijf aan het werk gezien. Alles wat je hier gemaakt hebt blijft staan, dus kijk gerust rond.';

  @override
  String get tutLateDoneHint =>
      'Stuur Alpha ook een overzicht. Het is in het Nederlands, zonder dat je dat kiest.';

  @override
  String get cbAddLine => 'Regel toevoegen';

  @override
  String get cbAddSchedule => 'Staffel toevoegen';

  @override
  String get cbAddTier => 'Trede toevoegen';

  @override
  String get cbAnnualRebates => 'Jaarkortingen';

  @override
  String get cbApproveRate => 'Korting goedkeuren';

  @override
  String get cbApprovedRate => 'Goedgekeurde korting';

  @override
  String get cbAssignedSchedule => 'Toegewezen staffel';

  @override
  String get cbConversionBlocked =>
      'Verzonden voordat eenheidsomrekeningen werden vastgelegd: kan pas gefactureerd worden als de bestelde hoeveelheid in de voorraadeenheid is vastgelegd.';

  @override
  String cbConversionIntro(
    String product,
    String ordered,
    String orderUnit,
    String shipped,
    String stockUnit,
  ) {
    return '$product: besteld $ordered $orderUnit, verzonden $shipped $stockUnit. Geef de volledige bestelde hoeveelheid in $stockUnit, zoals gecontroleerd in een brondocument. Ze kan daarna niet meer gewijzigd worden.';
  }

  @override
  String get cbConversionNote =>
      'Notitie: hoe de omrekening gecontroleerd werd';

  @override
  String get cbCredit => 'Creditnota';

  @override
  String get cbCreditReason => 'Reden voor creditering';

  @override
  String get cbCurrency => 'Valuta';

  @override
  String get cbCustomerInvoices => 'Klantfacturen';

  @override
  String get cbCutoff => 'Peildatum';

  @override
  String get cbDate => 'Documentdatum';

  @override
  String get cbDescription => 'Omschrijving';

  @override
  String get cbDiscard => 'Concept verwijderen';

  @override
  String get cbDomestic => 'Binnenlands';

  @override
  String get cbDraft => 'Concept';

  @override
  String get cbEligible => 'Telt mee voor de kortingsomzet';

  @override
  String get cbEligibleSales => 'In aanmerking komende omzet';

  @override
  String get cbEvidence => 'Referentie boekhoudbewijs';

  @override
  String get cbHidden => 'Verborgen op facturen';

  @override
  String get cbHighestTierWording => 'Tekst voor de hoogste trede';

  @override
  String get cbImportBalance => 'Gecontroleerd saldo importeren';

  @override
  String get cbIntraEu => 'Intracommunautair';

  @override
  String get cbInvoice => 'Factuur';

  @override
  String get cbInvoiceWording => 'Factuurtekst';

  @override
  String get cbLegacyInvoice => 'Historische factuur';

  @override
  String get cbNet => 'Exclusief btw';

  @override
  String get cbNewCredit => 'Nieuwe creditnota';

  @override
  String get cbNewInvoice => 'Nieuwe klantfactuur';

  @override
  String get cbNextTierWording => 'Tekst voor de volgende trede';

  @override
  String get cbNoDocuments => 'Geen klantfacturen of creditnota’s';

  @override
  String get cbNoSchedule => 'Geen staffel';

  @override
  String get cbOpeningBalances => 'Gecontroleerde beginsaldi';

  @override
  String get cbOrderedStockQuantity =>
      'Bestelde hoeveelheid in voorraadeenheid';

  @override
  String get cbOriginal => 'Oorspronkelijk factuurnummer';

  @override
  String get cbOutsideEu => 'Buiten de EU';

  @override
  String get cbPost => 'Document boeken';

  @override
  String get cbProductCode => 'Productcode';

  @override
  String get cbQuantity => 'Aantal';

  @override
  String get cbRate => 'Korting (%)';

  @override
  String get cbRateUnavailable => 'Verdiende korting niet beschikbaar';

  @override
  String get cbRateYear => 'Kortingsjaar';

  @override
  String get cbRecordConversion => 'Gecontroleerde omrekening vastleggen';

  @override
  String get cbRegisterLegacy => 'Historische factuur registreren';

  @override
  String get cbRemoveLine => 'Verwijderen';

  @override
  String get cbReverseCharge => 'Binnenlandse btw-verlegging';

  @override
  String get cbReviewRate => 'Verdiende korting bekijken';

  @override
  String get cbSalesYear => 'Omzetjaar';

  @override
  String get cbSave => 'Opslaan';

  @override
  String get cbSaveDraft => 'Concept opslaan';

  @override
  String get cbScheduleName => 'Naam van de staffel';

  @override
  String get cbSchedules => 'Kortingsstaffels';

  @override
  String get cbShippedDelivery => 'Verzonden levering';

  @override
  String get cbShowProgress => 'Toon kortingsvoortgang op facturen';

  @override
  String get cbStockUnit => 'Voorraadeenheid';

  @override
  String get cbThreshold => 'Omzetdrempel';

  @override
  String get cbTotal => 'Totaal';

  @override
  String get cbUnit => 'Eenheid';

  @override
  String get cbVatRate => 'Btw-tarief (%)';

  @override
  String get cbVatRegime => 'Btw-regime';

  @override
  String get cbVatTotal => 'Btw-bedrag';

  @override
  String get cbVisible => 'Zichtbaar op facturen';

  @override
  String get cbWordingHelp => 'Gebruik deze plaatshouders in de factuurtekst.';

  @override
  String get defaultMultiplier => 'Standaard vermenigvuldiger';

  @override
  String get defaultMultiplierHelp =>
      'Ten opzichte van de eerste zone (bijv. 1.15 = +15%)';

  @override
  String get defaultMultiplierInvalid =>
      'Vermenigvuldiger moet een positief getal zijn';

  @override
  String get defaultRounding => 'Afronding';

  @override
  String get roundingNone => 'Geen';

  @override
  String get baseZone => 'Basis';

  @override
  String get formula => 'Formule';

  @override
  String get enterAtLeastOnePrice => 'Vul minstens één prijs in';

  @override
  String get resetToFormula => 'Herstel naar formule';

  @override
  String get applyFormulas => 'Formules toepassen';

  @override
  String get copyFromProduct => 'Kopiëren van product...';

  @override
  String copiedFromProduct(String code) {
    return 'Gekopieerd van $code';
  }

  @override
  String get selectProductToCopy =>
      'Selecteer product om eigenschappen te kopiëren';

  @override
  String get filterSelectAll => 'Alles selecteren';

  @override
  String get listDeselectAll => 'Alles deselecteren';

  @override
  String get userPreferences => 'Voorkeuren';

  @override
  String get shortcutsTab => 'Sneltoetsen';

  @override
  String get shortcutSelectAll => 'Alles selecteren / deselecteren';

  @override
  String get shortcutResetDefaults => 'Standaardwaarden herstellen';

  @override
  String get shortcutReset => 'Herstellen';

  @override
  String get shortcutPressKeys => 'Druk op een toetsencombinatie...';

  @override
  String shortcutConflict(String action, String keys) {
    return 'Conflict met: $action ($keys)';
  }

  @override
  String get shortcutNeedsModifier => 'Gebruik Ctrl, Alt of Cmd met een toets';

  @override
  String get shortcutCustom => 'Aangepast';

  @override
  String get tutConveyorsTitle => 'Transportbanden & motoren';

  @override
  String get tutConveyorsSummary =>
      'Maak 1-fase en 3-fase motoren, een VFD en een transportbandassemblage met SVG-schema en stuklijst.';

  @override
  String get tutConveyorsOpenTitle => 'Producten';

  @override
  String get tutConveyorsOpenBody =>
      'Open Producten om de transportband en motoren aan te maken.';

  @override
  String get tutConveyorsMotor1pTitle => '1-fase AC-motor';

  @override
  String get tutConveyorsMotor1pBody =>
      'Maak code MOT-1P-037, naam Single-Phase AC Motor, type Ingekocht.';

  @override
  String get tutConveyorsMotorTitle => '3-fase AC-motor';

  @override
  String get tutConveyorsMotorBody =>
      'Maak code MOT-3P-055, naam 3-Phase AC Motor, type Ingekocht.';

  @override
  String get tutConveyorsMotorHint =>
      'Productcodes hebben geen voorvoegsel nodig; houd ze helder en beschrijvend.';

  @override
  String get tutConveyorsVfdTitle => 'Frequentieregelaar (VFD)';

  @override
  String get tutConveyorsVfdBody =>
      'Maak code VFD-3P-055, naam Variable Frequency Drive, type Ingekocht.';

  @override
  String get tutConveyorsConveyorTitle => 'Transportbandassemblage';

  @override
  String get tutConveyorsConveyorBody =>
      'Maak code CONV-BELT-1M, naam Conveyor Belt Assembly, type Geproduceerd.';

  @override
  String get tutConveyorsOpenConveyorTitle => 'Open de transportband';

  @override
  String get tutConveyorsOpenConveyorBody =>
      'Open CONV-BELT-1M om het SVG-schema en de stuklijst te bekijken.';

  @override
  String get tutConveyorsSvgPreviewTitle =>
      'SVG-assemblagevoorbeeld (met of zonder motor)';

  @override
  String get tutConveyorsSvgPreviewBody =>
      'Schakel hieronder tussen met of zonder motor (1-fase of 3-fase + VFD). U kunt ook image/svg+xml-tekeningen uploaden op het tabblad Media.';

  @override
  String get tutConveyorsBomTabTitle => 'Stuklijst';

  @override
  String get tutConveyorsBomTabBody =>
      'Open het tabblad Stuklijst op CONV-BELT-1M en druk op Volgende.';

  @override
  String get tutConveyorsRevisionTitle => 'Nieuwe stuklijstrevisie';

  @override
  String get tutConveyorsRevisionBody =>
      'Druk op Nieuwe revisie om een concept te starten.';

  @override
  String get tutConveyorsLinesTitle => 'Motor en VFD toevoegen';

  @override
  String get tutConveyorsLinesBody =>
      'Voeg MOT-3P-055 en VFD-3P-055 toe aan de conceptstuklijst en sla op.';

  @override
  String get tutConveyorsLinesHint =>
      'Zoek op MOT-3P-055 en VFD-3P-055 in het componentenveld.';

  @override
  String get tutConveyorsActivateTitle => 'Stuklijst activeren';

  @override
  String get tutConveyorsActivateBody =>
      'Druk op Activeren zodat productie en configurators deze revisie gebruiken.';

  @override
  String get tutConveyorsDoneTitle => 'Transportband gereed';

  @override
  String get tutConveyorsDoneBody =>
      'U heeft de transportband, motoren, VFD, SVG-weergave en actieve stuklijst aangemaakt.';

  @override
  String get tutPlcTitle => 'PLC’s, parallelle licenties & netwerk';

  @override
  String get tutPlcSummary =>
      'Modelleer standaard PLC’s (10 uitgangen), licentie-upgrades (30/50/100), RS-485-uitbreiding en een mastercontroller.';

  @override
  String get tutPlcOpenTitle => 'Open Producten';

  @override
  String get tutPlcOpenBody =>
      'Open Producten om de PLC-reeks en licentieartikelen toe te voegen.';

  @override
  String get tutPlcBaseTitle => 'Standaard PLC (10 uitgangen)';

  @override
  String get tutPlcBaseBody =>
      'Maak code PLC-BASE, naam Standard PLC (10 Outputs), type Ingekocht.';

  @override
  String get tutPlcBaseHint =>
      'Standaard zijn 10 uitgangen actief; parallelle licenties ontgrendelen 30, 50 of 100 uitgangen.';

  @override
  String get tutPlcLic30Title => 'Parallelle licentie 30 uitgangen';

  @override
  String get tutPlcLic30Body =>
      'Maak code PLC-LIC-30, naam PLC 30-Output Parallel License, type Dienst.';

  @override
  String get tutPlcLic50Title => 'Parallelle licentie 50 uitgangen';

  @override
  String get tutPlcLic50Body =>
      'Maak code PLC-LIC-50, naam PLC 50-Output Parallel License, type Dienst.';

  @override
  String get tutPlcLic100Title => 'Parallelle licentie 100 uitgangen';

  @override
  String get tutPlcLic100Body =>
      'Maak code PLC-LIC-100, naam PLC 100-Output Parallel License, type Dienst.';

  @override
  String get tutPlcExpansionTitle => 'RS-485 I/O-uitbreidingsmodule';

  @override
  String get tutPlcExpansionBody =>
      'Maak code PLC-EXP-RS485, naam RS-485 I/O Expansion Module, type Ingekocht.';

  @override
  String get tutPlcMasterTitle => 'Master netwerkcontroller';

  @override
  String get tutPlcMasterBody =>
      'Maak code PLC-MASTER, naam Master Network Controller, type Ingekocht.';

  @override
  String get tutPlcDoneTitle => 'PLC- & licentiecatalogus gereed';

  @override
  String get tutPlcDoneBody =>
      'De PLC-CONVEYOR-LINE-configurator controleert de benodigde uitgangen en voegt zonodig RS-485-uitbreiding en Master Controller toe.';

  @override
  String get tutDisplaysTitle => 'RS-485-displays & I2C-randapparatuur';

  @override
  String get tutDisplaysSummary =>
      'Voeg displays op de RS-485-bus toe met I2C-kaartlezer en temperatuurmeting.';

  @override
  String get tutDisplaysOpenTitle => 'Open Producten';

  @override
  String get tutDisplaysOpenBody =>
      'Open Producten voor het RS-485-display en de I2C-modules.';

  @override
  String get tutDisplaysDisplayTitle => 'RS-485-operatordisplay';

  @override
  String get tutDisplaysDisplayBody =>
      'Maak code DISP-RS485, naam RS-485 Operator Display, type Ingekocht.';

  @override
  String get tutDisplaysDisplayHint =>
      'DISP-RS485 verbindt via RS-485 en biedt een I2C-bus voor randapparatuur.';

  @override
  String get tutDisplaysSwipeTitle => 'I2C-kaartlezer';

  @override
  String get tutDisplaysSwipeBody =>
      'Maak code MOD-I2C-SWIPE, naam I2C Swipe Card Reader, type Ingekocht.';

  @override
  String get tutDisplaysTempTitle => 'I2C-temperatuursensor';

  @override
  String get tutDisplaysTempBody =>
      'Maak code SENS-I2C-TEMP, naam I2C Temperature Sensor, type Ingekocht.';

  @override
  String get tutDisplaysDoneTitle => 'Displays & I2C-bus gereed';

  @override
  String get tutDisplaysDoneBody =>
      'Operators kunnen inloggen met een pasje en temperatuur meten via de I2C-bus.';

  @override
  String get tutSensorsTitle => 'Sensoren & PowerFET-actuatoren';

  @override
  String get tutSensorsSummary =>
      'Voeg IR-sensoren, 4-20 mA-sensoren en door PowerFET aangestuurde solenoïdes toe.';

  @override
  String get tutSensorsOpenTitle => 'Open Producten';

  @override
  String get tutSensorsOpenBody =>
      'Open Producten voor de sensoren en PowerFET-actuatoren.';

  @override
  String get tutSensorsIrTitle => 'IR-fotocelsensor';

  @override
  String get tutSensorsIrBody =>
      'Maak code SENS-IR-24V, naam IR Photoelectric Sensor, type Ingekocht.';

  @override
  String get tutSensorsIrHint =>
      'Detecteert passerende producten op de band via een digitale PLC-ingang.';

  @override
  String get tutSensorsAnalogTitle => '4-20 mA analoge sensor';

  @override
  String get tutSensorsAnalogBody =>
      'Maak code SENS-420MA, naam 4-20 mA Analog Sensor, type Ingekocht.';

  @override
  String get tutSensorsPusherTitle => 'PowerFET-solenoïde-uitwerper';

  @override
  String get tutSensorsPusherBody =>
      'Maak code SOL-PUSH, naam PowerFET Solenoid Pusher, type Ingekocht.';

  @override
  String get tutSensorsLabelerTitle => 'PowerFET-labelstempel';

  @override
  String get tutSensorsLabelerBody =>
      'Maak code SOL-LABEL, naam PowerFET Label Stamper, type Ingekocht.';

  @override
  String get tutSensorsDoneTitle => 'Sensoren & actuatoren gereed';

  @override
  String get tutSensorsDoneBody =>
      'Uw catalogus omvat nu transportbanden, motoren, PLC’s, bussen, sensoren en PowerFET-apparaten.';

  @override
  String get tutAttributesAnalog420Title =>
      '4-20 mA analoge ingangen definiëren';

  @override
  String get tutAttributesAnalog420Body =>
      'Maak een Getal-eigenschap met sleutel analog_4_20ma_inputs, label 4-20 mA analog inputs, bereik Product.';

  @override
  String get tutAttributesRs485PortsTitle => 'RS-485-poorten definiëren';

  @override
  String get tutAttributesRs485PortsBody =>
      'Maak een Getal-eigenschap met sleutel rs485_ports, label RS-485 ports, bereik Product.';

  @override
  String get tutAttributesI2cBusTitle => 'I2C-bus definiëren';

  @override
  String get tutAttributesI2cBusBody =>
      'Maak een Ja/Nee-eigenschap met sleutel i2c_bus, label I2C peripheral bus, bereik Product.';

  @override
  String get tutAttributesLicensedOutputsTitle =>
      'Gelicentieerde uitgangen definiëren';

  @override
  String get tutAttributesLicensedOutputsBody =>
      'Maak een Getal-eigenschap met sleutel licensed_outputs_tier, label Licensed outputs tier, bereik Product.';

  @override
  String get tutConveyorsSvgWithMotor => 'Met motor';

  @override
  String get tutConveyorsSvgThreePhase => '3-fase + VFD';

  @override
  String get tutConveyorsSvgOnePhase => '1-fase';

  @override
  String get tutConveyorsSvgWithoutMotor => 'zonder motor';

  @override
  String get quotationLineLayoutTitle => 'Regelindeling offertes';

  @override
  String get quotationSingleLineLabel => 'Eén regel per artikel';

  @override
  String get quotationSingleLineHelp =>
      'Toon elk artikel op één compacte regel met opmerkingen in een dialoog; schakel uit om opmerkingsvelden op een tweede regel te tonen.';

  @override
  String get quotationSettingsSaved => 'Bedrijfsinstellingen opgeslagen';

  @override
  String get remarks => 'Opmerkingen';

  @override
  String get autosaveTitle => 'Concept automatisch opslaan';

  @override
  String get autosaveOff => 'Uit';

  @override
  String autosaveMinutes(int minutes) {
    return '$minutes min';
  }

  @override
  String autosaveDefault(int minutes) {
    return 'Bedrijfsstandaard ($minutes min)';
  }

  @override
  String get autosaveDefaultOff => 'Bedrijfsstandaard (Uit)';

  @override
  String get autosaveUserHelp =>
      'Overschrijf hoe vaak open concepten automatisch worden opgeslagen.';

  @override
  String get autosaveAdminHelp =>
      'Standaardinterval voor het automatisch opslaan van open concepten (gebruikers kunnen dit overschrijven in hun voorkeuren).';

  @override
  String get listGroupBy => 'Groeperen op';

  @override
  String get listGroupNone => 'Geen';

  @override
  String listGroupChip(String group) {
    return 'Groep: $group';
  }

  @override
  String listRemoveGrouping(String group) {
    return 'Groepering $group verwijderen';
  }

  @override
  String listGroupExpanded(String label, int count) {
    return '$label, $count rijen, uitgevouwen';
  }

  @override
  String listGroupCollapsed(String label, int count) {
    return '$label, $count rijen, ingeklapt';
  }

  @override
  String get adminLanguagesTitle => 'Inhoudstalen';

  @override
  String get adminLanguagesHelp =>
      'De talen waarin uw bedrijf schrijft en afdrukt: productteksten, prijslijsten, kennisbank, antwoorden, mails en documenten. Taalkeuzes tonen deze talen in deze volgorde.';

  @override
  String get adminLanguagesDefault => 'Standaard';

  @override
  String get adminLanguagesMakeDefault => 'Als standaard';

  @override
  String get adminLanguagesRemove => 'Taal verwijderen';

  @override
  String get adminLanguagesAdd => 'Taal toevoegen';

  @override
  String get adminLanguagesSearch => 'Zoeken op naam of code';

  @override
  String get adminLanguagesSaved => 'Talen opgeslagen';

  @override
  String get adminTranslations => 'Vertalingen';

  @override
  String get translationsTitle => 'Vertalingen';

  @override
  String get translationsHelp =>
      'Voeg een interfacetaal toe of verbeter teksten zonder nieuwe release: exporteer het Engelse sjabloon, vertaal het en importeer het bestand. Ontbrekende teksten verschijnen in het Engels.';

  @override
  String get translationsDomainApp => 'Interface';

  @override
  String get translationsDomainDocuments => 'Documenten';

  @override
  String get translationsDomainMail => 'Systeemmails';

  @override
  String get translationsExportTemplate => 'Engels sjabloon exporteren';

  @override
  String get translationsImport => 'Bestand importeren';

  @override
  String get translationsExport => 'Exporteren';

  @override
  String get translationsDelete => 'Bedrijfsteksten verwijderen';

  @override
  String get translationsShipped => 'Meegeleverd';

  @override
  String translationsCompanyTexts(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count bedrijfsteksten',
      one: '1 bedrijfstekst',
      zero: 'geen bedrijfsteksten',
    );
    return '$_temp0';
  }

  @override
  String get translationsSaved => 'Vertalingen opgeslagen';

  @override
  String get translationsDeleted => 'Bedrijfsteksten verwijderd';

  @override
  String get translationsExported => 'Bestand geëxporteerd';

  @override
  String get translationsBadFile =>
      'Het bestand is geen ARB- of JSON-bestand met teksten.';

  @override
  String translationsBadKeys(String keys) {
    return 'Onbekende sleutels of ongeldige berichten: $keys';
  }

  @override
  String get translationsMissingOnly => 'Alleen ontbrekende';

  @override
  String get adminServiceAccounts => 'Serviceaccounts';

  @override
  String get saHelp =>
      'Een serviceaccount is een aanmelding voor een extern hulpmiddel, niet voor een persoon. Geef het rollen en een toegangssleutel; het hulpmiddel stuurt de sleutel met elk verzoek mee. Welke rollen het ook heeft, een serviceaccount kan geen gebruikers, toegangssleutels of aanmelding beheren.';

  @override
  String get saNew => 'Nieuw serviceaccount';

  @override
  String get saEdit => 'Serviceaccount bewerken';

  @override
  String get saNone => 'Nog geen serviceaccounts.';

  @override
  String get saRolesHelp =>
      'Geef alleen de rollen die het hulpmiddel nodig heeft.';

  @override
  String get saActiveHelp =>
      'Een gedeactiveerd account kan zich niet aanmelden; de toegangssleutels blijven bewaard.';

  @override
  String get saNewKey => 'Nieuwe toegangssleutel';

  @override
  String get saKeyLabel => 'Waarvoor dient hij?';

  @override
  String get saKeyDays => 'Geldig gedurende (dagen, 1 tot 366)';

  @override
  String get saKeyCreate => 'Toegangssleutel aanmaken';

  @override
  String get saKeyShownOnce =>
      'Kopieer de toegangssleutel nu en bewaar hem in de geheimenopslag van het hulpmiddel. Hij wordt alleen deze ene keer getoond.';

  @override
  String get saCopy => 'Kopiëren';

  @override
  String get saCopied => 'Gekopieerd';

  @override
  String get saRevoke => 'Intrekken';

  @override
  String get saRevokeConfirm =>
      'Deze toegangssleutel intrekken? Het hulpmiddel dat hem gebruikt kan zich niet meer aanmelden.';

  @override
  String get saNoKeys =>
      'Geen toegangssleutels: dit account kan zich nog niet aanmelden.';

  @override
  String saKeyExpires(String date) {
    return 'verloopt op $date';
  }

  @override
  String saKeyExpired(String date) {
    return 'verlopen op $date';
  }

  @override
  String saKeyRevoked(String date) {
    return 'ingetrokken op $date';
  }

  @override
  String saKeyLastUsed(String date) {
    return 'laatst gebruikt op $date';
  }

  @override
  String get saKeyNeverUsed => 'nooit gebruikt';

  @override
  String get adminPacks => 'Pakketten';

  @override
  String get packHelp =>
      'Een pakket is één bestand van uw integrator met productfamilies, prijszones en hun opslagen, types uitgangssituatie, attributen, matchregels, importkoppelingen, configurators en documentsjablonen. Kies het bestand om te zien wat laden zou doen; er wordt niets opgeslagen tot u het laadt. Laden maakt aan wat ontbreekt en werkt bij wat afwijkt. Wat niet in het pakket staat, blijft behouden, met één uitzondering: voor elke prijszone die het pakket bij de opslagen noemt, worden de opslagen vervangen, dus opslagen die het pakket voor die zone niet noemt, worden verwijderd. Het laden van opslagen verandert geen prijzen. Hetzelfde pakket opnieuw laden verandert niets.';

  @override
  String get packChoose => 'Pakketbestand kiezen';

  @override
  String get packChooseOther => 'Ander pakketbestand kiezen';

  @override
  String get packNotJson => 'Dit bestand is geen JSON-document.';

  @override
  String get packNotObject =>
      'Dit bestand is geen pakket: het moet één JSON-object bevatten.';

  @override
  String get packTooLarge =>
      'Het bestand is te groot: een pakket mag hoogstens 50 MiB zijn.';

  @override
  String packSubtitle(String code, String version, String file) {
    return '$code · versie $version · $file';
  }

  @override
  String get packCanLoad =>
      'Het pakket kan worden geladen. Er is nog niets opgeslagen.';

  @override
  String get packInPlace =>
      'Alles in dit pakket is al aanwezig. Laden verandert niets.';

  @override
  String get packHasProblems =>
      'Het pakket heeft problemen en kan niet worden geladen. Er is niets opgeslagen.';

  @override
  String get packWasLoaded => 'Het pakket is geladen.';

  @override
  String packCounts(int created, int updated, int unchanged, int errors) {
    return 'Nieuw: $created · Gewijzigd: $updated · Ongewijzigd: $unchanged · Problemen: $errors';
  }

  @override
  String packUnchangedHidden(int count) {
    return 'Ongewijzigde onderdelen worden niet getoond ($count).';
  }

  @override
  String get packLoad => 'Pakket laden';

  @override
  String get packKindFamily => 'Productfamilie';

  @override
  String get packKindAttribute => 'Attribuut';

  @override
  String get packKindMapping => 'Importkoppeling';

  @override
  String get packKindConfigurator => 'Configurator';

  @override
  String get packOutcomeCreated => 'Nieuw';

  @override
  String get packOutcomeUpdated => 'Gewijzigd';

  @override
  String get packOutcomeUnchanged => 'Ongewijzigd';

  @override
  String get packOutcomeError => 'Probleem';

  @override
  String get packLoadedTitle => 'Geladen pakketten';

  @override
  String get packNoneLoaded => 'Er is nog geen pakket geladen.';

  @override
  String packLoadedLine(String code, String version, String date) {
    return '$code · versie $version · geladen op $date';
  }

  @override
  String packLastLoad(int created, int updated, int unchanged) {
    return 'Laatste keer: $created nieuw, $updated gewijzigd, $unchanged ongewijzigd';
  }

  @override
  String get packExportTitle => 'Als pakket exporteren';

  @override
  String get packExportHelp =>
      'Schrijft de configuratie van dit bedrijf naar een pakketbestand: elke productfamilie, elke prijszone met haar opslagen, elk type uitgangssituatie, elk attribuut, elke matchregel en elke opgeslagen importkoppeling, de actieve revisie van elke configurator in gebruik, en de eigen documentsjablonen van het bedrijf. Bewaar het bestand in een repository of laad het in een andere installatie. Het hier opnieuw laden verandert niets, tenzij een configurator in het bestand een concept heeft: dan wordt het laden geweigerd, zodat het concept niet wordt overschreven.';

  @override
  String get packExportCode => 'Code (kleine letters, cijfers, . _ -)';

  @override
  String get packExportName => 'Naam (leeg: de code)';

  @override
  String get packExportVersion => 'Versie (leeg: de datum van vandaag)';

  @override
  String get packExport => 'Exporteren';

  @override
  String packExportSaved(String file) {
    return 'Opgeslagen als $file';
  }

  @override
  String get packKindZone => 'Prijszone';

  @override
  String get packKindBaselineType => 'Type uitgangssituatie';

  @override
  String get packKindMatchRule => 'Matchregel';

  @override
  String get packKindZoneMarkups => 'Opslagen van prijszone';

  @override
  String get packKindDocumentTemplate => 'Documentsjabloon';

  @override
  String get adminTemplates => 'Documentsjablonen';

  @override
  String get tplHelp =>
      'Documenten worden opgemaakt door sjablonen in de taal Typst. Dit bedrijf kan voor elk document een eigen sjabloon hebben; de andere worden gemaakt met het sjabloon dat met TradoCraft wordt meegeleverd. Een sjabloon wordt niet gecontroleerd bij het opslaan. Het voorbeeld maakt een pdf van wat in de editor staat met voorbeeldgegevens, voordat er iets wordt opgeslagen. Een echt document kan gegevens bevatten die het voorbeeld niet heeft; maak er dus ook een na het opslaan. Mislukt dat, verbeter dan het sjabloon of keer terug naar het meegeleverde.';

  @override
  String get tplShipped => 'Meegeleverd sjabloon';

  @override
  String get tplOwn => 'Eigen sjabloon';

  @override
  String tplOwnChanged(String date) {
    return 'Eigen sjabloon, gewijzigd op $date';
  }

  @override
  String get tplEdit => 'Bewerken';

  @override
  String get tplIsOwn => 'Dit is het eigen sjabloon van het bedrijf.';

  @override
  String get tplIsOwnDirty =>
      'Het eigen sjabloon van het bedrijf, met wijzigingen die niet zijn opgeslagen.';

  @override
  String get tplIsShipped =>
      'Dit is het meegeleverde sjabloon. Wijzig het en sla op om het bedrijf een eigen sjabloon te geven.';

  @override
  String get tplIsShippedDirty =>
      'Het meegeleverde sjabloon, met wijzigingen die niet zijn opgeslagen.';

  @override
  String get tplSource => 'Typst-broncode';

  @override
  String get tplSave => 'Opslaan als sjabloon van het bedrijf';

  @override
  String get tplSaved =>
      'Opgeslagen. Het volgende document van deze soort wordt met dit sjabloon gemaakt: maak er een om het te controleren.';

  @override
  String get tplChooseFile => 'Overnemen uit een bestand (.typ)';

  @override
  String get tplDownload => 'Downloaden';

  @override
  String get tplUndo => 'Wijzigingen ongedaan maken';

  @override
  String get tplReset => 'Het meegeleverde sjabloon weer gebruiken';

  @override
  String get tplResetBody =>
      'Het eigen sjabloon van het bedrijf wordt verwijderd en kan hier niet worden teruggehaald. Download het eerst als u het nog nodig kunt hebben. Gedownload wordt de tekst in de editor: om het opgeslagen sjabloon te bewaren, maakt u uw wijzigingen eerst ongedaan, waarmee ze verloren gaan.';

  @override
  String get tplResetConfirm => 'Eigen sjabloon verwijderen';

  @override
  String get tplResetDone => 'Het meegeleverde sjabloon wordt weer gebruikt.';

  @override
  String get tplDiscardTitle => 'Wijzigingen verwerpen?';

  @override
  String tplDiscardBody(String document) {
    return 'Uw wijzigingen aan het sjabloon van $document zijn niet opgeslagen.';
  }

  @override
  String get tplDiscard => 'Wijzigingen verwerpen';

  @override
  String get tplKeep => 'Verder bewerken';

  @override
  String get tplEmpty => 'Het sjabloon is leeg.';

  @override
  String get tplTooLarge =>
      'Het sjabloon is te groot: het mag tot 256 KiB zijn.';

  @override
  String get tplNotText =>
      'Dit bestand is geen platte tekst (UTF-8) en dus geen Typst-sjabloon.';

  @override
  String get tplDocCustomerInvoice => 'Klantfactuur en creditnota';

  @override
  String get tplDocDeliveryNote => 'Leveringsbon';

  @override
  String get tplDocOrderConfirmation => 'Orderbevestiging';

  @override
  String get tplDocPriceList => 'Prijslijst';

  @override
  String get tplDocProductionOrder => 'Productieorder';

  @override
  String get tplDocQuotation => 'Offerte';

  @override
  String get tplDocReport => 'Rapport';

  @override
  String get tplDocServiceReport => 'Servicerapport';

  @override
  String get tplPreviewSaved =>
      'Voorbeeld opgeslagen: een pdf met voorbeeldgegevens. Er is niets opgeslagen.';

  @override
  String get loginErrInsecure =>
      'Een toegangstoken wordt niet via een onversleutelde verbinding naar een andere computer gestuurd. Gebruik een https://-adres (gewone http mag alleen voor localhost).';

  @override
  String get portalSignOutNotForgotten =>
      'U bent afgemeld, maar dit apparaat kon de aanmelding niet vergeten. Die kan na een herstart terugkomen; wis de sitegegevens van deze browser om zeker te zijn.';

  @override
  String get portalSessionEnded =>
      'Uw sessie is beëindigd: u wordt afgemeld na een uur zonder activiteit, en hoogstens na een dag. Vraag een nieuwe aanmeldlink aan om verder te gaan.';

  @override
  String get portalSignOutEverywhere => 'Overal afmelden';

  @override
  String get portalSignOutEverywhereHelp =>
      'Aangemeld op een toestel dat u niet meer gebruikt? Hiermee wordt u afgemeld op elk toestel en in elke browser, ook deze.';

  @override
  String get signOutNotForgotten =>
      'U bent afgemeld, maar dit apparaat kon de aanmelding niet vergeten. Die kan terugkomen wanneer de app opnieuw start.';

  @override
  String get signOutEverywhere => 'Overal afmelden';

  @override
  String get signOutEverywhereBody =>
      'Afmelden op elk apparaat en in elke browser waar u nu bent aangemeld, ook hier? Om ergens verder te werken, meldt u zich daar opnieuw aan.';

  @override
  String signOutEverywhereFailed(String error) {
    return 'Overal afmelden kon niet worden bevestigd: $error';
  }

  @override
  String get baselineItemChangedElsewhere =>
      'Iemand anders heeft dit item intussen gewijzigd. Sluit dit venster om die wijziging te zien en breng de uwe daarna opnieuw aan.';

  @override
  String get plGenCancelled => 'niet opgeslagen (geannuleerd)';

  @override
  String cbSavedNotRefreshed(String error) {
    return 'Opgeslagen. De lijst kon niet worden vernieuwd: $error';
  }

  @override
  String get rsDayOfMonthInvalid =>
      'Voer een dag van de maand van 1 tot 28 in.';

  @override
  String get adminCustomFields => 'Extra velden';

  @override
  String get cfEntityCustomer => 'Klanten';

  @override
  String get cfEntityContact => 'Contactpersonen';

  @override
  String get cfEntitySupplier => 'Leveranciers';

  @override
  String get cfEntityProduct => 'Producten';

  @override
  String get cfEntityLabel => 'Velden van';

  @override
  String get cfKindText => 'Tekst';

  @override
  String get cfKindNumber => 'Getal';

  @override
  String get cfKindBoolean => 'Ja/Nee';

  @override
  String get cfKindDate => 'Datum';

  @override
  String get cfKindChoice => 'Keuzelijst';

  @override
  String get cfNew => 'Nieuw veld';

  @override
  String get cfEdit => 'Extra veld bewerken';

  @override
  String get cfEmpty => 'Nog geen extra velden gedefinieerd.';

  @override
  String get cfKey => 'Sleutel';

  @override
  String get cfKeyInvalid =>
      'De sleutel bestaat uit kleine letters, cijfers en underscores, begint met een letter en telt hoogstens 64 tekens.';

  @override
  String cfLabelIn(String language) {
    return 'Label ($language)';
  }

  @override
  String get cfLabelRequired => 'Geef het veld een label in minstens één taal.';

  @override
  String get cfOptionsNeeded =>
      'Een keuzelijst heeft tussen 1 en 200 opties nodig.';

  @override
  String get cfOptionValueBlank => 'Elke optie heeft een waarde nodig.';

  @override
  String get cfOptionDuplicate => 'Optiewaarden moeten uniek zijn.';

  @override
  String get cfOptionsTooMany =>
      'Een keuzelijst kan hoogstens 200 opties hebben.';

  @override
  String cfDeleteConfirm(String key) {
    return 'Het extra veld \"$key\" verwijderen? Hebben records er al een waarde voor, deactiveer het dan in plaats daarvan (Actief uitzetten).';
  }

  @override
  String get cfDeleted => 'Extra veld verwijderd.';

  @override
  String cfLoadFailed(String error) {
    return 'De extra velden konden niet worden geladen: $error';
  }

  @override
  String get cfSection => 'Extra velden';

  @override
  String cfSectionFor(String name) {
    return 'Extra velden · $name';
  }

  @override
  String get cfLoading => 'Extra velden laden...';

  @override
  String get cfSave => 'Extra velden opslaan';

  @override
  String get cfSaved => 'Extra velden opgeslagen.';

  @override
  String get cfChanged =>
      'Deze velden zijn door iemand anders gewijzigd. De nieuwste waarden staan nu getoond; voer uw wijziging opnieuw in.';

  @override
  String get cfFix => 'Corrigeer de gemarkeerde velden en sla opnieuw op.';

  @override
  String get cfErrNumber => 'Voer een getal in, bijvoorbeeld 12,5.';

  @override
  String get cfErrText => 'Gebruik hoogstens 2000 tekens.';

  @override
  String get cfErrDate => 'Voer een datum in als JJJJ-MM-DD.';

  @override
  String get cfUnset => 'Niet ingesteld';

  @override
  String get cfYes => 'Ja';

  @override
  String get cfNo => 'Nee';

  @override
  String cfInactiveLabel(String label) {
    return '$label (inactief)';
  }

  @override
  String get cfPickDate => 'Kies een datum';

  @override
  String get cfClear => 'Wissen';

  @override
  String get cfReload => 'Opnieuw laden';

  @override
  String get cfUnsavedTitle => 'Niet-opgeslagen extra velden';

  @override
  String get cfUnsavedBody =>
      'De extra velden hebben wijzigingen die niet zijn opgeslagen. Ga terug om ze op te slaan met \"Extra velden opslaan\", of gooi ze weg.';

  @override
  String get cfGoBack => 'Terug';

  @override
  String get cfDiscard => 'Weggooien';

  @override
  String impCustomMissing(String fields) {
    return 'De opgeslagen mapping gebruikt extra velden die niet meer bestaan of inactief zijn: $fields. Die gekoppelde kolommen worden genegeerd en vaste waarden voor die velden worden niet meegenomen in de import.';
  }

  @override
  String impCustomUnknown(String fields) {
    return 'Onbekend extra veld: $fields. Kies een ander veld of Negeren.';
  }

  @override
  String impCustomLoadFailed(String error) {
    return 'De extra velden konden niet worden geladen en kunnen dus niet worden gekoppeld: $error';
  }

  @override
  String get custMobile => 'Mobiel';

  @override
  String get custFax => 'Fax';

  @override
  String get custWebsite => 'Website';

  @override
  String get custDeliveryAddress => 'Leveringsadres';

  @override
  String get custDeliverySame => 'Zelfde als het hoofdadres';

  @override
  String get custDeliveryCountryRequired =>
      'Een land voor de levering is verplicht als een leveringsadres is ingevuld.';

  @override
  String get custBlocked => 'Geblokkeerd';

  @override
  String get custNotBlocked => 'Niet geblokkeerd';

  @override
  String get custBlockedReason => 'Reden van de blokkering';

  @override
  String get custBlockedHelp =>
      'Geen nieuwe offertes of bestellingen. Bestaande documenten blijven beschikbaar.';

  @override
  String custMaxChars(int max) {
    return 'Maximaal $max tekens';
  }

  @override
  String get impChangeValues => 'Waarden wijzigen';

  @override
  String impChangeTranslate(int count) {
    return 'Vertalen ($count)';
  }

  @override
  String impChangeDate(String pattern) {
    return 'Datum $pattern';
  }

  @override
  String impChangeLookup(String entity) {
    return '$entity opzoeken';
  }

  @override
  String impChangeTitle(String column) {
    return 'Waarden van $column wijzigen';
  }

  @override
  String get impChangeKind => 'Wat te doen met de waarden';

  @override
  String get impChangeNone => 'Waarden laten zoals ze zijn';

  @override
  String get impChangeKindTranslate => 'Waarden vertalen';

  @override
  String get impChangeKindDate => 'Datumnotatie';

  @override
  String get impChangeKindLookup => 'Ander record opzoeken';

  @override
  String get impChangeSuggestDate =>
      'Dit veld is een datum, daarom wordt een datumnotatie voorgesteld.';

  @override
  String get impTrFrom => 'In het bestand';

  @override
  String get impTrTo => 'Wordt';

  @override
  String get impTrAdd => 'Waarde toevoegen';

  @override
  String impTrRemove(int n) {
    return 'Rij $n verwijderen';
  }

  @override
  String get impTrLoad => 'Waarden uit bestand laden';

  @override
  String impTrLoaded(int count) {
    return '$count waarden uit het bestand toegevoegd.';
  }

  @override
  String get impTrTruncated =>
      'Het bestand heeft meer dan 500 verschillende waarden: alleen de eerste 500 zijn geladen.';

  @override
  String impTrRowCount(int count) {
    return '$count rijen';
  }

  @override
  String get impTrCompareHelp =>
      'Waarden worden vergeleken zonder spaties eromheen en zonder op hoofdletters te letten. Laat het eerste vak leeg om lege cellen een standaardwaarde te geven.';

  @override
  String get impTrOtherwise => 'Andere waarden';

  @override
  String get impTrKeep => 'Laten zoals ze zijn';

  @override
  String get impTrMakeEmpty => 'Leegmaken';

  @override
  String get impTrReportError => 'Als fout melden';

  @override
  String get impTrOtherwiseHelp =>
      'Dit geldt voor niet-lege waarden buiten de lijst. Lege cellen blijven leeg tenzij je een standaardwaarde instelt.';

  @override
  String get impTrNoEntries => 'Voeg minstens één waarde toe.';

  @override
  String impTrTooMany(int max) {
    return 'Hoogstens $max waarden.';
  }

  @override
  String impTrFromLong(int max) {
    return 'Hoogstens $max tekens.';
  }

  @override
  String impTrToLong(int max) {
    return 'Hoogstens $max tekens.';
  }

  @override
  String get impTrDuplicate =>
      'Deze waarde staat twee keer in de lijst (spaties en hoofdletters tellen niet mee).';

  @override
  String get impDateHelp =>
      'Kies hoe het bestand datums schrijft, bijvoorbeeld 31/01/2026 is DD/MM/YYYY. De cellen worden YYYY-MM-DD. Datumcellen van een spreadsheet hebben geen notatie nodig.';

  @override
  String get impDatePattern => 'Datumpatroon';

  @override
  String get impDateOther => 'Ander patroon';

  @override
  String get impDateCustom => 'Uw patroon';

  @override
  String get impDateCustomHelp =>
      'Gebruik YYYY of YY, MM of M, DD of D, en scheidingstekens.';

  @override
  String get impDateTime => 'Waarden kunnen een tijdstip bevatten';

  @override
  String get impDateTimeHelp =>
      'De tijd in tekst wordt gecontroleerd en weggelaten. Datum-tijdcellen in spreadsheets behouden hun tijd.';

  @override
  String get impDatePreview => 'Voorbeeld';

  @override
  String get impDateNotRecognised => 'niet herkend';

  @override
  String get impDateNoSamples => 'Geen voorbeeldwaarden om te tonen.';

  @override
  String get impDateErrEmpty => 'Voer een datumpatroon in.';

  @override
  String impDateErrTooLong(int max) {
    return 'Hoogstens $max tekens.';
  }

  @override
  String impDateErrToken(String token) {
    return 'Onbekend onderdeel \"$token\" in het patroon.';
  }

  @override
  String get impDateErrParts =>
      'Een patroon heeft een jaar (YYYY of YY), een maand (MM of M) en een dag (DD of D) nodig, elk één keer.';

  @override
  String get impDateErrAdjacent =>
      'M en D moeten van het volgende getal gescheiden zijn door een scheidingsteken, bijvoorbeeld D/M/YYYY.';

  @override
  String get impLkHelp =>
      'De cellen bevatten het id dat een ander systeem aan een record gaf. Ze worden de sleutel van dat record. Importeer die records eerst, met hun externe id\'s en dezelfde bron, en u hebt leesrechten nodig.';

  @override
  String get impLkEntity => 'Opzoeken in';

  @override
  String get impLkSource => 'Bron';

  @override
  String get impLkSourceHelp =>
      'Het label van het andere systeem, zoals opgegeven bij het importeren van die records.';

  @override
  String get impLkNoEntities =>
      'Geen entiteit die u mag lezen bewaart externe verwijzingen.';

  @override
  String get impLkNoSources =>
      'Er zijn nog geen records van deze soort geïmporteerd met een externe id. Importeer ze eerst, met hun externe id en een bron.';

  @override
  String impLkSourcesInUse(String sources) {
    return 'In gebruik: $sources';
  }

  @override
  String impLkNamesLong(int max) {
    return 'De bron is hoogstens $max tekens.';
  }

  @override
  String get impSkipRaw =>
      'Voorwaarden kijken naar de waarden zoals ze in het bestand staan, vóór een eventuele wijziging van waarden.';

  @override
  String get impProfExport => 'Profiel exporteren…';

  @override
  String get impProfImport => 'Profiel importeren…';

  @override
  String get impProfExportTitle => 'Een importprofiel exporteren';

  @override
  String get impProfExportHelp =>
      'Een profiel is één bestand met de opgeslagen koppelingen die u kiest (kolommen, wijzigingen van waarden, vaste waarden, voorwaarden en regels) en de aanvullende velden die ze gebruiken. Het bevat geen geïmporteerde records en geen bedrijfsgegevens, maar vaste waarden, voorwaarden en vertaalde waarden worden ongewijzigd overgenomen: controleer ze voordat u het bestand deelt.';

  @override
  String get impProfName => 'Naam van het profiel';

  @override
  String get impProfChoose => 'Opgeslagen koppelingen voor het profiel';

  @override
  String get impProfNoMappings =>
      'Er zijn nog geen opgeslagen koppelingen. Sla eerst een koppeling op in de stap Kolommen.';

  @override
  String impProfTooMany(int max) {
    return 'Een profiel bevat hoogstens $max koppelingen.';
  }

  @override
  String get impProfExportAction => 'Exporteren';

  @override
  String get impProfSaved => 'Profiel opgeslagen.';

  @override
  String get impProfWarnings => 'Goed om te weten:';

  @override
  String get impProfImportTitle => 'Een importprofiel importeren';

  @override
  String get impProfImportHelp =>
      'Kies een profielbestand om te zien wat het importeren ervan zou doen. Er wordt niets opgeslagen tot u Importeren kiest. Ontbrekende aanvullende velden worden aangemaakt; bestaande velden en koppelingen worden nooit zonder uw toestemming gewijzigd.';

  @override
  String get impProfChooseFile => 'Profielbestand kiezen';

  @override
  String get impProfNotJson => 'Dit bestand is geen JSON-document.';

  @override
  String get impProfNotObject =>
      'Dit bestand is geen importprofiel: het moet één JSON-object bevatten.';

  @override
  String get impProfApply => 'Importeren';

  @override
  String get impProfExisting =>
      'Opgeslagen koppelingen met dezelfde naam die verschillen';

  @override
  String get impProfExistingSkip => 'De koppelingen van dit bedrijf behouden';

  @override
  String get impProfExistingReplace =>
      'Ze vervangen door de koppelingen van het profiel';

  @override
  String get impProfFields => 'Aanvullende velden';

  @override
  String get impProfMappings => 'Opgeslagen koppelingen';

  @override
  String get impProfCreated => 'Aangemaakt';

  @override
  String get impProfReplaced => 'Vervangen';

  @override
  String get impProfSkipped => 'Behouden (wijkt af van het profiel)';

  @override
  String get impProfUnchanged => 'Al hetzelfde';

  @override
  String get impProfExists => 'Bestaat al, blijft zoals het is';

  @override
  String get impProfConflict => 'Probleem';

  @override
  String get impProfWouldCreate => 'Wordt aangemaakt';

  @override
  String get impProfWouldReplace => 'Wordt vervangen';

  @override
  String get impProfVerdictApplied => 'Het profiel is geïmporteerd.';

  @override
  String get impProfVerdictConflicts =>
      'Het profiel heeft problemen en kan niet worden geïmporteerd. Er is niets opgeslagen.';

  @override
  String get impProfVerdictReady =>
      'Het profiel kan worden geïmporteerd. Er is nog niets opgeslagen.';

  @override
  String get impProfVerdictNothing =>
      'Dit profiel importeren met de gekozen opties verandert niets.';

  @override
  String get impSuggested => 'Voorgesteld';

  @override
  String get impNewField => 'Nieuw extra veld…';

  @override
  String impNewFieldFor(String column) {
    return 'Nieuw extra veld voor $column';
  }

  @override
  String get impNewFields =>
      'Nieuwe extra velden voor niet-gekoppelde kolommen…';

  @override
  String get impNewFieldsTitle =>
      'Nieuwe extra velden voor niet-gekoppelde kolommen';

  @override
  String get impNewFieldLabel => 'Label';

  @override
  String get impNewFieldKind => 'Soort';

  @override
  String get impNewFieldOptions => 'Opties, één per regel';

  @override
  String get impNewFieldReading => 'De waarden van de kolom worden gelezen…';

  @override
  String impNewFieldValuesFailed(String error) {
    return 'De waarden van de kolom konden niet worden gelezen, dus er wordt geen soort voorgesteld: $error';
  }

  @override
  String impNewFieldDateFormat(String pattern) {
    return 'De datums zijn geschreven als $pattern: de kolom wordt met dat patroon gelezen.';
  }

  @override
  String get impNewFieldCreate => 'Aanmaken';

  @override
  String get impNewFieldKeyTaken =>
      'Een ander extra veld van deze entiteit heeft deze sleutel.';

  @override
  String get impNewFieldLabelInvalid => 'Geef een label van 1 tot 200 tekens.';

  @override
  String get impNewFieldOptionsInvalid =>
      'Een keuzelijst heeft 1 tot 200 opties nodig van elk hoogstens 200 tekens.';

  @override
  String impNewFieldCreated(String key, String column) {
    return 'Extra veld $key aangemaakt en gekozen voor $column.';
  }

  @override
  String impNewFieldExisted(String key, String column) {
    return 'Extra veld $key bestond al en is gekozen voor $column.';
  }

  @override
  String impNewFieldNotPaired(String key, String column) {
    return 'Extra veld $key bestaat, maar $column is er niet aan gekoppeld: kies het in de lijst van de kolom.';
  }

  @override
  String get impNewFieldsHelp =>
      'Vink de kolommen aan waarvoor een extra veld moet worden aangemaakt. Elk veld wordt na elkaar aangemaakt en gekozen voor zijn kolom.';

  @override
  String get impNewFieldsNone => 'Elke kolom heeft een veld.';

  @override
  String get impNewFieldsCreateChecked => 'Aangevinkte velden aanmaken';

  @override
  String impNewFieldsSelect(String column) {
    return 'Een extra veld aanmaken voor $column';
  }

  @override
  String get impColLanguage => 'Taal';

  @override
  String get impNewFieldsUndo => 'Ongedaan maken (dit veld verwijderen)';

  @override
  String get impNewFieldsRowCreated => 'Aangemaakt';

  @override
  String get impNewFieldsRowExisted => 'Bestond al, gekozen voor de kolom';

  @override
  String get impNewFieldsRowNotPaired =>
      'Bestaat, maar niet gekozen voor de kolom: kies het in de lijst';

  @override
  String impNewFieldsRowFailed(String error) {
    return 'Mislukt: $error';
  }

  @override
  String impNewFieldsDone(int created, int failed) {
    return '$created aangemaakt, $failed mislukt.';
  }

  @override
  String get impLeaveRow => 'Deze rij weglaten';

  @override
  String impLeaveRowHelp(String column, String value) {
    return 'Voegt een voorwaarde toe onder Rijen overslaan: elke rij waar $column “$value” is, wordt weggelaten.';
  }

  @override
  String get impBlankValue => 'Zonder deze waarde importeren';

  @override
  String impBlankValueHelp(String column, String value) {
    return 'Wijzigt de waarden van $column: “$value” wordt als een lege cel gelezen. Bij een bestaand record wordt het veld leeggemaakt, of behoudt het zijn waarde als het niet leeg mag zijn.';
  }

  @override
  String get scanWithCamera => 'Scannen met de camera';

  @override
  String get scanTorch => 'Lamp';

  @override
  String scanCameraUnavailable(String error) {
    return 'De camera kan niet gebruikt worden: $error';
  }

  @override
  String get scanFieldLabel => 'Scannen';

  @override
  String get scanFieldHint => 'Scan, of typ een code en druk op Enter';

  @override
  String get scanSettings => 'Scannerinstellingen';

  @override
  String get scanSettingsHelp =>
      'Deze instellingen gelden alleen voor dit toestel. Een scanner in toetsenbordmodus sluit elke code af met Enter.';

  @override
  String get scanSettingsMaxGap =>
      'Langste pauze tussen twee tekens van een scan (ms)';

  @override
  String get scanSettingsMinLength => 'Kortste code';

  @override
  String get scanSettingsSeparator =>
      'Teken dat de scanner stuurt voor het GS1-scheidingsteken';

  @override
  String get scanSettingsIntentAction => 'Intent-actie (Android-handscanner)';

  @override
  String get scanSettingsIntentExtras =>
      'Intent-extra’s met de code, gescheiden door komma’s';

  @override
  String scanLocationSet(String location) {
    return 'Locatie $location';
  }

  @override
  String scanAmbiguous(String code) {
    return '$code staat voor meerdere records: kies zelf.';
  }

  @override
  String scanDoesNotFit(String code) {
    return '$code past hier niet.';
  }

  @override
  String scanClearQuantityFirst(String code) {
    return '$code: wis eerst de hoeveelheid, die is voor een ander product, lot of eenheid.';
  }

  @override
  String scanNotInStock(String code) {
    return '$code is niet in voorraad: er is geen zo\'n lot of serie-eenheid om te nemen.';
  }

  @override
  String productBarcodeGs1WithoutGtin(String code) {
    return '$code is een GS1-code zonder GTIN; scan of typ de eigen barcode van het product.';
  }

  @override
  String scanNothingFound(String code) {
    return 'Niets is gekend onder de code $code.';
  }

  @override
  String scanOtherProduct(String code, String product) {
    return '$code is product $product, niet het product van deze beweging.';
  }

  @override
  String get productBarcodes => 'Barcodes';

  @override
  String get productBarcodeAdd => 'Barcode toevoegen';

  @override
  String productBarcodeCheckDigit(String code, String kind, String digit) {
    return '$code lijkt een $kind, maar het controlecijfer klopt niet: het laatste cijfer moet $digit zijn.';
  }

  @override
  String productBarcodeTwice(String code) {
    return '$code is al een barcode van dit product.';
  }

  @override
  String countScanAt(String location) {
    return 'Scannen op $location';
  }

  @override
  String countScanCounted(String product, String quantity, String location) {
    return '$product: $quantity geteld op $location';
  }

  @override
  String countScanWhichLocation(String product) {
    return '$product wordt op meerdere locaties geteld: scan eerst de locatie.';
  }

  @override
  String countScanNoLine(String product) {
    return '$product heeft hier nog geen lijn: voeg ze toe.';
  }

  @override
  String get labelsPrint => 'Etiketten afdrukken';

  @override
  String get labelsSize => 'Etiketformaat';

  @override
  String get labelsSizeSheet => 'A4-vel, 3 × 8 etiketten';

  @override
  String get locationBarcode => 'Code om te scannen';

  @override
  String get tplDocLabels =>
      'Etiketten voor locaties, loten, serienummers en producten';

  @override
  String get calTitle => 'Agenda';

  @override
  String get moduleCalendar => 'Agenda';

  @override
  String get moduleAccounting => 'Boekhouding';

  @override
  String get calToday => 'Vandaag';

  @override
  String get calDay => 'Dag';

  @override
  String get calWeek => 'Week';

  @override
  String get calMonth => 'Maand';

  @override
  String get calPrevious => 'Vorige';

  @override
  String get calNext => 'Volgende';

  @override
  String get calNewMeeting => 'Nieuwe afspraak';

  @override
  String get calPlanMeeting => 'Afspraak plannen';

  @override
  String get calPeople => 'Personen';

  @override
  String get calMe => 'Ik';

  @override
  String get calOnlyMe => 'Alleen ik';

  @override
  String calPeopleCount(int count) {
    return '$count personen';
  }

  @override
  String get calColleagues => 'Collega\'s';

  @override
  String get calTeams => 'Teams';

  @override
  String get calShow => 'Tonen';

  @override
  String get calTruncated =>
      'Niet alles wordt getoond. Kies minder personen of een kortere periode.';

  @override
  String get calEmptyDay => 'Niets gepland';

  @override
  String get calBusy => 'Bezet';

  @override
  String get calKindMeeting => 'Afspraak';

  @override
  String get calKindFieldJob => 'Interventie';

  @override
  String get calKindActivity => 'Activiteit';

  @override
  String get calKindAbsence => 'Afwezigheid';

  @override
  String get calLoadFailed => 'De agenda kon niet worden geladen.';

  @override
  String get calRetry => 'Opnieuw proberen';

  @override
  String get calAllDay => 'Hele dag';

  @override
  String get calSettings => 'Agenda-instellingen';

  @override
  String get calSettingsTimeZone => 'Mijn tijdzone';

  @override
  String calSettingsTimeZoneHint(String zone) {
    return 'Zonder eigen tijdzone geldt die van het bedrijf ($zone)';
  }

  @override
  String get calSettingsReminder => 'Herinnering vóór een afspraak';

  @override
  String get calReminderOff => 'Geen herinnering';

  @override
  String calReminderMinutes(int minutes) {
    return '$minutes minuten van tevoren';
  }

  @override
  String get calSettingsMail => 'Mail mij over uitnodigingen en wijzigingen';

  @override
  String get calSettingsActivities =>
      'Mail mij mijn verschuldigde activiteiten';

  @override
  String get calSettingsCompanyZone => 'Tijdzone van het bedrijf';

  @override
  String get calSettingsSaved => 'Instellingen opgeslagen';

  @override
  String get calMeetingNew => 'Nieuwe afspraak';

  @override
  String get calMeetingEdit => 'Afspraak wijzigen';

  @override
  String get calFieldTitle => 'Titel';

  @override
  String get calStartDate => 'Eerste dag';

  @override
  String get calEndDate => 'Laatste dag';

  @override
  String get calFrom => 'Van';

  @override
  String get calUntilTime => 'Tot';

  @override
  String get calDate => 'Datum';

  @override
  String get calTimeZone => 'Tijdzone';

  @override
  String calTimesIn(String zone) {
    return 'Tijden in $zone';
  }

  @override
  String get calZoneHint =>
      'De agenda toont tijden in deze tijdzone. Wijzig die in de agenda-instellingen.';

  @override
  String calMovedTo(String when) {
    return 'Vergadering verplaatst naar $when';
  }

  @override
  String get calMoveHint =>
      'Houd een van je vergaderingen ingedrukt om ze te verplaatsen.';

  @override
  String get calZonePick => 'Kies een tijdzone';

  @override
  String get calZoneSearch => 'Zoek een stad of regio';

  @override
  String get calZoneNoMatch => 'Geen tijdzone gevonden.';

  @override
  String calZoneCompany(String zone) {
    return 'De tijdzone van het bedrijf ($zone)';
  }

  @override
  String get calRepeat => 'Herhalen';

  @override
  String get calRepeatNone => 'Herhaalt niet';

  @override
  String get calRepeatDaily => 'Dagelijks';

  @override
  String get calRepeatWeekly => 'Wekelijks';

  @override
  String get calRepeatMonthly => 'Maandelijks';

  @override
  String get calRepeatCustom => 'Eigen regel (blijft zoals die is)';

  @override
  String get calRepeatEvery => 'Elke';

  @override
  String get calUnitDays => 'dag(en)';

  @override
  String get calUnitWeeks => 'week/weken';

  @override
  String get calUnitMonths => 'maand(en)';

  @override
  String get calRepeatOn => 'Op';

  @override
  String get calRepeatEnds => 'Eindigt';

  @override
  String get calEndsNever => 'Nooit';

  @override
  String get calEndsOnDate => 'Op een datum';

  @override
  String get calEndsAfter => 'Na een aantal keer';

  @override
  String get calCount => 'Keer';

  @override
  String get calLocation => 'Plaats';

  @override
  String get calOnlineUrl => 'Link naar online vergadering';

  @override
  String get calDescription => 'Beschrijving';

  @override
  String get calVisibility => 'Zichtbaarheid';

  @override
  String get calPublic => 'Openbaar: collega\'s zien de details';

  @override
  String get calPrivate => 'Privé: anderen zien alleen \"bezet\"';

  @override
  String get calAbout => 'Over';

  @override
  String get calNoRecord => 'Niets';

  @override
  String get calAttendees => 'Uitgenodigd';

  @override
  String get calAddColleague => 'Collega toevoegen';

  @override
  String get calAddTeam => 'Team toevoegen';

  @override
  String get calAddContact => 'Contact toevoegen';

  @override
  String get calAddEmail => 'E-mailadres toevoegen';

  @override
  String get calEmail => 'E-mailadres';

  @override
  String get calRequired => 'Verplicht';

  @override
  String get calOptional => 'Optioneel';

  @override
  String get calRemove => 'Verwijderen';

  @override
  String calConflict(String names) {
    return 'Bezet op dit moment: $names';
  }

  @override
  String get calNoConflict =>
      'De uitgenodigde collega\'s zijn op dit moment vrij.';

  @override
  String calOutsideHours(String names) {
    return 'Buiten de werkuren: $names';
  }

  @override
  String get calFindTime => 'Zoek een moment';

  @override
  String get calFindLength =>
      'Vrije momenten worden gezocht voor afspraken van 5 minuten tot een dag.';

  @override
  String get calNoFreeTime =>
      'Geen momenten gevonden binnen de werkuren in de twee weken vanaf de gekozen dag.';

  @override
  String get calResources => 'Zalen en middelen';

  @override
  String get calResourcesHint =>
      'Zalen, voertuigen en materiaal die met een vergadering geboekt kunnen worden. Elk is per keer door één vergadering geboekt; zet er een uit om nieuwe boekingen te stoppen.';

  @override
  String get calResourceRoom => 'Zaal';

  @override
  String get calResourceVehicle => 'Voertuig';

  @override
  String get calResourceEquipment => 'Materiaal';

  @override
  String get calResourceName => 'Naam';

  @override
  String get calResourceCapacity => 'Plaatsen';

  @override
  String get calResourceAdd => 'Toevoegen';

  @override
  String calResourceSeats(int count) {
    return '$count plaatsen';
  }

  @override
  String get calErrTitle => 'Vul een titel in';

  @override
  String get calErrEnd => 'Het einde moet na het begin liggen';

  @override
  String get calErrUrl => 'De link moet beginnen met http:// of https://';

  @override
  String get calErrEmail => 'Geen geldig e-mailadres';

  @override
  String get calErrCount => 'Vul een getal van 1 of meer in';

  @override
  String get calErrWeekdays => 'Kies minstens één weekdag';

  @override
  String get calErrUntil =>
      'De laatste dag mag niet vóór de eerste afspraak liggen';

  @override
  String calOrganizer(String name) {
    return 'Organisator: $name';
  }

  @override
  String get calYourAnswer => 'Uw antwoord';

  @override
  String get calAccept => 'Accepteren';

  @override
  String get calTentative => 'Misschien';

  @override
  String get calDecline => 'Afwijzen';

  @override
  String get calRespNeedsAction => 'Nog geen antwoord';

  @override
  String get calRespAccepted => 'Geaccepteerd';

  @override
  String get calRespDeclined => 'Afgewezen';

  @override
  String get calRespTentative => 'Misschien';

  @override
  String get calEdit => 'Wijzigen';

  @override
  String get calCancelMeeting => 'Afspraak annuleren';

  @override
  String calCancelConfirm(String title) {
    return '\"$title\" annuleren? Klanten en externe gasten met een e-mailadres krijgen een annulering voor hun agenda; collega\'s krijgen bericht als ze afspraakmails ontvangen.';
  }

  @override
  String get calKeep => 'Behouden';

  @override
  String get calScopeTitle => 'Terugkerende afspraak';

  @override
  String get calScopeChange => 'Welke afspraken wilt u wijzigen?';

  @override
  String get calScopeCancel => 'Welke afspraken wilt u annuleren?';

  @override
  String get calScopeThis => 'Alleen deze afspraak';

  @override
  String get calScopeFollowing => 'Deze en de volgende';

  @override
  String get calScopeAll => 'Alle afspraken';

  @override
  String calOpenRecord(String label) {
    return '$label openen';
  }

  @override
  String get calJoin => 'Online deelnemen';

  @override
  String get calSaved => 'Afspraak opgeslagen';

  @override
  String get calCancelled => 'Afspraak geannuleerd';

  @override
  String get calAnswered => 'Antwoord verzonden';

  @override
  String get calClose => 'Sluiten';

  @override
  String get calSave => 'Opslaan';

  @override
  String get calRepeating => 'Terugkerend';

  @override
  String get calOrganizerShort => 'Organisator';

  @override
  String get calPickDate => 'Datum kiezen';

  @override
  String get calPickTime => 'Tijd kiezen';

  @override
  String chatterMeetingScheduled(String who, String title) {
    return '$who plande de afspraak \"$title\"';
  }

  @override
  String chatterMeetingRescheduled(String who, String title) {
    return '$who wijzigde het tijdstip van de afspraak \"$title\"';
  }

  @override
  String chatterMeetingCancelled(String who, String title) {
    return '$who annuleerde de afspraak \"$title\"';
  }

  @override
  String get calSettingsInvites => 'Uitnodigingen als agendabestand';

  @override
  String get calSettingsInvitesHint =>
      'Ontvang een echte uitnodiging die uw agendaprogramma toevoegt en beantwoordt, in plaats van een gewone e-mail';

  @override
  String get calFeedTitle => 'Abonneren in uw agenda-app';

  @override
  String get calFeedHint =>
      'Een privélink naar uw afspraken, van 30 dagen geleden tot een jaar vooruit. Wie de link heeft, kan ze lezen.';

  @override
  String get calFeedNone => 'U hebt nog geen link.';

  @override
  String calFeedActive(String date) {
    return 'Link gemaakt op $date.';
  }

  @override
  String get calFeedCreate => 'Link maken';

  @override
  String get calFeedRotate => 'Nieuwe link';

  @override
  String get calFeedRevoke => 'Link intrekken';

  @override
  String get calFeedCopy => 'Link kopiëren';

  @override
  String get calFeedCopied => 'Gekopieerd';

  @override
  String get calFeedShownOnce =>
      'Kopieer de link nu en voeg hem als abonnement toe aan uw agenda-app: hij wordt maar één keer getoond. Een nieuwe link stopt de oude.';

  @override
  String get calFeedRevoked => 'De link werkt niet meer.';

  @override
  String chatterMeetingAnswered(String who, String answer, String title) {
    return '$who antwoordde \"$answer\" op de uitnodiging voor \"$title\"';
  }

  @override
  String get calErrInterval => 'Vul een herhaling van 1 of meer in';

  @override
  String get calErrOccurrenceOnly =>
      'Voor alleen deze afspraak kunt u het tijdstip, de titel, de plaats, de link en de beschrijving wijzigen. Om de hele dag, de gasten, wie de afspraak ziet, de tijdzone of de herhaling te wijzigen, kiest u de volgende of alle afspraken.';

  @override
  String calRepeatOnZone(String zone) {
    return 'Op (dagen in $zone)';
  }

  @override
  String get calSettingsMicrosoft =>
      'Mijn afspraken in mijn Microsoft 365-agenda zetten';

  @override
  String get calSettingsMicrosoftHint =>
      'Afspraken die u vanaf nu organiseert, komen in de Outlook-agenda van uw e-mailadres in TradoCraft; Outlook verstuurt de uitnodigingen en verzamelt de antwoorden. Een afspraak die zich herhaalt op een manier die Outlook niet kent (bijvoorbeeld op de 31e), houdt haar uitnodigingen per e-mail.';

  @override
  String get calMicrosoftTitle => 'Microsoft 365-agenda\'s';

  @override
  String get calMicrosoftHint =>
      'De Entra-toepassing van het bedrijf (toepassingsmachtiging Calendars.ReadWrite). De worker leest het geheim uit MAILBOX_SECRET_<naam>, toegestaan door MAILBOX_BIND_<naam>, zoals bij een helpdeskmailbox.';

  @override
  String get calMicrosoftTenant => 'Tenant (directory-id of domein)';

  @override
  String get calMicrosoftClient => 'Toepassings-id (client)';

  @override
  String get calMicrosoftSecretRef => 'Naam van het geheim';

  @override
  String get calMicrosoftActive => 'Synchronisatie aan';

  @override
  String get calMicrosoftSave => 'Koppeling opslaan';

  @override
  String get calMicrosoftRemove => 'Koppeling verwijderen';

  @override
  String get calMicrosoftSaved => 'Koppeling opgeslagen.';

  @override
  String calMicrosoftError(String error) {
    return 'Laatste poging mislukt: $error';
  }

  @override
  String calMicrosoftOk(String at) {
    return 'Laatst gesynchroniseerd: $at';
  }

  @override
  String get calMicrosoftWaiting => 'Nog niet gesynchroniseerd.';

  @override
  String get calSettingsGoogle => 'Mijn afspraken in mijn Google-agenda zetten';

  @override
  String get calSettingsGoogleHint =>
      'Afspraken die u vanaf nu organiseert, komen in de Google-agenda van uw e-mailadres in TradoCraft; Google verstuurt de uitnodigingen en verzamelt de antwoorden. Uw afspraken gaan naar één agenda: Microsoft 365 of Google.';

  @override
  String get calGoogleTitle => 'Google-agenda\'s';

  @override
  String get calGoogleHint =>
      'Het serviceaccount van het bedrijf in Google Workspace, met domeinbrede delegatie voor het bereik https://www.googleapis.com/auth/calendar.events. De worker leest de sleutel (het JSON-sleutelbestand) uit MAILBOX_SECRET_<naam>, toegestaan door MAILBOX_BIND_<naam>.';

  @override
  String get calGoogleAccount => 'Serviceaccount (adres)';

  @override
  String get accTitle => 'Boekhouding';

  @override
  String get accEntries => 'Boekingen';

  @override
  String get accEntry => 'Journaalpost';

  @override
  String get accChart => 'Rekeningschema';

  @override
  String get accJournals => 'Dagboeken';

  @override
  String get accJournal => 'Dagboek';

  @override
  String get accKind => 'Soort';

  @override
  String get accKindAsset => 'Activa';

  @override
  String get accKindLiability => 'Passiva';

  @override
  String get accKindEquity => 'Eigen vermogen';

  @override
  String get accKindIncome => 'Opbrengst';

  @override
  String get accKindExpense => 'Kosten';

  @override
  String get accKindFixedWhenUsed =>
      'De soort kan niet meer wijzigen zodra de rekening boekingen heeft.';

  @override
  String get accSubkind => 'Subsoort';

  @override
  String get accSubkindHint =>
      'Bijvoorbeeld receivable, payable, bank, cash, stock of vat';

  @override
  String get accReconcilable => 'Afletterbaar';

  @override
  String get accNewAccount => 'Nieuwe rekening';

  @override
  String get accLedger => 'Grootboekkaart';

  @override
  String get accNewJournal => 'Nieuw dagboek';

  @override
  String get accJournalGeneral => 'Diversen';

  @override
  String get accJournalSales => 'Verkoop';

  @override
  String get accJournalPurchase => 'Aankoop';

  @override
  String get accJournalBank => 'Bank';

  @override
  String get accJournalCash => 'Kas';

  @override
  String get accJournalStock => 'Voorraad';

  @override
  String get accJournalOpening => 'Opening';

  @override
  String get accJournalClosing => 'Afsluiting';

  @override
  String get accDraft => 'Concept';

  @override
  String get accPosted => 'Geboekt';

  @override
  String get accNumber => 'Nummer';

  @override
  String get accReference => 'Referentie';

  @override
  String get accMemo => 'Omschrijving';

  @override
  String get accDebit => 'Debet';

  @override
  String get accCredit => 'Credit';

  @override
  String get accBalance => 'Saldo';

  @override
  String get accAccount => 'Rekening';

  @override
  String get accAccountHint => 'Nummer of naam';

  @override
  String get accLabel => 'Omschrijving regel';

  @override
  String get accNewEntry => 'Nieuwe boeking';

  @override
  String get accAddLine => 'Regel toevoegen';

  @override
  String get accRemoveLine => 'Regel verwijderen';

  @override
  String get accSaveDraft => 'Concept bewaren';

  @override
  String get accPost => 'Boeken';

  @override
  String get accEntryPosted => 'De boeking is geboekt.';

  @override
  String get accReverse => 'Tegenboeken';

  @override
  String get accReversalOf => 'Tegenboeking van';

  @override
  String get accReversedBy => 'Tegengeboekt door';

  @override
  String get accSourceDocument => 'Brondocument';

  @override
  String get accDeleteDraft => 'Concept verwijderen';

  @override
  String get accDeleteDraftConfirm =>
      'Deze conceptboeking verwijderen? Dit kan niet ongedaan worden gemaakt.';

  @override
  String get accEntryChangedElsewhere =>
      'Deze boeking is door iemand anders gewijzigd. Laad ze opnieuw om de laatste versie te zien.';

  @override
  String get accJournalRequired => 'Kies een dagboek.';

  @override
  String get accDateInvalid => 'Geef een datum in als dd/mm/jjjj.';

  @override
  String get accAccountRequired =>
      'Elke regel met een bedrag heeft een rekening nodig.';

  @override
  String get accAmountInvalid =>
      'Een bedrag is geen getal; verbeter of wis het.';

  @override
  String get accBalanced => 'In evenwicht';

  @override
  String get accEntryShortcuts =>
      'Ctrl+S bewaart het concept, Ctrl+Enter boekt het, Ctrl+L voegt een regel toe; Enter op het laatste credit ook.';

  @override
  String get accOpening => 'Beginsaldo';

  @override
  String get accClosing => 'Eindsaldo';

  @override
  String get accLedgerEmpty => 'Geen geboekte regels.';

  @override
  String get accLedgerTruncated =>
      'Alleen de eerste regels worden getoond; beperk de periode om de rest te zien.';

  @override
  String accOutOfBalance(String amount) {
    return 'Niet in evenwicht, verschil $amount';
  }

  @override
  String get accPosting => 'Boeken';

  @override
  String get accAutomaticPosting => 'Automatisch boeken';

  @override
  String get accAutomaticPostingHint =>
      'Verkoopfacturen en creditnota\'s komen in het grootboek wanneer het document wordt geboekt, goederenontvangsten wanneer ze worden vastgelegd en inkoopfacturen wanneer ze worden goedgekeurd. Kan pas aan als elke boekingsrol een rekening heeft.';

  @override
  String get accSetupTitle => 'Begin met een standaardset rekeningen';

  @override
  String get accSetupHint =>
      'Voegt een algemeen rekeningschema, de dagboeken, een rekening voor elke boekingsrol, de btw-tarieven van je land en een boekjaar voor dit kalenderjaar toe. Wat er al is, blijft zoals het is.';

  @override
  String get accSetupRun => 'Boekhouding instellen';

  @override
  String accSetupDone(int accounts, int journals) {
    return 'De boekhouding is ingesteld: $accounts rekeningen en $journals dagboeken toegevoegd.';
  }

  @override
  String get accBackfill => 'Eerdere documenten boeken';

  @override
  String get accBackfillHint =>
      'Boekt wat werd vastgelegd terwijl automatisch boeken uit stond, elk document op zijn eigen datum, met de rekeningen die nu gekoppeld zijn: controleer die eerst. U ziet eerst wat er geboekt zou worden.';

  @override
  String accBackfillPreview(int count) {
    return 'Er zouden $count boekingen gemaakt worden. Hun datums hebben open periodes nodig.';
  }

  @override
  String accBackfillDone(int count) {
    return '$count boekingen gemaakt.';
  }

  @override
  String get accBackfillNothing =>
      'Er zijn geen eerdere documenten om te boeken.';

  @override
  String get accBackfillBlocked =>
      'Deze kunnen niet automatisch geboekt worden, omdat de boeking van het document tussen haakjes teruggedraaid is of op een andere rekening staat. Boek ze met de hand:';

  @override
  String get accBackfillRun => 'Boeken';

  @override
  String accBackfillKind(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'customer_invoice': 'Verkoopfacturen',
      'customer_credit_note': 'Creditnota\'s',
      'goods_receipt': 'Goederenontvangsten',
      'stock_opening_value': 'Beginwaarde voorraad',
      'delivery_note': 'Leveringen',
      'production_order': 'Productieorders',
      'stock_count': 'Voorraadtellingen',
      'stock_move': 'Voorraadbewegingen',
      'supplier_invoice': 'Inkoopfacturen',
      'replaced_invoice_lines': 'Herwaarderingen van vervangen factuurregels',
      'landed_cost': 'Bijkomende aankoopkosten',
      'deleted_landed_cost':
          'Teruggenomen bijkomende kosten van verwijderde facturen',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get accExports => 'Exports';

  @override
  String get accExportHint =>
      'Exporteert de geboekte boekingen die nog niet geëxporteerd zijn, voor uw boekhoudpakket, als CSV of als XML. Elke boeking komt in één export; een eerder bestand kan opnieuw gedownload worden.';

  @override
  String accExportPending(int count, String total) {
    return '$count boekingen te exporteren, $total in debet.';
  }

  @override
  String get accExportNothing =>
      'Er zijn geen geboekte boekingen meer te exporteren.';

  @override
  String get accExportRun => 'Exporteren';

  @override
  String get accExportAllJournals => 'Alle dagboeken';

  @override
  String accExportDone(int number, int count) {
    return 'Export $number bevat $count boekingen.';
  }

  @override
  String accExportNumber(int number) {
    return 'Export $number';
  }

  @override
  String accExportLine(int count, String total, String name, String date) {
    return '$count boekingen, $total, door $name op $date';
  }

  @override
  String get accExportNone => 'Nog geen exports.';

  @override
  String get accExportDownload => 'Downloaden';

  @override
  String get accBank => 'Bank';

  @override
  String get accBankHint =>
      'Importeer de afschriften van je bank en geef aan wat elke verrichting is. Er wordt niets geboekt voordat je het bevestigt.';

  @override
  String get accBankImport => 'Afschrift importeren';

  @override
  String accBankImported(int count) {
    return 'Geïmporteerde afschriften: $count';
  }

  @override
  String get accBankAccounts => 'Bankrekeningen';

  @override
  String get accBankNoAccounts =>
      'Voeg eerst je bankrekening toe en importeer daarna de afschriften.';

  @override
  String get accBankNewAccount => 'Nieuwe bankrekening';

  @override
  String get accBankJournalNeeded => 'Bankdagboek';

  @override
  String get accBankNoJournal =>
      'Er is geen bankdagboek met een standaardrekening. Voeg er eerst een toe bij Dagboeken.';

  @override
  String get accBankJournalOff =>
      'Dit dagboek is uitgeschakeld of heeft geen standaardrekening. Kies een ander, of schakel de bankrekening uit.';

  @override
  String get accBankNone => 'Nog geen afschriften.';

  @override
  String accBankToDo(int open, int lines) {
    return '$open van $lines te doen';
  }

  @override
  String get accBankDone => 'Klaar';

  @override
  String get accBankGap => 'Een afschrift vóór dit ontbreekt.';

  @override
  String accBankDuplicate(String date) {
    return 'Staat ook op het afschrift van $date. Niets te doen.';
  }

  @override
  String accBankMaybeDuplicate(String date) {
    return 'Staat misschien ook op het afschrift van $date. Is het dezelfde betaling?';
  }

  @override
  String get accBankSamePayment => 'Zelfde betaling';

  @override
  String accBankDuplicates(int count) {
    return '$count ook op een ander afschrift';
  }

  @override
  String accBankBalance(String opening, String closing) {
    return 'Saldo $opening → $closing';
  }

  @override
  String get accBankAll => 'Alle afschriften';

  @override
  String accBankConfirmCertain(int count) {
    return '$count zekere bevestigen';
  }

  @override
  String get accBankDelete => 'Afschrift verwijderen';

  @override
  String get accBankDeleteAsk =>
      'Dit afschrift verwijderen? Je kunt het opnieuw importeren.';

  @override
  String get accBankCertain => 'Zeker';

  @override
  String get accBankLikely => 'Controleer dit';

  @override
  String get accBankWhyReference => 'betalingsreferentie';

  @override
  String get accBankWhyBatch => 'betalingsreferenties van de verzamelboeking';

  @override
  String accBankWhyRegistered(String number) {
    return 'eerder geregistreerd als $number';
  }

  @override
  String get accBankWhyNumber => 'factuurnummer in de mededeling';

  @override
  String get accBankWhyAccount => 'rekening eerder gebruikt';

  @override
  String get accBankConfirm => 'Bevestigen';

  @override
  String get accBankMatch => 'Toewijzen…';

  @override
  String accBankLinked(String number) {
    return 'Gekoppeld aan $number';
  }

  @override
  String accBankBooked(String number) {
    return 'Geboekt als $number';
  }

  @override
  String get accBankUndoAsk =>
      'Dit ongedaan maken? De boeking wordt tegengeboekt en de posten staan weer open.';

  @override
  String accBankBatch(int count) {
    return 'Verzamelboeking van $count';
  }

  @override
  String get accBankPartner => 'Zoek een klant of leverancier';

  @override
  String get accBankForPartner => 'Bedrag voor deze posten';

  @override
  String accBankSettles(String currency) {
    return 'Vereffent in $currency';
  }

  @override
  String accBankRest(String amount) {
    return '$amount gaat naar een rekening:';
  }

  @override
  String get accBankRestLabel => 'Omschrijving';

  @override
  String accBankAdvance(String name) {
    return 'Geen posten gekozen: het bedrag blijft open voor $name.';
  }

  @override
  String get accBankBook => 'Boeken';

  @override
  String get accOpenItems => 'Openstaande posten';

  @override
  String get accOpenItemsHint =>
      'Facturen, aankoopfacturen en betalingen die nog niet afgeletterd zijn. Kies posten van één relatie om ze af te letteren, of om te boeken wat ervoor ontvangen of betaald werd.';

  @override
  String get accOpenCustomers => 'Klanten';

  @override
  String get accOpenSuppliers => 'Leveranciers';

  @override
  String get accOpenNone => 'Er staat niets open.';

  @override
  String accOpenDue(String date) {
    return 'vervalt $date';
  }

  @override
  String accOpenResidual(String residual, String amount) {
    return '$residual open van $amount';
  }

  @override
  String accOpenSelected(int count, String total) {
    return '$count gekozen, $total';
  }

  @override
  String get accOnePartner => 'Kies posten van één relatie.';

  @override
  String get accReconcile => 'Afletteren';

  @override
  String get accReconciled => 'De aflettering is opgeslagen.';

  @override
  String get accUndo => 'Ongedaan maken';

  @override
  String get accRegisterPayment => 'Betaling boeken';

  @override
  String get accPaymentDiscount => 'Betalingskorting';

  @override
  String get accPaymentReference => 'Referentie';

  @override
  String accPaymentRegistered(String number) {
    return '$number is geboekt.';
  }

  @override
  String get accAccountMappings => 'Rekeningtoewijzingen';

  @override
  String get accTaxMappings => 'Btw-toewijzingen';

  @override
  String get accAddOverride => 'Uitzondering toevoegen';

  @override
  String get accCompanyWide => 'Hele bedrijf';

  @override
  String get accNoAccount => 'Geen rekening';

  @override
  String get accRole => 'Boekingsrol';

  @override
  String get accDirection => 'Richting';

  @override
  String get accDirectionSales => 'Verkoop';

  @override
  String get accDirectionPurchase => 'Inkoop';

  @override
  String get accVatRate => 'Btw-tarief';

  @override
  String get accTaxCode => 'Belastingcode';

  @override
  String get accBaseTags => 'Roosters van de grondslag';

  @override
  String get accTaxTags => 'Roosters van de btw';

  @override
  String get accTagsHint => 'Gescheiden door komma\'s';

  @override
  String get accNewTaxMapping => 'Nieuwe btw-toewijzing';

  @override
  String get accRemoveMappingConfirm => 'Deze toewijzing verwijderen?';

  @override
  String signInWith(String name) {
    return 'Aanmelden met $name';
  }

  @override
  String get signInOrOther => 'of';

  @override
  String get signInWaiting =>
      'Ga verder in uw browser. Dit venster wacht tot u zich daar hebt aangemeld.';

  @override
  String get signInNoBrowserHint =>
      'Opende er geen browser? Kopieer de link en open hem zelf.';

  @override
  String get signInCopyLink => 'Link kopiëren';

  @override
  String get signInLinkCopied => 'Link gekopieerd';

  @override
  String get signInErrNoBrowserAnswer =>
      'Er kwam geen antwoord van de browser. De identiteitsprovider accepteert het aanmeldadres van deze app mogelijk niet; vraag het uw beheerder.';

  @override
  String get signInErrRejected =>
      'De identiteitsprovider heeft de aanmelding geweigerd.';

  @override
  String get signInErrUnreachable =>
      'De identiteitsprovider is niet bereikbaar. Controleer de verbinding en probeer het opnieuw.';

  @override
  String get signInErrInsecure =>
      'Aanmeldtokens worden niet via een onversleutelde verbinding naar een andere computer gestuurd. Gebruik een https://-adres (gewoon http mag alleen voor localhost).';

  @override
  String get signInExpired =>
      'Uw aanmelding is beëindigd. Meld u opnieuw aan om verder te gaan.';

  @override
  String get signInMemoryOnly =>
      'De aanmelding kon niet veilig op dit apparaat worden opgeslagen en geldt daarom alleen tot de app sluit.';

  @override
  String get finMatchOverCredited => 'crediteert meer dan gefactureerd';

  @override
  String get finCreditNote => 'Creditnota';

  @override
  String get finLandedSpread => 'Verdelen over ontvangsten';

  @override
  String get finLandedCosts => 'Bijkomende aankoopkosten';

  @override
  String get finLandedHelp =>
      'De kosten worden deel van de waarde van de goederen die u kiest. Voor goederen die al uit de voorraad zijn, worden ze als prijsverschil geboekt.';

  @override
  String get finLandedBasis => 'Verdelen volgens';

  @override
  String get finLandedByValue => 'Waarde';

  @override
  String get finLandedByQuantity => 'Aantal';

  @override
  String get finLandedByWeight => 'Gewicht';

  @override
  String get finLandedSearch =>
      'Zoek een ontvangst, order, leverancier of product';

  @override
  String get finLandedNone => 'Geen goederenontvangsten gevonden.';

  @override
  String get finLandedPreview => 'Toon de verdeling';

  @override
  String finLandedChosen(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count regels gekozen',
      one: '1 regel gekozen',
      zero: 'Niets gekozen',
    );
    return '$_temp0';
  }

  @override
  String get finLandedShare => 'Aandeel';

  @override
  String get finLandedInStock => 'In voorraadwaarde';

  @override
  String get finLandedIssued => 'Prijsverschil';

  @override
  String finLandedEarlier(String amount) {
    return 'al $amount bijkomende kosten';
  }

  @override
  String get finLandedNoWeight => 'geen gewicht';

  @override
  String get finLandedTakeBack => 'Terugnemen';

  @override
  String get finLandedTakeBackConfirm =>
      'Wat er van de kosten nog in voorraad zit, gaat uit de voorraadwaarde, en het hele bedrag is weer een uitgave. Daarna kunt u ze anders verdelen.';

  @override
  String finLandedTakenBack(String date) {
    return 'Teruggenomen op $date';
  }

  @override
  String get finCreateCreditNote => 'Creditnota registreren';

  @override
  String finCreditsInvoice(String number) {
    return 'Crediteert factuur $number';
  }

  @override
  String get finCreditNoteHelp =>
      'Vul per factuurregel in wat de leverancier crediteert. Een lege regel wordt niet gecrediteerd.';

  @override
  String get finCreditNoteNoLines =>
      'Vul op minstens één regel een hoeveelheid in.';

  @override
  String get finCreditNoteNumber => 'Nummer van de creditnota';

  @override
  String get finCreditNotes => 'Creditnota\'s';

  @override
  String get payRuns => 'Betaalrondes';

  @override
  String get payHint =>
      'Een betaalronde betaalt de goedgekeurde leveranciersfacturen die vervallen tegen een datum, min hun creditnota\'s, in één SEPA-overschrijvingsbestand. Een tweede persoon keurt de ronde goed voor het bestand gemaakt wordt, tenzij de financiële instellingen één persoon alleen laten betalen; daarna boekt de betaling van de batch op het rekeninguittreksel ze.';

  @override
  String get payNew => 'Nieuwe betaalronde';

  @override
  String get payNone => 'Nog geen betaalrondes.';

  @override
  String get payNoBankAccount =>
      'Leg eerst een bankrekening in euro met een actief bankdagboek vast onder Boekhouding › Rekeninguittreksels.';

  @override
  String paySkipped(String reasons) {
    return 'Niet in deze ronde: $reasons';
  }

  @override
  String get payStatusDraft => 'Ontwerp';

  @override
  String get payStatusApproved => 'Goedgekeurd';

  @override
  String get payStatusExported => 'Bestand gemaakt';

  @override
  String get payStatusExecuted => 'Uitgevoerd';

  @override
  String get payStatusCancelled => 'Geannuleerd';

  @override
  String payExecutionOn(String date) {
    return 'Betaald op $date';
  }

  @override
  String payPlannedOn(String date) {
    return 'Te betalen op $date';
  }

  @override
  String payDueByOn(String date) {
    return 'Vervallen tegen $date';
  }

  @override
  String payTransfers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count overschrijvingen',
      one: '1 overschrijving',
      zero: 'geen overschrijvingen',
    );
    return '$_temp0';
  }

  @override
  String get payBankAccount => 'Betalen van';

  @override
  String get payDueBy => 'Facturen vervallen tegen';

  @override
  String get payExecutionDate => 'Dag waarop de bank betaalt';

  @override
  String get payPrepare => 'Voorbereiden';

  @override
  String get payApprove => 'Goedkeuren';

  @override
  String get payExport => 'Bestand maken';

  @override
  String get payDownload => 'Bestand downloaden';

  @override
  String get payExecute => 'Als betaald boeken';

  @override
  String get payCancelRun => 'Ronde annuleren';

  @override
  String payCancelTitle(String number) {
    return '$number annuleren?';
  }

  @override
  String get payCancelBody =>
      'De facturen worden weer open en kunnen in een andere ronde betaald worden.';

  @override
  String get payNotUploaded => 'Het bestand werd niet naar de bank opgeladen';

  @override
  String get payRemove => 'Uit de ronde halen';

  @override
  String get payRemoved => 'eruit gehaald';

  @override
  String payRejectTitle(String supplier) {
    return '$supplier uit de ronde halen?';
  }

  @override
  String get payRejectBody =>
      'Alleen voor een overschrijving die de bank geweigerd heeft. De facturen worden weer open en het bestand van deze ronde kan niet meer gedownload worden. Is het bestand nog niet opgeladen, annuleer dan de ronde.';

  @override
  String get payBankRejected => 'De bank heeft deze overschrijving geweigerd';

  @override
  String get payUndo => 'Boeking ongedaan maken';

  @override
  String payUndoTitle(String number) {
    return 'Boeking van $number ongedaan maken?';
  }

  @override
  String get payUndoBody =>
      'De boeking wordt tegengeboekt en de facturen zijn weer in betaling.';

  @override
  String get payCreditNote => 'creditnota';

  @override
  String payDue(String date) {
    return 'Vervalt $date';
  }

  @override
  String payEntry(String number) {
    return 'Boeking $number';
  }

  @override
  String get sbaTitle => 'Bankrekeningen van leveranciers';

  @override
  String get sbaHint =>
      'Betaalrondes betalen leveranciers op deze rekeningen. Een nieuwe of gewijzigde rekening wordt pas betaald als een tweede persoon ze bevestigde, bij voorkeur door de leverancier te bellen op een nummer dat u al had. Laten de financiële instellingen één persoon alleen betalen, dan bevestigt die ze zelf.';

  @override
  String get sbaAdd => 'Bankrekening toevoegen';

  @override
  String get sbaNone => 'Geen bankrekeningen van leveranciers.';

  @override
  String get sbaUnconfirmedOnly => 'Wacht op bevestiging';

  @override
  String get sbaUnconfirmed => 'Wacht op bevestiging';

  @override
  String get sbaConfirmed => 'Bevestigd';

  @override
  String sbaChangedOn(String date) {
    return 'gewijzigd op $date';
  }

  @override
  String sbaConfirmedOn(String date) {
    return 'bevestigd op $date';
  }

  @override
  String get sbaConfirm => 'Bevestigen';

  @override
  String sbaConfirmTitle(String supplier) {
    return 'De rekening van $supplier bevestigen?';
  }

  @override
  String sbaConfirmBody(String iban) {
    return 'Bevestig pas als u $iban zelf bij de leverancier nagegaan hebt.';
  }

  @override
  String sbaDeleteConfirm(String supplier) {
    return 'De bankrekening van $supplier verwijderen?';
  }

  @override
  String get sbaIban => 'IBAN';

  @override
  String get sbaBic => 'BIC (optioneel)';

  @override
  String get sbaHolder => 'Rekeninghouder (optioneel)';

  @override
  String get sbaHolderHelp =>
      'Als die verschilt van de naam van de leverancier';

  @override
  String get sbaNeedsConfirmation =>
      'Een tweede persoon bevestigt de rekening voor ze betaald wordt, tenzij één persoon alleen mag betalen.';

  @override
  String get finPaymentInPayment => 'In betaling';

  @override
  String get finPaymentsOnePerson => 'Eén persoon mag alleen betalen';

  @override
  String get finPaymentsOnePersonHelp =>
      'Laat wie een betaalronde voorbereidde ze goedkeuren, en wie een bankrekening van een leverancier invoerde ze bevestigen. Alleen voor bedrijven met één persoon in financiën.';

  @override
  String get finRemittanceReference => 'Betalingsreferentie';

  @override
  String get finRemittanceReferenceHelp =>
      'De referentie waarmee de leverancier betaald wil worden: +++090/9337/55493+++, RF… of een tekst; een betaalronde stuurt ze als de overschrijving alleen deze factuur betaalt';

  @override
  String accBankWhyRun(String number, int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count overschrijvingen',
      one: '1 overschrijving',
    );
    return 'betaalronde $number, $_temp0';
  }

  @override
  String get tplDocCustomerStatement => 'Rekeningoverzicht voor klanten';

  @override
  String get accAged => 'Ouderdomsanalyse';

  @override
  String get accAgedHint =>
      'Wat aan het einde van een dag openstaat, volgens hoelang het vervallen is, in de valuta van het bedrijf. Betalingen en creditnota\'s die nog geen factuur vereffenen, worden afgetrokken. Selecteer een rij voor de posten.';

  @override
  String accAgedOn(String date) {
    return 'Op $date';
  }

  @override
  String get accAgedPartner => 'Naam';

  @override
  String get accAgedNotDue => 'Niet vervallen';

  @override
  String accAgedDays(String range) {
    return '$range dagen';
  }

  @override
  String get accAgedNoPartner => 'Zonder klant of leverancier';

  @override
  String accAgedAgrees(String accounts) {
    return 'Het totaal is het saldo van $accounts op die dag.';
  }

  @override
  String accAgedDiffers(String account, String open, String balance) {
    return '$account: de posten zijn samen $open, maar het saldo is $balance.';
  }

  @override
  String get accStatementPdf => 'Overzicht als pdf';

  @override
  String get accStatementMail => 'Overzicht mailen';

  @override
  String get accStatementTo => 'Versturen naar';

  @override
  String accStatementSent(String to) {
    return 'Het overzicht is onderweg naar $to.';
  }

  @override
  String get accRevalue => 'Vreemde valuta herwaarderen';

  @override
  String get accRevalueHint =>
      'Boekt wat openstaande facturen in vreemde valuta meer of minder waard zijn tegen de koersen van een dag, en draait dat de dag erna terug.';

  @override
  String accRevalueLine(String booked, String value, String rate, String date) {
    return 'geboekt op $booked, waard $value tegen $rate (koers van $date)';
  }

  @override
  String accRevalueTotals(String gain, String loss) {
    return 'Winst $gain, verlies $loss';
  }

  @override
  String get accRevalueNothing => 'Er is op deze dag niets te herwaarderen.';

  @override
  String get accRevalueBooked =>
      'Deze dag is al geherwaardeerd. Maak dat eerst ongedaan om het opnieuw te doen.';

  @override
  String get accRevalueBook => 'Boeken';

  @override
  String get accRevalueEarlier => 'Eerdere herwaarderingen';

  @override
  String get accRevalueUndone => 'Ongedaan gemaakt';

  @override
  String accRevalueUndoAsk(String date) {
    return 'De herwaardering van $date ongedaan maken? De omgekeerde boekingen komen op dezelfde dagen.';
  }

  @override
  String get accReports => 'Financiële rapporten';

  @override
  String get accReportProfitLoss => 'Resultatenrekening';

  @override
  String get accReportBalanceSheet => 'Balans';

  @override
  String get accReportTrialBalance => 'Proef- en saldibalans';

  @override
  String get accReportVat => 'Btw per rooster';

  @override
  String get accReportGeneralLedger => 'Grootboek';

  @override
  String get accReportYear => 'Boekjaar';

  @override
  String get accReportFrom => 'Vanaf periode';

  @override
  String get accReportTo => 'Tot en met periode';

  @override
  String get accReportFirst => 'De eerste';

  @override
  String get accReportLast => 'De laatste';

  @override
  String get accReportCompare => 'Vergelijken met';

  @override
  String get accReportNoCompare => 'Niets';

  @override
  String get accReportPreviousYear => 'Dezelfde perioden vorig jaar';

  @override
  String get accReportPreviousPeriod => 'De perioden ervoor';

  @override
  String get accReportPerPeriod => 'Een kolom per periode';

  @override
  String get accReportAnalytic => 'Analytisch';

  @override
  String get accReportAll => 'Het hele bedrijf';

  @override
  String accReportPerValue(String dimension) {
    return 'Een kolom per waarde van $dimension';
  }

  @override
  String get accReportWithoutValue => 'Zonder waarde';

  @override
  String get accReportLayout => 'Indeling';

  @override
  String get accReportDefaultLayout => 'De standaard';

  @override
  String get accReportAccounts => 'Rekeningen tonen';

  @override
  String get accReportFileOnly =>
      'Dit rapport kan lang zijn en wordt daarom als bestand gemaakt. Eén rekening kan op het scherm worden gelezen vanuit het rekeningstelsel.';

  @override
  String get accReportUnassigned => 'Niet in de indeling';

  @override
  String get accReportUnassignedHint =>
      'De indeling heeft voor sommige rekeningen geen regel. De totalen bevatten ze niet; ze staan vermeld als debet min credit.';

  @override
  String get accReportOpening => 'Beginsaldo';

  @override
  String get accReportClosing => 'Eindsaldo';

  @override
  String get accReportBalance => 'Saldo';

  @override
  String get accReportGrid => 'Rooster';

  @override
  String get accReportVatHint =>
      'Wat met elk rooster van de btw-koppelingen is geboekt, om met de aangifte te vergelijken. Kies een rij voor de regels.';

  @override
  String get accReportNoGrids =>
      'Er is niets met een rooster geboekt. Vul de roosters van de btw-koppelingen in bij de boekingsinstellingen; ze gelden voor boekingen daarna.';

  @override
  String get accReportBelgianVat => 'Btw-aangifte (België)';

  @override
  String get accReportBelgianVatHint =>
      'De bedragen voor de roosters van de periodieke aangifte, uit geboekte facturen en creditnota’s. Handmatige boekingen tellen mee als hun regels een rooster hebben. Kies één maand of kwartaal. Selecteer een rooster voor de boekingen.';

  @override
  String get accReportBelgianVatEmpty => 'Geen bedragen voor deze periodes.';

  @override
  String get accReportClientListing => 'Klantenlisting (België)';

  @override
  String get accReportClientListingHint =>
      'Klanten met een Belgisch btw-nummer en meer dan 250 euro omzet in het jaar na aftrek van creditnota’s, of minder dan -250. Dien ze voor 31 maart in bij Intervat.';

  @override
  String get accReportIntraEuListing => 'Intracommunautaire opgave (België)';

  @override
  String get accReportIntraEuListingHint =>
      'Verkopen aan klanten met een btw-nummer van een ander EU-land. L zijn goederen, S diensten. Kies de maand of het kwartaal van uw btw-aangifte.';

  @override
  String get accReportListingEmpty => 'Geen klanten om op te geven.';

  @override
  String get accReportCalendarYear => 'Kalenderjaar';

  @override
  String get accReportTurnover => 'Omzet excl. btw';

  @override
  String get accReportVatAmount => 'Btw';

  @override
  String get accReportListingCode => 'Code';

  @override
  String get accReportCorrects => 'Verbetert';

  @override
  String get accReportIntervat => 'Bestand voor Intervat';

  @override
  String get accIntervatHint =>
      'Maakt het XML-bestand dat u oplaadt bij Intervat. TradoCraft verstuurt het niet. Controleer eerst de cijfers en de meldingen boven het rapport.';

  @override
  String get accIntervatRefund => 'Teruggave van de btw vragen';

  @override
  String get accIntervatNoListing =>
      'Er zijn geen klanten voor de jaarlijkse klantenlisting';

  @override
  String get accIntervatReplaces => 'Vervangt de indiening met deze referentie';

  @override
  String get accIntervatReplacesHint =>
      'Alleen als u een eerdere indiening verbetert. De referentie staat op het ontvangstbewijs van Intervat.';

  @override
  String get accIntervatMake => 'Bestand maken';

  @override
  String get finNature => 'Soort aankoop';

  @override
  String get finNatureAutomatic => 'Volgt het product';

  @override
  String get finNatureGoods => 'Handelsgoederen en grondstoffen';

  @override
  String get finNatureOtherGoods => 'Andere goederen';

  @override
  String get finNatureServices => 'Diensten';

  @override
  String get finNatureInvestment => 'Bedrijfsmiddelen';

  @override
  String get accReportWithoutGrid => 'Op btw-rekeningen zonder rooster';

  @override
  String get accReportWithoutGridHint =>
      'Handmatige boekingen, zoals de betaling van de btw, of btw-koppelingen zonder roosters.';

  @override
  String accReportTruncated(int count) {
    return 'Alleen de eerste $count regels worden getoond.';
  }

  @override
  String get tplDocFinancialReport => 'Financieel rapport';

  @override
  String get accReportLedgerResult => 'Resultaat in de boekhouding';

  @override
  String get accReportLedgerScope =>
      'De boekingen achter een rekening zijn alle boekingen van die dagen, niet alleen die met de analytische waarde.';

  @override
  String get accReportCashFlow => 'Kasstroom';

  @override
  String get rsSourceFinancial => 'Financieel rapport';

  @override
  String get rsPeriodLastFiscal => 'De laatste afgelopen periode';

  @override
  String get rsPeriodYearToDate => 'Het boekjaar tot en met die periode';

  @override
  String get rsPeriodLastYear => 'Het laatste afgelopen boekjaar';

  @override
  String get accAssets => 'Vaste activa';

  @override
  String get accNewAsset => 'Nieuw activum';

  @override
  String get accAssetCategories => 'Categorieën van activa';

  @override
  String get accNewAssetCategory => 'Nieuwe categorie';

  @override
  String get accAssetNoCategory =>
      'Er is nog geen categorie van activa. Voeg er een toe onder Boekhouding > Vaste activa > Categorieën van activa.';

  @override
  String get accAssetAccount => 'Activarekening';

  @override
  String get accDepreciationAccount =>
      'Rekening van de geboekte afschrijvingen';

  @override
  String get accDepreciationExpense => 'Kostenrekening';

  @override
  String get accAssetStart => 'In gebruik vanaf';

  @override
  String get accSalvageValue => 'Restwaarde';

  @override
  String get accAssetMethod => 'Methode';

  @override
  String get accMethodStraight => 'Lineair';

  @override
  String get accMethodDeclining => 'Degressief';

  @override
  String get accLifeMonths => 'Levensduur in maanden';

  @override
  String get accDecliningRate => 'Percentage per jaar (%)';

  @override
  String get accDecliningRateHint => 'Leeg: twee keer het lineaire percentage';

  @override
  String get accProration => 'Eerste maand';

  @override
  String get accProrationMonth => 'Telt volledig mee';

  @override
  String get accProrationDay => 'Telt mee per dag';

  @override
  String get accAssetFromAccount => 'Aangekocht op rekening';

  @override
  String get accAssetFromAccountHint =>
      'Bij het activeren gaat de waarde van deze rekening naar de activarekening. Laat dit leeg als de waarde daar al staat.';

  @override
  String get accPriorDepreciation => 'Eerder afgeschreven, buiten TradoCraft';

  @override
  String get accPriorUntil => 'Eerder afgeschreven tot';

  @override
  String get accDepreciated => 'Afgeschreven';

  @override
  String get accBookValue => 'Boekwaarde';

  @override
  String get accAssetEntry => 'Boeking';

  @override
  String get accAssetActivate => 'Activeren';

  @override
  String accAssetActivateAsk(String number) {
    return '$number activeren? Daarna liggen de waarde en de begindatum vast en kan de afschrijving geboekt worden.';
  }

  @override
  String get accAssetToDraft => 'Terug naar concept';

  @override
  String accAssetToDraftAsk(String number) {
    return '$number terugzetten naar concept? De boeking die de waarde verplaatste, wordt teruggedraaid als ze er is.';
  }

  @override
  String get accAssetUndo => 'Laatste maand ongedaan maken';

  @override
  String accAssetUndoAsk(String date) {
    return 'De afschrijving van $date ongedaan maken? De boeking wordt teruggedraaid.';
  }

  @override
  String accAssetDeleteAsk(String number) {
    return '$number verwijderen?';
  }

  @override
  String get accAssetOtherDate => 'Andere datum voor de boeking';

  @override
  String get accDepreciation => 'Afschrijving';

  @override
  String get accDepreciationHint =>
      'Boekt één boeking per activum en maand, voor elke maand die nog niet geboekt is.';

  @override
  String accDepreciationThrough(String date) {
    return 'Tot en met $date';
  }

  @override
  String get accDepreciationMonth => 'Maand tot';

  @override
  String accDepreciationMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count maanden',
      one: '1 maand',
    );
    return '$_temp0';
  }

  @override
  String accDepreciationTotal(String amount) {
    return 'Totaal: $amount';
  }

  @override
  String get accDepreciationNothing => 'Er is niets te boeken.';

  @override
  String accDepreciationDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count boekingen gemaakt',
      one: '1 boeking gemaakt',
    );
    return '$_temp0';
  }

  @override
  String get accDepreciationPlanned => 'Gepland';

  @override
  String get accDepreciationAutomatic => 'Elke maand automatisch boeken';

  @override
  String get accDepreciationAutomaticHint =>
      'Als een maand voorbij is, wordt de afschrijving geboekt op naam van wie dit aanzet.';

  @override
  String get accDepreciationProblem =>
      'De laatste automatische run kon niet alles doen:';

  @override
  String get accAssetFromLine => 'Activum maken';

  @override
  String get accAssetPerUnit => 'Eén activum per stuk';

  @override
  String accAssetsMade(String numbers) {
    return 'Toegevoegd als concept: $numbers';
  }

  @override
  String get accAssetDispose => 'Verkopen of afvoeren';

  @override
  String get accAssetDisposed => 'Verkocht of afgevoerd';

  @override
  String get accAssetDisposedOn => 'Dag van vertrek';

  @override
  String get accAssetProceeds => 'Verkocht voor, zonder btw';

  @override
  String get accAssetProceedsHint =>
      'Laat dit leeg als het activum weggegooid is.';

  @override
  String get accAssetProceedsAccount => 'De verkoop is geboekt op';

  @override
  String get accAssetProceedsAccountHint =>
      'Meestal de omzetrekening van de verkoopfactuur. De prijs gaat van daar naar de winst of het verlies op het activum.';

  @override
  String accAssetDisposalDepreciation(String amount) {
    return 'Eerst geboekte afschrijving: $amount';
  }

  @override
  String accAssetDisposalBookValue(String amount) {
    return 'Boekwaarde dan: $amount';
  }

  @override
  String accAssetDisposalGain(String amount) {
    return 'Winst: $amount';
  }

  @override
  String accAssetDisposalLoss(String amount) {
    return 'Verlies: $amount';
  }

  @override
  String get accAssetResult => 'Winst of verlies';

  @override
  String get accAssetDisposalEntry => 'Boeking van de afvoer';

  @override
  String get accAssetDisposalUndo => 'Afvoer ongedaan maken';

  @override
  String accAssetDisposalUndoAsk(String number) {
    return 'De afvoer van $number ongedaan maken? De boeking en de afschrijving die ermee geboekt werd, worden teruggedraaid en het activum is weer actief.';
  }

  @override
  String get accAssetGainAccount => 'Rekening voor winst bij verkoop';

  @override
  String get accAssetLossAccount => 'Rekening voor verlies bij afvoer';

  @override
  String get accReportFixedAssets => 'Afschrijvingstabel';

  @override
  String get whPickLists => 'Picklijsten';

  @override
  String get whPickList => 'Picklijst';

  @override
  String get whWavePlan => 'Picken plannen';

  @override
  String get whWaveCreate => 'Picklijsten maken';

  @override
  String get whWaveHelp =>
      'Kies de leveringsbonnen die in één ronde gepickt worden. Alleen geplande bonnen met lijnen die nog niet op een picklijst staan, worden getoond.';

  @override
  String get whWaveSplit => 'Eén lijst per zone';

  @override
  String get whWaveSplitHelp => 'Zo kunnen meerdere mensen tegelijk picken';

  @override
  String whWaveMade(String numbers) {
    return 'Gemaakt: $numbers';
  }

  @override
  String get whWaveNothing => 'Niets te picken.';

  @override
  String get whWave => 'Golf';

  @override
  String get whZone => 'Zone';

  @override
  String get whAllZones => 'Alle zones';

  @override
  String get whAllWarehouses => 'Alle magazijnen';

  @override
  String whPlannedFrom(String date) {
    return 'Vanaf $date';
  }

  @override
  String whPlannedTo(String date) {
    return 'Tot en met $date';
  }

  @override
  String get whLinesToPick => 'Te picken';

  @override
  String get whAssignedTo => 'Gepickt door';

  @override
  String get whAnybody => 'Iedereen';

  @override
  String get whMine => 'Aan mij toegewezen';

  @override
  String get whTake => 'Ik pick deze lijst';

  @override
  String get whStatusOpen => 'open';

  @override
  String get whStatusCompleted => 'afgewerkt';

  @override
  String get whProgress => 'Voortgang';

  @override
  String get whLinePicked => 'gepickt';

  @override
  String whLineShort(String picked, String asked) {
    return 'tekort: $picked van $asked gepickt';
  }

  @override
  String get whLineReleased => 'vrijgegeven';

  @override
  String whScanLocation(String location) {
    return 'Scan locatie $location';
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
  String get whScanAnyLot => 'Scan het lot';

  @override
  String get whScanSerial => 'Scan het serienummer';

  @override
  String whWrongLocation(String location) {
    return 'Verkeerde plaats: deze pick ligt op $location.';
  }

  @override
  String whLocationFirst(String location) {
    return 'Scan eerst de locatie $location.';
  }

  @override
  String whWrongLot(String lot) {
    return 'Verkeerd lot: neem lot $lot.';
  }

  @override
  String whWrongSerial(String serial) {
    return 'Verkeerd exemplaar: neem serienummer $serial.';
  }

  @override
  String whTooMany(String quantity) {
    return 'Meer dan gevraagd: slechts $quantity te picken.';
  }

  @override
  String whCounted(String counted, String asked) {
    return '$counted van $asked gescand';
  }

  @override
  String whPickedAll(String quantity) {
    return '$quantity gepickt';
  }

  @override
  String get whPickLess => 'Minder gevonden';

  @override
  String get whSkip => 'Later';

  @override
  String get whFoundQuantity => 'Hoeveel heb je gepickt?';

  @override
  String get whShortReason => 'Waarom is het minder?';

  @override
  String get whReasonNotFound => 'Niet gevonden';

  @override
  String get whReasonTooFew => 'Te weinig aanwezig';

  @override
  String get whReasonDamaged => 'Beschadigd';

  @override
  String get whReasonOther => 'Andere';

  @override
  String get whShortRest => 'En de rest?';

  @override
  String get whBackOrder => 'Later leveren';

  @override
  String get whBackOrderHelp =>
      'Het blijft open op de order voor een volgende levering.';

  @override
  String get whReallocate => 'Elders zoeken';

  @override
  String get whReallocateHelp =>
      'Wat op andere plaatsen in voorraad is, komt op deze lijst.';

  @override
  String whReallocated(String quantity) {
    return '$quantity elders gevonden en aan de lijst toegevoegd';
  }

  @override
  String get whNothingElsewhere =>
      'Elders niets gevonden: het blijft open op de order.';

  @override
  String get whListDone => 'Alles op deze lijst is klaar.';

  @override
  String get whListClose => 'Lijst sluiten';

  @override
  String get whListCloseConfirm =>
      'De lijnen die nog niet gepickt zijn, komen vrij voor een andere lijst.';

  @override
  String get whPack => 'Inpakken';

  @override
  String get whPackages => 'Colli';

  @override
  String whPackage(int position) {
    return 'Colli $position';
  }

  @override
  String get whNewPackage => 'Nieuw colli';

  @override
  String get whPackageType => 'Soort';

  @override
  String get whTypeBox => 'Doos';

  @override
  String get whTypePallet => 'Pallet';

  @override
  String get whTypeCrate => 'Krat';

  @override
  String get whTypeEnvelope => 'Envelop';

  @override
  String get whTypeOther => 'Andere';

  @override
  String get whWeight => 'Gewicht (kg)';

  @override
  String get whLength => 'Lengte (cm)';

  @override
  String get whWidth => 'Breedte (cm)';

  @override
  String get whHeight => 'Hoogte (cm)';

  @override
  String get whSscc => 'SSCC';

  @override
  String get whSsccHelp => '18 cijfers; scan het etiket of typ het. Optioneel.';

  @override
  String get whSsccGenerate => 'Een SSCC maken';

  @override
  String get whPackageRemove => 'Colli verwijderen';

  @override
  String get whPackageRemoveConfirm =>
      'Wat erin zit, moet opnieuw ingepakt worden.';

  @override
  String get whPackageEmpty => 'Leeg';

  @override
  String get whToPack => 'In te pakken';

  @override
  String whPackedOf(String packed, String quantity) {
    return '$packed van $quantity ingepakt';
  }

  @override
  String whPackRest(int position) {
    return 'Rest in colli $position';
  }

  @override
  String whPackedInto(String product, int position) {
    return '$product in colli $position';
  }

  @override
  String whPackingInto(int position) {
    return 'Scan in colli $position';
  }

  @override
  String whPackedAlready(String product) {
    return '$product is volledig ingepakt.';
  }

  @override
  String get whStillToPick => 'nog te picken';

  @override
  String get whPackComplete => 'Alles is ingepakt.';

  @override
  String get whPackingSlips => 'Paklijsten';

  @override
  String get whPackageLabels => 'Colli-etiketten';

  @override
  String get whScanTracking =>
      'Scan of typ het trackingnummer van de vervoerder.';

  @override
  String whBeingPicked(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count lijnen moeten nog gepickt worden van een picklijst. Tot dan kunnen de lijnen niet wijzigen.',
      one: '1 lijn moet nog gepickt worden van een picklijst. Tot dan kunnen de lijnen niet wijzigen.',
    );
    return '$_temp0';
  }

  @override
  String get whPickSequence => 'Pickvolgorde';

  @override
  String get whPickSequenceHelp =>
      'Picklijsten volgen deze nummers van laag naar hoog; 0 komt laatst.';

  @override
  String get whPickSequenceInvalid => 'Vul een geheel getal van 0 of meer in.';

  @override
  String get putAwayTitle => 'Inslag';

  @override
  String get putAwayRules => 'Inslagregels';

  @override
  String get putAwayRulesHelp =>
      'De regel voor een product gaat voor, dan die voor de familie, dan die voor alles. Wat geen regel noemt, gaat naar waar het product al ligt.';

  @override
  String get putAwayNewRule => 'Nieuwe regel';

  @override
  String get putAwayNoRules => 'Er zijn nog geen regels.';

  @override
  String get putAwayGoods => 'Voor';

  @override
  String get putAwayFamily => 'Productfamilie';

  @override
  String get putAwayEverything => 'Alles';

  @override
  String get putAwayOrder => 'Volgorde';

  @override
  String get putAwayOrderHelp =>
      'Regels voor dezelfde goederen worden van laag naar hoog geprobeerd.';

  @override
  String get putAwayRuleIncomplete =>
      'Kies waarvoor de regel is en waar het naartoe gaat.';

  @override
  String get putAwayNoPlace => 'Kies waar het naartoe gaat.';

  @override
  String get putAwayNoProposal =>
      'Geen regel noemt een plaats met ruimte. Kies er zelf een.';

  @override
  String get putAwayNothing => 'Er wacht niets op inslag.';

  @override
  String get putAwayNoReceiving =>
      'Dit magazijn heeft geen ontvangstlocatie. Zet het type van een locatie op Ontvangst bij Magazijnen.';

  @override
  String get putAwayScanGoods => 'Scan de goederen';

  @override
  String get putAwayScanPlace => 'Scan de plaats';

  @override
  String get putAwayGoodsFirst => 'Scan of kies eerst de goederen.';

  @override
  String get putAwayWrongPlace =>
      'Daar worden geen goederen ingeslagen: het is geen opslag-, pick- of quarantainelocatie van dit magazijn.';

  @override
  String get locationPurposeLabel => 'Type';

  @override
  String get locationPurposeReceiving => 'Ontvangst';

  @override
  String get locationPurposeStorage => 'Opslag';

  @override
  String get locationPurposePicking => 'Picken';

  @override
  String get locationPurposePacking => 'Inpakken';

  @override
  String get locationPurposeShipping => 'Verzending';

  @override
  String get locationPurposeQuarantine => 'Quarantaine';

  @override
  String get locationReceivingHelp =>
      'Hier komen goederen binnen en wachten ze op inslag.';

  @override
  String get locationQuarantineHelp =>
      'Voorraad hier kan niet worden gereserveerd, verzonden of gebruikt.';

  @override
  String get locationMaxQuantity => 'Hoogstens aantal voorraadeenheden';

  @override
  String get locationMaxWeight => 'Hoogste gewicht (kg)';

  @override
  String get locationMaxVolume => 'Hoogste volume (m³)';

  @override
  String get locationLimitHelp =>
      'Leeg: geen grens. Alleen de inslag houdt zich aan de grenzen. Een product zonder gewicht of maten telt niet mee voor die grens, maar altijd wel voor de eenheden.';

  @override
  String get locationMixedProducts => 'Neemt verschillende producten';

  @override
  String get locationMixedLots => 'Neemt verschillende loten van een product';

  @override
  String putAwayNotHere(String code) {
    return '$code wacht hier niet op inslag.';
  }

  @override
  String putAwayOtherPlace(String place) {
    return '$place is niet de voorgestelde plaats. Scan ze opnieuw of druk op de knop om ze te gebruiken.';
  }

  @override
  String putAwayReserved(String amount) {
    return '$amount gereserveerd voor orders blijft hier';
  }

  @override
  String putAwayAnyOf(String zone) {
    return 'Elke plaats in zone $zone';
  }

  @override
  String putAwayDone(String goods, String place) {
    return '$goods ingeslagen op $place';
  }

  @override
  String get whGs1Prefix => 'GS1-bedrijfsprefix';

  @override
  String get whGs1PrefixHelp =>
      '4 tot 12 cijfers, van je GS1-lidmaatschap. Alleen nodig om SSCC’s voor colli-etiketten te maken.';

  @override
  String get tplDocPackingSlip => 'Paklijst';

  @override
  String get tplDocPackageLabels => 'Colli-etiketten';

  @override
  String whWrongProduct(String product) {
    return 'Verkeerd product: neem $product.';
  }

  @override
  String get accBudget => 'Budget';

  @override
  String get accBudgets => 'Budgetten';

  @override
  String get accNewBudget => 'Nieuw budget';

  @override
  String get accBudgetApproved => 'Goedgekeurd';

  @override
  String get accBudgetApprove => 'Goedkeuren';

  @override
  String accBudgetApproveAsk(String name) {
    return 'Budget $name goedkeuren? Het kan niet meer wijzigen, en de rapporten van dat jaar gebruiken het tenzij je een ander kiest.';
  }

  @override
  String get accBudgetToDraft => 'Terug naar ontwerp';

  @override
  String accBudgetToDraftAsk(String name) {
    return 'Budget $name terugzetten naar ontwerp? De rapporten gebruiken het dan niet meer vanzelf.';
  }

  @override
  String accBudgetDeleteAsk(String name) {
    return 'Budget $name met alle lijnen verwijderen?';
  }

  @override
  String get accBudgetCopy => 'Kopiëren';

  @override
  String get accBudgetCopyFrom => 'Lijnen kopiëren van';

  @override
  String get accBudgetRaise => 'Bedragen verhogen met';

  @override
  String get accBudgetRaiseHint =>
      'Negatief om ze te verlagen; leeg houdt ze gelijk.';

  @override
  String get accBudgetIncome => 'Opbrengsten';

  @override
  String get accBudgetExpense => 'Kosten';

  @override
  String get accBudgetResult => 'Resultaat';

  @override
  String get accBudgetActual => 'Werkelijk';

  @override
  String get accBudgetDifference => 'Verschil';

  @override
  String get accBudgetPercentage => '% van budget';

  @override
  String get accBudgetAddLine => 'Lijn toevoegen';

  @override
  String get accBudgetLine => 'Budgetlijn';

  @override
  String get accBudgetNoLines => 'Dit budget heeft nog geen lijnen.';

  @override
  String get accBudgetAnalytics => 'Analytische rekeningen';

  @override
  String get accBudgetPerYear => 'Per jaar';

  @override
  String get accBudgetPerPeriod => 'Per periode';

  @override
  String get accBudgetYearAmount => 'Bedrag van het jaar';

  @override
  String get accBudgetYearHint => 'Gelijk verdeeld over de periodes.';

  @override
  String get accBudgetImport => 'Budgetlijnen importeren';

  @override
  String get accReportBudget => 'Budget tegenover werkelijk';

  @override
  String get accReportLatestBudget => 'Laatst goedgekeurd';

  @override
  String get accLedgerAnalyticOnly => 'Alleen de gekozen analytische waarde';

  @override
  String get accLedgerWithoutOnly => 'Alleen zonder analytische waarde';

  @override
  String get impEntityBudgetLines => 'Budgetlijnen';

  @override
  String get accLedgerNoClosing => 'Zonder afsluitboekingen';

  @override
  String get analyticChoose => 'Kiezen';

  @override
  String purchBudgetOver(String name, String amount) {
    return '$name gaat $amount over het budget';
  }

  @override
  String purchBudgetDetail(String budget, String used, String order) {
    return 'Budget $budget, al geboekt en besteld $used, deze bestelling $order';
  }

  @override
  String purchBudgetCheckFailed(String error) {
    return 'Het budget kon niet worden gecontroleerd: $error';
  }

  @override
  String get purchBudgetConfirm => 'Deze bestelling toch goedkeuren?';

  @override
  String get accReportOrderBudget => 'Budget met bestellingen';

  @override
  String get accOrderBudgetReceived => 'Ontvangen';

  @override
  String get accOrderBudgetOpen => 'Nog te ontvangen';

  @override
  String get accOrderBudgetAvailable => 'Beschikbaar';

  @override
  String get accOrderBudgetHint =>
      'Kosten van het hele jaar, met de bestellingen van dat jaar aan hun prijzen zonder btw. Ontvangen goederen zitten in de voorraad, niet in de werkelijke kosten. Boekt u ze later als kost van hetzelfde project, dan tellen ze dubbel.';

  @override
  String get accOrderBudgetEmpty =>
      'Niets gepland, geboekt of besteld in dit jaar.';

  @override
  String get accCostCentres => 'Kostenplaatsen';

  @override
  String get accAnalyticAccounts => 'Kostenplaatsen en projecten';

  @override
  String get accNewAnalyticAccount => 'Nieuwe kostenplaats of project';

  @override
  String get accAnalyticDimension => 'Soort';

  @override
  String get accAnalyticActiveHint =>
      'Uitgeschakeld is dit niet meer te kiezen. Wat erop geboekt is, blijft.';

  @override
  String get accYears => 'Boekjaren';

  @override
  String get accYearNew => 'Nieuw boekjaar';

  @override
  String get accYearStart => 'Eerste dag van het boekjaar';

  @override
  String get accYearNone => 'Er is nog geen boekjaar.';

  @override
  String get accYearOpen => 'Open';

  @override
  String get accYearClosed => 'Afgesloten';

  @override
  String get accYearLocked => 'Vergrendeld';

  @override
  String accYearResult(String amount) {
    return 'resultaat $amount';
  }

  @override
  String get accYearClose => 'Jaar afsluiten';

  @override
  String accYearEntry(String number) {
    return 'Afsluitboeking $number';
  }

  @override
  String get accYearReopen => 'Jaar heropenen';

  @override
  String accYearReopenAsk(String name) {
    return '$name heropenen? De afsluitboeking wordt teruggedraaid. De maanden blijven afgesloten: heropen de maanden die je nodig hebt.';
  }

  @override
  String get accYearLock => 'Definitief vergrendelen';

  @override
  String accYearLockAsk(String name) {
    return '$name definitief vergrendelen? Daarna kan niemand het nog heropenen.';
  }

  @override
  String get accPeriodClose => 'Afsluiten';

  @override
  String get accPeriodReopen => 'Heropenen';

  @override
  String get accBookOfRecord => 'TradoCraft is onze officiële boekhouding';

  @override
  String get accBookOfRecordHint =>
      'Uit: je boekingen gaan naar een ander boekhoudpakket, en het jaar wordt daar afgesloten.';

  @override
  String get accBookOfRecordOnAsk =>
      'Van TradoCraft je officiële boekhouding maken? Vraag het eerst aan je boekhouder.';

  @override
  String get accBookOfRecordOffAsk =>
      'Je officiële boekhouding in een ander pakket voeren? Je kunt hier dan geen jaar meer afsluiten.';

  @override
  String get accYearCloseHint =>
      'Dit brengt het resultaat van het jaar over naar het eigen vermogen en sluit alle maanden af. De andere saldi lopen vanzelf door in het volgende jaar.';

  @override
  String get accYearIncome => 'Opbrengsten';

  @override
  String get accYearExpenses => 'Kosten';

  @override
  String accYearProfit(String amount, String account) {
    return 'Winst van $amount naar $account';
  }

  @override
  String accYearLoss(String amount, String account) {
    return 'Verlies van $amount naar $account';
  }

  @override
  String get accYearProblems => 'Los dit eerst op:';

  @override
  String get accYearWarnings => 'Kijk dit na voor je afsluit:';

  @override
  String get accYearIssueExportMode =>
      'TradoCraft is niet je officiële boekhouding. Zet dat aan bij Boekjaren, of sluit het jaar af in je boekhoudpakket.';

  @override
  String get accYearIssueNotEnded => 'Het jaar is nog niet voorbij.';

  @override
  String get accYearIssueEarlier =>
      'Een eerder boekjaar is nog open. Sluit dat eerst af.';

  @override
  String get accYearIssueDrafts =>
      'Er staan conceptboekingen in dit jaar. Boek ze of verwijder ze.';

  @override
  String get accYearIssueLedger =>
      'De saldi kloppen niet met de boekingen. Vraag je beheerder om ze opnieuw op te bouwen.';

  @override
  String get accYearIssueAccount =>
      'Er is geen rekening van het eigen vermogen ingesteld voor het resultaat. Kies er een bij Boeken, bij retained_earnings.';

  @override
  String get accYearIssueJournal =>
      'Er is geen actief dagboek van de soort Afsluiting. Voeg er een toe bij Dagboeken.';

  @override
  String get accYearIssueDepreciation =>
      'Voor vaste activa moet dit jaar nog afschrijving geboekt worden.';

  @override
  String get accYearIssuePostingOff =>
      'Automatisch boeken staat uit: er kunnen facturen en voorraadbewegingen ontbreken.';

  @override
  String get accYearIssueNextYear =>
      'Er is nog geen volgend boekjaar. Voeg het toe, anders kan er na dit jaar niets geboekt worden.';

  @override
  String get purchRegimeDomestic => 'Btw op de factuur, of geen verschuldigd';

  @override
  String get purchRegimeReverseCharge => 'Btw verlegd in ons eigen land';

  @override
  String get purchRegimeIntraEu => 'Ander EU-land, geen btw aangerekend';

  @override
  String get purchRegimeOutsideEu => 'Buiten de EU, geen btw aangerekend';

  @override
  String get finVatRegimeAuto =>
      'Automatisch, volgens het land van de leverancier';

  @override
  String get finVatChargedHint =>
      'Vul 0 in als btw % als de leverancier geen btw aanrekent.';

  @override
  String get finReverseChargeHint =>
      'Deze btw ben je zelf verschuldigd. Ze wordt geboekt als verschuldigd en als aftrekbaar, en komt niet bij wat je de leverancier betaalt.';

  @override
  String get finReverseChargeRate => 'Zelf verschuldigd %';

  @override
  String get finReverseChargeVat => 'Zelf verschuldigde btw';

  @override
  String get accVatDueAccount => 'Rekening van de verschuldigde btw';

  @override
  String get accVatDeductible => 'Rekening van de aftrekbare btw';

  @override
  String get accDueTags => 'Tags van de verschuldigde btw';

  @override
  String get transferTitle => 'Transfers tussen magazijnen';

  @override
  String get transferNew => 'Nieuwe transfer';

  @override
  String get transferTwoWarehouses => 'Kies twee verschillende magazijnen.';

  @override
  String get transferExpected => 'Verwacht op';

  @override
  String get transferLate => 'Deze goederen hadden al moeten aankomen.';

  @override
  String get transferStatusInTransit => 'onderweg';

  @override
  String get transferInTransit => 'Onderweg';

  @override
  String get transferSend => 'Verzenden';

  @override
  String transferSendAsk(String from, String to) {
    return 'De goederen verlaten $from nu. Ze zijn onderweg tot ze in $to ontvangen zijn.';
  }

  @override
  String get transferCancel => 'Transfer annuleren';

  @override
  String get transferCancelAsk =>
      'Er is nog niets verzonden. De transfer kan niet meer gebruikt worden.';

  @override
  String get transferAdd => 'Goederen toevoegen';

  @override
  String get transferNoGoods => 'Er staan nog geen goederen op deze transfer.';

  @override
  String get transferTakenFrom => 'Genomen uit';

  @override
  String get transferChooseFrom => 'Kies waar de goederen vandaan komen.';

  @override
  String get transferScanFrom =>
      'Scan of kies eerst de locatie waar de goederen vandaan komen.';

  @override
  String transferNoStock(String product) {
    return '$product is niet op voorraad in dit magazijn.';
  }

  @override
  String transferAlreadyOnIt(String code) {
    return '$code staat al op deze transfer.';
  }

  @override
  String transferNotOnIt(String code) {
    return '$code staat niet op deze transfer.';
  }

  @override
  String get transferSent => 'Verzonden';

  @override
  String get transferReceived => 'ontvangen';

  @override
  String get transferReturned => 'teruggekeerd';

  @override
  String get transferLost => 'verloren';

  @override
  String get transferReceiveInto => 'Ontvangen in';

  @override
  String get transferChooseInto =>
      'Kies de locatie waar de goederen ontvangen worden.';

  @override
  String get transferEverything => 'Alles is aangekomen';

  @override
  String get transferEnterQuantities =>
      'Vul het aantal van minstens één lijn in.';

  @override
  String transferTooMany(String quantity, String product) {
    return 'Er is nog maar $quantity van $product onderweg.';
  }

  @override
  String transferCounted(String goods, String quantity, String open) {
    return '$goods: $quantity van $open';
  }

  @override
  String get transferReturn => 'Terugsturen';

  @override
  String get transferReturnAsk =>
      'De aantallen die je invulde gaan terug in voorraad op de locatie waar ze vandaan kwamen.';

  @override
  String get transferWriteOff => 'Afschrijven als verloren';

  @override
  String get transferWriteOffHelp =>
      'De aantallen die je invulde verdwijnen definitief uit de voorraad. Als automatisch boeken aan staat, wordt hun waarde als kost geboekt.';

  @override
  String get transferLossNote => 'Wat is er gebeurd?';

  @override
  String get stockReasonTransferSent => 'Verzonden naar een ander magazijn';

  @override
  String get stockReasonTransferReceived => 'Ontvangen uit een ander magazijn';

  @override
  String get stockReasonTransferReturned => 'Transfer teruggestuurd';

  @override
  String get stockReasonTransitLoss => 'Onderweg verloren';

  @override
  String get transferScanAgain =>
      'Die scan is niet gebruikt. Rond eerst deze stap af en scan dan opnieuw.';

  @override
  String get transferUnanswered =>
      'De server gaf geen antwoord, dus de laatste stap is misschien wel en misschien niet geboekt. Probeer die eerst opnieuw; er wordt niets dubbel geboekt.';

  @override
  String get stockValueTitle => 'Voorraadwaarde';

  @override
  String stockValueOn(String date) {
    return 'Op $date';
  }

  @override
  String get stockValueTotal => 'Totale waarde';

  @override
  String get stockAverageCost => 'Gemiddelde kostprijs';

  @override
  String get stockValueHint =>
      'Wat de goederen in voorraad gekost hebben, ook wat onderweg is tussen magazijnen.';

  @override
  String stockValueNoCost(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count producten in voorraad hebben geen kostprijs, dus het totaal kan te laag zijn.',
      one: '1 product in voorraad heeft geen kostprijs, dus het totaal kan te laag zijn.',
    );
    return '$_temp0';
  }

  @override
  String get stockValueNone => 'Geen voorraad op deze dag';

  @override
  String get stockNoCost => 'Geen kostprijs';

  @override
  String get stockCostTitle => 'Kostprijs';

  @override
  String get stockCostNoChanges => 'Nog niets heeft de kostprijs veranderd';

  @override
  String stockCostChanged(String before, String after) {
    return 'Gemiddelde kostprijs $before → $after';
  }

  @override
  String stockCostSame(String cost) {
    return 'Gemiddelde kostprijs blijft $cost';
  }

  @override
  String stockCostFirst(String cost) {
    return 'Gemiddelde kostprijs $cost';
  }

  @override
  String get stockCostNothingLeft => 'Niets meer in voorraad';

  @override
  String stockCostDifference(String amount) {
    return '$amount voor goederen die al weg waren';
  }

  @override
  String get stockCostReasonInvoice => 'Prijs op de leveranciersfactuur';

  @override
  String get stockCostReasonLanded => 'Bijkomende kosten';

  @override
  String get stockCostReasonOpening => 'Beginwaarde';

  @override
  String get stockCostKeepsChanging =>
      'Er worden op dit moment goederen geboekt, dus de lijst kon niet opnieuw worden gelezen. Probeer het opnieuw.';

  @override
  String get replenishTitle => 'Picklocaties aanvullen';

  @override
  String get replenishConfirm => 'Verplaatsen';

  @override
  String replenishDone(String goods, String place) {
    return '$goods verplaatst naar $place';
  }

  @override
  String replenishTake(String product, String from, String to) {
    return '$product: van $from naar $to';
  }

  @override
  String replenishNotHere(String code) {
    return '$code staat niet op deze lijst.';
  }

  @override
  String replenishHolds(String quantity, String min) {
    return 'bevat $quantity, minimum $min';
  }

  @override
  String get replenishNoRoom => 'er is meer in opslag, maar dat past hier niet';

  @override
  String get replenishNoStock => 'niet genoeg vrij in opslag';

  @override
  String get replenishNothing =>
      'Geen enkele locatie met een minimum hoeft aangevuld te worden.';

  @override
  String get replenishLevels => 'Minimum en maximum';

  @override
  String get replenishLevelsHelp =>
      'Bevat een picklocatie minder dan het minimum van een product, dan worden verplaatsingen vanuit opslag voorgesteld om ze tot het maximum aan te vullen.';

  @override
  String get replenishNoLevels =>
      'Er is nog geen minimum of maximum ingesteld.';

  @override
  String get replenishNoPicking =>
      'Dit magazijn heeft geen picklocatie. Zet het type van een locatie op Picken onder Magazijnen.';

  @override
  String get replenishNewLevel => 'Product toevoegen';

  @override
  String get replenishPickingLocation => 'Picklocatie';

  @override
  String get replenishMin => 'Minimum';

  @override
  String get replenishMax => 'Maximum';

  @override
  String get replenishLevelIncomplete => 'Kies een product en een picklocatie.';

  @override
  String get replenishMinMax =>
      'Vul een minimum boven 0 in en een maximum dat niet lager is.';

  @override
  String get countPlanTitle => 'Geplande tellingen';

  @override
  String get countPlanHelp =>
      'Producten krijgen een klasse volgens de waarde van wat ervan verbruikt is. Elke klasse wordt één keer in haar aantal dagen geteld, en elke werkdag wordt een telling gemaakt met een deel van wat aan de beurt is. Producten met serienummers worden niet gepland; tel die apart.';

  @override
  String get countPlanNone =>
      'Voor dit magazijn worden nog geen tellingen gepland.';

  @override
  String get countPlanPaused => 'Er worden geen tellingen automatisch gemaakt.';

  @override
  String get countPlanSettings => 'Instellingen';

  @override
  String get countPlanActive => 'Elke werkdag een telling maken';

  @override
  String get countPlanMonths => 'Verbruik van de laatste maanden bekijken';

  @override
  String get countPlanAShare => 'Klasse A tot % van de waarde';

  @override
  String get countPlanBShare => 'Klasse B tot % van de waarde';

  @override
  String countPlanDays(String name) {
    return 'Klasse $name tellen om de (dagen)';
  }

  @override
  String get countPlanInvalid =>
      'Vul hele maanden (1 tot 36) en dagen (1 tot 1095) in, en percentages boven 0 en tot 100 waarbij klasse A lager is dan klasse B.';

  @override
  String get countPlanNow => 'Nu een telling maken';

  @override
  String countPlanOpen(String number) {
    return 'Telling $number openen';
  }

  @override
  String countPlanClass(String name) {
    return 'Klasse $name';
  }

  @override
  String countPlanProgress(int due, int places, int perDay, int days) {
    return '$due van $places plaatsen aan de beurt · $perDay per werkdag · om de $days dagen';
  }

  @override
  String countPlanProducts(int count) {
    return '$count producten';
  }

  @override
  String countPlanClassified(String date) {
    return 'Klassen van $date';
  }

  @override
  String countPlanOlder(String share) {
    return '$share% van de waarde is van vóór de gemiddelde kostprijs en gebruikt de standaardkostprijs van toen.';
  }

  @override
  String countPlanUnknown(int count) {
    return '$count product(en) zijn verbruikt zonder bekende kostprijs. Controleer hun klasse.';
  }

  @override
  String countPlanUnknownUse(String quantity) {
    return 'verbruikt zonder bekende kostprijs: $quantity';
  }

  @override
  String countPlanUsed(String value) {
    return 'verbruikt: $value';
  }

  @override
  String countPlanAuto(String name) {
    return 'Automatisch ($name)';
  }

  @override
  String get countPlanAllClasses => 'Alle klassen';

  @override
  String get countPlanNoCost => 'Zonder bekende kostprijs';

  @override
  String get countPlanned => 'Gepland';

  @override
  String get countBlind => 'Je telt zonder te zien wat er verwacht wordt.';

  @override
  String get countCheck => 'Nakijken';

  @override
  String get countChecked => 'Er moet niets opnieuw geteld worden.';

  @override
  String countRecount(int count) {
    return '$count lijn(en) moeten opnieuw geteld worden.';
  }

  @override
  String get countAgain => 'Opnieuw tellen';

  @override
  String get countTwice => 'Twee keer geteld';

  @override
  String countFirst(String quantity) {
    return 'Eerste telling: $quantity';
  }

  @override
  String get countPlanTolerance =>
      'Opnieuw tellen als het verschil groter is dan';

  @override
  String get countPlanTolerancePercent =>
      '% van de voorraad (leeg: niet nagekeken)';

  @override
  String countPlanToleranceValue(String currency) {
    return 'Waarde in $currency (leeg: niet nagekeken)';
  }

  @override
  String get countPlanToleranceInvalid =>
      'Vul een percentage tot 100 en een waarde van 0 of meer in, of laat ze leeg.';

  @override
  String get accuracyTitle => 'Nauwkeurigheid van de voorraad';

  @override
  String get accuracyHelp =>
      'Hoe vaak de voorraad in het systeem precies klopte met wat geteld werd, volgens de geboekte tellingen.';

  @override
  String get accuracyNone => 'In deze periode werd niets geteld.';

  @override
  String accuracyMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Laatste $count maanden',
      one: 'Laatste maand',
    );
    return '$_temp0';
  }

  @override
  String get accuracyAllWarehouses => 'Alle magazijnen';

  @override
  String accuracyShare(String share) {
    return '$share% juist';
  }

  @override
  String accuracyLines(int correct, int counted) {
    return '$correct van $counted lijnen';
  }

  @override
  String accuracyRecounted(int count) {
    return '$count twee keer geteld';
  }

  @override
  String accuracySurplus(String value) {
    return 'overschot $value';
  }

  @override
  String accuracyShortage(String value) {
    return 'tekort $value';
  }

  @override
  String get accuracyByClass => 'Per klasse';

  @override
  String get accuracyByMonth => 'Per maand';

  @override
  String get accuracyProducts => 'Producten met de grootste verschillen';

  @override
  String get serialCountTitle => 'Tellingen van serienummers';

  @override
  String get serialCountNew => 'Nieuwe telling van serienummers';

  @override
  String get serialCountHelp =>
      'Scan elke eenheid met een serienummer op één locatie. De telling toont daarna wat ontbreekt en wat ergens anders hoort.';

  @override
  String get serialCountLocationRequired => 'Kies een locatie.';

  @override
  String get serialCountScanned => 'Gescand';

  @override
  String get serialCountBlind =>
      'Scan elke eenheid die je ziet. Een voorraadbeheerder ziet wat ontbreekt.';

  @override
  String serialCountOtherLocation(String scanned, String location) {
    return 'Dit is $scanned. De telling is voor $location.';
  }

  @override
  String serialCountAgain(String serial) {
    return '$serial was al gescand.';
  }

  @override
  String serialCountChooseLocation(String serial) {
    return 'Kies waar $serial is.';
  }

  @override
  String serialCountPostConfirm(int found, int scrapped, int moved, int kept) {
    return 'Gevonden en op deze locatie geboekt: $found. Ontbrekend: $scrapped afgeschreven, $moved verplaatst, $kept ongewijzigd.';
  }

  @override
  String get serialGroupMissing => 'Ontbrekend';

  @override
  String get serialGroupToBook => 'Gevonden, wordt op deze locatie geboekt';

  @override
  String get serialGroupFound => 'Gevonden, volgens het systeem niet hier';

  @override
  String get serialGroupNotBooked => 'Gescand, er wordt niets geboekt';

  @override
  String get serialGroupHere => 'Op hun plaats';

  @override
  String get serialGroupLeft => 'Vertrokken tijdens de telling';

  @override
  String get serialAllMissing => 'Alle ontbrekende eenheden';

  @override
  String get serialKeep => 'Laten zoals het is';

  @override
  String get serialWriteOff => 'Afschrijven';

  @override
  String get serialMoveElsewhere => 'Het is op een andere locatie';

  @override
  String get serialWrittenOff => 'Afgeschreven';

  @override
  String serialMovedTo(String location) {
    return 'Verplaatst naar $location';
  }

  @override
  String get serialMissing => 'Niet gescand';

  @override
  String serialElsewhere(String location) {
    return 'Volgens het systeem op $location';
  }

  @override
  String get serialUnlocated => 'In voorraad, maar zonder locatie';

  @override
  String get serialScrappedBefore => 'Was eerder afgeschreven';

  @override
  String serialUnavailable(String status) {
    return '$status volgens het systeem: ga na wat er gebeurd is';
  }

  @override
  String get serialOnItsWay => 'onderweg naar een ander magazijn';

  @override
  String get serialMoved =>
      'Verplaatst nadat het gescand was. Scan het opnieuw als het nog hier is.';

  @override
  String get serialLeft => 'Van deze locatie vertrokken tijdens de telling';

  @override
  String get serialHere => 'Op zijn plaats';

  @override
  String get serialUnscan => 'Deze scan ongedaan maken';

  @override
  String get lotsTitle => 'Loten';

  @override
  String get lotStatusAvailable => 'Beschikbaar';

  @override
  String get lotStatusQuarantine => 'In quarantaine';

  @override
  String get lotStatusBlocked => 'Geblokkeerd';

  @override
  String get lotToQuarantine => 'In quarantaine plaatsen';

  @override
  String get lotBlock => 'Blokkeren';

  @override
  String get lotRelease => 'Vrijgeven';

  @override
  String get lotReason => 'Reden';

  @override
  String get lotReasonRequired => 'Geef een reden op.';

  @override
  String get lotRestrictedHelp =>
      'Dit lot telt mee als voorraad, maar kan niet gereserveerd, verzonden of gebruikt worden. Verplaatsen, tellen en afschrijven kan wel.';

  @override
  String lotReservedHelp(String quantity) {
    return '$quantity is in dit lot gereserveerd en dekt niets. Reserveer opnieuw op de orders om andere voorraad te nemen.';
  }

  @override
  String get lotReleaseHelp => 'Een voorraadbeheerder kan het vrijgeven.';

  @override
  String get lotHistory => 'Wat er beslist is';

  @override
  String get lotArrivedInQuarantine => 'In quarantaine binnengekomen';

  @override
  String get lotRulesTitle => 'Quarantaine bij ontvangst';

  @override
  String get lotRulesHelp =>
      'Nieuwe loten van deze producten en van deze leveranciers beginnen in quarantaine. Loten die je al hebt houden hun status.';

  @override
  String get lotRulesNone => 'Geen enkel lot begint in quarantaine.';

  @override
  String get lotRuleProduct => 'Product toevoegen';

  @override
  String get lotRuleSupplier => 'Leverancier toevoegen';

  @override
  String get traceTitle => 'Herkomst en bestemming';

  @override
  String get traceCustomers => 'Klanten die het kregen';

  @override
  String get traceNoCustomers => 'Geen enkele klant kreeg het.';

  @override
  String get traceInAndOut => 'In en uit voorraad';

  @override
  String get traceNoMoves => 'Er kwam niets binnen en er ging niets uit.';

  @override
  String get traceMadeOf => 'Waarvan het gemaakt is';

  @override
  String get traceNoSources =>
      'Er zijn geen onderdelen met een lot- of serienummer bekend.';

  @override
  String get traceUsedIn => 'Waarin het gebruikt is';

  @override
  String get traceNoUses => 'Het is nergens in gebruikt.';

  @override
  String get traceIn => 'In voorraad';

  @override
  String get traceOut => 'Uit voorraad';

  @override
  String traceMadeWith(String what) {
    return 'Gemaakt met $what';
  }

  @override
  String traceUsedFor(String what) {
    return 'Gebruikt voor $what';
  }

  @override
  String traceRemoved(String date) {
    return 'uitgenomen op $date';
  }

  @override
  String get traceUntracked =>
      'Heeft geen loten of serienummers en kan dus niet verder gevolgd worden.';

  @override
  String get traceOpenEnds =>
      'Een deel ging in producten zonder loten of serienummers. Wie die kreeg, is niet bekend.';

  @override
  String traceWithoutCustomer(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          'Het ging $count keer buiten zonder dat er een klant vermeld is, bijvoorbeeld voor een herstelling.',
      one: 'Het ging één keer buiten zonder dat er een klant vermeld is, bijvoorbeeld voor een herstelling.',
    );
    return '$_temp0';
  }

  @override
  String get traceHidden =>
      'Sommige nummers of namen zijn weggelaten, omdat je ze niet mag zien.';

  @override
  String get traceTruncated =>
      'Dit is niet alles: er zijn te veel loten en eenheden om te volgen.';

  @override
  String get stockReasonOpeningBalance => 'Beginvoorraad';

  @override
  String get recallsTitle => 'Terugroepingen';

  @override
  String get recallTitle => 'Terugroeping';

  @override
  String get recallStart => 'Terugroepen';

  @override
  String get recallOpen => 'Open';

  @override
  String get recallClosed => 'Afgesloten';

  @override
  String get recallStarted => 'Gestart';

  @override
  String get recallCustomers => 'Klanten';

  @override
  String recallProgress(int handled, int total) {
    return '$handled van $total afgehandeld';
  }

  @override
  String get recallNoCustomers => 'Geen klanten op de lijst.';

  @override
  String recallNewCustomers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count klanten die ervan kregen, staan nog niet op de lijst.',
      one: 'Eén klant die ervan kreeg, staat nog niet op de lijst.',
    );
    return '$_temp0';
  }

  @override
  String get recallLotUsable =>
      'Dit lot kan nog verzonden en gebruikt worden. Blokkeer het om dat te stoppen.';

  @override
  String get recallRefresh => 'Opnieuw klanten zoeken';

  @override
  String get recallAddCustomer => 'Klant toevoegen';

  @override
  String get recallByHand => 'Met de hand toegevoegd';

  @override
  String get recallHandled => 'Afgehandeld';

  @override
  String get recallHandledHelp =>
      'Krijgt geen mail meer over deze terugroeping.';

  @override
  String get recallNotHandled => 'Nog niet afgehandeld';

  @override
  String recallHandledBy(String name, String date) {
    return 'Afgehandeld door $name op $date';
  }

  @override
  String recallMailed(String date) {
    return 'Mail van $date';
  }

  @override
  String get recallMail => 'De klanten schrijven';

  @override
  String get recallMailHelp =>
      'Dit gaat naar elke klant van de terugroeping die nog niet is afgehandeld, ook naar wie zich uitschreef voor mailings. Schrijf alleen over de terugroeping. De plaatshouder goods somt op wat elke klant kreeg.';

  @override
  String get recallNoDocument => 'Geen pdf';

  @override
  String get recallClose => 'Terugroeping afsluiten';

  @override
  String get recallReopen => 'Opnieuw openen';

  @override
  String get lineDeliveryDate => 'Leverdatum';

  @override
  String get lineDeliveryAsOrder => 'Zoals de order';

  @override
  String lineDeliveryOn(String date) {
    return 'Levering $date';
  }

  @override
  String get lineDeliveryClear => 'De datum van de order gebruiken';

  @override
  String get purchOrderDays => 'Besteldagen';

  @override
  String get purchOrderDaysHelp =>
      'De planning stelt alleen op deze dagen besteldatums voor en telt de levertijd in deze dagen.';

  @override
  String get purchOrderDaysRequired => 'Kies minstens één besteldag.';

  @override
  String get purchClosuresHelp =>
      'Op deze dagen neemt de leverancier geen bestellingen aan en levert die niets. De planning houdt er rekening mee.';
}
