// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for German (`de`).
class AppLocalizationsDe extends AppLocalizations {
  AppLocalizationsDe([String locale = 'de']) : super(locale);

  @override
  String get accepted => 'Angenommen';

  @override
  String get accessToken => 'Zugriffstoken';

  @override
  String get account => 'Konto';

  @override
  String get action => 'Aktion';

  @override
  String get actionAddTag => 'Tag hinzufügen';

  @override
  String get actionSetCategory => 'Kategorie setzen';

  @override
  String get actionSetInternal => 'Als intern markieren';

  @override
  String get actionSetOwner => 'Besitzer setzen';

  @override
  String get actionSetPriority => 'Priorität setzen';

  @override
  String get actionSetTeam => 'Team setzen';

  @override
  String get actions => 'Aktionen';

  @override
  String get activate => 'Aktivieren';

  @override
  String get active => 'Aktiv';

  @override
  String activeSince(String date) {
    return 'Aktiv seit $date. Änderungen erfolgen über eine neue Revision.';
  }

  @override
  String get add => 'Hinzufügen';

  @override
  String get addAction => 'Aktion hinzufügen';

  @override
  String get addClosure => 'Schließzeit hinzufügen';

  @override
  String get addComponent => 'Komponente hinzufügen';

  @override
  String get addComponentBySerial =>
      'Komponente per Seriennummer hinzufügen (auf Lager)';

  @override
  String get addEquipment => 'Anlage hinzufügen';

  @override
  String get addMember => 'Mitglied hinzufügen';

  @override
  String get addNote => 'Notiz hinzufügen';

  @override
  String get addNoteHint => 'Interne Notiz hinzufügen';

  @override
  String get addPart => 'Teil hinzufügen';

  @override
  String get addPhone => 'Nummer hinzufügen';

  @override
  String get addPhoto => 'Foto hinzufügen';

  @override
  String get addProduct => 'Produkt hinzufügen';

  @override
  String get addRebate => 'Rabatt hinzufügen';

  @override
  String get addTag => 'Tag hinzufügen';

  @override
  String get addTask => 'Aufgabe hinzufügen';

  @override
  String addedBy(String date, String name) {
    return 'hinzugefügt am $date von $name';
  }

  @override
  String get addressForm => 'Anredeform';

  @override
  String get addressFormal => 'Förmlich (Sie)';

  @override
  String get addressInformal => 'Informell (du)';

  @override
  String get addVisit => 'Besuch hinzufügen';

  @override
  String get agreed => 'Vereinbart';

  @override
  String get all => 'Alle';

  @override
  String get allCategories => 'Alle Kategorien';

  @override
  String get allOwners => 'Alle Besitzer';

  @override
  String get allProducts => 'Alle Produkte';

  @override
  String get allStatuses => 'Alle Status';

  @override
  String get allTags => 'Alle Tags';

  @override
  String get allTeams => 'Alle Teams';

  @override
  String get always => 'immer';

  @override
  String andMore(int count) {
    return '… und $count weitere';
  }

  @override
  String get announceRepair => 'Reparatur ankündigen';

  @override
  String get announcedNotReceived => 'Angekündigt, noch nicht eingegangen';

  @override
  String answerFallback(String ticketLanguage, String usedLanguage) {
    return 'Noch kein Text auf $ticketLanguage: der Text auf $usedLanguage wurde verwendet. Vor dem Senden übersetzen.';
  }

  @override
  String get anyValue => 'Alle';

  @override
  String get appLanguage => 'Sprache';

  @override
  String get appTitle => 'TradoCraft';

  @override
  String get apply => 'Anwenden';

  @override
  String get assignTo => 'Zuweisen an';

  @override
  String get attachFile => 'Datei anhängen';

  @override
  String get attachments => 'Anhänge';

  @override
  String get attachmentsHelp => 'Bilder (JPEG, PNG, WebP) und PDF, bis 12 MB';

  @override
  String get automatic => 'Automatisch';

  @override
  String get automationHelp =>
      'Regeln laufen in dieser Reihenfolge, wenn ein Ticket erstellt, geändert oder vom Kunden beantwortet wird. Eine Regel gilt, wenn alle Bedingungen zutreffen. Regeln können Tickets ändern und E-Mails senden.';

  @override
  String get automationRules => 'Automatisierungsregeln';

  @override
  String get autoRenew => 'Automatisch verlängern';

  @override
  String get backIntoWork => 'Zurück in Arbeit';

  @override
  String get backToCurrentRevision => 'Zurück zur aktuellen Revision';

  @override
  String get backlogByOwner => 'Offene Tickets nach Besitzer';

  @override
  String get backlogByPriority => 'Offene Tickets nach Priorität';

  @override
  String get backlogByStatus => 'Offene Tickets nach Status';

  @override
  String get backlogByTeam => 'Offene Tickets nach Team';

  @override
  String get basisBusiness => 'Geschäftszeiten';

  @override
  String get basisElapsed => 'verstrichene Zeit';

  @override
  String get billOfMaterials => 'Stückliste';

  @override
  String get billable => 'Abrechenbar';

  @override
  String get bomActive => 'aktiv';

  @override
  String get bomObsolete => 'veraltet';

  @override
  String get bomRev => 'Stücklistenrev.';

  @override
  String get bomRevision => 'Stücklistenrevision';

  @override
  String get breached => 'Verletzt';

  @override
  String get breachesByTeam => 'SLA-Verletzungen nach Team';

  @override
  String get builtInto => 'Verbaut in';

  @override
  String get bulkKeepsQuotes =>
      'Angebote vor diesem Datum behalten die aktuellen Preise';

  @override
  String get bulkPriceChange => 'Preise gesammelt ändern';

  @override
  String get businessHours => 'Geschäftszeiten';

  @override
  String get businessHoursEnabled => 'Nur Geschäftszeiten zählen';

  @override
  String get businessHoursHelp =>
      'Servicezeiten zählen nur die Stunden unten, an Tagen ohne Feiertag. Ausgeschaltet laufen sie rund um die Uhr.';

  @override
  String get businessHoursInvalidTime => 'Zeiten als HH:MM eingeben.';

  @override
  String get businessHoursRecompute =>
      'Beim Speichern werden die Fristen aller offenen Tickets neu berechnet.';

  @override
  String get businessHoursSaved =>
      'Gespeichert. Offene Tickets wurden neu berechnet.';

  @override
  String get byStage => 'nach Phase';

  @override
  String get callIncoming => 'Eingehender Anruf';

  @override
  String get callLogged => 'Anruf erfasst';

  @override
  String get callMinutes => 'Dauer (Minuten)';

  @override
  String get callOutgoing => 'Ausgehender Anruf';

  @override
  String get callSummary => 'Gesprächsinhalt';

  @override
  String callWith(String name) {
    return 'Gespräch mit $name';
  }

  @override
  String get canStillKeep =>
      'Die vereinbarten Preise können beibehalten werden.';

  @override
  String get cancel => 'Abbrechen';

  @override
  String get cancelJob => 'Einsatz stornieren';

  @override
  String get cancelOrder => 'Auftrag stornieren';

  @override
  String get cancelReasonLabel => 'Stornierungsgrund';

  @override
  String get cancelRepair => 'Reparatur stornieren';

  @override
  String get cancelled => 'storniert';

  @override
  String cancelledReason(String reason) {
    return 'Storniert: $reason';
  }

  @override
  String get cannotConfirmNewer =>
      'Eine neuere Revision dieses Auftrags wird vorbereitet. Sie können sie bestätigen, sobald sie Ihnen zugesandt wurde.';

  @override
  String get cannotConfirmOther =>
      'Dieser Auftrag kann nicht bestätigt werden.';

  @override
  String get captureSignature => 'Unterschrift erfassen';

  @override
  String get category => 'Kategorie';

  @override
  String get categoryComplaint => 'Reklamation';

  @override
  String get categoryLead => 'Lead (neue Anfrage)';

  @override
  String get categoryOrderConfirmation => 'Auftragsbestätigung';

  @override
  String get categoryOther => 'sonstiges';

  @override
  String get categoryProductionQuestion => 'Rückfrage Produktion';

  @override
  String get categoryQuestion => 'Frage';

  @override
  String get categoryQuoteChange => 'Angebotsänderung';

  @override
  String get categoryService => 'Service / Reparatur';

  @override
  String get cc => 'Cc';

  @override
  String get change => 'Änderung';

  @override
  String get changePriority => 'Priorität ändern';

  @override
  String get channel => 'Kanal';

  @override
  String get channelEmail => 'E-Mail';

  @override
  String get channelInternal => 'Interne Frage';

  @override
  String get channelManual => 'Manuell erfasst';

  @override
  String get channelPhone => 'Telefon';

  @override
  String get channelPortal => 'Portal';

  @override
  String get checklistOnePerLine => 'Checkliste (eine Aufgabe pro Zeile)';

  @override
  String get chooseCustomerAndLine =>
      'Kunden wählen und mindestens eine gültige Position hinzufügen.';

  @override
  String get choosePhoto => 'Aus Galerie wählen';

  @override
  String get chooseRebateTarget =>
      'Produkt oder Familie wählen und Prozentsatz eingeben.';

  @override
  String get chooseZonePrice => 'Zone wählen und Preis eingeben.';

  @override
  String get city => 'Ort';

  @override
  String get clear => 'Löschen';

  @override
  String get close => 'Schließen';

  @override
  String get closedLabel => 'geschlossen';

  @override
  String get closes => 'Schließt';

  @override
  String get closureKindCollectiveLeave => 'Betriebsurlaub';

  @override
  String get closureKindHoliday => 'Feiertag';

  @override
  String get closureKindInventory => 'Inventur';

  @override
  String get closureKindLabel => 'Grund';

  @override
  String get closureKindOther => 'Sonstiges';

  @override
  String get closureKindWorks => 'Bauarbeiten';

  @override
  String get closurePolicyBlock => 'Nicht erlaubt';

  @override
  String get closurePolicyBlockHelp =>
      'Eine Lieferung kann nicht an einem Schließtag geplant werden; wählen Sie ein anderes Datum.';

  @override
  String get closurePolicyOverride =>
      'Braucht einen Grund und das Recht zum Übersteuern';

  @override
  String get closurePolicyOverrideHelp =>
      'Nur Benutzer mit dem Recht zum Übersteuern können an einem Schließtag planen, mit Begründung.';

  @override
  String get closurePolicyTitle =>
      'Wenn eine Lieferung an einem Schließtag des Kunden geplant wird';

  @override
  String get closurePolicyWarn => 'Nur warnen';

  @override
  String get closurePolicyWarnHelp =>
      'Das Datum wird gespeichert und die Schließzeit als Warnung angezeigt.';

  @override
  String get closures => 'Schließtage';

  @override
  String get closuresShowPast => 'Vergangene Schließzeiten anzeigen';

  @override
  String get code => 'Code';

  @override
  String get codeNameRequired => 'Code und Name sind erforderlich.';

  @override
  String get incomingCallNoOpenTickets =>
      'Keine offenen Tickets für diese Person.';

  @override
  String get incomingCallNoneOfThese => 'Keine davon';

  @override
  String get incomingCallOpenTickets => 'Offene Tickets';

  @override
  String get incomingCallShared =>
      'Mehrere Personen teilen sich diese Nummer. Wer ruft an?';

  @override
  String incomingCallStatusLine(String status, String date) {
    return '$status · aktualisiert am $date';
  }

  @override
  String get incomingCallSwitchAccount => 'Konto wechseln';

  @override
  String get poLineVatInvalid =>
      'Der MwSt.-Satz muss zwischen 0 und 100 liegen.';

  @override
  String get codeNameVatRequired =>
      'Code, Name und MwSt.-Satz sind Pflichtfelder.';

  @override
  String get completeJob => 'Einsatz abschließen';

  @override
  String get completionNotes => 'Was wurde getan (und was offen bleibt)';

  @override
  String get component => 'Komponente';

  @override
  String get componentHistory => 'Komponentenhistorie';

  @override
  String componentSince(String product, String date) {
    return '$product · seit $date';
  }

  @override
  String get componentsAsBuilt => 'Komponenten (wie gebaut)';

  @override
  String get confirm => 'bestätigen';

  @override
  String get confirmOnBehalf => 'Im Namen des Kunden bestätigen';

  @override
  String get confirmOnBehalfHelp =>
      'Halten Sie fest, dass der Kunde diese Revision bestätigt hat, zum Beispiel telefonisch oder per E-Mail.';

  @override
  String get confirmOrder => 'Auftrag bestätigen';

  @override
  String get confirmOrderHelp =>
      'Mit der Bestätigung akzeptieren Sie diesen Auftrag wie dargestellt.';

  @override
  String get confirmation => 'Bestätigung';

  @override
  String get confirmationDate => 'Bestätigt am';

  @override
  String get confirmed => 'bestätigt';

  @override
  String get confirmedRevision => 'Bestätigte Revision';

  @override
  String get confirmedVia => 'Bestätigt über';

  @override
  String get confirmedViaPortal => 'Kundenportal';

  @override
  String get confirmedViaStaff => 'Mitarbeiter, im Namen des Kunden';

  @override
  String conflictsOnDate(int count) {
    return '$count haben an diesem Datum bereits einen Preis';
  }

  @override
  String get contactName => 'Name des Ansprechpartners';

  @override
  String get contactPerson => 'Ansprechpartner';

  @override
  String get contacts => 'Kontakte';

  @override
  String get contractEnded => 'Beendet';

  @override
  String get contractJobs => 'Einsätze dieses Vertrags';

  @override
  String contractLabel(String number) {
    return 'Vertrag $number';
  }

  @override
  String contractOpenJobs(String count) {
    return '$count offene Einsätze';
  }

  @override
  String get contracts => 'Verträge';

  @override
  String get contractSuspended => 'Ausgesetzt';

  @override
  String get convertHelp =>
      'Wünscht der Kunde Änderungen? Erst eine neue Angebotsrevision erstellen, hier verknüpfen und dann umwandeln.';

  @override
  String get convertToOrder => 'In Auftrag umwandeln';

  @override
  String get countAddLine => 'Nicht aufgeführten Bestand hinzufügen';

  @override
  String get countCancel => 'Inventur abbrechen';

  @override
  String get countCounted => 'Gezählt';

  @override
  String get countDifference => 'Differenz';

  @override
  String get countExpected => 'Erwartet';

  @override
  String get countInvalidQuantity => 'Eine gezählte Menge ist keine Zahl.';

  @override
  String countMovedDuring(int count) {
    return 'Bei $count Zeile(n) gab es Bewegungen während des Zählens.';
  }

  @override
  String get countNew => 'Neue Inventur';

  @override
  String countOf(int count, int total) {
    return '$count von $total';
  }

  @override
  String get countOneProduct => 'Nur ein Artikel (optional)';

  @override
  String get countOverwriteWarning =>
      'Speichern Sie, was Sie an einem Platz zählen, bevor dort Waren bewegt werden. Bewegungen nach dem Speichern bleiben erhalten.';

  @override
  String get countPost => 'Inventur buchen';

  @override
  String get countPostConfirm =>
      'Die Differenzen werden als Bestandskorrekturen gebucht. Zeilen ohne gezählte Menge bleiben unverändert.';

  @override
  String get countProgress => 'Gezählt';

  @override
  String get countStart => 'Inventur starten';

  @override
  String get countStatusCounting => 'In Arbeit';

  @override
  String get countStatusPosted => 'Gebucht';

  @override
  String countStockAtPost(String quantity) {
    return 'Bestand beim Buchen: $quantity';
  }

  @override
  String get countWarehouseRequired => 'Wählen Sie ein Lager.';

  @override
  String get countWholeWarehouse => 'Gesamtes Lager';

  @override
  String get countedBy => 'Gestartet von';

  @override
  String get country => 'Land';

  @override
  String get create => 'Anlegen';

  @override
  String get createLead => 'Lead anlegen';

  @override
  String get createRepair => 'Reparatur anlegen';

  @override
  String get created => 'erstellt';

  @override
  String get csatAlready => 'Diese Umfrage wurde bereits beantwortet.';

  @override
  String get csatAverage => 'Kundenzufriedenheit';

  @override
  String get csatBad => 'Nicht zufrieden';

  @override
  String get csatComment => 'Kommentar (optional)';

  @override
  String get csatEnabled =>
      'Zufriedenheitsumfrage beim Schließen eines Tickets senden';

  @override
  String get csatExpired => 'Dieser Link ist abgelaufen.';

  @override
  String get csatGood => 'Zufrieden';

  @override
  String get csatNone => 'Noch keine Bewertung';

  @override
  String csatQuestion(String number) {
    return 'Wie zufrieden sind Sie mit der Bearbeitung von Ticket $number?';
  }

  @override
  String csatResponses(int count) {
    return '$count Antworten';
  }

  @override
  String get csatThanks => 'Vielen Dank für Ihr Feedback!';

  @override
  String get csatTitle => 'Kundenzufriedenheit';

  @override
  String get csvCopied => 'CSV in die Zwischenablage kopiert';

  @override
  String get current => 'Aktuell';

  @override
  String get customer => 'Kunde';

  @override
  String get customerDeclinedToSign =>
      'Der Kunde hat die Unterschrift verweigert';

  @override
  String get customerEquipment => 'Anlagen des Kunden';

  @override
  String get customerLanguage => 'Kundensprache';

  @override
  String customerMainNumber(String name) {
    return 'Hauptnummer von $name';
  }

  @override
  String customerNamed(String name) {
    return 'Kunde: $name';
  }

  @override
  String get customerOptional => 'Kunde (optional)';

  @override
  String get customerReference => 'Kundenreferenz';

  @override
  String get customers => 'Kunden';

  @override
  String get customerSignature => 'Unterschrift des Kunden';

  @override
  String get date => 'Datum';

  @override
  String declinedToSignWithReason(String reason) {
    return 'Unterschrift verweigert: $reason';
  }

  @override
  String get defaultTeam => 'Standardteam für neue Tickets';

  @override
  String get deleteRuleConfirm =>
      'Diese Regel löschen? Von ihr geänderte Tickets behalten ihre Änderungen.';

  @override
  String get deliveries => 'Lieferungen';

  @override
  String get deliveryBlocked =>
      'Lieferungen an einem Schließtag sind nicht erlaubt. Wählen Sie ein anderes Datum.';

  @override
  String get deliveryCancel => 'Lieferung stornieren';

  @override
  String get deliveryCancelReason => 'Grund der Stornierung';

  @override
  String get deliveryChooseSerial => 'Seriennummer wählen';

  @override
  String deliveryClosedWarning(String from, String to, String next) {
    return 'Der Kunde ist von $from bis $to geschlossen. Nächster offener Tag: $next.';
  }

  @override
  String get deliveryFailed => 'nicht gesendet';

  @override
  String get deliveryLocation => 'Lagerort';

  @override
  String get deliveryLot => 'Charge';

  @override
  String get deliveryNew => 'Neue Lieferung';

  @override
  String get deliveryNoDate => 'kein Datum';

  @override
  String get deliveryNoLines =>
      'Noch nichts zu liefern: reservieren Sie zuerst Bestand für den Auftrag.';

  @override
  String get deliveryOnClosure => 'an einem Schließtag';

  @override
  String get deliveryOverrideNeedsRight =>
      'Eine Lieferung an einem Schließtag braucht einen Grund und das Recht zum Übersteuern.';

  @override
  String get deliveryOverrideReason =>
      'Grund für die Lieferung an einem Schließtag';

  @override
  String get deliveryPicking => 'Kommissionierliste';

  @override
  String get deliveryPlannedDate => 'Geplantes Datum';

  @override
  String get deliveryQueued => 'wartet auf Versand';

  @override
  String get deliverySent => 'gesendet';

  @override
  String get deliverySerial => 'Seriennummer';

  @override
  String get deliverySettingsTitle => 'Lieferungseinstellungen';

  @override
  String get deliveryShip => 'Versenden';

  @override
  String get deliveryShipTo => 'Lieferadresse';

  @override
  String get deliveryShippedSnack => 'Lieferung versendet';

  @override
  String get deliveryStatusPlanned => 'geplant';

  @override
  String get deliveryStatusShipped => 'versendet';

  @override
  String deliveryUseDay(String date) {
    return '$date wählen';
  }

  @override
  String get department => 'Abteilung';

  @override
  String get departmentCode => 'Kürzel';

  @override
  String get departmentMembers => 'Kollegen dieser Abteilung';

  @override
  String get departments => 'Abteilungen';

  @override
  String get departmentsHelp =>
      'Reparaturen werden an diese Abteilungen weitergeleitet. Nur Kollegen einer Abteilung können deren Reparaturen bearbeiten.';

  @override
  String get description => 'Beschreibung';

  @override
  String get devModeHelp => 'Der Server muss mit AUTH_MODE=dev laufen';

  @override
  String get developmentUser => 'Entwicklungsbenutzer';

  @override
  String get deviceLanguage => 'Gerätesprache';

  @override
  String get difference => 'Differenz';

  @override
  String get dismiss => 'Ablehnen';

  @override
  String get dismissRequest => 'Anfrage ablehnen';

  @override
  String get draftSaved => 'Entwurf gespeichert';

  @override
  String get dryRun => 'An einem Ticket testen';

  @override
  String get dryRunHelp =>
      'Zeigt, welche Regeln für ein Ticket gelten würden und was sie ändern würden. Es wird nichts geändert.';

  @override
  String get dryRunRun => 'Test ausführen';

  @override
  String get drawSignatureFirst => 'Bitte zuerst unterschreiben';

  @override
  String dueOnDate(String date) {
    return 'Fällig am $date';
  }

  @override
  String get edit => 'Bearbeiten';

  @override
  String get editClosure => 'Schließzeit bearbeiten';

  @override
  String get editContact => 'Kontakt bearbeiten';

  @override
  String get editDepartment => 'Abteilung bearbeiten';

  @override
  String get editJob => 'Einsatz bearbeiten';

  @override
  String get email => 'E-Mail';

  @override
  String get emailAddresses =>
      'E-Mail-Adressen (die erste ist die Hauptadresse)';

  @override
  String get endContract => 'Vertrag beenden';

  @override
  String get endDate => 'Enddatum';

  @override
  String get enterChange => 'Änderung eingeben, z. B. 4,5 für +4,5 %.';

  @override
  String enterValidNumbersLine(int line) {
    return 'Position $line: gültige Zahlen eingeben.';
  }

  @override
  String get equipment => 'Anlage';

  @override
  String get estimatedMinutes => 'Geschätzte Minuten';

  @override
  String get expectedClose => 'Voraussichtlicher Abschluss';

  @override
  String expectedCloseDate(String date) {
    return 'Voraussichtlicher Abschluss $date';
  }

  @override
  String get expectedValue => 'Erwarteter Wert';

  @override
  String get expectedValueEur => 'Erwarteter Wert (€)';

  @override
  String get expectedValueOptional => 'Erwarteter Wert (optional)';

  @override
  String get explode => 'Auflösen';

  @override
  String get exportCsv => 'Als CSV kopieren';

  @override
  String get families => 'Familien';

  @override
  String get family => 'Familie';

  @override
  String familyNamed(String code) {
    return 'Familie $code';
  }

  @override
  String get faultDescription => 'Was ist defekt';

  @override
  String get firstDueDate => 'Erste Fälligkeit';

  @override
  String get firstName => 'Vorname';

  @override
  String get firstResponseMinutes => 'Erstreaktion (Min.)';

  @override
  String get firstResponseTime => 'Erstreaktion';

  @override
  String get from => 'Ab';

  @override
  String get fromYou => 'Sie';

  @override
  String generalRebateInfo(String percent) {
    return 'Allgemeiner Rabatt auf alle Produkte: $percent % (Nettopreisprodukte werden nie rabattiert).';
  }

  @override
  String get generalRebatePercent => 'Allgemeiner Rabatt %';

  @override
  String greetingPreview(String greeting) {
    return 'Anrede: $greeting';
  }

  @override
  String get helpdesk => 'Kundendienst';

  @override
  String get helpdeskReports => 'Berichte';

  @override
  String get helpdeskSettings => 'Helpdesk-Einstellungen';

  @override
  String get history => 'Verlauf';

  @override
  String get holidayDate => 'Datum';

  @override
  String get holidayInvalid => 'Datum (JJJJ-MM-TT) und Namen eingeben.';

  @override
  String get holidays => 'Feiertage';

  @override
  String get holidaysHelp => 'Tage, an denen der Helpdesk geschlossen ist.';

  @override
  String get calendarFor => 'Kalender für';

  @override
  String get calendarCompanyWide => 'Ganzes Unternehmen';

  @override
  String get calendarInherited =>
      'Dieses Team hat keinen eigenen Kalender und nutzt den des Unternehmens. Beim Speichern wird einer für das Team angelegt.';

  @override
  String get calendarHolidaysInherited =>
      'Die Feiertage des Unternehmens gelten auch für dieses Team. Hier hinzugefügte Feiertage gehören dem Team selbst.';

  @override
  String get calendarUseCompany => 'Unternehmenskalender verwenden';

  @override
  String get calendarRemoved =>
      'Das Team nutzt wieder den Unternehmenskalender.';

  @override
  String get basisMixed => 'Geschäftszeiten oder verstrichene Zeit, je Team';

  @override
  String get inactive => 'inaktiv';

  @override
  String get inactiveContact => 'Nicht mehr aktiv (ausgeschieden)';

  @override
  String priceOnRequestLine(String description) {
    return '$description (Preis auf Anfrage, einzugeben)';
  }

  @override
  String priceOnRequestToEnter(int count) {
    return '$count Position(en) mit Preis auf Anfrage ohne Preis: den vereinbarten Preis im Feld Listenpreis eingeben, bevor das Angebot versendet werden kann.';
  }

  @override
  String get insertPreparedAnswer => 'Textbaustein einfügen';

  @override
  String get instructions => 'Anweisungen';

  @override
  String get internalNote => 'Interne Notiz';

  @override
  String internalQuestionHelp(String language) {
    return 'Interne Frage. Fragen Sie den Kunden per Antwort auf $language und geben Sie die Antwort danach als interne Notiz an Ihren Kollegen weiter.';
  }

  @override
  String get internalTicket => 'Internes Ticket';

  @override
  String get internalTicketHelp =>
      'Eine Frage unter Kollegen; nichts wird an den Kunden gesendet.';

  @override
  String get interval => 'Intervall';

  @override
  String get jobCancelled => 'Storniert';

  @override
  String get jobCompleted => 'Abgeschlossen';

  @override
  String jobCount(String count) {
    return '$count Einsätze';
  }

  @override
  String jobCreatedOnDate(String date) {
    return 'Einsatz wird am $date angelegt';
  }

  @override
  String get jobInProgress => 'In Arbeit';

  @override
  String get jobKindInspection => 'Inspektion';

  @override
  String get jobKindInstallation => 'Installation';

  @override
  String get jobKindMaintenance => 'Wartung';

  @override
  String get jobKindOther => 'Sonstiges';

  @override
  String get jobKindRepair => 'Reparatur';

  @override
  String get jobName => 'Titel';

  @override
  String get jobPlanned => 'Geplant';

  @override
  String get jobTitle => 'Funktion';

  @override
  String get jobs => 'Einsätze';

  @override
  String get keepAgreedPrices => 'Vereinbarte Preise beibehalten';

  @override
  String get language => 'Sprache';

  @override
  String languageSameAsCustomer(String language) {
    return 'Wie das Unternehmen ($language)';
  }

  @override
  String lastDays(int days) {
    return 'Letzte $days Tage';
  }

  @override
  String get lastName => 'Nachname';

  @override
  String get leadCreated => 'Lead angelegt';

  @override
  String get leadDays => 'Einsatz anlegen (Tage vorher)';

  @override
  String get lineDiscount => 'Zusatzrab. ±';

  @override
  String get listPrice => 'Listenpreis';

  @override
  String get loadMore => 'Mehr laden';

  @override
  String get logCall => 'Anruf erfassen';

  @override
  String get logTime => 'Zeit erfassen';

  @override
  String get logWork => 'Arbeit erfassen';

  @override
  String get loginLinkInvalid =>
      'Dieser Anmeldelink ist abgelaufen oder wurde bereits verwendet. Fordern Sie einen neuen an.';

  @override
  String get loginLinkSent =>
      'Wenn diese Adresse das Portal nutzen darf, ist ein Anmeldelink unterwegs. Prüfen Sie Ihren Posteingang.';

  @override
  String get lookUp => 'Suchen';

  @override
  String get lost => 'Verloren';

  @override
  String get lostReason => 'Verlustgrund';

  @override
  String get markAsLost => 'Als verloren markieren';

  @override
  String get markAsSent => 'Als versendet markieren';

  @override
  String get markCompleted => 'Als abgeschlossen markieren';

  @override
  String get markReceived => 'Als eingegangen markieren';

  @override
  String get markShipped => 'Als zurückgesendet markieren';

  @override
  String get markWaitingCustomer => 'Wartet auf Kunden';

  @override
  String get markWaitingParts => 'Wartet auf Teile';

  @override
  String get materialRequirements => 'Materialbedarf (aktive Revision)';

  @override
  String get mergeAction => 'Zusammenführen';

  @override
  String get mergeHelp =>
      'Alle Nachrichten, Dateien, Tags und Zeiteinträge wandern in das gewählte Ticket desselben Kunden. Dieses Ticket wird geschlossen. Das kann nicht rückgängig gemacht werden.';

  @override
  String get mergeNoCandidates => 'Kein anderes offenes Ticket dieses Kunden.';

  @override
  String get mergeTicket => 'In anderes Ticket zusammenführen…';

  @override
  String mergedInto(String number) {
    return 'Zusammengeführt mit $number';
  }

  @override
  String get message => 'Nachricht';

  @override
  String get messageSent => 'Nachricht gesendet';

  @override
  String get minutes => 'Minuten';

  @override
  String minutesShort(String minutes) {
    return '$minutes Min.';
  }

  @override
  String get moduleDelivery => 'Lieferung';

  @override
  String get moduleProduction => 'Produktion';

  @override
  String get moveDown => 'Nach unten';

  @override
  String get moveUp => 'Nach oben';

  @override
  String get months => 'Monate';

  @override
  String get myJobs => 'Meine Einsätze';

  @override
  String get myOrders => 'Meine Aufträge';

  @override
  String get myProfile => 'Meine Daten';

  @override
  String get myRepairs => 'Meine Reparaturen';

  @override
  String get myTickets => 'Meine Tickets';

  @override
  String get name => 'Name';

  @override
  String get navigate => 'Navigieren';

  @override
  String get netPrice => 'Nettopreis';

  @override
  String get newAnswer => 'Neuer Textbaustein';

  @override
  String get newContact => 'Neuer Kontakt';

  @override
  String get newContract => 'Neuer Vertrag';

  @override
  String get newCustomer => 'Neuer Kunde';

  @override
  String get newDepartment => 'Neue Abteilung';

  @override
  String get newFamily => 'Neue Familie';

  @override
  String get newItem => 'Neu';

  @override
  String get newJob => 'Neuer Einsatz';

  @override
  String get newLabel => 'Neu';

  @override
  String get newOpportunity => 'Neue Verkaufschance';

  @override
  String get correctPrice => 'Geplanten Preis korrigieren';

  @override
  String get newPrice => 'Neuer Preis';

  @override
  String newPricesValidFrom(String date) {
    return 'Neue Preise gültig ab $date';
  }

  @override
  String get newPriority => 'Neue Priorität';

  @override
  String get newProduct => 'Neues Produkt';

  @override
  String get newQuotation => 'Neues Angebot';

  @override
  String get newRepair => 'Neue Reparatur';

  @override
  String get newRevision => 'Neue Revision';

  @override
  String newRevisionOf(String number) {
    return 'Neue Revision von $number';
  }

  @override
  String get newRule => 'Neue Regel';

  @override
  String get newTeam => 'Neues Team';

  @override
  String get newTicket => 'Neues Ticket';

  @override
  String get no => 'Nein';

  @override
  String get noAccess =>
      'Ihr Konto hat noch keinen Zugriff auf einen Bereich. Fragen Sie einen Administrator.';

  @override
  String get noActiveBom => 'Keine aktive Stückliste.';

  @override
  String get noBom => 'Noch keine Stückliste.';

  @override
  String get noClosures => 'Keine Schließzeiten erfasst.';

  @override
  String get noContactLinked => 'Kein Ansprechpartner verknüpft';

  @override
  String get noContacts => 'Noch keine Kontakte.';

  @override
  String get noContracts => 'Keine Verträge';

  @override
  String get noCustomerEquipment =>
      'Dieser Kunde hat keine installierten Geräte';

  @override
  String get noCustomerLinked => 'Kein Kunde verknüpft';

  @override
  String get noEquipment => 'Keine Anlage verknüpft';

  @override
  String get noExpectedClose => 'Kein voraussichtliches Abschlussdatum';

  @override
  String get noJobsAssigned => 'Ihnen sind keine Einsätze zugewiesen.';

  @override
  String get noLines => 'Noch keine Positionen.';

  @override
  String get noOrdersYet => 'Sie haben noch keine Aufträge.';

  @override
  String get noParts => 'Keine Teile erfasst';

  @override
  String get noPermission =>
      'Sie haben keine Berechtigung, diese Einstellungen zu ändern.';

  @override
  String get noPhotos => 'Noch keine Fotos.';

  @override
  String get noPrices => 'Noch keine Preise.';

  @override
  String get noPriorityChanges => 'Noch keine Prioritätsänderungen.';

  @override
  String get noPriorityRequests => 'Keine Anfragen.';

  @override
  String get noQuotations => 'Noch keine Angebote.';

  @override
  String get noRebates => 'Keine Produkt- oder Familienrabatte.';

  @override
  String get noRepairs => 'Keine Reparaturen.';

  @override
  String get noRepairsYet => 'Sie haben noch keine Reparaturen.';

  @override
  String get noRules => 'Noch keine Regeln.';

  @override
  String get noSerialComponents => 'Keine Komponenten mit Seriennummer.';

  @override
  String get noSignature => 'Noch nicht unterschrieben';

  @override
  String get noTeam => 'Kein Team';

  @override
  String get noTechnicians => 'Niemand zugewiesen';

  @override
  String get noTicketsYet => 'Sie haben noch keine Tickets.';

  @override
  String get noTimeEntries => 'Noch keine Zeit erfasst.';

  @override
  String get nobodyFound => 'Niemand mit dieser Nummer gefunden.';

  @override
  String get nonBillable => 'Nicht abrechenbar';

  @override
  String get none => 'Keine';

  @override
  String get notClosed => 'Nicht geschlossen';

  @override
  String get notRouted => 'Noch nicht weitergeleitet';

  @override
  String get notScheduled => 'Nicht geplant';

  @override
  String get noteAdded => 'Notiz hinzugefügt';

  @override
  String get noteOptional => 'Bemerkung (optional)';

  @override
  String get notes => 'Bemerkungen';

  @override
  String get noUpcomingVisits => 'Keine Besuche fällig';

  @override
  String get number => 'Nummer';

  @override
  String get numberRequired => 'Zahl';

  @override
  String get obsoleteRevision => 'Veraltete Revision (nur Lesen).';

  @override
  String get oidcAccessToken => 'OIDC-Zugriffstoken';

  @override
  String get ok => 'OK';

  @override
  String get onSiteContact => 'Ansprechpartner vor Ort';

  @override
  String get openEnded => 'offen';

  @override
  String get openJobsOnly => 'Nur aktive';

  @override
  String get openOnly => 'Nur offene';

  @override
  String get openOpportunity => 'Verkaufschance öffnen';

  @override
  String openPriorityRequests(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count offene Prioritätsanfragen',
      one: '1 offene Prioritätsanfrage',
    );
    return '$_temp0';
  }

  @override
  String openRepairsCount(String count) {
    return '$count offen';
  }

  @override
  String get opens => 'Öffnet';

  @override
  String get opportunities => 'Verkaufschancen';

  @override
  String get opportunity => 'Verkaufschance';

  @override
  String get opportunityOptional => 'Verkaufschance (optional)';

  @override
  String get order => 'Auftrag';

  @override
  String orderAlreadyConfirmed(String date) {
    return 'Dieser Auftrag wurde am $date bestätigt.';
  }

  @override
  String get orderAwaitingConfirmation => 'wartet auf Ihre Bestätigung';

  @override
  String get orderConfirmationQueued =>
      'Die Auftragsbestätigung wurde zum Versand vorgemerkt.';

  @override
  String get orderConfirmedSnack => 'Auftrag bestätigt.';

  @override
  String get orderConfirmedThanks => 'Vielen Dank, Ihr Auftrag ist bestätigt.';

  @override
  String get orderCreated => 'Auftrag angelegt';

  @override
  String get orderSaved => 'Auftrag gespeichert.';

  @override
  String get orderStatusInPlanning => 'in Planung';

  @override
  String get orderStatusInProduction => 'in Produktion';

  @override
  String get orderStatusPartiallyShipped => 'teilweise versendet';

  @override
  String get orderStatusPlanned => 'geplant';

  @override
  String get orderStatusReadyForShipping => 'versandbereit';

  @override
  String get orderStatusShipped => 'versendet';

  @override
  String get orderStockRelease => 'Freigeben';

  @override
  String get orderStockReserve => 'Reservieren';

  @override
  String get orderStockReserveHint =>
      'Bestand kann reserviert werden, sobald der Kunde den Auftrag bestätigt hat.';

  @override
  String orderStockThisLine(String quantity) {
    return '$quantity für diese Zeile reserviert';
  }

  @override
  String get orderStockTitle => 'Lagerverfügbarkeit';

  @override
  String get orders => 'Aufträge';

  @override
  String get owner => 'Verantwortlich';

  @override
  String get ownerEmpty => 'Niemand';

  @override
  String get ownerSet => 'Jemand';

  @override
  String get p90 => '90 % innerhalb';

  @override
  String get partFreeTextHint => 'Produkt wählen oder Beschreibung eingeben';

  @override
  String get partsUsed => 'Verwendete Teile';

  @override
  String get paymentDays => 'Zahlungsziel (Tage)';

  @override
  String get pdf => 'PDF';

  @override
  String get perDay => 'Pro Tag';

  @override
  String get perWeek => 'Pro Woche';

  @override
  String get personTitle => 'Anrede';

  @override
  String get phone => 'Telefon';

  @override
  String get phoneCall => 'Telefonanruf';

  @override
  String get phoneDirect => 'Durchwahl';

  @override
  String get phoneHint => 'Mit Ländervorwahl, z. B. +32 475 12 34 56';

  @override
  String get phoneMobile => 'Mobil';

  @override
  String get phoneNumber => 'Telefonnummer';

  @override
  String get phoneNumbers => 'Telefonnummern';

  @override
  String get phoneOther => 'Sonstige';

  @override
  String get phoneWork => 'Büro';

  @override
  String photoBy(String name) {
    return 'von $name';
  }

  @override
  String get photos => 'Fotos';

  @override
  String get photosAdded => 'Fotos hinzugefügt';

  @override
  String get placeholdersHelp =>
      'Platzhalter (klicken zum Einfügen in der aktuellen Sprache):';

  @override
  String get portalAccess => 'Zugang zum Kundenportal';

  @override
  String get portalScope => 'Sieht im Portal';

  @override
  String get portalScopeCustomer => 'Alle Tickets des Unternehmens';

  @override
  String get portalScopeOwn => 'Nur eigene Tickets';

  @override
  String get portalSignInIntro =>
      'Geben Sie Ihre E-Mail-Adresse ein. Wir senden Ihnen einen Anmeldelink, ein Passwort ist nicht nötig.';

  @override
  String get portalTitle => 'Kundenportal';

  @override
  String get postalCode => 'PLZ';

  @override
  String get preparedAnswers => 'Textbausteine';

  @override
  String get preparedAnswersHelp =>
      'Wiederverwendbare Antworten auf wiederkehrende Fragen, ein Text pro Sprache. Platzhalter wie «quotation.number» werden für das Ticket ausgefüllt; der Text kann vor dem Senden noch bearbeitet werden.';

  @override
  String get answerKind => 'Art';

  @override
  String answerKindName(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'reply': 'Antwort',
      'internal_note': 'Interne Notiz',
      'handover': 'Übergabe',
      'notice': 'Hinweis',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get answerTeam => 'Team';

  @override
  String get answerAllTeams => 'Alle Teams';

  @override
  String get answerKeywords => 'Schlagwörter (durch Kommas getrennt)';

  @override
  String get answerKeywordsHelp =>
      'Tickets, deren Betreff ein Schlagwort enthält, erhalten diese Antwort zuerst vorgeschlagen.';

  @override
  String get answerShortcutHint =>
      'Geben Sie /code ein, um eine Antwort einzufügen';

  @override
  String ticketLanguageSource(String source) {
    String _temp0 = intl.Intl.selectLogic(source, {
      'record': 'Vom Kontakt oder Kunden übernommen',
      'detected': 'Aus der Nachricht erkannt',
      'agent': 'Von einem Agenten festgelegt',
      'other': '$source',
    });
    return '$_temp0';
  }

  @override
  String get ticketLanguage => 'Ticketsprache';

  @override
  String get mailTemplate => 'Vorlage (optional)';

  @override
  String get mailTemplateNone => 'Text hier verfassen';

  @override
  String get ticketLanguageCondition => 'Ticketsprache';

  @override
  String get preview => 'Vorschau';

  @override
  String priceListOf(String date) {
    return 'Preisliste vom $date';
  }

  @override
  String get priceListValidOn => 'Preisliste gültig am';

  @override
  String get priceZone => 'Preiszone';

  @override
  String pricedOnPriceListOf(String date) {
    return 'Kalkuliert nach der Preisliste vom $date';
  }

  @override
  String get prices => 'Preise';

  @override
  String pricesCreated(int count, String date) {
    return '$count Preise angelegt, gültig ab $date';
  }

  @override
  String pricesWillChange(int count) {
    return '$count Preise werden geändert';
  }

  @override
  String get pricing => 'Preisbildung';

  @override
  String get pricingIndicative => 'unverbindlich';

  @override
  String get productIncludedInTurnover => 'Zählt zum rabattberechtigten Umsatz';

  @override
  String get productTurnoverUnclassified => 'Nicht klassifiziert';

  @override
  String get pricingIndicativeHelp =>
      'Richtpreis (als unverbindlich gedruckt; Rabatte gelten)';

  @override
  String get pricingNet => 'netto';

  @override
  String get pricingNetHelp =>
      'Nicht rabattierbar (kein Kundenrabatt, kein Positionsrabatt)';

  @override
  String get pricingOnRequestHelp =>
      'Preis auf Anfrage (Preis in jedem Angebot eingeben)';

  @override
  String get pricingOnRequest => 'Preis auf Anfrage';

  @override
  String get priority => 'Priorität';

  @override
  String priorityChangeLine(String date, String from, String to, String name) {
    return '$date: $from → $to von $name';
  }

  @override
  String get priorityChangedSnack => 'Priorität geändert.';

  @override
  String get priorityExpedite => 'dringend';

  @override
  String get priorityHigh => 'hoch';

  @override
  String get priorityHistory => 'Prioritätsverlauf';

  @override
  String get priorityLow => 'niedrig';

  @override
  String get priorityNormal => 'normal';

  @override
  String get priorityRequestHelp =>
      'Unser Team entscheidet, ob und wie die Priorität geändert wird.';

  @override
  String priorityRequestLine(String name, String priority) {
    return '$name wünscht Priorität: $priority';
  }

  @override
  String get priorityRequestSent => 'Ihre Anfrage wurde gesendet.';

  @override
  String get priorityRequests => 'Prioritätsanfragen des Kunden';

  @override
  String get priorityUrgent => 'dringend';

  @override
  String get probability => 'Wahrscheinlichkeit';

  @override
  String get probabilityPercent => 'Wahrscheinlichkeit %';

  @override
  String get probabilityShort => 'Wahrsch.';

  @override
  String get product => 'Produkt';

  @override
  String productCount(int count) {
    return '$count Produkte';
  }

  @override
  String get productDescription => 'Produkt';

  @override
  String get productFamilies => 'Produktfamilien';

  @override
  String get productFamily => 'Produktfamilie';

  @override
  String get productRebates => 'Produktrabatte';

  @override
  String get productTypeConfigurable => 'konfigurierbar';

  @override
  String get productTypeManufactured => 'eigengefertigt';

  @override
  String get productTypePurchased => 'zugekauft';

  @override
  String get productTypeService => 'Dienstleistung';

  @override
  String get production => 'Produktion';

  @override
  String productionBomRevision(String revision) {
    return 'Stücklistenrevision $revision';
  }

  @override
  String get productionBuildComponent => 'Fertigen';

  @override
  String get productionBuildForStock => 'Auf Lager fertigen';

  @override
  String get productionCancel => 'Fertigungsauftrag stornieren';

  @override
  String get productionCancelReason => 'Grund der Stornierung';

  @override
  String get productionChooseSerials => 'Seriennummern wählen';

  @override
  String get productionComplete => 'Abschließen';

  @override
  String get productionCompleted => 'Fertigungsauftrag abgeschlossen';

  @override
  String get productionComponents => 'Komponenten';

  @override
  String get productionConsumed => 'Verbraucht';

  @override
  String get productionDivision => 'Bereich';

  @override
  String get productionDivisionAdd => 'Bereich hinzufügen';

  @override
  String get productionDivisionEdit => 'Bereich bearbeiten';

  @override
  String get productionDivisions => 'Bereiche';

  @override
  String get productionExpiry => 'Verfallsdatum';

  @override
  String get productionExtraFrom => 'Zusätzlicher Bestand aus';

  @override
  String get productionLocation => 'Einlagern in';

  @override
  String get productionLot => 'Chargennummer';

  @override
  String get productionNoDivision => 'kein Bereich';

  @override
  String get productionNothingToRelease =>
      'Nichts freizugeben: jede zu fertigende Position ist durch Fertigungsaufträge gedeckt.';

  @override
  String get productionOrderCancelled =>
      'Der Kundenauftrag wurde storniert. Stornieren Sie diesen Fertigungsauftrag, um die Komponenten freizugeben.';

  @override
  String get productionOrdersOfOrder => 'Fertigungsaufträge';

  @override
  String get productionOutput => 'Ergebnis';

  @override
  String get productionPlannedReady => 'Geplant fertig';

  @override
  String get productionPromised => 'Zugesagt';

  @override
  String get productionQuantityBuilt => 'Gefertigte Menge';

  @override
  String get productionRelease => 'Für die Produktion freigeben';

  @override
  String get productionReleased => 'Für die Produktion freigegeben';

  @override
  String get productionRequired => 'Benötigt';

  @override
  String get productionReserveAgain => 'Erneut reservieren';

  @override
  String get productionReserved => 'Reserviert';

  @override
  String get productionScrap => 'Ausschuss';

  @override
  String get productionSerials => 'Seriennummern, eine pro Zeile';

  @override
  String productionSerialsNeeded(String count) {
    return 'Wählen Sie $count Seriennummern';
  }

  @override
  String get productionShort => 'Bestand reicht nicht';

  @override
  String get productionStart => 'Starten';

  @override
  String get productionStatusCompleted => 'abgeschlossen';

  @override
  String get productionStatusInProgress => 'in Arbeit';

  @override
  String get productionStatusReleased => 'freigegeben';

  @override
  String get productionToRelease => 'Freizugeben';

  @override
  String get products => 'Produkte';

  @override
  String get profileHelp =>
      'Wählen Sie die Sprache und die Anrede in unseren E-Mails und in diesem Portal.';

  @override
  String get quantity => 'Menge';

  @override
  String get question => 'Frage';

  @override
  String get questionToSales => 'Frage an den Vertrieb';

  @override
  String questionToSalesHelp(String salesperson) {
    return '$salesperson erhält diese Frage und stellt sie dem Kunden in seiner Sprache.';
  }

  @override
  String get quotation => 'Angebot';

  @override
  String get quotations => 'Angebote';

  @override
  String raisedBy(String name) {
    return 'Erstellt von $name';
  }

  @override
  String get reason => 'Grund';

  @override
  String get reasonRequired => 'Ein Grund ist erforderlich.';

  @override
  String get rebate => 'Std.-Rabatt';

  @override
  String rebateFor(String target, String percent) {
    return '$target: $percent %';
  }

  @override
  String get rebatePercent => 'Rabatt %';

  @override
  String get rebateSourceFamily => 'Familie';

  @override
  String get rebateSourceGeneral => 'allgemein';

  @override
  String get rebateSourceProduct => 'Produkt';

  @override
  String rebatesOf(String customer) {
    return 'Rabatte · $customer';
  }

  @override
  String get recurrenceMonthList => 'In gewählten Monaten';

  @override
  String get recurrenceMonths => 'Alle N Monate';

  @override
  String get recurrenceWeeks => 'Alle N Wochen';

  @override
  String registerProduct(String product) {
    return '$product erfassen';
  }

  @override
  String get registerUnit => 'Einheit erfassen';

  @override
  String get registered => 'Erfasst';

  @override
  String get rejected => 'Abgelehnt';

  @override
  String get remove => 'Entfernen';

  @override
  String get removeAndScrap => 'Entfernen und verschrotten';

  @override
  String get removeBackToStock => 'Entfernen, zurück ins Lager';

  @override
  String get removeLine => 'Zeile entfernen';

  @override
  String removedBy(String date, String name) {
    return 'entfernt am $date von $name';
  }

  @override
  String get reopenJob => 'Einsatz wieder öffnen';

  @override
  String get repairAnnouncedByTicket =>
      'Der Kunde hat sie angekündigt (das Produkt ist noch nicht eingetroffen)';

  @override
  String get repairAnnouncedOk =>
      'Reparatur angekündigt. Schreiben Sie die Nummer auf das Paket und senden Sie uns das Produkt.';

  @override
  String get repairPhotosHelp =>
      'Fotos vom Produkt und vom Defekt helfen uns sehr.';

  @override
  String get repairPortalAnnounced => 'Angekündigt, noch nicht eingegangen';

  @override
  String get repairPortalInRepair => 'In Reparatur';

  @override
  String get repairPortalReady => 'Repariert, versandbereit';

  @override
  String get repairPortalWaitingCustomer => 'Wartet auf Ihre Antwort';

  @override
  String get repairStatusAnnounced => 'Angekündigt';

  @override
  String get repairStatusCancelled => 'Storniert';

  @override
  String get repairStatusCompleted => 'Abgeschlossen';

  @override
  String get repairStatusInProgress => 'In Arbeit';

  @override
  String get repairStatusReceived => 'Eingegangen';

  @override
  String get repairStatusRouted => 'In der Abteilungswarteschlange';

  @override
  String get repairStatusShipped => 'Zurückgesendet';

  @override
  String get repairStatusWaitingCustomer => 'Wartet auf Kunden';

  @override
  String get repairStatusWaitingParts => 'Wartet auf Teile';

  @override
  String get repairs => 'Reparaturen';

  @override
  String get replaceSignature => 'Unterschrift ersetzen';

  @override
  String get replyQueued => 'Antwort zum Versand bereit';

  @override
  String get replyToCustomer => 'Antwort an Kunden';

  @override
  String get reportQueued => 'Der Bericht wird gesendet';

  @override
  String get reportSend => 'Bericht per E-Mail senden';

  @override
  String reportSentTo(String to, String date) {
    return 'Gesendet an $to am $date';
  }

  @override
  String get reportView => 'Bericht ansehen (PDF)';

  @override
  String repricingFailed(String error) {
    return 'Die heutigen Preise konnten nicht berechnet werden: $error';
  }

  @override
  String get requestDismissedSnack => 'Anfrage abgelehnt.';

  @override
  String get requestLessUrgent => 'Weniger dringend';

  @override
  String get requestMoreUrgent => 'Dringender (eilig)';

  @override
  String get requestPriorityChange => 'Prioritätsänderung anfragen';

  @override
  String get requestStatusApplied => 'angewendet';

  @override
  String get requestStatusDismissed => 'abgelehnt';

  @override
  String get requestStatusOpen => 'offen';

  @override
  String get required => 'Pflichtfeld';

  @override
  String get resolutionHours => 'Lösung innerhalb (Stunden)';

  @override
  String get resolutionMinutes => 'Lösung (Min.)';

  @override
  String get resolutionTime => 'Lösung';

  @override
  String get responseTimes => 'Reaktions- und Lösungszeiten';

  @override
  String get responseHours => 'Reaktion innerhalb (Stunden)';

  @override
  String get retry => 'Erneut versuchen';

  @override
  String get revisionActivated => 'Revision aktiviert';

  @override
  String revisionItem(int revision, String status, int lines) {
    return 'Revision $revision · $status · $lines Positionen';
  }

  @override
  String get revisionNotes => 'Revisionsnotizen';

  @override
  String revisionNumber(int revision) {
    return 'Revision $revision';
  }

  @override
  String revisionPriceLists(String agreed, String current) {
    return 'Vereinbarte Preise: Preisliste vom $agreed. Aktuelle Preise: Preisliste vom $current.';
  }

  @override
  String revisionViewNotice(int revision, int current) {
    return 'Sie sehen Revision $revision (schreibgeschützt). Die aktuelle Revision ist $current.';
  }

  @override
  String get revisions => 'Revisionen';

  @override
  String get roleInvoicing => 'Buchhaltung';

  @override
  String get roleManagement => 'Geschäftsleitung';

  @override
  String get roleOther => 'Sonstige';

  @override
  String get rolePurchasing => 'Einkauf';

  @override
  String get roleQuality => 'Qualität';

  @override
  String get roleSalesContact => 'Vertriebskontakt';

  @override
  String get roleTechnical => 'Techniker';

  @override
  String get roles => 'Rollen';

  @override
  String get roundTo => 'Runden auf';

  @override
  String get routeNote => 'Hinweis für die Abteilung';

  @override
  String get routeRepair => 'An Abteilung weiterleiten';

  @override
  String get ruleActions => 'Aktionen';

  @override
  String get ruleConditions => 'Bedingungen (alle müssen zutreffen)';

  @override
  String get ruleConditionsHelp =>
      'Pro Zeile beliebig viele Werte wählen; ein Ticket braucht einen davon. Leere Zeilen werden ignoriert.';

  @override
  String get ruleNameRequired => 'Eine Regel braucht einen Namen.';

  @override
  String get ruleResultAfterStop => 'übersprungen (gestoppt)';

  @override
  String get ruleResultInactive => 'aus';

  @override
  String get ruleResultMatched => 'gilt';

  @override
  String get ruleResultNoMatch => 'trifft nicht zu';

  @override
  String get ruleResultOtherTrigger => 'anderes Ereignis';

  @override
  String get ruleTrigger => 'Wann';

  @override
  String get ruleTriggerCreated => 'Ein Ticket wird erstellt';

  @override
  String get ruleTriggerCustomerReplied => 'Der Kunde antwortet';

  @override
  String get ruleTriggerUpdated => 'Ein Ticket wird von Mitarbeitern geändert';

  @override
  String get ruleTriggerLinked => 'Ein Ticket wird verknüpft';

  @override
  String get ruleLinkRelations => 'Verknüpfungsart';

  @override
  String get ruleLinkChild => 'Hat Unterticket im Bündel';

  @override
  String get ruleLinkParent => 'In einem Bündel';

  @override
  String get ruleLinkRelated => 'Verwandt';

  @override
  String get ruleLinkDuplicateOf => 'Duplikat von';

  @override
  String get ruleLinkDuplicatedBy => 'Hat Duplikat';

  @override
  String get salesperson => 'Verkäufer';

  @override
  String get save => 'Speichern';

  @override
  String get saveChanges => 'Änderungen speichern';

  @override
  String get saveDraft => 'Entwurf speichern';

  @override
  String get saved => 'Gespeichert';

  @override
  String savedNumber(String number) {
    return '$number gespeichert';
  }

  @override
  String get scheduledEnd => 'Ende';

  @override
  String get scheduledStart => 'Beginn';

  @override
  String get scrapPercent => 'Ausschuss %';

  @override
  String get search => 'Suchen';

  @override
  String get send => 'Senden';

  @override
  String get sendBackToTriage => 'Zurück zur Triage';

  @override
  String get sendLoginLink => 'Anmeldelink senden';

  @override
  String get sendOrderConfirmation => 'Auftragsbestätigung senden';

  @override
  String get sendOrderConfirmationHelp =>
      'Die Auftragsbestätigung wird dem Kunden als PDF per E-Mail geschickt. Die Revision kann danach nicht mehr bearbeitet werden.';

  @override
  String get senderDomain => 'Absender-Domain';

  @override
  String get serial => 'Seriennr.';

  @override
  String get serialBuiltIn => 'verbaut';

  @override
  String get serialDelivered => 'geliefert';

  @override
  String get serialInStock => 'auf Lager';

  @override
  String get serialInstalled => 'installiert';

  @override
  String get serialNumber => 'Seriennummer';

  @override
  String get serialNumbers => 'Seriennummern';

  @override
  String get serialNumbersHelp =>
      'Jede Einheit erhält eine eigene Seriennummer und Historie';

  @override
  String get serialScrapped => 'verschrottet';

  @override
  String get server => 'Server';

  @override
  String get serviceReport => 'Servicebericht';

  @override
  String get setWarranty => 'Garantie festlegen';

  @override
  String get showInactive => 'Inaktive anzeigen';

  @override
  String signedByOn(String name, String date) {
    return 'Unterschrieben von $name am $date';
  }

  @override
  String get signerName => 'Name des Unterzeichners';

  @override
  String get signHere => 'Hier unterschreiben';

  @override
  String get signIn => 'Anmelden';

  @override
  String get signOut => 'Abmelden';

  @override
  String signedInAs(String name) {
    return 'Angemeldet als $name';
  }

  @override
  String get signingIn => 'Anmeldung…';

  @override
  String get singleProduct => 'Einzelnes Produkt';

  @override
  String get siteAddress => 'Einsatzort';

  @override
  String get siteName => 'Name des Standorts';

  @override
  String skippedWithoutPrice(int count) {
    return '$count Produkt/Zonen-Kombinationen haben keinen Preis und werden übersprungen';
  }

  @override
  String get sla => 'SLA';

  @override
  String get slaAndSatisfaction => 'SLA und Zufriedenheit';

  @override
  String get slaAtRisk => 'Gefährdet';

  @override
  String get slaBreached => 'Überschritten';

  @override
  String get slaCompliance => 'SLA-Einhaltung';

  @override
  String slaComplianceDetail(int breached, int total) {
    return '$breached von $total verletzt';
  }

  @override
  String slaDue(String date) {
    return 'Fällig $date';
  }

  @override
  String get slaFilterAny => 'Jeder SLA-Status';

  @override
  String get slaFirstResponse => 'Erstreaktion';

  @override
  String slaLeft(String time) {
    return 'noch $time';
  }

  @override
  String get slaMet => 'Eingehalten';

  @override
  String get slaNone => 'Kein SLA';

  @override
  String get slaOnTime => 'Im Plan';

  @override
  String slaOverdue(String time) {
    return '$time überfällig';
  }

  @override
  String get slaPaused => 'Uhr angehalten: wartet auf den Kunden';

  @override
  String get slaPolicies => 'Service-Level (SLA)';

  @override
  String get slaPoliciesHelp =>
      'Reine verstrichene Zeit, Geschäftszeiten werden nicht berücksichtigt. Die Uhr steht, solange ein Ticket auf den Kunden wartet.';

  @override
  String get slaResolution => 'Lösung';

  @override
  String get splitAction => 'Teilen';

  @override
  String splitFiles(int count) {
    return '$count Datei(en)';
  }

  @override
  String get splitHelp =>
      'Wählen Sie die Nachrichten, die in ein neues Ticket desselben Kunden wandern. Ihre Dateien wandern mit. Nicht rückgängig zu machen (Tickets lassen sich wieder zusammenführen).';

  @override
  String get splitKeepOne =>
      'Mindestens eine Nachricht muss in diesem Ticket bleiben.';

  @override
  String get splitSubjectOptional => 'Betreff des neuen Tickets (optional)';

  @override
  String get splitTicket => 'Ticket teilen…';

  @override
  String get stage => 'Phase';

  @override
  String get stageLead => 'Lead';

  @override
  String get stageLost => 'verloren';

  @override
  String get stageNegotiation => 'Verhandlung';

  @override
  String get stageProposal => 'Angebot';

  @override
  String get stageQualified => 'qualifiziert';

  @override
  String get stageWon => 'gewonnen';

  @override
  String get startDate => 'Startdatum';

  @override
  String get startJob => 'Einsatz starten';

  @override
  String get startWork => 'Arbeit beginnen';

  @override
  String get status => 'Status';

  @override
  String get statusAccepted => 'angenommen';

  @override
  String get statusAfterwards => 'Status danach';

  @override
  String get statusDraft => 'Entwurf';

  @override
  String get statusRejected => 'abgelehnt';

  @override
  String get statusSent => 'versendet';

  @override
  String get statusSuperseded => 'ersetzt';

  @override
  String get stopOnMatch => 'Nach dieser Regel stoppen';

  @override
  String get stopOnMatchHelp =>
      'Wenn sie zutrifft, werden die folgenden Regeln übersprungen.';

  @override
  String get stockAdjust => 'Korrigieren';

  @override
  String get stockAdjustReason => 'Warum wird der Bestand korrigiert?';

  @override
  String get stockAdjustRequired =>
      'Wählen Sie einen Lagerplatz, geben Sie eine Menge und einen Grund an.';

  @override
  String get stockAllWarehouses => 'Alle Lager';

  @override
  String get stockAssignedTo => 'Zugeordnet an';

  @override
  String get stockAvailable => 'Verfügbar';

  @override
  String get stockBarcode => 'Barcode';

  @override
  String get stockBelowReorder => 'Unter Meldebestand';

  @override
  String get stockChangeBy => 'Ändern um (+/−)';

  @override
  String get stockCounts => 'Inventuren';

  @override
  String stockQuarantinedQty(String quantity) {
    return '$quantity in Quarantäne oder gesperrt';
  }

  @override
  String stockExpiredQty(String quantity) {
    return '$quantity abgelaufen';
  }

  @override
  String get stockExpiry => 'Verfallsdatum';

  @override
  String get stockFrom => 'Von';

  @override
  String get stockInVans => 'In Fahrzeugen';

  @override
  String get stockInvalidNumbers =>
      'Kosten, Bestandsgrenzen und Lieferzeit müssen Zahlen sein.';

  @override
  String get stockIssue => 'Warenausgang';

  @override
  String get stockKindVan => 'Servicefahrzeug';

  @override
  String get stockKindWarehouse => 'Lager';

  @override
  String get stockLeadTime => 'Lieferzeit (Tage)';

  @override
  String get stockLocation => 'Lagerplatz';

  @override
  String get stockLocations => 'Bestand je Lagerplatz';

  @override
  String get stockLot => 'Charge';

  @override
  String get stockLotNumber => 'Chargennummer';

  @override
  String get stockLotTrackingHelp => 'Chargen';

  @override
  String get stockMoves => 'Bewegungen';

  @override
  String get stockNewLocation => 'Neuer Lagerplatz';

  @override
  String get stockNewLot => 'Neue Charge';

  @override
  String get stockNewQuantity => 'Neue Menge';

  @override
  String get stockNewVan => 'Neues Servicefahrzeug';

  @override
  String get stockNewWarehouse => 'Neues Lager';

  @override
  String get stockNoMoves => 'Noch keine Bewegungen';

  @override
  String get stockNoLocationsHint =>
      'Noch keine Lagerorte. Ein Administrator legt unter Lager > Lager und Fahrzeuge ein Lager und einen Lagerort an.';

  @override
  String get stockNoWarehouses =>
      'Noch keine Lager. Ein Administrator legt sie hier an.';

  @override
  String get stockNote => 'Bemerkung';

  @override
  String get stockNothingInStock => 'Kein Bestand';

  @override
  String get stockOnHand => 'Bestand';

  @override
  String get stockOnlyInStock => 'Nur auf Lager';

  @override
  String get stockProductQuantityRequired =>
      'Wählen Sie einen Artikel und geben Sie eine Menge ein.';

  @override
  String get stockReasonConsumption => 'Verbrauch';

  @override
  String get stockReasonCorrection => 'Korrektur';

  @override
  String get stockReasonCount => 'Inventur';

  @override
  String get stockReasonManualReceipt => 'Manueller Wareneingang';

  @override
  String get stockReasonProductionOutput => 'Produktionsausgang';

  @override
  String get stockReasonPurchaseReceipt => 'Wareneingang Bestellung';

  @override
  String get stockReasonRepairUse => 'Bei Reparatur verbraucht';

  @override
  String get stockReasonReturn => 'Kundenretoure';

  @override
  String get stockReasonReversal => 'Stornierung';

  @override
  String get stockReasonScrap => 'Ausschuss';

  @override
  String get stockReasonShipment => 'Lieferung';

  @override
  String get stockReasonVanReplenishment => 'Fahrzeug auffüllen';

  @override
  String get stockReceive => 'Wareneingang';

  @override
  String get stockReorderMax => 'Höchstbestand';

  @override
  String get stockReorderMin => 'Mindestbestand';

  @override
  String get stockReservations => 'Für Aufträge reserviert';

  @override
  String get stockReserved => 'Reserviert';

  @override
  String get stockReverse => 'Stornieren';

  @override
  String get stockReverseAnyway => 'Trotzdem stornieren';

  @override
  String get stockReverseTitle => 'Diese Bewegung stornieren';

  @override
  String get stockReversed => 'storniert';

  @override
  String stockShortBy(String quantity) {
    return 'Es fehlen $quantity';
  }

  @override
  String get stockStandardCost => 'Standardkosten';

  @override
  String get stockStateAvailable => 'Auf Lager';

  @override
  String get stockStateNotStocked => 'Kein Lagerartikel';

  @override
  String get stockStatePartial => 'Teilweise auf Lager';

  @override
  String get stockStateReserved => 'Reserviert';

  @override
  String get stockStateShort => 'Nicht auf Lager';

  @override
  String get stockTitle => 'Lager';

  @override
  String get stockTo => 'Nach';

  @override
  String get stockTrackingLot => 'Charge';

  @override
  String get stockTransfer => 'Umlagern';

  @override
  String get stockWarehouse => 'Lager';

  @override
  String get stockWarehouses => 'Lager und Fahrzeuge';

  @override
  String get street => 'Straße';

  @override
  String get streetAddress => 'Straße und Nr.';

  @override
  String structureRevision(int revision) {
    return 'Struktur (Revision $revision)';
  }

  @override
  String get subassembly => 'Baugruppe';

  @override
  String get subject => 'Betreff';

  @override
  String get subjectContains => 'Betreff enthält';

  @override
  String get subjectOptional => 'Betreff (optional)';

  @override
  String suggested(String value) {
    return 'Vorschlag: $value';
  }

  @override
  String get tag => 'Tag';

  @override
  String get suspendContract => 'Aussetzen';

  @override
  String get tags => 'Tags';

  @override
  String get takePhoto => 'Foto aufnehmen';

  @override
  String get tasks => 'Aufgaben';

  @override
  String tasksProgress(String done, String total) {
    return '$done von $total erledigt';
  }

  @override
  String get team => 'Team';

  @override
  String get teamLead => 'Teamleiter';

  @override
  String get teamMembers => 'Mitglieder';

  @override
  String get teamName => 'Teamname';

  @override
  String get teams => 'Teams';

  @override
  String get technicians => 'Techniker';

  @override
  String get text => 'Text';

  @override
  String get ticket => 'Ticket';

  @override
  String get ticketClosed => 'Geschlossen';

  @override
  String get ticketDetails => 'Ticketdetails';

  @override
  String get ticketInProgress => 'In Bearbeitung';

  @override
  String get ticketMerged => 'Tickets zusammengeführt';

  @override
  String get ticketOpened => 'Ticket erstellt';

  @override
  String ticketSplit(String number) {
    return 'Ticket $number erstellt';
  }

  @override
  String get ticketStatusClosed => 'geschlossen';

  @override
  String get ticketStatusNew => 'neu';

  @override
  String get ticketStatusOpen => 'offen';

  @override
  String get ticketStatusPendingCustomer => 'wartet auf Kunden';

  @override
  String get ticketStatusPendingInternal => 'wartet auf Kollegen';

  @override
  String get ticketVolume => 'Erstellte und geschlossene Tickets';

  @override
  String get ticketWaitingForYou => 'Wartet auf Ihre Antwort';

  @override
  String get tickets => 'Tickets';

  @override
  String get timeLogged => 'Erfasste Zeit';

  @override
  String get timeNote => 'Notiz';

  @override
  String timeTotal(String total, String billable) {
    return 'Gesamt $total, abrechenbar $billable';
  }

  @override
  String timeTotals(String work, String travel) {
    return 'Arbeit $work · Fahrt $travel';
  }

  @override
  String get timeTracking => 'Zeiterfassung';

  @override
  String get timeZone => 'Zeitzone';

  @override
  String get title => 'Titel';

  @override
  String get titleCustomerValueRequired =>
      'Titel, Kunde und ein gültiger Wert sind erforderlich.';

  @override
  String get titleMr => 'Herr';

  @override
  String get titleMs => 'Frau';

  @override
  String get titleNone => 'Nicht angegeben';

  @override
  String get to => 'An';

  @override
  String get topCategories => 'Häufigste Kategorien';

  @override
  String get topTags => 'Häufigste Tags';

  @override
  String get total => 'Gesamt';

  @override
  String productsTotalChange(String from, String to, String difference) {
    return 'Produkte ohne Versand und MwSt.: $from → $to ($difference)';
  }

  @override
  String get totalExclVat => 'Summe netto';

  @override
  String get totalInclVat => 'Gesamtbetrag brutto';

  @override
  String get totalsToBuyOrMake => 'Summen zu kaufen oder zu fertigen';

  @override
  String get tracking => 'Rückverfolgung';

  @override
  String get twoLetters => '2 Buchstaben';

  @override
  String get type => 'Typ';

  @override
  String get unassigned => 'Nicht zugewiesen';

  @override
  String get unchanged => 'Unverändert';

  @override
  String get unit => 'Einheit';

  @override
  String get unitPrice => 'Einzelpreis';

  @override
  String get unitPriceExclVat => 'Einzelpreis (netto)';

  @override
  String get unknownCaller => 'Unbekannter Anrufer';

  @override
  String get until => 'Bis';

  @override
  String get upcomingVisits => 'Anstehende Besuche';

  @override
  String get updateToCurrentPrices => 'Auf aktuelle Preise aktualisieren';

  @override
  String get updated => 'Aktualisiert';

  @override
  String get uploadingFile => 'Wird hochgeladen…';

  @override
  String get uploadingPhotos => 'Hochladen…';

  @override
  String get useAnotherPriceListDate => 'Anderes Preislistendatum verwenden';

  @override
  String get validFrom => 'Gültig ab';

  @override
  String validFromDate(String date) {
    return 'Gültig ab $date';
  }

  @override
  String validUntil(String date) {
    return 'gültig bis $date';
  }

  @override
  String get value => 'Wert';

  @override
  String get vat => 'MwSt.';

  @override
  String get vatNumber => 'USt-IdNr.';

  @override
  String vatOn(String rate, String base) {
    return 'MwSt. $rate % auf $base';
  }

  @override
  String get vatPercent => 'MwSt. %';

  @override
  String get viaPortal => 'Über das Kundenportal';

  @override
  String get visitTemplates => 'Besuche';

  @override
  String get visitTitleRequired => 'Jeder Besuch braucht einen Titel';

  @override
  String get warranty => 'Garantie';

  @override
  String get warrantyExpired => 'Garantie abgelaufen';

  @override
  String get warrantyIn => 'In Garantie';

  @override
  String get warrantyOut => 'Außerhalb der Garantie';

  @override
  String get warrantyUnknown => 'Unbekannt';

  @override
  String get weekdayFriday => 'Freitag';

  @override
  String get weekdayMonday => 'Montag';

  @override
  String get weekdaySaturday => 'Samstag';

  @override
  String get weekdaySunday => 'Sonntag';

  @override
  String get weekdayThursday => 'Donnerstag';

  @override
  String get weekdayTuesday => 'Dienstag';

  @override
  String get weekdayWednesday => 'Mittwoch';

  @override
  String warrantyUntilDate(String date) {
    return 'bis $date';
  }

  @override
  String get warrantyUntilLabel => 'Garantie bis';

  @override
  String weighted(String amount) {
    return 'gewichtet $amount';
  }

  @override
  String get whatWasAsked => 'Was wurde gefragt?';

  @override
  String get whoIsCalling => 'Wer ruft an?';

  @override
  String get won => 'Gewonnen';

  @override
  String get workFrom => 'Von';

  @override
  String get workKindTravel => 'Fahrt';

  @override
  String get workKindWork => 'Arbeit';

  @override
  String get workLogs => 'Erfasste Zeit';

  @override
  String get workUntil => 'Bis';

  @override
  String writeIn(String language) {
    return 'Auf $language schreiben';
  }

  @override
  String get yes => 'Ja';

  @override
  String get yourMessage => 'Ihre Nachricht';

  @override
  String get yourReference => 'Ihre Referenz (RMA oder Bestellung)';

  @override
  String get zone => 'Zone';

  @override
  String zoneAndRebate(String zone, String percent) {
    return 'Zone $zone · allgemeiner Rabatt $percent %';
  }

  @override
  String get zonesNoneAll => 'Zonen (keine Auswahl = alle)';

  @override
  String get kbTitle => 'Wissensdatenbank';

  @override
  String get kbNewArticle => 'Neuer Artikel';

  @override
  String get kbSearchHint => 'Artikel suchen';

  @override
  String get kbAllCategories => 'Alle Kategorien';

  @override
  String get kbAllStatuses => 'Alle Status';

  @override
  String get kbAllAudiences => 'Alle Zielgruppen';

  @override
  String get kbManageCategories => 'Kategorien';

  @override
  String get kbStatusPublished => 'Veröffentlicht';

  @override
  String get kbStatusArchived => 'Archiviert';

  @override
  String get kbAudience => 'Zielgruppe';

  @override
  String get kbAudienceInternal => 'Intern (nur Mitarbeiter)';

  @override
  String get kbAudiencePortal => 'Kundenportal';

  @override
  String get kbAudiencePublic => 'Öffentlich';

  @override
  String get kbArticleTitle => 'Titel';

  @override
  String get kbSummary => 'Zusammenfassung';

  @override
  String get kbBody => 'Text (Markdown)';

  @override
  String get kbPreview => 'Vorschau';

  @override
  String get kbWriteTab => 'Schreiben';

  @override
  String get kbMarkdownHelp =>
      'Verwenden Sie # für Überschriften, **fett**, *kursiv*, - für Listen, [Text](https://…) für Links und ![Beschreibung](image:ID) für Bilder.';

  @override
  String get kbTagsLabel => 'Tags (durch Komma getrennt)';

  @override
  String get kbRelated => 'Verwandte Artikel';

  @override
  String get kbAddRelated => 'Verwandten Artikel hinzufügen';

  @override
  String get kbImages => 'Bilder';

  @override
  String get kbUploadImage => 'Bild hochladen';

  @override
  String get kbInsertImage => 'In Text einfügen';

  @override
  String get kbPublish => 'Veröffentlichen';

  @override
  String get kbUnpublish => 'Zurückziehen';

  @override
  String get kbArchive => 'Archivieren';

  @override
  String get kbHistory => 'Versionsverlauf';

  @override
  String kbVersionLine(int version, String name, String date) {
    return 'Version $version · $name · $date';
  }

  @override
  String get kbRestore => 'Diese Version wiederherstellen';

  @override
  String kbRestoredFrom(int version) {
    return 'wiederhergestellt aus Version $version';
  }

  @override
  String kbFeedback(int yes, int no) {
    return '$yes fanden dies hilfreich, $no nicht';
  }

  @override
  String kbViews(int count) {
    return '$count Aufrufe';
  }

  @override
  String get kbNoArticles => 'Keine Artikel gefunden.';

  @override
  String kbAppLanguage(String language) {
    return '$language (App-Sprache)';
  }

  @override
  String get kbNoCategory => 'Keine Kategorie';

  @override
  String get kbMainCategory => 'Hauptkategorie';

  @override
  String get kbSortOrder => 'Reihenfolge';

  @override
  String get kbNewCategory => 'Neue Kategorie';

  @override
  String get kbCategoryNames => 'Name je Sprache';

  @override
  String get kbDelete => 'Löschen';

  @override
  String get kbSuggestedArticles => 'Vorgeschlagene Artikel';

  @override
  String get kbNoSuggestions => 'Keine passenden Artikel.';

  @override
  String get kbInsertText => 'Text einfügen';

  @override
  String get kbInsertLink => 'Link einfügen';

  @override
  String get kbInsertArticle => 'Artikel einfügen';

  @override
  String get kbNoPortalLink =>
      'Dieser Artikel ist intern: nur der Text kann eingefügt werden.';

  @override
  String get kbHelp => 'Hilfe';

  @override
  String get kbHelpHeading => 'Wie können wir helfen?';

  @override
  String get kbHelpSearch => 'Hilfeartikel durchsuchen';

  @override
  String get kbHelpEmpty =>
      'Keine Artikel gefunden. Sie können stattdessen ein Ticket eröffnen.';

  @override
  String get kbWasHelpful => 'War dieser Artikel hilfreich?';

  @override
  String get kbYes => 'Ja';

  @override
  String get kbNo => 'Nein';

  @override
  String get kbThanks => 'Vielen Dank für Ihr Feedback.';

  @override
  String get kbStillNeedHelp =>
      'Brauchen Sie noch Hilfe? Eröffnen Sie ein Ticket.';

  @override
  String get kbRelatedReading => 'Verwandte Artikel';

  @override
  String get kbDeflectionTitle =>
      'Diese Artikel beantworten Ihre Frage vielleicht schon';

  @override
  String kbShownIn(String language) {
    return 'In Ihrer Sprache nicht verfügbar; angezeigt auf $language.';
  }

  @override
  String kbUpdatedOn(String date) {
    return 'Aktualisiert am $date';
  }

  @override
  String offlineWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Änderungen warten auf die Synchronisierung',
      one: '1 Änderung wartet auf die Synchronisierung',
    );
    return '$_temp0';
  }

  @override
  String offlineFailedCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count brauchen Ihre Aufmerksamkeit',
      one: '1 braucht Ihre Aufmerksamkeit',
    );
    return '$_temp0';
  }

  @override
  String get offlineQueueTitle =>
      'Änderungen, die auf die Synchronisierung warten';

  @override
  String get offlineSyncNow => 'Jetzt synchronisieren';

  @override
  String get offlineRetry => 'Erneut versuchen';

  @override
  String get offlineDiscard => 'Verwerfen';

  @override
  String get offlineDiscardQuestion =>
      'Diese Änderung verwerfen? Sie wird nicht an den Server gesendet.';

  @override
  String get offlineAllSynced => 'Alles ist synchronisiert.';

  @override
  String offlineAttempts(int count) {
    return 'Versuche: $count';
  }

  @override
  String offlineLastError(String message) {
    return 'Letzter Fehler: $message';
  }

  @override
  String get offlineRejected =>
      'Der Server hat diese Änderung abgelehnt. Der Auftrag wurde möglicherweise inzwischen neu zugewiesen, storniert oder geändert.';

  @override
  String offlineDataFrom(String time) {
    return 'Offline: Daten von $time';
  }

  @override
  String get offlinePendingSync => 'Wartet auf Synchronisierung';

  @override
  String get offlineQueuedMessage =>
      'Keine Verbindung: auf diesem Gerät gespeichert, wird gesendet, sobald Sie wieder online sind.';

  @override
  String offlinePhotosWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Fotos warten auf das Hochladen',
      one: '1 Foto wartet auf das Hochladen',
    );
    return '$_temp0';
  }

  @override
  String get offlineTooLarge =>
      'Zu groß, um offline gespeichert zu werden. Bitte verbinden Sie sich, um es zu senden.';

  @override
  String get offlineReload => 'Neu laden';

  @override
  String get offlineOpStart => 'Auftrag starten';

  @override
  String get offlineOpTaskDone => 'Aufgabe abgehakt';

  @override
  String get offlineOpTaskUndone => 'Aufgabe abgewählt';

  @override
  String get offlineOpTaskAdd => 'Neue Aufgabe';

  @override
  String get offlineOpWorkLog => 'Zeiteintrag';

  @override
  String get offlineOpPart => 'Verwendetes Teil';

  @override
  String get offlineOpComplete => 'Auftrag abschließen';

  @override
  String get offlineOpDecline => 'Kunde verweigert die Unterschrift';

  @override
  String get offlineOpSignature => 'Unterschrift des Kunden';

  @override
  String get offlineOpPhoto => 'Foto';

  @override
  String get collabEscalate => 'Eskalieren';

  @override
  String get collabEscalateTitle => 'Ticket eskalieren';

  @override
  String get collabDelegate => 'Übergeben';

  @override
  String get collabDelegateTitle => 'Ticket übergeben';

  @override
  String get collabEscalateTo => 'Eskalieren an';

  @override
  String get collabNoTarget => 'Teamleiter des Ticket-Teams';

  @override
  String get collabPerson => 'Kollege';

  @override
  String get collabTeam => 'Team';

  @override
  String get collabHandOverTo => 'Neuer Verantwortlicher';

  @override
  String get collabReasonRequired => 'Grund (erforderlich)';

  @override
  String get collabRaisePriority => 'Priorität um eine Stufe erhöhen';

  @override
  String get collabCommentOptional =>
      'Kommentar für den neuen Verantwortlichen (optional)';

  @override
  String get collabInternalHint => 'Intern: wird nie an den Kunden gesendet.';

  @override
  String get collabEscalated => 'Ticket eskaliert';

  @override
  String get collabHandedOver => 'Ticket übergeben';

  @override
  String get collabEscalatedBadge => 'Eskaliert';

  @override
  String collabEscalatedBy(String name) {
    return 'Eskaliert von $name';
  }

  @override
  String get collabWatch => 'Beobachten';

  @override
  String get collabUnwatch => 'Nicht mehr beobachten';

  @override
  String get collabWatchers => 'Beobachter';

  @override
  String get collabNoWatchers => 'Niemand beobachtet dieses Ticket';

  @override
  String get collabAddWatcher => 'Beobachter hinzufügen';

  @override
  String get collabActivity => 'Aktivität';

  @override
  String get collabNoActivity => 'Noch keine Aktivität';

  @override
  String collabSeenBy(String readers) {
    return 'Gesehen von $readers';
  }

  @override
  String get collabFilterUnread => 'Ungelesen';

  @override
  String get collabFilterWatching => 'Beobachtet';

  @override
  String get collabFilterEscalated => 'Eskaliert';

  @override
  String get collabUnreadTooltip => 'Ungelesen';

  @override
  String collabReplying(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names antworten gerade',
      one: '$names antwortet gerade',
    );
    return '$_temp0 — vor dem Senden abstimmen';
  }

  @override
  String collabViewing(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names sehen sich dieses Ticket an',
      one: '$names sieht sich dieses Ticket an',
    );
    return '$_temp0';
  }

  @override
  String collabConfirmSend(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names antworten gerade auf dieses Ticket.',
      one: '$names antwortet gerade auf dieses Ticket.',
    );
    return '$_temp0 Trotzdem senden?';
  }

  @override
  String get collabSendAnyway => 'Trotzdem senden';

  @override
  String get collabSystem => 'System';

  @override
  String collabEventCreated(String actor) {
    return '$actor hat das Ticket angelegt';
  }

  @override
  String collabEventAssignedOwner(String actor, String owner) {
    return '$actor hat das Ticket $owner zugewiesen';
  }

  @override
  String collabEventOwnerCleared(String actor) {
    return '$actor hat den Verantwortlichen entfernt';
  }

  @override
  String collabEventTeam(String actor, String team) {
    return '$actor hat das Ticket in das Team $team verschoben';
  }

  @override
  String collabEventTeamCleared(String actor) {
    return '$actor hat das Team entfernt';
  }

  @override
  String collabEventDelegated(String actor, String owner) {
    return '$actor hat das Ticket an $owner übergeben';
  }

  @override
  String collabEventEscalated(String actor) {
    return '$actor hat das Ticket eskaliert';
  }

  @override
  String collabEventStatus(String actor, String before, String after) {
    return '$actor hat den Status von $before auf $after geändert';
  }

  @override
  String collabEventPriority(String actor, String before, String after) {
    return '$actor hat die Priorität von $before auf $after geändert';
  }

  @override
  String collabEventMergedInto(String actor, String number) {
    return '$actor hat dieses Ticket mit $number zusammengeführt';
  }

  @override
  String collabEventMergedFrom(String actor, String number) {
    return '$actor hat $number in dieses Ticket zusammengeführt';
  }

  @override
  String collabEventTagAdded(String actor, String tag) {
    return '$actor hat das Tag $tag hinzugefügt';
  }

  @override
  String collabEventTagRemoved(String actor, String tag) {
    return '$actor hat das Tag $tag entfernt';
  }

  @override
  String collabMsgCustomer(String actor) {
    return '$actor (Kunde) schrieb';
  }

  @override
  String collabMsgReply(String actor) {
    return '$actor hat dem Kunden geantwortet';
  }

  @override
  String collabMsgNote(String actor) {
    return '$actor hat eine interne Notiz hinzugefügt';
  }

  @override
  String collabMsgCall(String actor) {
    return '$actor hat ein Telefonat erfasst';
  }

  @override
  String get planningTitle => 'Planung';

  @override
  String get planningDay => 'Tag';

  @override
  String get planningWeek => 'Woche';

  @override
  String get planningToday => 'Heute';

  @override
  String get planningPrevious => 'Zurück';

  @override
  String get planningNext => 'Weiter';

  @override
  String get planningBacklog => 'Zu planen';

  @override
  String get planningBacklogEmpty => 'Nichts mehr zu planen.';

  @override
  String get planningSkillFilter => 'Fähigkeit';

  @override
  String get planningAllSkills => 'Alle Fähigkeiten';

  @override
  String get planningNoTechnicians =>
      'Keine Techniker vorhanden. Weisen Sie Benutzern die Rolle Techniker zu.';

  @override
  String get planningPlan => 'Planen';

  @override
  String planningScheduleJob(String number) {
    return '$number planen';
  }

  @override
  String get planningSuggestions => 'Vorschläge';

  @override
  String get planningShowSuggestions => 'Vorschläge anzeigen';

  @override
  String get planningNoSuggestions =>
      'Kein freier Termin in den nächsten zwei Wochen gefunden.';

  @override
  String planningMissingSkills(int count) {
    return '$count Fähigkeit(en) fehlen';
  }

  @override
  String get planningRequiredSkills => 'Erforderliche Fähigkeiten';

  @override
  String get planningChecking => 'Prüfen…';

  @override
  String get planningNoConflicts => 'Keine Konflikte.';

  @override
  String get planningConfirmTitle => 'Trotz Konflikten planen?';

  @override
  String get planningConfirmBody => 'Diese Planung enthält Fehler:';

  @override
  String get planningScheduleAnyway => 'Trotzdem planen';

  @override
  String get planningScheduled => 'Auftrag geplant.';

  @override
  String planningConflictDoubleBooked(String name) {
    return '$name hat zu dieser Zeit einen anderen Auftrag (inklusive Fahrzeit).';
  }

  @override
  String planningConflictOutsideHours(String name) {
    return '$name liegt außerhalb der Arbeitszeit.';
  }

  @override
  String planningConflictOnAbsence(String name) {
    return '$name ist abwesend.';
  }

  @override
  String planningConflictMissingSkill(String name, String skill) {
    return '$name fehlt die Fähigkeit $skill.';
  }

  @override
  String get planningConflictCrossesDays =>
      'Der Auftrag geht über Mitternacht hinaus.';

  @override
  String get planningAbsenceVacation => 'Urlaub';

  @override
  String get planningAbsenceSick => 'Krank';

  @override
  String get planningAbsenceTraining => 'Schulung';

  @override
  String get planningAbsenceOther => 'Andere Abwesenheit';

  @override
  String get planningAgendaEmpty => 'Nichts geplant.';

  @override
  String get planningSettingsTitle => 'Planungseinstellungen';

  @override
  String get planningAbsences => 'Abwesenheiten';

  @override
  String get planningHours => 'Arbeitszeiten';

  @override
  String get planningSkills => 'Fähigkeiten';

  @override
  String get planningGeneral => 'Allgemein';

  @override
  String get planningAddAbsence => 'Abwesenheit hinzufügen';

  @override
  String get planningNoAbsences => 'Keine Abwesenheiten erfasst.';

  @override
  String get planningTechnician => 'Techniker';

  @override
  String get planningKind => 'Art';

  @override
  String get planningDefaultHours => 'Standard des Unternehmens';

  @override
  String get planningUsesDefault =>
      'Keine eigenen Zeiten: Es gilt der Standard des Unternehmens.';

  @override
  String get planningAddBlock => 'Zeitblock hinzufügen';

  @override
  String get planningAddSkill => 'Fähigkeit hinzufügen';

  @override
  String get planningTechnicianSkills => 'Fähigkeiten je Techniker';

  @override
  String planningSkillLevel(int n) {
    return 'Stufe $n';
  }

  @override
  String get planningTravelBuffer => 'Fahrzeit zwischen Aufträgen (Minuten)';

  @override
  String get planningTravelBufferHelp =>
      'Wird zwischen zwei Aufträgen eines Technikers am selben Tag freigehalten.';

  @override
  String get planningDefaultJobMinutes =>
      'Standarddauer eines Auftrags (Minuten)';

  @override
  String get planningTimezone => 'Zeitzone';

  @override
  String get adminTitle => 'Verwaltung';

  @override
  String get adminUsers => 'Benutzer';

  @override
  String get adminModules => 'Module';

  @override
  String get newUser => 'Neuer Benutzer';

  @override
  String get editUser => 'Benutzer bearbeiten';

  @override
  String get userDisabledModules => 'Deaktivierte Module';

  @override
  String get userNotSignedIn => 'Noch nicht angemeldet';

  @override
  String get userResendInvitation => 'Einladung erneut senden';

  @override
  String get userInvitationSent => 'Einladung gesendet';

  @override
  String get userCreated => 'Benutzer hinzugefügt';

  @override
  String get userFilterAll => 'Alle Mitglieder';

  @override
  String get userFilterActive => 'Aktive Mitglieder';

  @override
  String get userFilterInactive => 'Deaktivierte Mitglieder';

  @override
  String get userActiveHelp =>
      'Ein deaktiviertes Mitglied kann sich nicht mehr bei dieser Firma anmelden.';

  @override
  String get userCannotDeactivateSelf =>
      'Sie können sich nicht selbst deaktivieren.';

  @override
  String get userCannotDropOwnAdmin =>
      'Sie können Ihre eigene Administratorrolle nicht entfernen.';

  @override
  String userRolePermissions(int count) {
    return '$count Berechtigungen';
  }

  @override
  String get userModulesHelp =>
      'Schalten Sie Module für diese Person aus. Von der Firma deaktivierte Module können hier nicht wieder eingeschaltet werden.';

  @override
  String get userModuleCompanyOff => 'Für die ganze Firma ausgeschaltet';

  @override
  String moduleRequires(String modules) {
    return 'Benötigt $modules';
  }

  @override
  String get modulesIntro =>
      'Schalten Sie die Module aus, die diese Firma nicht nutzt. Sie verschwinden für die Benutzer und der Server lehnt ihre Anfragen ab.';

  @override
  String get modulesSaved => 'Module gespeichert';

  @override
  String moduleAlsoRequires(String modules) {
    return 'Benötigt auch $modules';
  }

  @override
  String moduleAlsoSwitchedOff(String modules) {
    return 'Schaltet auch aus: $modules';
  }

  @override
  String moduleAlsoSwitchedOn(String modules) {
    return 'Schaltet auch ein: $modules';
  }

  @override
  String moduleExpand(String module) {
    return '$module aufklappen';
  }

  @override
  String moduleCollapse(String module) {
    return '$module zuklappen';
  }

  @override
  String get moduleOn => 'An';

  @override
  String get moduleOff => 'Aus';

  @override
  String moduleLevel(int level) {
    return 'Ebene $level';
  }

  @override
  String get userRoleAdmin => 'Administrator';

  @override
  String get userRoleSalesManager => 'Vertriebsleiter';

  @override
  String get userRoleSales => 'Vertrieb';

  @override
  String get userRoleSupport => 'Support';

  @override
  String get userRoleProduction => 'Produktion';

  @override
  String get userRoleWarehouse => 'Lager';

  @override
  String get userRoleProductManager => 'Produktmanager';

  @override
  String get userRoleWorkshop => 'Werkstatt';

  @override
  String get userRoleTechnician => 'Techniker';

  @override
  String get userRoleDispatcher => 'Disponent';

  @override
  String get userRoleLogistics => 'Logistik';

  @override
  String get userRoleViewer => 'Leser';

  @override
  String get moduleCustomers => 'Kunden';

  @override
  String get moduleProducts => 'Produkte';

  @override
  String get moduleSales => 'Vertrieb';

  @override
  String get moduleEngineering => 'Engineering';

  @override
  String get moduleInventory => 'Lagerbestand';

  @override
  String get moduleHelpdesk => 'Helpdesk';

  @override
  String get moduleKb => 'Wissensdatenbank';

  @override
  String get moduleRepairs => 'Reparaturen';

  @override
  String get moduleField => 'Außendienst';

  @override
  String get purpose => 'Verwendungszweck';

  @override
  String get purposeInstallation => 'Installation';

  @override
  String get purposeStock => 'Lager';

  @override
  String get deliveryCountry => 'Lieferland';

  @override
  String deliveryCountryDefault(String country) {
    return 'Standard: $country';
  }

  @override
  String get deliveryCountryInvalid =>
      'Geben Sie einen zweistelligen Ländercode ein, zum Beispiel BE.';

  @override
  String get shippingNotRequired => 'nicht erforderlich';

  @override
  String get shippingPending => 'ausstehend';

  @override
  String get shippingQuoted => 'angeboten';

  @override
  String get shippingRequested => 'angefragt';

  @override
  String get shippingPendingBanner =>
      'Warten auf ein Versandangebot der Logistik. Das Angebot kann erst versendet werden, wenn die Kosten erfasst sind.';

  @override
  String get shippingQuotedBanner =>
      'Die Versandkosten wurden angeboten und stehen als Versandposition im Angebot.';

  @override
  String get shippingLineNote => 'Von der Logistik hinzugefügt';

  @override
  String get sendAnyway => 'Trotzdem senden';

  @override
  String sendAnywayHelp(String message) {
    return '$message\n\nAls Logistik dürfen Sie das Angebot ohne Versandkosten senden. Trotzdem senden?';
  }

  @override
  String get shippingRequests => 'Versandanfragen';

  @override
  String get shippingQueue => 'Offen und angefragt';

  @override
  String get markAsRequested => 'Als angefragt markieren';

  @override
  String get enterQuote => 'Angebot erfassen';

  @override
  String get carrier => 'Spediteur';

  @override
  String get amount => 'Betrag';

  @override
  String get currency => 'Währung';

  @override
  String get quotedAmount => 'Angebotener Betrag';

  @override
  String get requestedAt => 'Angefragt am';

  @override
  String get amountRequired => 'Geben Sie einen gültigen Betrag ein.';

  @override
  String get carrierRequired => 'Geben Sie den Spediteur an.';

  @override
  String get packagingCategory => 'Verpackungskategorie';

  @override
  String get packagingCategories => 'Verpackungskategorien';

  @override
  String get newPackagingCategory => 'Neue Verpackungskategorie';

  @override
  String get requiresShippingQuote => 'Erfordert ein Versandangebot';

  @override
  String get lengthMm => 'Länge (mm)';

  @override
  String get widthMm => 'Breite (mm)';

  @override
  String get heightMm => 'Höhe (mm)';

  @override
  String get weightG => 'Gewicht (g)';

  @override
  String get dimensions => 'Abmessungen';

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
      'Abmessungen und Gewicht müssen positive ganze Zahlen sein oder leer.';

  @override
  String get powerTab => 'Stromversorgung';

  @override
  String get powerNotElectrical =>
      'Es sind keine Versorgungen angegeben: Das ist kein elektrisches Produkt und wird nie mit einem Stromnetz abgeglichen.';

  @override
  String get powerAddSupply => 'Versorgung hinzufügen';

  @override
  String get currentType => 'Stromart';

  @override
  String get currentAc => 'AC';

  @override
  String get currentDc => 'DC';

  @override
  String get voltageV => 'Spannung (V)';

  @override
  String get phases => 'Phasen';

  @override
  String get frequencyHz => 'Frequenz (Hz)';

  @override
  String get frequencyBoth => '50 und 60 Hz';

  @override
  String get tolerancePct => 'Toleranz (%)';

  @override
  String get powerVoltageInvalid =>
      'Geben Sie die Spannung als positive ganze Zahl ein.';

  @override
  String get powerToleranceInvalid =>
      'Die Toleranz muss eine ganze Zahl von 0 bis 50 sein.';

  @override
  String get powerSupplyDuplicate =>
      'Dieselbe Versorgung ist doppelt aufgeführt.';

  @override
  String get powerCheckTitle => 'Netzverträglichkeit prüfen';

  @override
  String get powerCheckHelp =>
      'Gleicht die gespeicherten Versorgungen mit den Stromnetzen eines Landes ab.';

  @override
  String get powerGrid => 'Stromnetz';

  @override
  String get powerAnyGrid => 'Jedes Netz in diesem Land';

  @override
  String get powerCheck => 'Prüfen';

  @override
  String powerResultCompatible(String country) {
    return 'Verträglich mit dem Stromnetz von $country.';
  }

  @override
  String powerResultIncompatible(
    String country,
    String supported,
    String available,
  ) {
    return 'Passt nicht zum Netz von $country. Unterstützt: $supported. Dort verfügbar: $available.';
  }

  @override
  String get powerResultExternal =>
      'Läuft nur mit Gleichstrom und braucht ein externes Netzteil; es wird nicht gegen das Netz geprüft.';

  @override
  String get powerResultNotApplicable =>
      'Kein elektrisches Produkt; es gibt nichts zu prüfen.';

  @override
  String powerResultUnknown(String country) {
    return 'Für $country liegen keine Netzdaten vor; die Verträglichkeit kann nicht geprüft werden.';
  }

  @override
  String get powerStatusCompatible => 'Verträglich';

  @override
  String get powerStatusIncompatible => 'Nicht verträglich';

  @override
  String get powerStatusExternal => 'Externes Netzteil nötig';

  @override
  String get powerStatusNotApplicable => 'Nicht zutreffend';

  @override
  String get powerStatusUnknown => 'Netz unbekannt';

  @override
  String get relatedTab => 'Verwandt';

  @override
  String get relationRules => 'Regeln';

  @override
  String get relationSuggestions => 'Vorschläge';

  @override
  String get relationNoRules => 'Für dieses Produkt gelten keine Regeln.';

  @override
  String get relationNoSuggestions => 'Noch keine Vorschläge.';

  @override
  String get relationKindCompatible => 'Kompatibel';

  @override
  String get relationKindIncompatible => 'Inkompatibel';

  @override
  String get relationKindSuggested => 'Empfohlen';

  @override
  String get relationAddRule => 'Regel hinzufügen';

  @override
  String get relationEdit => 'Beziehung bearbeiten';

  @override
  String get relationsTitle => 'Produktbeziehungen';

  @override
  String get newRelation => 'Neue Beziehung';

  @override
  String get relationKindLabel => 'Art';

  @override
  String get relationSideA => 'Erste Seite';

  @override
  String get relationSideB => 'Zweite Seite';

  @override
  String get relationBidirectional => 'Gilt in beide Richtungen';

  @override
  String get relationStrength => 'Stärke (1-100)';

  @override
  String get relationStrengthHelp =>
      'Wird nur von Empfehlungsregeln verwendet.';

  @override
  String get relationNeedSides =>
      'Wählen Sie auf beiden Seiten ein Produkt oder eine Familie.';

  @override
  String get relationStrengthInvalid =>
      'Die Stärke muss eine ganze Zahl von 1 bis 100 sein.';

  @override
  String get relationsEmpty => 'Keine Beziehungen.';

  @override
  String relationFamilyValue(String code) {
    return 'Familie $code';
  }

  @override
  String get suggestionReasonRule => 'Regel';

  @override
  String get suggestionReasonOften => 'Oft zusammen gekauft';

  @override
  String suggestionStrength(int n) {
    return 'Stärke $n';
  }

  @override
  String suggestionConfidence(int pct) {
    return 'Konfidenz $pct %';
  }

  @override
  String suggestionBecause(String code) {
    return 'Wegen $code';
  }

  @override
  String get powerGridsTitle => 'Stromnetze';

  @override
  String get newPowerGrid => 'Neues Stromnetz';

  @override
  String get powerGridInvalid =>
      'Geben Sie einen zweistelligen Ländercode, eine Spannung, 1 oder 3 Phasen und 50 oder 60 Hz an.';

  @override
  String get warningKindPowerGrid => 'Stromnetz';

  @override
  String get warningKindIncompatible => 'Inkompatible Produkte';

  @override
  String hintsPowerIncompatible(String code) {
    return '$code passt nicht zum Stromnetz am Lieferort.';
  }

  @override
  String hintsSupported(String value) {
    return 'Unterstützt: $value';
  }

  @override
  String hintsAvailable(String value) {
    return 'Verfügbar: $value';
  }

  @override
  String hintsPowerExternal(String code) {
    return '$code läuft mit Gleichstrom und braucht ein externes Netzteil.';
  }

  @override
  String hintsPowerUnknown(String country, String code) {
    return 'Keine Netzdaten für $country, daher konnte $code nicht geprüft werden. Ergänzen Sie das Netz des Landes unter Stromnetze auf der Produktseite.';
  }

  @override
  String hintsIncompatibleProducts(String a, String b) {
    return '$a und $b sind nicht kompatibel.';
  }

  @override
  String get suggestionsTitle => 'Vorgeschlagene Ergänzungen';

  @override
  String get hintsTitle => 'Warnungen und Vorschläge';

  @override
  String revisionShippingExisting(String amount) {
    return 'Bestehende Versandkosten: $amount';
  }

  @override
  String get revisionShippingReset =>
      'Mit aktuellen Preisen werden diese Versandkosten zurückgesetzt. Vor dem Versand des überarbeiteten Angebots ist ein neues Versandangebot der Logistik erforderlich.';

  @override
  String revisionShippingKept(String amount) {
    return 'Mit vereinbarten Preisen wird der angebotene Versand in das überarbeitete Angebot übernommen (aktuelle Kosten: $amount).';
  }

  @override
  String get packagesReceiving => 'Wareneingang';

  @override
  String get packagesIntake => 'Reparaturannahme';

  @override
  String get registerParcel => 'Paket erfassen';

  @override
  String get registeredParcels => 'Erfasste Pakete';

  @override
  String get noParcels => 'Keine Pakete.';

  @override
  String get sender => 'Absender';

  @override
  String get trackingNumber => 'Sendungsnummer';

  @override
  String get parcelCount => 'Anzahl Pakete';

  @override
  String get packageCondition => 'Zustand des Kartons';

  @override
  String get conditionIntact => 'Unbeschädigt';

  @override
  String get conditionDamaged => 'Beschädigt';

  @override
  String get conditionOpened => 'Geöffnet';

  @override
  String get conditionWet => 'Nass';

  @override
  String get conditionNote => 'Bemerkung zum Zustand';

  @override
  String get removePhoto => 'Foto entfernen';

  @override
  String parcelRegistered(String number) {
    return 'Paket $number erfasst';
  }

  @override
  String get pkgStatusRegistered => 'Erfasst';

  @override
  String get pkgStatusOpened => 'Geöffnet';

  @override
  String get pkgStatusLinked => 'Reparatur zugeordnet';

  @override
  String get pkgStatusClosed => 'Abgeschlossen';

  @override
  String get packageKindRepair => 'Reparatur';

  @override
  String get packageKindOther => 'Sonstiges (keine Reparatur)';

  @override
  String get packageKindReturn => 'Zurück an den Absender';

  @override
  String get toOpen => 'Zu öffnen';

  @override
  String get toProcess => 'Zu bearbeiten';

  @override
  String get toRoute => 'Weiterzuleiten';

  @override
  String get nothingHere => 'Hier ist nichts zu tun.';

  @override
  String get openParcel => 'Paket öffnen';

  @override
  String get parcelContents => 'Was ist im Paket?';

  @override
  String get closeParcel => 'Paket abschließen';

  @override
  String get noteRequired => 'Eine Bemerkung ist erforderlich.';

  @override
  String get linkToRepair => 'Reparatur zuordnen';

  @override
  String get repairSuggestions => 'Vorgeschlagene Reparaturen';

  @override
  String get noSuggestions => 'Keine angekündigte Reparatur passt.';

  @override
  String suggestedCustomer(String name) {
    return 'Vorgeschlagener Kunde: $name';
  }

  @override
  String suggestionScore(String score) {
    return 'Punktzahl $score';
  }

  @override
  String get reasonSerial => 'Gleiche Seriennummer';

  @override
  String get reasonCustomer => 'Gleicher Kunde';

  @override
  String get reasonReference => 'Gleiche Referenz';

  @override
  String get reasonTicket => 'Gleiches Ticket';

  @override
  String get reasonProduct => 'Ähnliches Produkt';

  @override
  String get reasonRecent => 'Kürzlich angekündigt';

  @override
  String get confirmLinkTitle => 'Zuordnung bestätigen';

  @override
  String confirmLinkBody(String parcel, String repair) {
    return 'Paket $parcel enthält Reparatur $repair. Eine angekündigte Reparatur wird als eingegangen markiert.';
  }

  @override
  String get customerMismatchWarning =>
      'Der Kunde des Pakets ist nicht der Kunde der Reparatur.';

  @override
  String get confirmCustomerMismatch =>
      'Ja, es wurde von jemand anderem geschickt (z. B. einem Kollegen)';

  @override
  String get confirmLink => 'Bestätigen und zuordnen';

  @override
  String get linkConflict =>
      'Die Reparatur wurde inzwischen geändert. Die Liste wurde aktualisiert; bitte prüfen und erneut versuchen.';

  @override
  String get createNewRepair => 'Neue Reparatur anlegen';

  @override
  String get parcelsSection => 'Pakete';

  @override
  String get noParcelsLinked => 'Kein Paket zugeordnet.';

  @override
  String get unlinkParcel => 'Paket lösen';

  @override
  String get parcelsToLink => 'Pakete, die auf diese Reparatur warten';

  @override
  String get linkParcel => 'Paket zuordnen';

  @override
  String get parcelLinked => 'Paket zugeordnet';

  @override
  String get parcelUnlinked => 'Paket gelöst';

  @override
  String get customerUnknown => 'Kunde unbekannt';

  @override
  String get findingsSection => 'Befunde';

  @override
  String get findingsLabel => 'Was festgestellt wurde';

  @override
  String get diagnosisLabel => 'Diagnose';

  @override
  String get saveFindings => 'Befunde speichern';

  @override
  String get warrantySection => 'Garantie';

  @override
  String get warrantyVoid => 'Erloschen (Missbrauch)';

  @override
  String get warrantyAutomatic => 'Automatisches Ergebnis';

  @override
  String warrantyComparedWith(String date) {
    return 'Verglichen mit dem Eingangsdatum $date';
  }

  @override
  String get warrantyProvisional =>
      'Noch nicht eingegangen: mit heute verglichen, daher vorläufig.';

  @override
  String serialUnitLabel(String unit) {
    return 'Seriennummern-Einheit: $unit';
  }

  @override
  String get noSerialUnit => 'Keine Seriennummern-Einheit verknüpft';

  @override
  String get linkSerialUnit => 'Seriennummern-Einheit verknüpfen';

  @override
  String get unlinkSerialUnit => 'Seriennummern-Einheit lösen';

  @override
  String get serialUnitSeveral =>
      'Mehrere Einheiten passen. Wählen Sie die richtige.';

  @override
  String get serialUnitNoResults => 'Keine Einheiten gefunden';

  @override
  String get recheckWarranty => 'Garantie erneut prüfen';

  @override
  String get markWarrantyVoid => 'Garantie erlöschen lassen (Missbrauch)';

  @override
  String get removeWarrantyOverride => 'Überschreibung entfernen';

  @override
  String get warrantyVoidTitle => 'Garantie erlöschen lassen';

  @override
  String get warrantyRemoveTitle => 'Überschreibung „erloschen“ entfernen';

  @override
  String get warrantyReasonLabel => 'Grund (erforderlich)';

  @override
  String warrantyOverriddenBy(String name, String date, String reason) {
    return 'Von $name am $date auf erloschen gesetzt: $reason';
  }

  @override
  String get eventFindings => 'Befunde aktualisiert';

  @override
  String get eventSerialUnit => 'Seriennummern-Einheit';

  @override
  String get eventWarrantyAuto => 'Automatische Garantie';

  @override
  String get eventWarrantyManual => 'Garantie manuell gesetzt';

  @override
  String get eventWarrantyVoid => 'Garantie erloschen';

  @override
  String get eventWarrantyVoidRemoved => 'Garantie-Überschreibung entfernt';

  @override
  String get csvMenu => 'Import und Export';

  @override
  String get csvImport => 'Aus Datei importieren';

  @override
  String get csvImportWizard => 'Importieren…';

  @override
  String get csvImportWizardHint =>
      'Jede Datei: Sie ordnen ihre Spalten den Feldern zu';

  @override
  String get csvReimport => 'Exportierte Datei erneut importieren…';

  @override
  String get csvReimportHint =>
      'Nur eine hier exportierte Datei mit unveränderten Spalten';

  @override
  String get csvHeaderMismatch =>
      'Die Spalten dieser Datei sind nicht die einer hier exportierten Datei.';

  @override
  String csvUnknownColumns(String columns) {
    return 'Unbekannte Spalten: $columns.';
  }

  @override
  String get csvUseWizard =>
      'Um Ihre eigenen Spalten Feldern zuzuordnen, nutzen Sie den Import mit Spaltenzuordnung.';

  @override
  String get csvAskWizard =>
      'Um Ihre eigenen Spalten zuzuordnen, bitten Sie einen Administrator, Verwaltung → Import zu nutzen.';

  @override
  String get csvOpenWizard => 'Import mit Spaltenzuordnung öffnen';

  @override
  String csvExported(String name) {
    return '$name gespeichert';
  }

  @override
  String csvExportFailed(String error) {
    return 'Export fehlgeschlagen: $error';
  }

  @override
  String csvImportTitle(String entity) {
    return 'Import: $entity';
  }

  @override
  String get csvImportHelp =>
      'Wählen Sie eine CSV-, Excel- (XLSX) oder OpenDocument-Datei (ODS). Zeilen werden über den Code zugeordnet: ein vorhandener Code wird aktualisiert, ein neuer Code wird angelegt. Spalten, die in der Datei fehlen, bleiben unverändert, und es wird nie etwas gelöscht. Alles oder nichts: Bei einem Fehler in einer Zeile wird nichts importiert. CSV: getrennt durch Semikolon oder Komma, UTF-8. Tabellen: Das erste Tabellenblatt wird gelesen; für ein anderes Blatt oder anders benannte Spalten nutzen Sie Verwaltung, Import.';

  @override
  String get csvChooseFile => 'Datei auswählen';

  @override
  String get csvChooseOther => 'Andere Datei auswählen';

  @override
  String get csvChecking => 'Datei wird geprüft...';

  @override
  String get csvImporting => 'Import läuft...';

  @override
  String get csvPreview => 'Vorschau: Es wurde noch nichts importiert';

  @override
  String get csvDone => 'Import abgeschlossen';

  @override
  String get csvToCreate => 'Neu anzulegen';

  @override
  String get csvToUpdate => 'Zu aktualisieren';

  @override
  String get csvUnchanged => 'Unverändert';

  @override
  String get csvCreated => 'Angelegt';

  @override
  String get csvUpdated => 'Aktualisiert';

  @override
  String get csvImportAction => 'Importieren';

  @override
  String get csvEmptyFile => 'Die Datei ist leer.';

  @override
  String get csvReadFailed => 'Die Datei konnte nicht gelesen werden.';

  @override
  String csvErrorsFound(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Probleme gefunden',
      one: '1 Problem gefunden',
    );
    return '$_temp0. Es wurde nichts importiert.';
  }

  @override
  String csvErrorRow(int row) {
    return 'Zeile $row';
  }

  @override
  String csvErrorRowColumn(int row, String column) {
    return 'Zeile $row, Spalte $column';
  }

  @override
  String csvAndMore(int count) {
    return 'und $count weitere';
  }

  @override
  String profileTooltip(String name) {
    return 'Profil: $name';
  }

  @override
  String get tabTicket => 'Ticket';

  @override
  String get tabQuotation => 'Angebot';

  @override
  String get tabNewQuotation => 'Neues Angebot';

  @override
  String get tabOrder => 'Auftrag';

  @override
  String get tabRepair => 'Reparatur';

  @override
  String get tabJob => 'Einsatz';

  @override
  String get tabProduct => 'Produkt';

  @override
  String get tabOpportunity => 'Chance';

  @override
  String get tabStock => 'Bestand';

  @override
  String get tabArticle => 'Artikel';

  @override
  String get tabContract => 'Vertrag';

  @override
  String get tabCount => 'Inventur';

  @override
  String get workspaceOverview => 'Übersicht';

  @override
  String get openTabs => 'Offene Tabs';

  @override
  String get closeTab => 'Tab schließen';

  @override
  String get openInNewTab => 'In neuem Tab öffnen';

  @override
  String get unsavedChangesTitle => 'Ungespeicherte Änderungen';

  @override
  String get unsavedChangesBody =>
      'Dieser Tab hat ungespeicherte Änderungen. Schließen und verwerfen?';

  @override
  String get discardChanges => 'Änderungen verwerfen';

  @override
  String get remarkProduction => 'Produktionshinweis';

  @override
  String get remarkProductionHelp => 'Intern, wird dem Kunden nie angezeigt';

  @override
  String get remarkCustomer => 'Kundenhinweis';

  @override
  String get remarkCustomerHelp =>
      'Wird auf Angebot und Auftragsbestätigung gedruckt';

  @override
  String get remarkHistory => 'Frühere Hinweise';

  @override
  String get remarkHistoryThisCustomer => 'Dieser Kunde';

  @override
  String get remarkHistoryThisLanguage => 'Diese Sprache';

  @override
  String get remarkHistoryAll => 'Alle';

  @override
  String get remarkHistoryEmpty => 'Keine früheren Hinweise zu diesem Produkt.';

  @override
  String remarkHistoryUsed(int count, String quotation) {
    return '$count-mal verwendet, zuletzt auf $quotation';
  }

  @override
  String get defaultProductionRemark => 'Standard-Produktionshinweis';

  @override
  String get optionsTab => 'Optionen';

  @override
  String get optionsIntro =>
      'Produkte, die zusammen mit diesem im Angebot angeboten werden. Eine erforderliche Option wird automatisch hinzugefügt.';

  @override
  String get optionsNone => 'Dieses Produkt hat keine Optionen.';

  @override
  String get optionAdd => 'Option hinzufügen';

  @override
  String get optionRequired => 'Erforderlich';

  @override
  String get optionQuantity => 'Menge pro Einheit';

  @override
  String get optionRemove => 'Option entfernen';

  @override
  String get optionsSaved => 'Optionen gespeichert.';

  @override
  String get optionsInvalidQuantity =>
      'Geben Sie für jede Option eine Menge größer als 0 ein.';

  @override
  String optionsChooseTitle(String product) {
    return 'Optionen für $product';
  }

  @override
  String get optionsChooseHelp =>
      'Erforderliche Optionen werden automatisch hinzugefügt. Haken Sie optionale Optionen zum Hinzufügen an.';

  @override
  String get optionsAddSelected => 'Hinzufügen';

  @override
  String get optionsSkip => 'Ohne optionale Optionen';

  @override
  String get optionLine => 'Option der Zeile darüber';

  @override
  String get configurator => 'Konfigurator';

  @override
  String get configurators => 'Konfiguratoren';

  @override
  String get configure => 'Konfigurieren';

  @override
  String get newConfiguration => 'Neue Konfiguration';

  @override
  String get savedConfigurations => 'Gespeicherte Konfigurationen';

  @override
  String cfgAddRow(String item) {
    return '$item hinzufügen';
  }

  @override
  String cfgAddRowToGroup(String group) {
    return 'Zeile zu $group hinzufügen';
  }

  @override
  String get cfgCalculated => 'Berechnet';

  @override
  String get cfgChangeCustomer => 'Anderer Kunde';

  @override
  String get cfgCreateQuotation => 'Angebot erstellen';

  @override
  String get cfgUpdateQuotation => 'Angebot aktualisieren';

  @override
  String get cfgDeleteConfirm =>
      'Diese Konfiguration löschen? Daraus erstellte Angebote bleiben erhalten.';

  @override
  String get cfgDeleteRow => 'Zeile löschen';

  @override
  String get cfgDuplicateRow => 'Zeile duplizieren';

  @override
  String get cfgDiscard => 'Verwerfen';

  @override
  String get cfgDiscardChanges => 'Nicht gespeicherte Änderungen verwerfen?';

  @override
  String cfgEach(String value) {
    return 'Je Element: $value';
  }

  @override
  String get cfgErrors => 'Fehler';

  @override
  String get cfgWarnings => 'Warnungen';

  @override
  String get cfgInfo => 'Information';

  @override
  String cfgEvalFailed(String message) {
    return 'Neuberechnung fehlgeschlagen: $message';
  }

  @override
  String get cfgInput => 'Eingabe';

  @override
  String get cfgIssues => 'Hinweise';

  @override
  String get cfgSolutions => 'Lösungen';

  @override
  String get cfgRecommended => 'empfohlen';

  @override
  String get cfgSolutionNotApplicable => 'Passt nicht zu diesen Eingaben.';

  @override
  String cfgSolutionErrors(int count) {
    return '$count Fehler in dieser Lösung.';
  }

  @override
  String cfgSolutionLines(int count) {
    return '$count Position(en)';
  }

  @override
  String get cfgLines => 'Positionen';

  @override
  String get cfgWhy => 'Warum?';

  @override
  String get cfgInvalidNumber => 'Keine gültige Zahl';

  @override
  String get cfgNewerRevision =>
      'Eine neuere Revision dieses Konfigurators ist verfügbar.';

  @override
  String get cfgUpgrade => 'Aktualisieren';

  @override
  String get cfgNoConfigurations => 'Noch keine gespeicherten Konfigurationen.';

  @override
  String get cfgNoModels => 'Noch kein Konfigurator ist aktiv.';

  @override
  String get cfgNoCustomer => 'Kein Kunde';

  @override
  String get cfgNoIssues => 'Keine Hinweise.';

  @override
  String get cfgNoLines => 'Die Konfiguration ergibt noch keine Positionen.';

  @override
  String get cfgNotInCatalogue => 'Nicht im Produktkatalog';

  @override
  String get cfgPinned => 'Eigener Wert (fixiert)';

  @override
  String get cfgPricesNeedCustomer =>
      'Wählen Sie einen Kunden, um Preise zu sehen.';

  @override
  String get cfgQuoteBlocked =>
      'Beheben Sie die Fehler, bevor Sie ein Angebot erstellen.';

  @override
  String get cfgQuoteNeedsCustomer =>
      'Wählen Sie einen Kunden, bevor Sie ein Angebot erstellen.';

  @override
  String cfgQuoteCreated(String number) {
    return 'Angebot $number erstellt.';
  }

  @override
  String cfgQuoteUpdated(String number) {
    return 'Angebot $number aktualisiert.';
  }

  @override
  String cfgQuoteRevised(String number) {
    return 'Angebot $number: eine neue Revision wurde erstellt.';
  }

  @override
  String cfgResetToCalculated(String value) {
    return 'Auf berechneten Wert zurücksetzen ($value)';
  }

  @override
  String cfgStale(String value) {
    return 'Die Berechnung ergibt jetzt $value';
  }

  @override
  String cfgRevision(int revision) {
    return 'Revision $revision';
  }

  @override
  String cfgRule(String rule) {
    return 'Regel: $rule';
  }

  @override
  String get cfgSaved => 'Gespeichert.';

  @override
  String get cfgSelectLine =>
      'Wählen Sie eine Position, um ihre Herkunft zu sehen.';

  @override
  String get cfgSetForAll => 'Für alle Zeilen setzen…';

  @override
  String cfgSetForAllTitle(String column) {
    return '$column für alle Zeilen';
  }

  @override
  String get cfgStart => 'Starten';

  @override
  String get cfgUnsaved => 'Nicht gespeichert';

  @override
  String cfgNewerRevisionAvailable(int revision) {
    return 'Revision $revision verfügbar';
  }

  @override
  String get cfgbActivate => 'Aktivieren';

  @override
  String get cfgbActivateConfirm =>
      'Diesen Entwurf aktivieren? Der Vertrieb nutzt ihn für neue Konfigurationen; die aktive Revision wird veraltet.';

  @override
  String get cfgbActivated => 'Aktiviert.';

  @override
  String cfgbActivatedOn(String date) {
    return 'aktiviert am $date';
  }

  @override
  String get cfgbActivateModel => 'Verfügbar machen';

  @override
  String cfgbActivateRefused(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Probleme',
      one: '1 Problem',
    );
    return 'Nicht aktiviert: $_temp0 zu lösen.';
  }

  @override
  String cfgbActiveRevision(int revision) {
    return 'aktiv: Revision $revision';
  }

  @override
  String get cfgbAddChild => 'Optionszeile hinzufügen';

  @override
  String get cfgbAddColumn => 'Spalte hinzufügen';

  @override
  String get cfgbAddComputed => 'Berechneten Wert hinzufügen';

  @override
  String get cfgbAddField => 'Feld hinzufügen';

  @override
  String get cfgbAddItemTable => 'Positionstabelle hinzufügen';

  @override
  String get cfgbAddOption => 'Option hinzufügen';

  @override
  String get cfgbAddRow => 'Zeile hinzufügen';

  @override
  String get cfgbAddRule => 'Ausgaberegel hinzufügen';

  @override
  String get cfgbSolutions => 'Alternative Lösungen';

  @override
  String get cfgbSolutionsHelp =>
      'Jede Lösung ist eine vollständige Auswertung derselben Eingaben. Formeln unterscheiden sie über den Namen solution, zum Beispiel solution == \'premium\' in der Bedingung einer Ausgaberegel. Unter den passenden Lösungen gehen die ohne Fehler vor, dann die mit der höchsten Bewertung, dann die ohne Bewertung; bei Gleichstand entscheidet die erste in der Liste. Der Benutzer kann eine andere wählen.';

  @override
  String get cfgbSolutionId => 'Id';

  @override
  String get cfgbSolutionWhenHelp =>
      'Ob die Lösung bei diesen Eingaben angeboten werden kann. Leer: immer.';

  @override
  String get cfgbSolutionScore => 'Bewertung';

  @override
  String get cfgbSolutionScoreHelp =>
      'Eine Zahl; höher ist besser. Leer: nach jeder Lösung mit Bewertung eingereiht.';

  @override
  String get cfgbAddSolution => 'Lösung hinzufügen';

  @override
  String get cfgbAddSection => 'Abschnitt hinzufügen';

  @override
  String get cfgbAddTable => 'Tabelle hinzufügen';

  @override
  String get cfgbAddValidation => 'Prüfung hinzufügen';

  @override
  String get cfgbApply => 'Übernehmen';

  @override
  String cfgbChildRuleTitle(String id) {
    return 'Optionszeile $id';
  }

  @override
  String get cfgbCode => 'Produktcode (Formel)';

  @override
  String get cfgbCodeExpr => 'Formel';

  @override
  String get cfgbCodeHelp => 'z. B. \'BELT-M\' oder motor_code';

  @override
  String get cfgbCodeTemplate => 'Produktcode (Vorlage)';

  @override
  String get cfgbCodeTemplateHelp =>
      'Text mit Formeln in geschweiften Klammern, z. B. DRV- und dann motor_size in Klammern';

  @override
  String get cfgbColumn => 'Spalte';

  @override
  String get cfgbColumnName => 'Spalte';

  @override
  String get cfgbCommentTemplate => 'Kommentar (Vorlage)';

  @override
  String cfgbComputedOf(String scope) {
    return 'Berechnete Werte: $scope';
  }

  @override
  String cfgbComputedTitle(String name) {
    return 'Berechneter Wert $name';
  }

  @override
  String get cfgbConditions => 'Bedingungen';

  @override
  String get cfgbCreate => 'Anlegen';

  @override
  String get cfgbCsvExport => 'CSV exportieren';

  @override
  String get cfgbCsvImport => 'CSV importieren';

  @override
  String cfgbCsvImported(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Zeilen importiert.',
      one: '1 Zeile importiert.',
    );
    return '$_temp0';
  }

  @override
  String get cfgbCsvProblems => 'Die CSV-Datei wurde nicht importiert';

  @override
  String get cfgbDeactivateModel => 'Zurückziehen';

  @override
  String get cfgbDefault => 'Standardwert';

  @override
  String get cfgbDefaultExpr => 'Standardwert (Formel)';

  @override
  String get cfgbDefaultExprHelp => 'Statt eines festen Standardwerts';

  @override
  String get cfgbDescriptionTemplate => 'Beschreibung (Vorlage)';

  @override
  String get cfgbDesignTitle => 'Konfiguratoren gestalten';

  @override
  String get cfgbDimCurrent => 'Strom';

  @override
  String get cfgbDimension => 'Größe';

  @override
  String get cfgbDimLength => 'Länge';

  @override
  String get cfgbDimMass => 'Masse';

  @override
  String get cfgbDimPower => 'Leistung';

  @override
  String get cfgbDimSpeed => 'Geschwindigkeit';

  @override
  String get cfgbDimVoltage => 'Spannung';

  @override
  String get cfgbDiscard => 'Verwerfen';

  @override
  String get cfgbDisplayUnits => 'Anzeigeeinheiten:';

  @override
  String cfgbDraftRevision(int revision) {
    return 'Entwurf: Revision $revision';
  }

  @override
  String get cfgbEditDraft => 'Entwurf bearbeiten';

  @override
  String get cfgbEnabledIf => 'Aktiv wenn';

  @override
  String cfgbExported(String name) {
    return '$name gespeichert.';
  }

  @override
  String get cfgbExportJson => 'JSON exportieren';

  @override
  String get cfgbExpr => 'Formel';

  @override
  String get cfgbFamily => 'Produktfamilie (Code)';

  @override
  String cfgbFieldsOf(String scope) {
    return 'Felder: $scope';
  }

  @override
  String cfgbFieldTitle(String name) {
    return 'Feld $name';
  }

  @override
  String get cfgbForEach => 'Für jedes';

  @override
  String get cfgbForEachHelp =>
      'Eine Liste: eine Zeile pro Element, mit each und each_index';

  @override
  String cfgbFormulaType(String type) {
    return 'Ergebnis: $type';
  }

  @override
  String get cfgbGroupField => 'Gruppieren nach Feld';

  @override
  String get cfgbGroupHelp =>
      'Eine Gruppe ist ein Abschnitt von Zeilen (z. B. eine Halle): eine pro Wert des Gruppierungsfelds einer Positionstabelle. Gruppenfelder mit dem Namen eines Projektfelds überschreiben dieses in der Gruppe.';

  @override
  String get cfgbGroupLabel => 'Name einer Gruppe';

  @override
  String get cfgbHelp => 'Hilfetext';

  @override
  String get cfgbId => 'Id';

  @override
  String get cfgbImported =>
      'In den Editor importiert; speichern, um es zu behalten.';

  @override
  String cfgbImportFailed(String message) {
    return 'Nicht importiert: $message';
  }

  @override
  String get cfgbImportJson => 'JSON importieren';

  @override
  String get cfgbImportNotExport => 'Diese Datei ist kein Konfigurator-Export.';

  @override
  String cfgbImportReplace(String name) {
    return 'Die gesamte Definition dieses Entwurfs durch $name ersetzen?';
  }

  @override
  String get cfgbInactive => 'für den Vertrieb nicht verfügbar';

  @override
  String get cfgbItemLabel => 'Positionsbezeichnung (Vorlage)';

  @override
  String get cfgbItemLabelHelp =>
      'Benennt eine Zeile in Kommentaren und Meldungen; Formeln in geschweiften Klammern, z. B. group_name und index';

  @override
  String get cfgbItemTable => 'Positionstabelle';

  @override
  String get cfgbKeys => 'Schlüsselspalten:';

  @override
  String get cfgbKindExact => 'Exakt';

  @override
  String get cfgbKindRange => 'Bereich';

  @override
  String get cfgbLabel => 'Bezeichnung';

  @override
  String get cfgbLayout => 'Layout';

  @override
  String get cfgbLayoutSections => 'Formularabschnitte';

  @override
  String get cfgbLayoutSectionsHelp =>
      'Felder nennen in ihrem Layout einen Abschnitt; das Formular zeigt sie unter dessen Überschrift.';

  @override
  String get cfgbMax => 'Maximum';

  @override
  String get cfgbMaxLength => 'Maximale Länge';

  @override
  String get cfgbMaxRows => 'Maximale Zeilen';

  @override
  String get cfgbMergeIdentical => 'Gleiche Zeilen zusammenfassen';

  @override
  String get cfgbMergeIdenticalHelp =>
      'Zeilen mit gleichem Code werden eine; der Kommentar nennt die Positionen';

  @override
  String get cfgbMessage => 'Meldung (Vorlage)';

  @override
  String get cfgbMin => 'Minimum';

  @override
  String get cfgbMinRows => 'Minimale Zeilen';

  @override
  String get cfgbMoveDown => 'Nach unten';

  @override
  String get cfgbMoveUp => 'Nach oben';

  @override
  String get cfgbNewDraft => 'Neuer Entwurf aus der aktiven Revision';

  @override
  String get cfgbNewDraftFromThis => 'Neuer Entwurf aus dieser Revision';

  @override
  String get cfgbNewModel => 'Neuer Konfigurator';

  @override
  String get cfgbNoProblems => 'Keine Probleme';

  @override
  String get cfgbOnMissing => 'Wenn keine Zeile passt';

  @override
  String get cfgbOnMissingClamp => 'Nächsthöhere Zeile';

  @override
  String get cfgbOnMissingHelp =>
      'Nächsthöhere Zeile: Ein Wert unter oder zwischen den Bereichen nimmt die Zeile mit dem nächsthöheren Bereich, ein Wert über allen Bereichen die letzte Zeile; ein Versatz über ein Ende hinaus stoppt bei der ersten oder letzten Zeile.';

  @override
  String get cfgbOnMissingError => 'Fehler';

  @override
  String get cfgbOnMissingNull => 'Kein Wert';

  @override
  String get cfgbOptionsFamily => 'Produktfamilie';

  @override
  String get cfgbOptionsFrom => 'Erlaubte Alternativen (Formel)';

  @override
  String get cfgbOptionsFromHelp =>
      'Eine Liste, aus der der Benutzer statt des berechneten Werts wählen kann';

  @override
  String get cfgbOptionsStatic => 'Feste Liste';

  @override
  String get cfgbOptionsTable => 'Tabellenspalte';

  @override
  String get cfgbOrder => 'Reihenfolge';

  @override
  String get cfgbOutputRules => 'Ausgaberegeln';

  @override
  String get cfgbOverridable => 'Der Benutzer darf ihn überschreiben';

  @override
  String get cfgbOverridableHelp =>
      'Angezeigt als berechnet, fixiert oder fixiert aber veraltet';

  @override
  String get cfgbPattern => 'Muster (regulärer Ausdruck)';

  @override
  String get cfgbPercentBase => 'Prozentsatz von';

  @override
  String get cfgbPercentBaseList => 'dem Listenpreis der Hauptzeile';

  @override
  String get cfgbPercentBaseNet => 'dem Nettopreis der Hauptzeile';

  @override
  String get cfgbPercentOfParent => 'Prozent der Hauptzeile (Formel)';

  @override
  String get cfgbPercentOfParentHelp =>
      'Bepreist die Zeile mit diesem Prozentsatz der Hauptzeile, z. B. 20';

  @override
  String cfgbProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Probleme',
      one: '1 Problem',
    );
    return '$_temp0';
  }

  @override
  String get cfgbProductFilter => 'Produktfilter (Formel auf p)';

  @override
  String get cfgbProductFilterHelp => 'z. B. p.attr(\'kw\') >= 1';

  @override
  String get cfgbQuantity => 'Menge (Formel)';

  @override
  String get cfgbQuantityHelp =>
      'Standard 1; null oder weniger lässt die Zeile weg';

  @override
  String get cfgbRangeKey => 'Bereichsschlüssel';

  @override
  String get cfgbRangeKeyHelp => 'Der Suchschlüssel mit dem Wert';

  @override
  String get cfgbRangeMax => 'Maximumspalte';

  @override
  String get cfgbRangeMin => 'Minimumspalte';

  @override
  String get cfgbPurchasePrices => 'Einkaufspreise lesen';

  @override
  String get cfgbPurchasePricesHelp =>
      'Formeln können list_price, net_price und currency des Lieferdatensatzes (supply) eines Produkts lesen. Alle, die diesen Konfigurator verwenden, sehen dann Werte, die aus Einkaufspreisen berechnet sind; Speichern und Aktivieren erfordert das Leserecht für den Einkauf.';

  @override
  String get cfgbRawJson => 'Definition als JSON';

  @override
  String get cfgbRemoveColumn => 'Spalte entfernen';

  @override
  String get cfgbRemoveItemTable => 'Positionstabelle entfernen';

  @override
  String get cfgbRemoveRow => 'Zeile entfernen';

  @override
  String get cfgbReplace => 'Ersetzen';

  @override
  String get cfgbRequired => 'Pflichtfeld';

  @override
  String get cfgbRevisions => 'Revisionen';

  @override
  String cfgbRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Zeilen',
      one: '1 Zeile',
    );
    return '$_temp0';
  }

  @override
  String cfgbRuleTitle(String id) {
    return 'Ausgaberegel $id';
  }

  @override
  String get cfgbSavedValid =>
      'Gespeichert. Der Entwurf kann aktiviert werden.';

  @override
  String cfgbSavedWithProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Problemen',
      one: '1 Problem',
    );
    return 'Gespeichert mit $_temp0.';
  }

  @override
  String get cfgbScope => 'Ebene';

  @override
  String get cfgbScopeGroup => 'Gruppe';

  @override
  String get cfgbScopeItem => 'Position (Zeile)';

  @override
  String cfgbScopeItems(String table) {
    return 'Positionen: $table';
  }

  @override
  String get cfgbScopeProject => 'Projekt';

  @override
  String get cfgbScopes => 'Ebenen';

  @override
  String get cfgbSection => 'Abschnitt';

  @override
  String get cfgbSectionTemplate => 'Abschnitt (Vorlage)';

  @override
  String get cfgbSectionTemplateHelp =>
      'Standard: der Gruppenname bei Gruppen- und Positionsregeln';

  @override
  String get cfgbSelectComputed =>
      'Wählen Sie einen berechneten Wert oder fügen Sie einen hinzu.';

  @override
  String get cfgbSelectField =>
      'Wählen Sie ein Feld oder fügen Sie eines hinzu.';

  @override
  String get cfgbSelectRule =>
      'Wählen Sie eine Ausgaberegel oder fügen Sie eine hinzu.';

  @override
  String get cfgbSelectTable =>
      'Wählen Sie eine Tabelle oder fügen Sie eine hinzu.';

  @override
  String get cfgbSelectValidation =>
      'Wählen Sie eine Prüfung oder fügen Sie eine hinzu.';

  @override
  String get cfgbSeverity => 'Schweregrad';

  @override
  String get cfgbSeverityError => 'Fehler';

  @override
  String get cfgbSeverityInfo => 'Information';

  @override
  String get cfgbSeverityWarning => 'Warnung';

  @override
  String get cfgbShow => 'Für den Benutzer sichtbar';

  @override
  String get cfgbShownAt => 'Angezeigt bei Feld';

  @override
  String get cfgbStatusActive => 'aktiv';

  @override
  String get cfgbStatusDraft => 'Entwurf';

  @override
  String get cfgbStatusObsolete => 'veraltet';

  @override
  String get cfgbStep => 'Schritt';

  @override
  String get cfgbTabComputed => 'Berechnete Werte';

  @override
  String get cfgbTabFields => 'Felder & Layout';

  @override
  String get cfgbTabGeneral => 'Allgemein';

  @override
  String get cfgbTable => 'Tabelle';

  @override
  String get cfgbTableKind => 'Art';

  @override
  String get cfgbTables => 'Nachschlagetabellen';

  @override
  String cfgbTableTitle(String name) {
    return 'Tabelle $name';
  }

  @override
  String get cfgbTabOutputs => 'Ausgaberegeln';

  @override
  String get cfgbTabTables => 'Tabellen';

  @override
  String get cfgbTabTest => 'Testen';

  @override
  String get cfgbTabTransfer => 'Import/Export';

  @override
  String get cfgbTabValidations => 'Prüfungen';

  @override
  String get cfgbTestHelp =>
      'Testen Sie den gespeicherten Entwurf, wie der Vertrieb ihn sieht. Nichts wird gespeichert; wählen Sie eine Zeile, um zu sehen, warum sie da ist.';

  @override
  String get cfgbTestNeedsValid =>
      'Der gespeicherte Entwurf hat Probleme; der Test kann fehlschlagen, bis sie gelöst sind.';

  @override
  String get cfgbTestReset => 'Neu beginnen';

  @override
  String get cfgbTestUnsaved =>
      'Der Test verwendet den gespeicherten Entwurf; speichern Sie, um Ihre letzten Änderungen einzubeziehen.';

  @override
  String get cfgbTranslations => 'Übersetzungen';

  @override
  String get cfgbTypeBoolean => 'Ja/Nein';

  @override
  String get cfgbTypeChoice => 'Auswahl';

  @override
  String get cfgbTypeInteger => 'Ganzzahl';

  @override
  String get cfgbTypeNumber => 'Zahl';

  @override
  String get cfgbTypeProduct => 'Produkt';

  @override
  String get cfgbTypeText => 'Text';

  @override
  String get cfgbUnsavedText => 'Der Entwurf hat ungespeicherte Änderungen.';

  @override
  String get cfgbUnsavedTitle => 'Ungespeicherte Änderungen';

  @override
  String get cfgbValidations => 'Prüfungen';

  @override
  String cfgbValidationTitle(String id) {
    return 'Prüfung $id';
  }

  @override
  String get cfgbValidationWhenHelp => 'Wenn wahr, wird die Meldung angezeigt';

  @override
  String get cfgbValue => 'Wert';

  @override
  String get cfgbVisibleIf => 'Sichtbar wenn';

  @override
  String get cfgbWhen => 'Wenn';

  @override
  String get cfgbWhenHelp => 'Zeilen entstehen nur, wenn dies wahr ist';

  @override
  String get cfgbWidth => 'Breite';

  @override
  String get tabProductionOrder => 'Fertigungsauftrag';

  @override
  String get tabDeliveryNote => 'Lieferschein';

  @override
  String get vatRegime => 'MwSt.-Regime';

  @override
  String get vatRegimeDomestic => 'EU-Kunde, MwSt. berechnet';

  @override
  String get vatRegimeIntraEu => 'EU-Unternehmen, Reverse Charge';

  @override
  String get vatRegimeOutsideEu => 'Außerhalb der EU, keine MwSt.';

  @override
  String get addSubItem => 'Unterposition hinzufügen';

  @override
  String subItemsOptions(String product) {
    return 'Optionen von $product';
  }

  @override
  String get subItemsNoOptions => 'Dieses Produkt hat keine Optionen.';

  @override
  String get subItemsOtherProducts => 'Andere Produkte';

  @override
  String get crTitle => 'Berichte';

  @override
  String get crNew => 'Neuer Bericht';

  @override
  String get crEmpty =>
      'Noch keine Berichte. Erstellen Sie einen, um Ihre Daten zu gruppieren und zu summieren.';

  @override
  String get crShared => 'Geteilt';

  @override
  String get crPrivate => 'Privat';

  @override
  String get crShare => 'Mit allen im Unternehmen teilen';

  @override
  String crOwnedBy(String name) {
    return 'Von $name';
  }

  @override
  String get crObject => 'Bericht über';

  @override
  String get crJoin => 'Verknüpfte Daten hinzufügen';

  @override
  String get crGroupBy => 'Gruppieren nach';

  @override
  String get crAddGrouping => 'Gruppierung hinzufügen';

  @override
  String get crColumns => 'Spalten';

  @override
  String get crAddColumn => 'Spalte hinzufügen';

  @override
  String get crField => 'Feld';

  @override
  String get crSummary => 'Zusammenfassung';

  @override
  String get crSummaryNone => 'Wert anzeigen';

  @override
  String get crSumCount => 'Anzahl';

  @override
  String get crSumSum => 'Summe';

  @override
  String get crSumAvg => 'Durchschnitt';

  @override
  String get crSumMin => 'Minimum';

  @override
  String get crSumMax => 'Maximum';

  @override
  String get crFilters => 'Filter';

  @override
  String get crAddFilter => 'Filter hinzufügen';

  @override
  String get crMatchAll => 'Alle Filter müssen zutreffen';

  @override
  String get crMatchAny => 'Mindestens ein Filter muss zutreffen';

  @override
  String get crOpEq => 'ist gleich';

  @override
  String get crOpNe => 'ist ungleich';

  @override
  String get crOpGt => 'größer als';

  @override
  String get crOpGte => 'mindestens';

  @override
  String get crOpLt => 'kleiner als';

  @override
  String get crOpLte => 'höchstens';

  @override
  String get crOpContains => 'enthält';

  @override
  String get crOpStartsWith => 'beginnt mit';

  @override
  String get crOpIn => 'ist eines von';

  @override
  String get crOpIsNull => 'ist leer';

  @override
  String get crOpNotNull => 'ist nicht leer';

  @override
  String get crValue => 'Wert';

  @override
  String get crValueListHint => 'Werte durch Kommas trennen';

  @override
  String get crBucketNone => 'Genauer Wert';

  @override
  String get crBucketDay => 'Pro Tag';

  @override
  String get crBucketMonth => 'Pro Monat';

  @override
  String get crBucketYear => 'Pro Jahr';

  @override
  String get crSort => 'Sortieren';

  @override
  String get crAddSort => 'Sortierung hinzufügen';

  @override
  String get crDescending => 'Absteigend';

  @override
  String get crChart => 'Diagramm';

  @override
  String get crChartNone => 'Kein Diagramm';

  @override
  String get crChartBar => 'Balken';

  @override
  String get crChartLine => 'Linie';

  @override
  String get crChartPie => 'Kreis';

  @override
  String get crChartX => 'Kategorien';

  @override
  String get crChartY => 'Werte';

  @override
  String crRows(int count) {
    return '$count Zeilen';
  }

  @override
  String crRowsShown(int shown, int total) {
    return '$shown von $total Zeilen angezeigt';
  }

  @override
  String crChartShareShown(int count) {
    return 'Die Anteile beziehen sich auf die $count angezeigten Gruppen.';
  }

  @override
  String get crSaved => 'Bericht gespeichert';

  @override
  String get crDeleted => 'Bericht gelöscht';

  @override
  String get crDelete => 'Löschen';

  @override
  String get crDeleteConfirm => 'Diesen Bericht löschen?';

  @override
  String get crExportCsv => 'CSV exportieren';

  @override
  String get crExportPdf => 'PDF exportieren';

  @override
  String get crNeedName => 'Geben Sie dem Bericht einen Namen.';

  @override
  String get crNeedColumn => 'Fügen Sie mindestens eine Spalte hinzu.';

  @override
  String get crLoadMore => 'Weitere Zeilen anzeigen';

  @override
  String get crNoRows => 'Keine Zeilen für diesen Bericht.';

  @override
  String get crRun => 'Ausführen';

  @override
  String get crDateMode => 'Datum';

  @override
  String get crDateFixed => 'Festes Datum';

  @override
  String get crDateRelative => 'Relativ zu heute';

  @override
  String get crRelativePeriod => 'Zeitraum';

  @override
  String get crRelativeDays => 'Anzahl Tage';

  @override
  String get crRelativeDaysInvalid =>
      'Geben Sie eine ganze Zahl von Tagen zwischen 1 und 3660 ein.';

  @override
  String get crRelToday => 'Heute';

  @override
  String get crRelYesterday => 'Gestern';

  @override
  String get crRelThisWeek => 'Diese Woche';

  @override
  String get crRelLastWeek => 'Letzte Woche';

  @override
  String get crRelThisMonth => 'Dieser Monat';

  @override
  String get crRelLastMonth => 'Letzter Monat';

  @override
  String get crRelThisQuarter => 'Dieses Quartal';

  @override
  String get crRelLastQuarter => 'Letztes Quartal';

  @override
  String get crRelThisYear => 'Dieses Jahr';

  @override
  String get crRelLastYear => 'Letztes Jahr';

  @override
  String get crRelLastNDays => 'Letzte N Tage';

  @override
  String get crRelNextNDays => 'Nächste N Tage';

  @override
  String get envLive => 'Live';

  @override
  String get envTest => 'Test';

  @override
  String get envTutorial => 'Tutorial';

  @override
  String envBannerSemantics(String name, String kind) {
    return 'Umgebung $name, $kind';
  }

  @override
  String get envSwitcherTitle => 'Umgebungen';

  @override
  String envSwitchMenu(String name) {
    return 'Umgebung: $name';
  }

  @override
  String get envSwitchTooltip => 'Umgebung wechseln';

  @override
  String get envActive => 'Aktiv';

  @override
  String get envAdd => 'Umgebung hinzufügen';

  @override
  String get envName => 'Name';

  @override
  String get envServerUrl => 'Serveradresse';

  @override
  String get envCheck => 'Server prüfen';

  @override
  String envDetected(String kind, String db) {
    return 'Der Server meldet: $kind-Umgebung, Datenbank $db';
  }

  @override
  String get envInvalidUrl =>
      'Geben Sie eine vollständige Adresse ein, z. B. https://erp.example.com';

  @override
  String get envAlreadyListed => 'Dieser Server ist bereits in der Liste.';

  @override
  String envUnreachable(String error) {
    return 'Die Umgebung dieses Servers konnte nicht gelesen werden: $error';
  }

  @override
  String get envRemove => 'Entfernen';

  @override
  String get envRemoveTitle => 'Umgebung entfernen?';

  @override
  String envRemoveBody(String name) {
    return '$name wird von diesem Gerät entfernt, samt gespeicherter Anmeldung. Auf dem Server ändert sich nichts.';
  }

  @override
  String get envCannotRemoveActive =>
      'Wechseln Sie zuerst zu einer anderen Umgebung';

  @override
  String envUnsavedBody(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count offene Tabs haben nicht gespeicherte Änderungen',
      one: '1 offener Tab hat nicht gespeicherte Änderungen',
    );
    return '$_temp0. Beim Wechsel der Umgebung werden alle Tabs geschlossen und diese Änderungen verworfen.';
  }

  @override
  String get envDiscardAndSwitch => 'Verwerfen und wechseln';

  @override
  String get adminPriceZones => 'Preiszonen';

  @override
  String get newPriceZone => 'Neue Preiszone';

  @override
  String get editPriceZone => 'Preiszone bearbeiten';

  @override
  String get sortOrder => 'Sortierreihenfolge';

  @override
  String get noPriceZones => 'Noch keine Preiszonen.';

  @override
  String get priceZoneDeleted => 'Preiszone gelöscht';

  @override
  String get delete => 'Löschen';

  @override
  String deletePriceZoneConfirm(String code) {
    return 'Preiszone $code löschen? Abgelehnt, wenn Preise oder Kunden sie verwenden.';
  }

  @override
  String get sortOrderInvalid =>
      'Die Sortierreihenfolge muss eine ganze Zahl sein.';

  @override
  String get envNotSaved =>
      'Erledigt, aber die Liste der Umgebungen konnte auf diesem Gerät nicht gespeichert werden.';

  @override
  String get tutTitle => 'Tutorial';

  @override
  String get tutBack => 'Zurück';

  @override
  String get tutNext => 'Weiter';

  @override
  String get tutAssist => 'Diesen Schritt für mich ausführen';

  @override
  String tutAssistFailed(String reason) {
    return 'Dieser Schritt konnte nicht abgeschlossen werden: $reason. Versuchen Sie es erneut.';
  }

  @override
  String get tutSkipStep => 'Schritt überspringen';

  @override
  String get tutPause => 'Pausieren';

  @override
  String get tutResume => 'Fortsetzen';

  @override
  String get tutPaused => 'Tutorial pausiert';

  @override
  String tutMenuPath(String path) {
    return 'Menüpfad · $path';
  }

  @override
  String tutShortcut(String path) {
    return 'Tutorial-Verknüpfung · $path';
  }

  @override
  String get tutAssistManual => 'So führen Sie diesen Schritt aus';

  @override
  String get tutAssistConfirm =>
      'Das Tutorial nimmt diese Änderungen für Sie vor und prüft das Ergebnis.';

  @override
  String get tutAssistRun => 'Schritt ausführen';

  @override
  String get tutAssistRunning => 'Der Schritt wird ausgeführt und geprüft…';

  @override
  String get tutShowControl => 'Bedienelement zeigen';

  @override
  String get tutShowInstructions => 'Anleitung zeigen';

  @override
  String get tutControlUnavailable =>
      'Das Bedienelement ist auf diesem Bildschirm nicht verfügbar. Öffnen Sie den entsprechenden Bereich und versuchen Sie es erneut.';

  @override
  String tutShortcutHelp(String keys) {
    return 'Drücken Sie $keys, um die Tastenkürzel für den aktuellen Bildschirm anzuzeigen.';
  }

  @override
  String get tutTakeMe => 'Dorthin gehen';

  @override
  String tutStepOf(int current, int total) {
    return 'Schritt $current von $total';
  }

  @override
  String get tutOfferTitle => 'Willkommen bei TradoCraft';

  @override
  String get tutOfferBody =>
      'Dies ist eine Tutorial-Umgebung. Möchten Sie eine geführte Tour, die Ihnen die App Schritt für Schritt mit Übungsdaten zeigt?';

  @override
  String get tutOfferStart => 'Tutorial starten';

  @override
  String get tutOfferLater => 'Nicht jetzt';

  @override
  String get tutLiveTitle => 'Das Tutorial läuft nicht mit Live-Daten';

  @override
  String get tutLiveBody =>
      'Das Tutorial legt Datensätze an und läuft daher nur in einer Test- oder Tutorial-Umgebung. Wechseln Sie in eine solche oder fügen Sie eine hinzu.';

  @override
  String get tutSwitchEnv => 'Umgebung wechseln';

  @override
  String get tutAddEnv => 'Umgebung hinzufügen';

  @override
  String get tutMapIntro =>
      'Arbeiten Sie die Kapitel der Reihe nach durch. Sie können ein Kapitel jederzeit pausieren, wiederholen oder überspringen.';

  @override
  String get tutStatusDone => 'Erledigt';

  @override
  String get tutStatusCurrent => 'Als Nächstes';

  @override
  String get tutStatusLocked => 'Gesperrt';

  @override
  String get tutStatusSkipped => 'Übersprungen';

  @override
  String get tutStatusPaused => 'In Arbeit';

  @override
  String get tutStart => 'Starten';

  @override
  String get tutReplay => 'Wiederholen';

  @override
  String tutFinishedTitle(String name) {
    return 'Kapitel $name abgeschlossen';
  }

  @override
  String tutFinishedNext(String name) {
    return 'Gut gemacht. Als Nächstes: $name. Starte es jetzt oder wähle es später in der Kapitelübersicht.';
  }

  @override
  String get tutFinishedLast =>
      'Das war das letzte Kapitel. Gut gemacht. Jedes Kapitel lässt sich in der Kapitelübersicht wiederholen.';

  @override
  String get tutStartNext => 'Nächstes Kapitel starten';

  @override
  String get tutBackToMap => 'Zurück zur Kapitelübersicht';

  @override
  String get tutSkipChapter => 'Kapitel überspringen';

  @override
  String get tutWelcomeTitle => 'Willkommen';

  @override
  String get tutWelcomeSummary =>
      'Orientierung: das Umgebungsband, die Tabs und die Tutorial-Steuerung.';

  @override
  String get tutWelcomeBannerTitle => 'Das Band oben';

  @override
  String get tutWelcomeBannerBody =>
      'Dieses Band zeigt immer, in welcher Umgebung Sie sind: Name und Art. Gelb steht für Test, Grün für Tutorial. Eine Live-Umgebung mit echten Daten hat kein Band; in der Liste Umgebungen ist sie blau. Das Tutorial läuft nur in Test- und Tutorial-Umgebungen, nichts davon berührt echte Daten.';

  @override
  String get tutWelcomeTabsTitle => 'Tabs und Bereiche';

  @override
  String get tutWelcomeTabsBody =>
      'Wählen Sie über Anwendung wechseln eine Kategorie. Ihre Module erscheinen links oder auf einem Telefon in der unteren Leiste. Ein geöffneter Datensatz, etwa ein Produkt oder ein Angebot, erscheint als Tab im Arbeitsbereich.';

  @override
  String get tutWelcomeControlsTitle => 'Diese Karte';

  @override
  String get tutWelcomeControlsBody =>
      'Ich bin Ihr Erzähler. „Weiter“ geht weiter, wenn ein Schritt nur eine Erklärung ist. Schritte, in denen Sie etwas tun sollen, sind von selbst erledigt, sobald Sie es getan haben. Mit „Zurück“ und „Schritt überspringen“ bewegen Sie sich frei, „Pausieren“ blendet mich bis „Fortsetzen“ aus.';

  @override
  String get tutWelcomeMenuTitle => 'Wo Sie mich finden';

  @override
  String get tutWelcomeMenuBody =>
      'Öffnen Sie das Kontomenü, dort finden Sie den Eintrag Tutorial. Er öffnet die Kapitelübersicht, in der Sie ein Kapitel jederzeit fortsetzen, wiederholen oder überspringen können.';

  @override
  String get tutWelcomeProductsTitle => 'Fangen wir an';

  @override
  String get tutWelcomeProductsBody =>
      'Öffnen Sie den Bereich Produkte. Das nächste Kapitel beginnt dort.';

  @override
  String get purchasing => 'Einkauf';

  @override
  String get tabSupplier => 'Lieferant';

  @override
  String get purchSuppliers => 'Lieferanten';

  @override
  String get purchNewSupplier => 'Neuer Lieferant';

  @override
  String get purchPaymentTerms => 'Zahlungsziel';

  @override
  String purchDays(int count) {
    return '$count Tage';
  }

  @override
  String get purchActiveOnly => 'Nur aktive';

  @override
  String get purchNameRequired => 'Der Name ist erforderlich.';

  @override
  String get purchCountryInvalid => 'Das Land muss ein 2-Buchstaben-Code sein.';

  @override
  String get purchCurrencyInvalid =>
      'Die Währung muss ein 3-Buchstaben-Code sein.';

  @override
  String get purchTermsInvalid =>
      'Das Zahlungsziel muss eine ganze Zahl von Tagen sein.';

  @override
  String get purchInactive => 'Inaktiv';

  @override
  String get purchPriceList => 'Preisliste';

  @override
  String get purchAddProduct => 'Produkt hinzufügen';

  @override
  String get purchEditPrice => 'Preis ändern';

  @override
  String get purchNoPrices => 'Noch keine Produkte in dieser Preisliste.';

  @override
  String get purchPickProduct => 'Wählen Sie ein Produkt.';

  @override
  String get purchPriceInvalid => 'Geben Sie einen gültigen Stückpreis ein.';

  @override
  String get purchMoqInvalid =>
      'Geben Sie eine gültige Mindestbestellmenge ein.';

  @override
  String get purchLeadInvalid =>
      'Die Lieferzeit muss eine ganze Zahl von Tagen sein.';

  @override
  String get purchSupplierArticleCode => 'Artikelnummer des Lieferanten';

  @override
  String get purchSupplierArticleName => 'Artikelbezeichnung des Lieferanten';

  @override
  String get purchMoq => 'Mindestbestellmenge';

  @override
  String get purchLeadTimeDays => 'Lieferzeit (Tage)';

  @override
  String get purchPreferred => 'Bevorzugter Lieferant';

  @override
  String get purchOrderMultiple => 'Bestellvielfaches';

  @override
  String get purchSupplierLink => 'Link zur Seite des Lieferanten';

  @override
  String get purchLinkInvalid => 'Der Link muss mit https:// beginnen.';

  @override
  String get purchPriceOnRequest => 'Preis auf Anfrage';

  @override
  String get purchPriceIndicative => 'Richtpreis';

  @override
  String get purchNonDiscountable => 'Lieferantenrabatt gilt nicht';

  @override
  String get purchListPriceHint =>
      'Gilt bei Änderung ab heute; leer lässt die Preise unverändert';

  @override
  String get purchPriceSets => 'Preise nach Datum';

  @override
  String purchPriceSetsTitle(String code) {
    return 'Preise von $code';
  }

  @override
  String get purchPriceSetsHelp =>
      'Die Preise ab einem Datum ersetzen die früheren vollständig. Geltende Preise können nicht geändert werden; fügen Sie neue Preise ab heute oder später hinzu.';

  @override
  String get purchNoPriceSets => 'Noch keine Listenpreise.';

  @override
  String get zmOpen => 'Lieferantenaufschläge';

  @override
  String zmTitle(String zone) {
    return 'Preise aus Lieferantenkatalogen: $zone';
  }

  @override
  String get zmHelp =>
      'Der Prozentsatz, der auf den Nettopreis des bevorzugten Lieferanten jedes Produkts aufgeschlagen wird. Es gilt der genaueste Aufschlag: Produktfamilie bei einem Lieferanten, Produktfamilie, Lieferant, dann der Aufschlag für alle Lieferanten. Preise ändern sich erst, wenn ein Vorschlag gespeichert wird.';

  @override
  String get zmDefault => 'Aufschlag für alle Lieferanten (%)';

  @override
  String get zmDefaultHelp =>
      'Leer: nur die Lieferanten unten werden verwendet.';

  @override
  String get zmMarkup => 'Aufschlag (%)';

  @override
  String get zmAddSupplier => 'Lieferant hinzufügen';

  @override
  String get zmSave => 'Aufschläge speichern';

  @override
  String get zmSaved =>
      'Aufschläge gespeichert. Preise ändern sich erst, wenn ein Vorschlag gespeichert wird.';

  @override
  String get zmPickSupplier =>
      'Wählen Sie für jeden Aufschlag einen Lieferanten.';

  @override
  String get zmPercentInvalid =>
      'Ein Aufschlag ist ein Prozentsatz über -100 und höchstens 10000.';

  @override
  String get zmDuplicateSupplier =>
      'Ein Lieferant kann nur einen Aufschlag haben.';

  @override
  String get zmShowProposal => 'Vorschlag anzeigen';

  @override
  String zmProposalHeader(String date, String step) {
    return 'Ab $date, gerundet auf $step';
  }

  @override
  String get zmNoLines =>
      'Kein Produkt mit bevorzugtem Lieferanten hat einen Aufschlag in dieser Zone.';

  @override
  String get zmNetPrice => 'Nettopreis';

  @override
  String get zmCurrent => 'Aktuell';

  @override
  String get zmProposed => 'Vorschlag';

  @override
  String get zmIndicative => 'Richtpreis';

  @override
  String get zmIncludeIndicative =>
      'Auch Richtpreise von Lieferanten verwenden';

  @override
  String zmStore(int count) {
    return '$count Zonenpreise speichern';
  }

  @override
  String zmStored(int written, String date, int skipped) {
    return '$written Zonenpreise ab $date gespeichert; $skipped unverändert gelassen.';
  }

  @override
  String get zmStatusNew => 'Neu';

  @override
  String get zmStatusChange => 'Änderung';

  @override
  String get zmStatusUnchanged => 'Unverändert';

  @override
  String get zmStatusFixed => 'An diesem Datum gilt bereits ein Preis';

  @override
  String get zmStatusPriceOnRequest => 'Preis auf Anfrage';

  @override
  String get zmStatusNoPrice => 'Kein Lieferantenpreis';

  @override
  String get zmStatusCurrency => 'Andere Währung';

  @override
  String get zmFamily => 'Produktfamilie';

  @override
  String get zmEverySupplier => 'Alle Lieferanten';

  @override
  String get zmAddFamily => 'Produktfamilie hinzufügen';

  @override
  String get zmPickFamily =>
      'Wählen Sie für jeden Familienaufschlag eine Produktfamilie.';

  @override
  String get zmDuplicateFamily =>
      'Eine Produktfamilie kann je Lieferant nur einen Aufschlag haben.';

  @override
  String purchPriceSetFrom(String date) {
    return 'Ab $date';
  }

  @override
  String get purchPriceInEffect => 'Gültig';

  @override
  String get purchPricePlanned => 'Geplant';

  @override
  String get purchPriceEarlier => 'Früher';

  @override
  String get purchNewPriceSet => 'Neue Preise ab einem Datum';

  @override
  String get purchPricesStartOn => 'Preise gelten ab';

  @override
  String get purchFromQuantity => 'Ab Menge';

  @override
  String get purchAddBreak => 'Mengenstaffel hinzufügen';

  @override
  String get purchPickStartDate =>
      'Wählen Sie das Datum, ab dem die Preise gelten.';

  @override
  String get purchBreakInvalid =>
      'Geben Sie in jeder Zeile eine Menge über null und einen Preis ein.';

  @override
  String get purchBreakDuplicate => 'Eine Menge ist doppelt aufgeführt.';

  @override
  String purchDeletePriceSetConfirm(String date) {
    return 'Die geplanten Preise ab $date löschen?';
  }

  @override
  String purchRemoveProductConfirm(String code) {
    return '$code aus dieser Preisliste entfernen?';
  }

  @override
  String purchMoqValue(String qty) {
    return 'MBM $qty';
  }

  @override
  String purchLeadValue(int days) {
    return 'Lieferzeit $days T';
  }

  @override
  String get purchNoSuppliers => 'Keine Lieferanten gefunden.';

  @override
  String get purchOrders => 'Bestellungen';

  @override
  String get purchNewOrder => 'Neue Bestellung';

  @override
  String get purchNoOrders => 'Keine Bestellungen gefunden.';

  @override
  String get purchOrderNumber => 'Nummer';

  @override
  String get purchSupplier => 'Lieferant';

  @override
  String get purchAllSuppliers => 'Alle Lieferanten';

  @override
  String get purchOrderDate => 'Bestelldatum';

  @override
  String get purchExpectedDate => 'Gewünschter Liefertermin';

  @override
  String get purchStatusDraft => 'Entwurf';

  @override
  String get purchStatusApproved => 'genehmigt';

  @override
  String get purchStatusSent => 'gesendet';

  @override
  String get purchStatusPartial => 'teilweise erhalten';

  @override
  String get purchStatusReceived => 'erhalten';

  @override
  String get purchStatusCancelled => 'storniert';

  @override
  String get purchLines => 'Positionen';

  @override
  String get purchAddLine => 'Position hinzufügen';

  @override
  String get purchGoodsPickSupplier =>
      'Wählen Sie einen Lieferanten, um seine Artikel zu sehen.';

  @override
  String get purchGoodsEmpty =>
      'Dieser Lieferant hat noch keine Produkte in seiner Preisliste. Fügen Sie unten unter \"Weitere Produkte\" Produkte zu dieser Bestellung hinzu oder pflegen Sie die Preisliste später.';

  @override
  String get purchGoodsNoMatch => 'Kein Artikel passt zum Filter.';

  @override
  String get purchGoodsFilter => 'Artikel filtern';

  @override
  String get purchGoodsHeader =>
      'Artikel dieses Lieferanten: Haken setzen, was bestellt werden soll';

  @override
  String purchGoodsBelowMoq(String qty) {
    return 'Unter der Mindestbestellmenge ($qty)';
  }

  @override
  String get purchGoodsCleared =>
      'Die gewählten Artikel wurden entfernt, weil der Lieferant gewechselt wurde.';

  @override
  String get purchGoodsOther => 'Weitere Produkte (nicht in der Preisliste)';

  @override
  String purchGoodsSummary(int count, String total) {
    return '$count Positionen, Summe $total';
  }

  @override
  String get purchGoodsLoadFailed =>
      'Die Artikel des Lieferanten konnten nicht geladen werden. Sie können weiterhin unter \"Weitere Produkte\" Produkte hinzufügen oder es erneut versuchen.';

  @override
  String purchGoodsMixedCurrencies(int count, String currencies) {
    return '$count Positionen in gemischten Währungen ($currencies): keine Gesamtsumme';
  }

  @override
  String get purchPickSupplier => 'Wählen Sie einen Lieferanten.';

  @override
  String get purchLineQtyInvalid =>
      'Die Menge muss größer als null sein, mit höchstens 4 Dezimalstellen.';

  @override
  String get purchLinePriceInvalid =>
      'Der Stückpreis muss null oder größer sein, mit höchstens 4 Dezimalstellen.';

  @override
  String get purchNeedLine => 'Fügen Sie mindestens eine Position hinzu.';

  @override
  String get purchApprove => 'Genehmigen';

  @override
  String get purchCancelOrder => 'Bestellung stornieren';

  @override
  String purchCancelOrderConfirm(String number) {
    return 'Bestellung $number stornieren? Das kann nicht rückgängig gemacht werden.';
  }

  @override
  String get purchKeepOrder => 'Bestellung behalten';

  @override
  String get purchQtyReceived => 'Erhalten';

  @override
  String get purchLineTotal => 'Positionssumme';

  @override
  String get purchSubtotal => 'Zwischensumme';

  @override
  String get purchTax => 'MwSt.';

  @override
  String get tabPurchaseOrder => 'Bestellung';

  @override
  String get purchReceiveGoods => 'Ware annehmen';

  @override
  String purchReceiveTitle(String number) {
    return 'Ware für $number annehmen';
  }

  @override
  String get purchReceiveDestination => 'Ziellagerplatz';

  @override
  String get purchReceiveQty => 'Anzunehmende Menge';

  @override
  String purchReceiveRemaining(String qty) {
    return 'Offen: $qty';
  }

  @override
  String get purchReceiveSerialsHelp => 'Eine Seriennummer pro Zeile';

  @override
  String get purchDeliveryNote => 'Lieferschein des Lieferanten';

  @override
  String purchReceiveQtyInvalid(String product, String max) {
    return '$product: Menge zwischen 0 und $max eingeben.';
  }

  @override
  String purchReceiveLotNeeded(String product) {
    return '$product: Chargennummer eingeben.';
  }

  @override
  String purchReceiveSerialWhole(String product) {
    return '$product: Die Menge muss eine ganze Zahl sein.';
  }

  @override
  String purchReceiveSerialCount(String product, int count) {
    return '$product: genau $count verschiedene Seriennummern eingeben.';
  }

  @override
  String get purchReceiveNothing =>
      'Für mindestens eine Position eine Menge eingeben.';

  @override
  String get purchReceiveLocationNeeded => 'Ziellagerplatz wählen.';

  @override
  String get purchReceiveUnsettled =>
      'Der Wareneingang wurde möglicherweise schon gebucht. Erneut buchen sendet denselben Wareneingang; er wird nicht doppelt gebucht.';

  @override
  String purchReceiptBooked(String number) {
    return 'Wareneingang $number gebucht.';
  }

  @override
  String purchReceiptBookedAsFirstSent(String number) {
    return 'Wareneingang $number wurde wie zuerst gesendet gebucht; die Änderungen danach wurden nicht gebucht.';
  }

  @override
  String get purchOpenReceipt => 'Wareneingang öffnen';

  @override
  String get purchReceipts => 'Wareneingänge';

  @override
  String get purchReceivedDate => 'Erhalten';

  @override
  String get purchOpenOrder => 'Bestellung';

  @override
  String get tabGoodsReceipt => 'Wareneingang';

  @override
  String get setupTitle => 'Neues Unternehmen einrichten';

  @override
  String get setupOffer => 'Neues Unternehmen einrichten';

  @override
  String get setupOfferHint => 'Dieser Server hat noch kein Unternehmen.';

  @override
  String setupServer(String url) {
    return 'Server: $url';
  }

  @override
  String setupStepOf(int n, int total) {
    return 'Schritt $n von $total';
  }

  @override
  String get setupStepCompany => 'Unternehmen';

  @override
  String get setupStepRegion => 'Land, Währung und Sprache';

  @override
  String get setupStepAdmin => 'Administrator';

  @override
  String get setupStepToken => 'Einrichtungstoken';

  @override
  String get setupStepReview => 'Überprüfung';

  @override
  String get setupCompanyName => 'Name des Unternehmens';

  @override
  String get setupLegalName => 'Rechtlicher Name (optional)';

  @override
  String get setupVatNumber => 'USt-IdNr. (optional)';

  @override
  String get setupCountry => 'Ländercode (2 Buchstaben, z. B. BE)';

  @override
  String get setupCurrency => 'Währung (3 Buchstaben, z. B. EUR)';

  @override
  String get setupLanguage => 'Standardsprache';

  @override
  String get setupAdminEmail => 'E-Mail des Administrators';

  @override
  String get setupAdminName => 'Name des Administrators';

  @override
  String get setupToken => 'Einrichtungstoken';

  @override
  String get setupTokenHelp => 'Der Wert von BOOTSTRAP_TOKEN auf dem Server.';

  @override
  String get setupErrName => 'Geben Sie den Namen des Unternehmens ein.';

  @override
  String get setupErrVat =>
      'Eine USt-IdNr. hat 4 bis 20 Buchstaben und Ziffern.';

  @override
  String get setupErrCountry => 'Geben Sie einen zweistelligen Ländercode ein.';

  @override
  String get setupErrCurrency =>
      'Geben Sie einen dreistelligen Währungscode ein.';

  @override
  String get setupErrEmail => 'Geben Sie eine gültige E-Mail-Adresse ein.';

  @override
  String get setupErrAdminName => 'Geben Sie den Namen des Administrators ein.';

  @override
  String get setupErrToken => 'Geben Sie das Einrichtungstoken ein.';

  @override
  String get setupNext => 'Weiter';

  @override
  String get setupBack => 'Zurück';

  @override
  String get setupCreate => 'Unternehmen anlegen';

  @override
  String get setupReviewHint =>
      'Prüfen Sie die Angaben. Auf diesem Server kann nur einmal ein Unternehmen angelegt werden.';

  @override
  String get setupErr403 => 'Das Einrichtungstoken fehlt oder ist falsch.';

  @override
  String get setupErr404 =>
      'Die Einrichtung ist auf diesem Server deaktiviert. Setzen Sie BOOTSTRAP_TOKEN auf dem Server und starten Sie ihn neu.';

  @override
  String get setupErr409 => 'Dieser Server hat bereits ein Unternehmen.';

  @override
  String setupDone(String name) {
    return 'Unternehmen $name angelegt.';
  }

  @override
  String setupDoneDev(String email) {
    return 'Anmeldung als $email.';
  }

  @override
  String setupDoneOidc(String email) {
    return 'Melden Sie sich über Ihren Identitätsanbieter mit $email an: Dieses Konto ist der Administrator.';
  }

  @override
  String get setupToLogin => 'Zur Anmeldung';

  @override
  String get setupAddOfferTitle => 'Diesen Server einrichten?';

  @override
  String get setupAddOfferBody =>
      'Dieser Server hat noch kein Unternehmen. Jetzt eines einrichten?';

  @override
  String get setupLater => 'Später';

  @override
  String get finMatchColumn => 'Abgleich';

  @override
  String get finance => 'Finanzen';

  @override
  String get finSupplierInvoices => 'Eingangsrechnungen';

  @override
  String get finSettings => 'Einstellungen';

  @override
  String get tabSupplierInvoice => 'Eingangsrechnung';

  @override
  String get finNewInvoice => 'Neue Eingangsrechnung';

  @override
  String get finNoInvoices => 'Keine Eingangsrechnungen gefunden.';

  @override
  String get finInvoiceNumber => 'Rechnungsnummer';

  @override
  String get finInternalNumber => 'Interne Nummer';

  @override
  String get finInvoiceDate => 'Rechnungsdatum';

  @override
  String get finDueDate => 'Fälligkeitsdatum';

  @override
  String get finStatusDraft => 'Entwurf';

  @override
  String get finStatusMatched => 'abgeglichen';

  @override
  String get finStatusDisputed => 'beanstandet';

  @override
  String get finStatusApproved => 'freigegeben';

  @override
  String get finPaymentPaid => 'bezahlt';

  @override
  String get finMatchOk => 'in Ordnung';

  @override
  String get finMatchNotReceived => 'nicht erhalten';

  @override
  String get finMatchOverInvoiced => 'überfakturiert';

  @override
  String get finMatchPriceVariance => 'Preisabweichung';

  @override
  String get finMatchNoPoLine => 'keine Bestellposition';

  @override
  String get finOrderOptional => 'Bestellung (optional)';

  @override
  String get finNoOrder => 'Keine Bestellung';

  @override
  String get finOrderPrefillHint =>
      'Die Positionen werden aus dem erhaltenen, noch nicht berechneten Wareneingang übernommen.';

  @override
  String get finNumberRequired =>
      'Die Rechnungsnummer ist erforderlich (höchstens 64 Zeichen).';

  @override
  String get finLineDescriptionRequired =>
      'Eine Freitextposition braucht eine Beschreibung.';

  @override
  String get finVatInvalid =>
      'Der MwSt-Satz muss zwischen 0 und 100 liegen, mit höchstens 2 Dezimalstellen.';

  @override
  String get finOrdered => 'Bestellt';

  @override
  String get finInvoiced => 'Berechnet';

  @override
  String get finOrderPrice => 'Bestellpreis';

  @override
  String get finInvoicePrice => 'Rechnungspreis';

  @override
  String get finVariance => 'Abweichung';

  @override
  String get finMatches =>
      'Die Rechnung stimmt mit Bestellung und Wareneingängen überein.';

  @override
  String get finNotMatches =>
      'Die Rechnung stimmt nicht mit Bestellung und Wareneingängen überein.';

  @override
  String finTolerances(String qty, String price) {
    return 'Toleranzen: Menge $qty %, Preis $price %';
  }

  @override
  String get finSubmitMatch => 'Abgleich prüfen';

  @override
  String get finApprove => 'Freigeben';

  @override
  String get finOverrideTitle => 'Trotz Abweichung freigeben';

  @override
  String get finOverrideHelp =>
      'Die Rechnung stimmt nicht überein. Geben Sie den Grund für die Freigabe an; er wird mit der Freigabe gespeichert.';

  @override
  String get finOverrideReason => 'Grund der Ausnahme';

  @override
  String get finReasonRequired => 'Ein Grund ist erforderlich.';

  @override
  String get finDispute => 'Beanstanden';

  @override
  String get finDisputeReason => 'Grund der Beanstandung';

  @override
  String get finReopen => 'Wieder öffnen';

  @override
  String get finPaymentNotPaid => 'unbezahlt';

  @override
  String get finPaymentPartial => 'teilweise bezahlt';

  @override
  String get finDeleteDraft => 'Entwurf löschen';

  @override
  String finDeleteConfirm(String number) {
    return 'Rechnung $number löschen? Das kann nicht rückgängig gemacht werden.';
  }

  @override
  String get finNetTotal => 'Netto';

  @override
  String get finGrossTotal => 'Gesamt inkl. MwSt';

  @override
  String get finDisputeReasonShown => 'Grund der Beanstandung';

  @override
  String get finOverrideShown => 'Grund der Ausnahme';

  @override
  String get finAmountDue => 'Offener Betrag';

  @override
  String get finPurchaseOrder => 'Bestellung';

  @override
  String get finQuantityTolerance => 'Mengentoleranz (%)';

  @override
  String get finPriceTolerance => 'Preistoleranz (%)';

  @override
  String get finToleranceInvalid =>
      'Geben Sie einen Prozentsatz zwischen 0 und 100 ein.';

  @override
  String get finSettingsSaved => 'Einstellungen gespeichert.';

  @override
  String get finSettingsHelp =>
      'Größte akzeptierte Abweichung zwischen Bestellung und Rechnung, bevor eine Position als Abweichung gilt.';

  @override
  String get custPeppolId => 'Peppol-Adresse';

  @override
  String get custPeppolHelp =>
      'Zum Beispiel 0208:0403170701. Für ein belgisches Unternehmen leer lassen: sie ergibt sich aus der USt-IdNr.';

  @override
  String get custPeppolInvalid =>
      'Vier Ziffern, ein Doppelpunkt und eine Nummer, wie 0208:0403170701.';

  @override
  String get custInvoiceReference => 'Referenz auf elektronischen Rechnungen';

  @override
  String get eiTitle => 'Elektronische Rechnung';

  @override
  String get eiSettings => 'E-Rechnung';

  @override
  String eiReady(String recipient) {
    return 'Vollständig. Empfänger auf Peppol: $recipient.';
  }

  @override
  String get eiNotApplicable =>
      'Nicht nötig: ein Privatkunde oder ein Kunde ohne Peppol-Adresse.';

  @override
  String get eiFixFirst => 'Vor dem Buchen beheben:';

  @override
  String get eiIncomplete =>
      'Die elektronische Rechnung kann noch nicht erstellt werden:';

  @override
  String get eiRefresh => 'Aktuelle Daten von Kunde und Unternehmen übernehmen';

  @override
  String get eiOpenCustomer => 'Kunde öffnen';

  @override
  String get eiOpenSettings => 'E-Rechnungs-Einstellungen öffnen';

  @override
  String get eiRequiredToPost =>
      'Buchen verweigern, wenn aus der Rechnung keine elektronische werden kann';

  @override
  String get eiRequiredHelp =>
      'Für Rechnungen und Gutschriften zwischen zwei belgischen Unternehmen.';

  @override
  String get eiIban => 'Konto, auf das Kunden zahlen (IBAN)';

  @override
  String get eiIbanHelp =>
      'Steht auf Rechnungen und in elektronischen Rechnungen. Gebuchte Rechnungen behalten ihr Konto.';

  @override
  String get cbPaymentReference => 'Zahlungsreferenz';

  @override
  String get cbPayTo => 'Zahlbar auf IBAN';

  @override
  String get cbPostedWithoutIban =>
      'Diese Rechnung wurde ohne IBAN gebucht: Sie nennt kein Konto für die Zahlung.';

  @override
  String get cbNoIban =>
      'Für das Unternehmen ist keine gültige IBAN hinterlegt: Die Rechnung nennt kein Konto für die Zahlung.';

  @override
  String get eiOwnAddress => 'Peppol-Adresse des Unternehmens';

  @override
  String eiAddressInUse(String address) {
    return 'In Verwendung: $address';
  }

  @override
  String get eiAddressNone =>
      'Noch keine. Sie ergibt sich aus einer belgischen USt-IdNr. oder wird hier eingegeben.';

  @override
  String get eiZeroVat => 'Inländische Zeilen mit 0 % USt';

  @override
  String get eiZeroUndecided => 'Nicht festgelegt';

  @override
  String get eiZeroRated => 'Mit Nullsatz besteuert';

  @override
  String get eiZeroExempt => 'Von der USt befreit';

  @override
  String get eiZeroReason => 'Grund der Befreiung, wie ihn der Kunde liest';

  @override
  String get eiUnits => 'Einheitencodes';

  @override
  String get eiUnitsHelp =>
      'Jede Einheit auf einer elektronischen Rechnung braucht ihren UN/ECE-Code, zum Beispiel H87 (Stück), KGM (Kilogramm), MTR (Meter), HUR (Stunde) oder XBX (Karton). Gilt für alle Unternehmen.';

  @override
  String eiProblemUnit(String value) {
    return 'Die Einheit \"$value\" hat keinen UN/ECE-Code.';
  }

  @override
  String get eiProblemZeroVat =>
      'Die Einstellungen legen nicht fest, ob inländische Zeilen mit 0 % dem Nullsatz unterliegen oder befreit sind.';

  @override
  String get eiProblemExemption => 'Der Grund der USt-Befreiung fehlt.';

  @override
  String eiProblemRate(String value) {
    return 'Es gibt keinen Wechselkurs für $value am Rechnungsdatum.';
  }

  @override
  String get eiProblemSellerVat =>
      'Die USt-IdNr. des Unternehmens fehlt oder ist ungültig.';

  @override
  String get eiProblemSellerAddress =>
      'Die Peppol-Adresse des Unternehmens fehlt oder ist ungültig.';

  @override
  String eiProblemIban(String value) {
    return 'Das Bankkonto \"$value\" des Unternehmens ist keine gültige IBAN.';
  }

  @override
  String get eiProblemBuyerVat =>
      'Die USt-IdNr. des Kunden fehlt auf diesem Beleg oder ist ungültig.';

  @override
  String get eiProblemBuyerAddress =>
      'Die Peppol-Adresse des Kunden fehlt oder ist ungültig.';

  @override
  String get eiProblemCountry =>
      'Das Land des Kunden oder des Unternehmens ist ungültig.';

  @override
  String get eiProblemDelivery =>
      'Lieferdatum oder Lieferadresse fehlt; eine Lieferung in ein anderes EU-Land braucht sie.';

  @override
  String get eiAttention => 'Braucht Aufmerksamkeit';

  @override
  String get eiStatusNotSent => 'Nicht gesendet';

  @override
  String get eiStatusQueued => 'Wartet auf Versand';

  @override
  String get eiStatusSending => 'Wird gesendet';

  @override
  String get eiStatusAccepted => 'Unterwegs';

  @override
  String get eiStatusDelivered => 'Zugestellt';

  @override
  String get eiStatusRejected => 'Nicht angekommen';

  @override
  String get eiStatusFailed => 'Senden fehlgeschlagen';

  @override
  String get eiStatusUnknown => 'Unbekannt, ob sie gesendet wurde';

  @override
  String get eiStatusOther => 'Auf anderem Weg zugestellt';

  @override
  String get eiStatusWithdrawn => 'Nicht gesendet, zurückgezogen';

  @override
  String get eiSend => 'Über Peppol senden';

  @override
  String get eiSendAgain => 'Erneut senden';

  @override
  String get eiRetry => 'Jetzt prüfen';

  @override
  String get eiWithdraw => 'Nicht senden';

  @override
  String get eiArrived => 'Sie ist angekommen';

  @override
  String get eiNotArrived => 'Sie wurde nicht gesendet';

  @override
  String get eiUnknownHelp =>
      'Der Zugangspunkt gab keine klare Antwort. TradoCraft sucht die Rechnung einen Tag lang selbst. Suchen Sie sie danach beim Anbieter oder fragen Sie den Kunden. Wählen Sie „Sie ist angekommen“ nur, wenn der Anbieter sie als zugestellt zeigt oder der Kunde sie hat. Hat der Anbieter sie, aber noch nicht zugestellt, klicken Sie auf „Jetzt prüfen“. Wenn Sie angeben, dass sie nicht gesendet wurde, obwohl sie es wurde, kann der Kunde sie zweimal erhalten.';

  @override
  String get eiNotOnPeppol =>
      'Der Kunde kann dies nicht über Peppol empfangen. Prüfen Sie die Peppol-Adresse, oder stellen Sie die Rechnung auf anderem Weg zu und erfassen Sie das.';

  @override
  String get eiNotConnected =>
      'Es besteht keine Verbindung zu einem Peppol-Zugangspunkt, daher wird nichts gesendet.';

  @override
  String eiNextTry(String time) {
    return 'Nächster Versuch: $time';
  }

  @override
  String get eiHistory => 'Verlauf';

  @override
  String get eiRecordOther => 'Andere Zustellung erfassen';

  @override
  String get eiMethodEmail => 'Per E-Mail';

  @override
  String get eiMethodPost => 'Per Post';

  @override
  String get eiMethodPortal => 'Im Portal des Kunden';

  @override
  String get eiMethodOther => 'Auf anderem Weg';

  @override
  String get eiMethod => 'Wie';

  @override
  String get eiDeliveredOn => 'Datum';

  @override
  String get eiNote => 'Notiz';

  @override
  String get eiConnection => 'Verbindung mit Peppol';

  @override
  String get eiConnectionHelp =>
      'Rechnungen gehen über Recommand. Der Schlüssel wird nicht hier eingegeben: ein Administrator des Servers gibt ihn dem Worker.';

  @override
  String get eiProviderCompany => 'Unternehmens-ID bei Recommand';

  @override
  String get eiSecretRef => 'Name des Schlüssels im Worker';

  @override
  String eiSecretHelp(String ref) {
    return 'Der Worker braucht EINVOICE_SECRET_$ref und EINVOICE_BIND_$ref.';
  }

  @override
  String get eiConnectionActive => 'Verbindung ist eingeschaltet';

  @override
  String get eiTestAccount => 'Dies ist ein Testkonto';

  @override
  String get eiTestOnly =>
      'Diese Umgebung sendet nur an ein Testkonto des Anbieters.';

  @override
  String get eiAutoSend => 'Eine Rechnung senden, sobald sie gebucht ist';

  @override
  String get eiAutoSendHelp =>
      'Beenden Sie zuerst den Versand dieser Rechnungen aus Ihrem Buchhaltungsprogramm, sonst erhalten Kunden sie doppelt.';

  @override
  String get eiChecking => 'Der Worker hat dieses Konto noch nicht geprüft.';

  @override
  String eiWorks(String time) {
    return 'Das Konto funktioniert. Zuletzt geprüft: $time';
  }

  @override
  String get eiConnectionSave => 'Verbindung speichern';

  @override
  String get finCreateInvoice => 'Eingangsrechnung anlegen';

  @override
  String get userRoleFinance => 'Finanzen';

  @override
  String get userRoleAccountant => 'Buchhalter';

  @override
  String get userRoleDeployer => 'Bereitstellung';

  @override
  String get moduleFinance => 'Finanzen';

  @override
  String get productionDivisionMembers => 'Mitglieder';

  @override
  String get productionDivisionNoMembers => 'Keine Mitglieder';

  @override
  String get productionScopeMine => 'Meine Bereiche';

  @override
  String get productionScopeAll => 'Alle Bereiche';

  @override
  String get productionScopeEmpty =>
      'Keine Aufträge in Ihren Bereichen. Aufträge ohne Bereich sind eingeschlossen.';

  @override
  String get productionShowAllDivisions => 'Alle Bereiche anzeigen';

  @override
  String get productionYourDivisions => 'Ihre Bereiche';

  @override
  String get setupErrInsecure =>
      'Das Einrichtungstoken wird nicht über eine unverschlüsselte Verbindung an einen anderen Rechner gesendet. Verwenden Sie eine https://-Adresse (reines http ist nur für localhost erlaubt).';

  @override
  String get setupUnavailable =>
      'Die Einrichtung ist auf diesem Server nicht verfügbar: Er hat bereits ein Unternehmen, oder die Einrichtung ist deaktiviert.';

  @override
  String get setupErrRedirect =>
      'Der Server hat die Anfrage umgeleitet, daher wurde das Einrichtungstoken nicht weitergesendet. Prüfen Sie die Serveradresse (verwenden Sie die endgültige https://-Adresse).';

  @override
  String get tutSuppliersTitle => 'Lieferanten';

  @override
  String get tutSuppliersSummary =>
      'Hut: Einkäufer. Legen Sie zwei Lieferanten an und geben Sie ihnen eine Preisliste für Ihre Komponenten.';

  @override
  String get tutSuppliersNeedsTitle =>
      'Zuerst Kapitel 1 (Förderbänder & Motoren)';

  @override
  String get tutSuppliersNeedsBody =>
      'Dieses Kapitel benötigt die vier Kernprodukte aus Kapitel 1 (Förderbänder & Motoren: MOT-3P-055, VFD-3P-055, CONV-BELT-1M) und Kapitel 2 (SPS, Parallellizenzen & Netzwerk: PLC-BASE) und konnte sie nicht finden. Kehren Sie zur Übersicht zurück und schließen Sie diese Kapitel zuerst ab.';

  @override
  String get tutSuppliersOpenTitle => 'Setzen Sie den Einkäufer-Hut auf';

  @override
  String get tutSuppliersOpenBody =>
      'Ihre Komponenten müssen von irgendwoher kommen. Öffnen Sie Einkauf im Menü: Die Lieferantenliste ist das erste Segment.';

  @override
  String get tutSuppliersSupplierATitle => 'Der erste Lieferant';

  @override
  String get tutSuppliersSupplierABody =>
      'Legen Sie einen Lieferanten mit Code TUT-SUP-A und Name Voltaic Drives Ltd an. Code und Name sind die einzigen Pflichtfelder; Zahlungsbedingungen, USt-IdNr. und Kontaktdaten können später folgen.';

  @override
  String get tutSuppliersSupplierBTitle => 'Ein zweiter Lieferant';

  @override
  String get tutSuppliersSupplierBBody =>
      'Ein Einkäufer vergleicht gern. Legen Sie einen zweiten Lieferanten mit Code TUT-SUP-B und Name Ironbridge Frames an.';

  @override
  String get tutSuppliersOpenATitle => 'Öffnen Sie den ersten Lieferanten';

  @override
  String get tutSuppliersOpenABody =>
      'Öffnen Sie Voltaic Drives Ltd in der Liste. Die Preisliste steht unten auf dem Lieferantenbildschirm.';

  @override
  String get tutSuppliersPriceMotorTitle => 'Ein Preis für den Motor';

  @override
  String get tutSuppliersPriceMotorBody =>
      'Fügen Sie MOT-3P-055 der Preisliste hinzu: Stückpreis 120, Lieferzeit 14 Tage, Mindestbestellmenge 5. Bestellungen füllen ihre Positionen damit vor.';

  @override
  String get tutSuppliersPriceMotorHint =>
      'Wählen Sie das Produkt über das Suchfeld im Dialog; tippen Sie MOT-3P-055.';

  @override
  String get tutSuppliersPriceFrameTitle => 'Ein Preis für den VFD';

  @override
  String get tutSuppliersPriceFrameBody =>
      'Dasselbe für VFD-3P-055: Stückpreis 45, Lieferzeit 10 Tage, Mindestbestellmenge 5.';

  @override
  String get tutSuppliersPriceControllerTitle => 'Ein Preis für die Steuerung';

  @override
  String get tutSuppliersPriceControllerBody =>
      'Und PLC-BASE: Stückpreis 30, Lieferzeit 7 Tage, Mindestbestellmenge 5. Dieser Lieferant deckt nun alle drei Komponenten ab.';

  @override
  String get tutSuppliersOpenBTitle => 'Öffnen Sie den zweiten Lieferanten';

  @override
  String get tutSuppliersOpenBBody =>
      'Gehen Sie zurück zur Liste und öffnen Sie Ironbridge Frames.';

  @override
  String get tutSuppliersPriceMotorBTitle => 'Ein Konkurrenzpreis';

  @override
  String get tutSuppliersPriceMotorBBody =>
      'Geben Sie auch diesem Lieferanten einen Preis für MOT-3P-055: Stückpreis 135, Lieferzeit 5 Tage, Mindestbestellmenge 1. Teurer, aber schneller; bei solchen Entscheidungen hilft eine Preisliste.';

  @override
  String get tutSuppliersDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutSuppliersDoneBody =>
      'Ein Lieferant ist ein Datensatz mit Zahlungsbedingungen und Kontakten; seine Preisliste verknüpft ihn mit Produkten samt Preis, Lieferzeit und Mindestbestellmenge. Als Nächstes: die Ware bestellen.';

  @override
  String get tutBuyingTitle => 'Einkaufen und Wareneingang';

  @override
  String get tutBuyingSummary =>
      'Hüte: Einkäufer und Wareneingang. Bestellen Sie die Komponenten, senden Sie die Bestellung und nehmen Sie die Ware in zwei Lieferungen an.';

  @override
  String get tutBuyingNeedsTitle =>
      'Zuerst Kapitel 1 (Förderbänder & Motoren) und 5';

  @override
  String get tutBuyingNeedsBody =>
      'Dieses Kapitel braucht die Produkte aus Kapitel 1 (Förderbänder & Motoren) und den Lieferanten Voltaic Drives Ltd mit Preisliste aus Kapitel 5 und hat die Produkte nicht gefunden. Schließen Sie diese Kapitel zuerst ab.';

  @override
  String get tutBuyingOpenTitle => 'Die Bestellliste';

  @override
  String get tutBuyingOpenBody =>
      'Öffnen Sie Einkauf. Neben Lieferanten gibt es ein Segment für Bestellungen; öffnen Sie es.';

  @override
  String get tutBuyingOrderTitle => 'Bestellen Sie die Komponenten';

  @override
  String get tutBuyingOrderBody =>
      'Legen Sie eine Bestellung an Voltaic Drives Ltd an. Nach der Wahl des Lieferanten werden seine Artikel aufgelistet: Haken Sie MOT-3P-055, VFD-3P-055 und PLC-BASE an, setzen Sie die Menge jeweils auf 30 und speichern Sie. Die Preise kommen aus der Preisliste.';

  @override
  String get tutBuyingOrderHint =>
      'Wählen Sie zuerst den Lieferanten. Beim Anhaken wird die Mindestbestellmenge (oder 1) eingetragen; tippen Sie stattdessen 30 in das Mengenfeld. Mit dem Filterfeld finden Sie ein Produkt schnell.';

  @override
  String get tutBuyingOpenOrderTitle => 'Der Bestellbildschirm';

  @override
  String get tutBuyingOpenOrderBody =>
      'Öffnen Sie die gerade angelegte Bestellung. Eine Bestellung ist zuerst ein Entwurf; die Schaltflächen oben folgen ihrem Verlauf: genehmigen, senden, empfangen.';

  @override
  String get tutBuyingApproveTitle => 'Genehmigen Sie die Bestellung';

  @override
  String get tutBuyingApproveBody =>
      'Genehmigen ist ein eigenes Recht, so kann ein Einkäufer Bestellungen vorbereiten, die ein Manager freigibt. Als Admin tragen Sie beide Hüte: Drücken Sie Genehmigen.';

  @override
  String get tutBuyingSendTitle => 'An den Lieferanten senden';

  @override
  String get tutBuyingSendBody =>
      'Drücken Sie Senden. Die Bestellung wird als gesendet markiert und der Lieferant erhält sie. In Test- und Tutorial-Umgebungen wird ausgehende E-Mail nur in Dateien auf dem Server geschrieben, nichts verlässt das Haus.';

  @override
  String get tutBuyingOpenWarehousesTitle => 'Wohin kommt die Ware?';

  @override
  String get tutBuyingOpenWarehousesBody =>
      'Ware braucht einen Platz, bevor sie angenommen werden kann. Öffnen Sie Bestand und drücken Sie Lager und Fahrzeuge: Hier werden die Lager und ihre Lagerplätze verwaltet.';

  @override
  String get tutBuyingWarehouseTitle => 'Das Lager anlegen';

  @override
  String get tutBuyingWarehouseBody =>
      'Drücken Sie Neues Lager, geben Sie den Code MAIN und den Namen Hauptlager ein und speichern Sie. Ein neues Lager kommt mit seinem Lagerplatz MAIN; dorthin buchen Sie die Ware als Nächstes. Wird das Speichern abgelehnt, weil der Code MAIN schon vergeben ist, gehört er einem inaktiven Lager: Schalten Sie es (und seinen Lagerplatz) unter Bestand > Lager und Fahrzeuge wieder ein oder geben Sie ihm mit dem Bearbeiten-Knopf einen anderen Code, und drücken Sie dann Weiter.';

  @override
  String get tutBuyingWarehouseHint =>
      'Code und Name sind Pflicht. Gibt es schon ein Lager mit einem Lagerplatz, wird dieser Schritt übersprungen.';

  @override
  String get tutBuyingReceivePartTitle => 'Die erste Lieferung kommt an';

  @override
  String get tutBuyingReceivePartBody =>
      'Setzen Sie den Wareneingangs-Hut auf. Drücken Sie Ware annehmen, wählen Sie den Lagerplatz MAIN und buchen Sie je 10 Stück jeder Komponente, weniger als bestellt. Die Bestellung ist dann teilweise empfangen.';

  @override
  String get tutBuyingReceivePartHint =>
      'Ändern Sie im Dialog die Menge jeder Position; die Restmenge steht daneben. Eine Lieferscheinnummer ist optional.';

  @override
  String get tutBuyingReceiveRestTitle => 'Der Rest kommt an';

  @override
  String get tutBuyingReceiveRestBody =>
      'Nehmen Sie die restlichen 20 Stück jeder Komponente genauso an. Ist alles da, ist die Bestellung vollständig empfangen; jede Lieferung behält ihren eigenen Wareneingangsbeleg.';

  @override
  String get tutBuyingStockTitle => 'Sehen Sie sich den Bestand an';

  @override
  String get tutBuyingStockBody =>
      'Öffnen Sie Bestand. Die 30 Motoren, VFDs und SPS liegen im Lager MAIN. Jeder Wareneingang hat eine Lagerbewegung erzeugt, die Menge ist also immer nachvollziehbar.';

  @override
  String get tutBuyingDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutBuyingDoneBody =>
      'Eine Bestellung geht von Entwurf über genehmigt und gesendet zu empfangen. Ware darf in mehreren Lieferungen kommen, jede erhöht den Bestand. Die Lieferantenrechnung folgt.';

  @override
  String get tutInvoicesTitle => 'Rechnungen prüfen';

  @override
  String get tutInvoicesSummary =>
      'Hut: Buchhalter. Erfassen Sie Lieferantenrechnungen, lesen Sie den Drei-Wege-Abgleich, genehmigen und beanstanden Sie.';

  @override
  String get tutInvoicesNeedsTitle => 'Zuerst Kapitel 6';

  @override
  String get tutInvoicesNeedsBody =>
      'Dieses Kapitel braucht die vollständig empfangene Bestellung aus Kapitel 6, und die gibt es (noch) nicht. Schließen Sie zuerst Kapitel 6 ab.';

  @override
  String get tutInvoicesOpenOrderTitle => 'Zurück zur Bestellung';

  @override
  String get tutInvoicesOpenOrderBody =>
      'Die Rechnung des Lieferanten trifft ein. Öffnen Sie die Bestellung aus Kapitel 6 erneut: Sobald Ware empfangen ist, bietet sie eine Abkürzung zum Erfassen der Rechnung.';

  @override
  String get tutInvoicesCreateTitle => 'Erfassen Sie die Rechnung';

  @override
  String get tutInvoicesCreateBody =>
      'Drücken Sie Eingangsrechnung anlegen. Tippen Sie die Rechnungsnummer des Lieferanten, zum Beispiel TUT-INV-001, und speichern Sie. Die Positionen werden aus Bestellung und Wareneingang vorausgefüllt.';

  @override
  String get tutInvoicesCreateHint =>
      'Rechnungsdatum und Fälligkeit stehen standardmäßig auf heute und die Zahlungsbedingungen des Lieferanten.';

  @override
  String get tutInvoicesMatchTitle => 'Der Drei-Wege-Abgleich';

  @override
  String get tutInvoicesMatchBody =>
      'Das Banner vergleicht drei Belege: was bestellt, was empfangen und was berechnet wurde, Position für Position. Grün heißt, sie stimmen innerhalb der Toleranzen überein, die im Banner stehen. Drücken Sie Weiter, wenn Sie hingesehen haben.';

  @override
  String get tutInvoicesApproveTitle => 'Genehmigen Sie die Rechnung';

  @override
  String get tutInvoicesApproveBody =>
      'Der Abgleich ist grün, also drücken Sie Freigeben. Eine genehmigte Rechnung ist zahlungsbereit.';

  @override
  String get tutInvoicesSecondTitle => 'Eine verdächtige Rechnung';

  @override
  String get tutInvoicesSecondBody =>
      'Jetzt kommt eine zweite Rechnung von Voltaic Drives Ltd, diesmal ohne Bestellung: Legen Sie in Finanzen eine Lieferantenrechnung für diesen Lieferanten an, Nummer TUT-INV-002, lassen Sie die Bestellung leer und fügen Sie eine Position mit Beschreibung Motoren, Menge 10, Stückpreis 150 hinzu.';

  @override
  String get tutInvoicesSecondHint =>
      'Der echte Motorpreis ist 120 und diese Position hat keine Bestellposition zum Vergleich. Die App kann Preise einer bestellbezogenen Rechnung nicht ändern, daher zeigt hier eine Freitext-Rechnung eine Abweichung.';

  @override
  String get tutInvoicesMismatchTitle => 'Der Abgleich schlägt fehl';

  @override
  String get tutInvoicesMismatchBody =>
      'Das Banner ist orange: Eine Freitext-Position hat nichts zum Abgleichen und kann daher weder mit einer Bestellung noch mit einem Wareneingang geprüft werden. Die Position zeigt den Grund. Drücken Sie Weiter, wenn Sie hingesehen haben.';

  @override
  String get tutInvoicesDisputeTitle => 'Beanstanden Sie die Rechnung';

  @override
  String get tutInvoicesDisputeBody =>
      'Drücken Sie Beanstanden und nennen Sie einen Grund, zum Beispiel Preis entspricht nicht der Vereinbarung. Eine beanstandete Rechnung kann erst nach dem Wiedereröffnen bezahlt werden. (Ein Genehmiger kann einen fehlgeschlagenen Abgleich auch mit einem Abweichungsgrund genehmigen, der an der Rechnung bleibt.)';

  @override
  String get tutInvoicesTolerancesTitle => 'Die Toleranzen';

  @override
  String get tutInvoicesTolerancesBody =>
      'Wie weit eine Rechnung abweichen darf, ist eine Einstellung: Öffnen Sie das Segment Einstellungen in Finanzen, um die Mengen- und Preistoleranz in Prozent zu sehen. Sehen Sie nach und drücken Sie Weiter; Änderungen liegen bei Ihnen.';

  @override
  String get tutInvoicesDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutInvoicesDoneBody =>
      'Der Drei-Wege-Abgleich vergleicht Bestellung, Wareneingang und Rechnung, bevor Geld fließt. Stimmige Rechnungen werden genehmigt und sind bezahlt, sobald in der Buchhaltung zugeordnete Zahlungen sie vollständig decken; zweifelhafte werden beanstandet. Als Nächstes: die Förderbänder selbst bauen.';

  @override
  String get tutManufacturingTitle => 'Fertigung';

  @override
  String get tutManufacturingSummary =>
      'Hüte: Fertigungsleiter und Werker. Richten Sie eine Abteilung ein und bauen Sie fünf Förderbänder aus den Komponenten.';

  @override
  String get tutManufacturingNeedsTitle =>
      'Zuerst Kapitel 1 (Förderbänder & Motoren) bis 6';

  @override
  String get tutManufacturingNeedsBody =>
      'Dieses Kapitel braucht den Förderbänder mit Stückliste (Kapitel 1 (Förderbänder & Motoren)) und Komponenten auf Lager (Kapitel 6) und hat die Produkte nicht gefunden. Schließen Sie diese Kapitel zuerst ab.';

  @override
  String get tutManufacturingOpenDivisionsTitle => 'Abteilungen';

  @override
  String get tutManufacturingOpenDivisionsBody =>
      'Fertigungsarbeit ist in Abteilungen organisiert, zum Beispiel eine Montagelinie. Nur ein Administrator legt sie fest. Öffnen Sie Fertigung und erreichen Sie die Abteilungen über das Zahnrad oben rechts.';

  @override
  String get tutManufacturingDivisionTitle => 'Legen Sie eine Abteilung an';

  @override
  String get tutManufacturingDivisionBody =>
      'Fügen Sie eine Abteilung mit Code TUT-ASM und Name Tutorial assembly hinzu und haken Sie sich in der Mitgliederliste an: Mitglieder sind die Werker der Abteilung.';

  @override
  String get tutManufacturingDivisionHint =>
      'Der Dialog listet die Benutzer der Firma; haken Sie den Chip mit Ihrem Namen an.';

  @override
  String get tutManufacturingQueueTitle => 'Die Fertigungswarteschlange';

  @override
  String get tutManufacturingQueueBody =>
      'Gehen Sie zurück zu Fertigung. Wählen Sie oben in der Warteschlange Meine Bereiche: Das zeigt die Aufträge Ihrer Abteilungen plus Aufträge ohne Abteilung, nichts Unzugewiesenes bleibt verborgen. Sie sind Mitglied einer Abteilung, daher ist das für Sie die Voreinstellung; wählen Sie Alle Bereiche, um alles zu sehen.';

  @override
  String get tutManufacturingReleaseTitle =>
      'Geben Sie einen Fertigungsauftrag frei';

  @override
  String get tutManufacturingReleaseBody =>
      'Drücken Sie Auf Lager fertigen, wählen Sie CONV-BELT-1M mit Menge 5 und geben Sie frei. Die Stückliste wird eingefroren und die Komponenten werden reserviert. Normalerweise startet die Fertigung aus einer Auftragsposition; das sehen Sie in Kapitel 12.';

  @override
  String get tutManufacturingReleaseHint =>
      'Nur gefertigte Produkte mit aktiver Stückliste können freigegeben werden.';

  @override
  String get tutManufacturingAssignTitle => 'Weisen Sie es der Abteilung zu';

  @override
  String get tutManufacturingAssignBody =>
      'Der neue Auftrag ist offen. Wählen Sie im Feld Bereich die Abteilung Tutorial assembly und drücken Sie Speichern, damit er in der Warteschlange dieser Abteilung erscheint.';

  @override
  String get tutManufacturingStartTitle => 'Starten Sie die Arbeit';

  @override
  String get tutManufacturingStartBody =>
      'Setzen Sie den Werker-Hut auf und drücken Sie Starten. Der Auftrag geht von freigegeben auf in Arbeit.';

  @override
  String get tutManufacturingWarehouseTitle =>
      'Ein Lagerplatz für die Förderbänder';

  @override
  String get tutManufacturingWarehouseBody =>
      'Die fertigen Förderbänder brauchen einen Lagerplatz, und es gibt noch kein Lager (Kapitel 6 legt es an). Öffnen Sie Bestand, drücken Sie Lager und Fahrzeuge und legen Sie das Lager MAIN mit dem Namen Hauptlager an; gehen Sie danach zurück zum Fertigungsauftrag. Wird das Speichern abgelehnt, weil der Code MAIN schon vergeben ist, gehört er einem inaktiven Lager: Schalten Sie es (und seinen Lagerplatz) unter Bestand > Lager und Fahrzeuge wieder ein oder geben Sie ihm mit dem Bearbeiten-Knopf einen anderen Code, und drücken Sie dann Weiter.';

  @override
  String get tutManufacturingWarehouseHint =>
      'Der Lagerplatz MAIN wird zusammen mit dem Lager angelegt. Gibt es schon ein Lager mit einem Lagerplatz, wird dieser Schritt übersprungen.';

  @override
  String get tutManufacturingCompleteTitle => 'Schließen Sie den Auftrag ab';

  @override
  String get tutManufacturingCompleteBody =>
      'Drücken Sie Abschließen. Der Dialog zeigt die Ausbringungsmenge (5) und die verbrauchten Komponenten. Wählen Sie unter Einlagern in den Lagerplatz MAIN, damit die fertigen Förderbänder einen Platz haben, und bestätigen Sie: Die Komponenten verlassen den Bestand und fünf fertige Förderbänder kommen hinein.';

  @override
  String get tutManufacturingCompleteHint =>
      'Lassen Sie die Planwerte stehen; der Dialog erlaubt, Ausschuss oder Mehrverbrauch zu erfassen, wenn die Wirklichkeit abweicht.';

  @override
  String get tutManufacturingStockTitle => 'Prüfen Sie den Bestand';

  @override
  String get tutManufacturingStockBody =>
      'Öffnen Sie Bestand: Von CONV-BELT-1M sind nun 5 auf Lager, die Stücklistenkomponenten (MOT-3P-055 und VFD-3P-055) sind um 5 gesunken (jeweils noch 25), und PLC-BASE bleibt bei 30. Die Produktion verbindet Einkauf und Verkauf.';

  @override
  String get tutManufacturingDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutManufacturingDoneBody =>
      'Abteilungen gruppieren Werker; ein Fertigungsauftrag friert die Stückliste ein, reserviert Komponenten, wird gestartet und abgeschlossen und macht aus Komponenten Fertigware. Als Nächstes: Preise.';

  @override
  String get tutPricesTitle => 'Preise und Zonen';

  @override
  String get tutPricesSummary =>
      'Hut: Vertriebsleiter. Legen Sie eine Preiszone an und geben Sie dem Förderbänder einen Preis in zwei Zonen.';

  @override
  String get tutPricesNeedsTitle => 'Zuerst Kapitel 1 (Förderbänder & Motoren)';

  @override
  String get tutPricesNeedsBody =>
      'Dieses Kapitel braucht den Förderbänder aus Kapitel 1 (Förderbänder & Motoren) und hat ihn nicht gefunden. Schließen Sie zuerst Kapitel 1 (Förderbänder & Motoren) ab.';

  @override
  String get tutPricesOpenAdminTitle => 'Öffnen Sie die Verwaltung';

  @override
  String get tutPricesOpenAdminBody =>
      'Ein Preis hängt von der Zone des Kunden ab: ein Land oder Markt mit eigener Preisliste. Zonen verwalten Sie unter Verwaltung. Öffnen Sie Verwaltung und wählen Sie das Segment Preiszonen; die Firma hat schon einige Zonen, angefangen mit Z1.';

  @override
  String get tutPricesZoneTitle => 'Legen Sie eine Zone an';

  @override
  String get tutPricesZoneBody =>
      'Fügen Sie eine Preiszone mit Code TUT-EXPORT und Name Exportzone hinzu. Kunden erhalten später eine Zone, wenn Sie einen anlegen.';

  @override
  String get tutPricesZoneHint =>
      'Wählen Sie zuerst oben auf der Verwaltungsseite das Segment Preiszonen.';

  @override
  String get tutPricesOpenCartTitle => 'Förderband öffnen';

  @override
  String get tutPricesOpenCartBody =>
      'Öffnen Sie das Produkt CONV-BELT-1M aus der Produktliste. Der erste Reiter, Preise, enthält die Preise je Zone.';

  @override
  String get tutPricesPriceExportTitle => 'Ein Preis in der neuen Zone';

  @override
  String get tutPricesPriceExportBody =>
      'Drücken Sie Neuer Preis, wählen Sie die Zone TUT-EXPORT, geben Sie den Stückpreis 1450 (ohne USt.) ein und speichern Sie.';

  @override
  String get tutPricesPriceExportHint =>
      'Das Gültig-ab-Datum steht standardmäßig auf heute; ein späteres Datum plant eine Preisänderung.';

  @override
  String get tutPricesPriceHomeTitle => 'Ein Preis in einer anderen Zone';

  @override
  String get tutPricesPriceHomeBody =>
      'Fügen Sie einen zweiten Preis für den Förderbänder in einer bestehenden Zone hinzu, zum Beispiel Z1 mit 1200. Dasselbe Produkt kann nun je nach Zone des Kunden unterschiedlich kosten.';

  @override
  String get tutPricesDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutPricesDoneBody =>
      'Eine Preiszone gruppiert Kunden mit derselben Preisliste, und ein Produkt hat einen Preis je Zone und Datum. Angebote übernehmen den Preis der Kundenzone. Als Nächstes: Ein neuer Kunde schreibt.';

  @override
  String get tutCustomerTitle => 'Ein neuer Kunde schreibt';

  @override
  String get tutCustomerSummary =>
      'Hüte: Vertrieb und Helpdesk. Eine Kunden-E-Mail wird zum Ticket; der Absender ist neu, also fragen Sie Firmendaten ab und legen den Kunden an.';

  @override
  String get tutCustomerNeedsTitle => 'Zuerst Kapitel 9';

  @override
  String get tutCustomerNeedsBody =>
      'Dieses Kapitel braucht die Preiszone TUT-EXPORT aus Kapitel 9 (der neue Kunde bekommt sie) und hat sie nicht gefunden. Schließen Sie zuerst die früheren Kapitel ab.';

  @override
  String get tutCustomerMail1Title => 'Eine E-Mail kommt an';

  @override
  String get tutCustomerMail1Body =>
      'Jemand Unbekanntes bittet um ein Angebot für Ihren Förderbänder. Ein echtes Postfach würde die Nachricht selbst liefern; hier spielt die Schaltfläche unten den Kunden und übergibt eine fertige E-Mail (von Maya Okafor, example.test) an das Helpdesk, genau wie der Mail-Import.';

  @override
  String get tutCustomerMail1Action => 'Kunden-E-Mail simulieren';

  @override
  String get tutCustomerOpenHelpdeskTitle => 'Das Ticket';

  @override
  String get tutCustomerOpenHelpdeskBody =>
      'Jede eingehende Nachricht wird ein Ticket. Öffnen Sie Helpdesk: Das Ticket von Maya Okafor steht in der Liste.';

  @override
  String get tutCustomerOpenTicketTitle => 'Öffnen Sie das Ticket';

  @override
  String get tutCustomerOpenTicketBody =>
      'Öffnen Sie das Ticket. Links steht die Konversation, rechts die Eigenschaften. Noch ist kein Kunde verknüpft, weil niemand mit dieser Adresse im System existiert.';

  @override
  String get tutCustomerReplyTitle => 'Fragen Sie Firmendaten ab';

  @override
  String get tutCustomerReplyBody =>
      'Antworten Sie Maya: Bedanken Sie sich und fragen Sie nach Firmenname, USt-IdNr. und Adresse, dann drücken Sie Senden. Die Antwort kommt in die Warteschlange des Mail-Workers. In Test- und Tutorial-Umgebungen wird ausgehende Post nur in Dateien auf dem Server geschrieben, Maya erhält also nichts.';

  @override
  String get tutCustomerReplyHint =>
      'Achten Sie darauf, dass über dem Nachrichtenfeld der Reiter Antwort (nicht Interne Notiz) gewählt ist.';

  @override
  String get tutCustomerMail2Title => 'Der Kunde antwortet';

  @override
  String get tutCustomerMail2Body =>
      'Spielen Sie mit der Schaltfläche Mayas Antwort ab. Sie ist die Antwort auf ihre erste Nachricht und landet als neue Nachricht im selben Ticket, mit Firmenname, USt-IdNr. und Adresse.';

  @override
  String get tutCustomerMail2Action => 'Kunden-E-Mail simulieren';

  @override
  String get tutCustomerReadDetailsTitle => 'Lesen Sie die Angaben';

  @override
  String get tutCustomerReadDetailsBody =>
      'Gehen Sie zurück zum Ticket (öffnen Sie es neu, falls die neue Nachricht noch fehlt) und lesen Sie Mayas Antwort: Firma Brightwheel Logistics BV, USt-IdNr. BE0123456749, Voorbeeldlaan 12, 9000 Gent, Belgien. Drücken Sie Weiter, wenn Sie die Angaben haben.';

  @override
  String get tutCustomerCreateCustomerTitle => 'Legen Sie den Kunden an';

  @override
  String get tutCustomerCreateCustomerBody =>
      'Drücken Sie in den Ticket-Eigenschaften auf Neuer Kunde. Tragen Sie Name Brightwheel Logistics BV, einen Code wie TUT-CUST, USt-IdNr. und Adresse ein und wählen Sie die Preiszone TUT-EXPORT. Beim Speichern wird das Ticket mit dem neuen Kunden verknüpft.';

  @override
  String get tutCustomerCreateCustomerHint =>
      'Straße Voorbeeldlaan 12, PLZ 9000, Ort Gent, Land BE. Sprache und Zahlungsbedingungen können bleiben, wie sie sind.';

  @override
  String get tutCustomerLinkedTitle => 'Verknüpfen Sie den Kunden';

  @override
  String get tutCustomerLinkedBody =>
      'Das Ticket sollte den neuen Kunden automatisch übernehmen. Falls nicht, wählen Sie Brightwheel Logistics BV im Feld Kunde aus und speichern Sie die Änderungen. Das Tutorial geht weiter, sobald die Verknüpfung gespeichert ist.';

  @override
  String get tutCustomerDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutCustomerDoneBody =>
      'Eingehende Post wird zu Tickets, eine Antwort fragt beim Kunden nach dem Fehlenden, und aus dem Ticket lässt sich ein Kunde anlegen, damit alles verknüpft bleibt. Als Nächstes: das Angebot.';

  @override
  String get tutQuotationTitle => 'Das Angebot';

  @override
  String get tutQuotationSummary =>
      'Hut: Vertriebsmitarbeiter. Bieten Sie dem neuen Kunden 8 Förderbänder an, holen Sie die Zeitangabe der Fertigung ein und senden Sie das Angebot.';

  @override
  String get tutQuotationNeedsTitle => 'Zuerst Kapitel 10';

  @override
  String get tutQuotationNeedsBody =>
      'Dieses Kapitel braucht den Kunden Brightwheel Logistics BV aus Kapitel 10 und hat ihn nicht gefunden. Schließen Sie zuerst Kapitel 10 ab.';

  @override
  String get tutQuotationOpenQuotationsTitle => 'Angebote';

  @override
  String get tutQuotationOpenQuotationsBody =>
      'Öffnen Sie Angebote im Menü. Diese Liste enthält jedes Angebot mit Nummer, Kunde und Status.';

  @override
  String get tutQuotationCreateTitle => 'Erstellen Sie das Angebot';

  @override
  String get tutQuotationCreateBody =>
      'Drücken Sie Neues Angebot, wählen Sie Brightwheel Logistics BV, fügen Sie CONV-BELT-1M mit Menge 8 hinzu und speichern Sie den Entwurf. Der Stückpreis stammt aus der Preiszone des Kunden, TUT-EXPORT, also die 1450 aus Kapitel 9.';

  @override
  String get tutQuotationCreateHint =>
      'Nutzen Sie die Produktsuche bei den Positionen; tippen Sie CONV-BELT-1M. Ist der Kunde nicht vorausgewählt, suchen Sie nach Brightwheel.';

  @override
  String get tutQuotationLeadTitle => 'Wie lange dauert es?';

  @override
  String get tutQuotationLeadBody =>
      'Der Kunde wollte eine Lieferzeit. Ehrlich gesagt: Die App berechnet Lieferzeiten noch nicht automatisch, und ein Angebot hat kein Lieferdatumsfeld. Fragen Sie also die Fertigung (Hut wechseln, Fertigungswarteschlange und Komponentenbestand ansehen) und schreiben Sie die Antwort in die Notizen des Angebots, zum Beispiel: Lieferung etwa 3 Wochen nach Bestellung. Speichern Sie den Entwurf.';

  @override
  String get tutQuotationLeadHint =>
      'Bei einem Auftrag können Sie der Fertigung eine Frage als Ticket schicken (siehe Kapitel 12); Angebote haben diese Schaltfläche noch nicht.';

  @override
  String get tutQuotationSendTitle => 'Senden Sie das Angebot';

  @override
  String get tutQuotationSendBody =>
      'Drücken Sie Als versendet markieren. Ab jetzt ist das Angebot eingefroren: Es kann nur noch angenommen, abgelehnt oder überarbeitet werden. (Diese Schaltfläche versendet keine Mail; Sie schicken das PDF selbst oder antworten im Ticket.)';

  @override
  String get tutQuotationPdfTitle => 'Das PDF';

  @override
  String get tutQuotationPdfBody =>
      'Die PDF-Schaltfläche zeigt das Angebot, wie der Kunde es sähe. Es wird auf dem Server mit einem Satzprogramm erzeugt; ohne dieses gibt es eine Fehlermeldung, die sonst nichts beeinflusst. Sehen Sie gern hinein und drücken Sie dann Weiter.';

  @override
  String get tutQuotationPdfHint =>
      'Es geht nichts kaputt, wenn das PDF fehlschlägt: Das Angebot ist bereits gesendet.';

  @override
  String get tutQuotationDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutQuotationDoneBody =>
      'Ein Angebot übernimmt den Preis der Kundenzone, trägt Notizen und friert beim Senden ein. Lieferzeiten bleiben Ihre Einschätzung, gemeinsam mit der Fertigung. Als Nächstes: Der Kunde wünscht eine Änderung.';

  @override
  String get tutChangeTitle => 'Änderung, Auftrag, Fertigung';

  @override
  String get tutChangeSummary =>
      'Hüte: Vertrieb und Fertigung. Überarbeiten Sie das Angebot, machen Sie einen Auftrag daraus, bauen Sie die Förderbänder und ein paar zusätzliche für den Bestand.';

  @override
  String get tutChangeNeedsTitle => 'Zuerst Kapitel 11';

  @override
  String get tutChangeNeedsBody =>
      'Dieses Kapitel braucht das gesendete Angebot aus Kapitel 11 und hat es nicht gefunden. Schließen Sie zuerst Kapitel 11 ab.';

  @override
  String get tutChangeMail3Title => 'Der Kunde antwortet wieder';

  @override
  String get tutChangeMail3Body =>
      'Maya ist mit dem Angebot zufrieden, will aber 10 Förderbänder statt 8. Spielen Sie ihre E-Mail mit der Schaltfläche ab; sie landet im selben Ticket.';

  @override
  String get tutChangeMail3Action => 'Kunden-E-Mail simulieren';

  @override
  String get tutChangeOpenQuoteTitle => 'Öffnen Sie das gesendete Angebot';

  @override
  String get tutChangeOpenQuoteBody =>
      'Ein gesendetes Angebot ist eingefroren, eine Änderung bedeutet also eine neue Revision. Öffnen Sie das Angebot aus Kapitel 11.';

  @override
  String get tutChangeReviseTitle => 'Erstellen Sie eine Revision';

  @override
  String get tutChangeReviseBody =>
      'Drücken Sie Neue Revision und wählen Sie Vereinbarte Preise beibehalten. Die alte Revision gilt als ersetzt und ein neuer Entwurf mit derselben Nummer öffnet sich.';

  @override
  String get tutChangeReviseHint =>
      'Auf aktuelle Preise aktualisieren würde mit der heutigen Preisliste neu bewerten; hier behält der Kunde den vereinbarten Preis.';

  @override
  String get tutChangeEditTitle => 'Ändern Sie die Menge';

  @override
  String get tutChangeEditBody =>
      'Setzen Sie die Menge von CONV-BELT-1M auf 10 und speichern Sie den Entwurf.';

  @override
  String get tutChangeEditHint =>
      'Die Notizen der ersten Revision wurden kopiert; passen Sie sie an, wenn sich die Lieferzeit ändert.';

  @override
  String get tutChangeSendTitle => 'Senden Sie die Revision';

  @override
  String get tutChangeSendBody =>
      'Markieren Sie die neue Revision als gesendet, wie zuvor.';

  @override
  String get tutChangeAcceptTitle => 'Der Kunde nimmt an';

  @override
  String get tutChangeAcceptBody =>
      'Maya stimmt der neuen Revision zu: Drücken Sie Angenommen, um das festzuhalten.';

  @override
  String get tutChangeConvertTitle => 'Machen Sie einen Verkaufsauftrag daraus';

  @override
  String get tutChangeConvertBody =>
      'Drücken Sie In Auftrag umwandeln. Aus der angenommenen Revision entsteht ein Verkaufsauftrag im Entwurf, der sich öffnet.';

  @override
  String get tutChangeConvertHint =>
      'Der Dialog fragt nach der Referenz des Kunden; tippen Sie zum Beispiel TUT-PO-1 oder lassen Sie es leer.';

  @override
  String get tutChangeOpenOrderTitle => 'Der Verkaufsauftrag';

  @override
  String get tutChangeOpenOrderBody =>
      'Hat sich der Auftrag nicht von selbst geöffnet, öffnen Sie ihn unter Aufträge. Er enthält die 10 Förderbänder, den Preis und die Kundenreferenz. Aufträge gehen von Entwurf über gesendet zu bestätigt.';

  @override
  String get tutChangeSendOrderTitle => 'Senden Sie die Auftragsbestätigung';

  @override
  String get tutChangeSendOrderBody =>
      'Drücken Sie Auftragsbestätigung senden. Der Auftrag wird gesendet: Der Kunde kann ihn nun bestätigen.';

  @override
  String get tutChangeSendOrderHint =>
      'Das Bestätigungsdokument braucht das Satzprogramm des Servers; fehlt es, verweigert der Server diesen Schritt und zum Weitermachen wird ein Server mit dem Programm gebraucht.';

  @override
  String get tutChangeConfirmTitle => 'Bestätigen Sie im Namen des Kunden';

  @override
  String get tutChangeConfirmBody =>
      'Maya hat per E-Mail schon zugesagt, also drücken Sie Im Namen des Kunden bestätigen und notieren etwa per E-Mail bestätigt. Der Auftrag ist nun bestätigt und kann in die Fertigung.';

  @override
  String get tutChangeReleaseTitle => 'Freizugeben';

  @override
  String get tutChangeReleaseBody =>
      'Setzen Sie den Fertigungs-Hut auf. Öffnen Sie Fertigung > Freizugeben: Die bestätigte Auftragsposition mit 10 Förderbänder wartet. Drücken Sie Für die Produktion freigeben, um den Fertigungsauftrag genau für diese Position zu erzeugen.';

  @override
  String get tutChangeStartTitle => 'Starten Sie die Fertigung';

  @override
  String get tutChangeStartBody =>
      'Drücken Sie Starten beim neuen Fertigungsauftrag.';

  @override
  String get tutChangeWarehouseTitle => 'Ein Lagerplatz für die Förderbänder';

  @override
  String get tutChangeWarehouseBody =>
      'Die fertigen Förderbänder brauchen einen Lagerplatz, und es gibt noch kein Lager (Kapitel 6 legt es an). Öffnen Sie Bestand, drücken Sie Lager und Fahrzeuge und legen Sie das Lager MAIN mit dem Namen Hauptlager an; gehen Sie danach zurück zum Fertigungsauftrag. Wird das Speichern abgelehnt, weil der Code MAIN schon vergeben ist, gehört er einem inaktiven Lager: Schalten Sie es (und seinen Lagerplatz) unter Bestand > Lager und Fahrzeuge wieder ein oder geben Sie ihm mit dem Bearbeiten-Knopf einen anderen Code, und drücken Sie dann Weiter.';

  @override
  String get tutChangeWarehouseHint =>
      'Der Lagerplatz MAIN wird zusammen mit dem Lager angelegt. Gibt es schon ein Lager mit einem Lagerplatz, wird dieser Schritt übersprungen.';

  @override
  String get tutChangeCompleteTitle => 'Schließen Sie die Fertigung ab';

  @override
  String get tutChangeCompleteBody =>
      'Drücken Sie Abschließen, wählen Sie unter Einlagern in den Lagerplatz MAIN und bestätigen Sie die 10 Förderbänder. Die Komponenten werden verbraucht und die Förderbänder gehen an den Auftrag.';

  @override
  String get tutChangeReadyTitle => 'Versandbereit';

  @override
  String get tutChangeReadyBody =>
      'Öffnen Sie den Auftrag erneut: Mit allen produzierten Positionen ist er versandbereit. Lieferung und Kundenrechnung folgen in Kapitel 15. Drücken Sie Weiter.';

  @override
  String get tutChangeStockTitle => 'Ein paar extra für den Bestand';

  @override
  String get tutChangeStockBody =>
      'Die Fertigung läuft oft den Aufträgen voraus. Öffnen Sie Fertigung, drücken Sie Auf Lager fertigen und geben Sie 4 weitere Förderbänder CONV-BELT-1M frei. Ohne Auftrag landen sie nach Abschluss einfach im Bestand.';

  @override
  String get tutChangeStockHint =>
      'Sie können diesen Auftrag wie in Kapitel 8 starten und abschließen oder ihn freigegeben lassen.';

  @override
  String get tutChangeDoneTitle => 'Gut gemacht: die ganze Geschichte';

  @override
  String get tutChangeDoneBody =>
      'Sie sind von Lieferanten über Einkauf, Rechnungen, Fertigung und Preise zu einem Ticket, einem neuen Kunden, einem überarbeiteten Angebot, einem Auftrag und der Fertigung für Auftrag und Bestand gekommen. Wie weiter: Kapitel 15 liefert und fakturiert diesen Auftrag; Reparaturen, Außendienst und Berichte haben je einen eigenen Menüpunkt. Jedes Kapitel lässt sich aus der Kapitelübersicht wiederholen; bereits erledigte Schritte werden übersprungen.';

  @override
  String get tutHelpdeskTitle => 'Ein Ticket bearbeiten';

  @override
  String get tutHelpdeskSummary =>
      'Hut: Helpdesk-Mitarbeiter. Am Ticket aus Kapitel 10: eine interne Notiz, ein Tag, die aufgewendete Zeit und eine Eskalation.';

  @override
  String get tutHelpdeskNeedsTitle => 'Zuerst Kapitel 10';

  @override
  String get tutHelpdeskNeedsBody =>
      'Dieses Kapitel arbeitet am Ticket, das die E-Mail von Maya in Kapitel 10 erzeugt hat, und fand es nicht. Schließen Sie zuerst Kapitel 10 ab.';

  @override
  String get tutHelpdeskNoteTitle => 'Eine interne Notiz hinterlassen';

  @override
  String get tutHelpdeskNoteBody =>
      'Öffnen Sie das Ticket, wechseln Sie zu Interne Notiz und schreiben Sie, was ein Kollege wissen muss, zum Beispiel dass der Kunde ein Angebot für 8 Förderbänder möchte. Drücken Sie Notiz hinzufügen. Der Kunde sieht eine Notiz nie.';

  @override
  String get tutHelpdeskNoteHint =>
      'Wählen Sie Interne Notiz über dem Nachrichtenfeld; bei Antwort ginge der Text an den Kunden.';

  @override
  String get tutHelpdeskTagTitle => 'Einen Tag hinzufügen';

  @override
  String get tutHelpdeskTagBody =>
      'Tags gruppieren Tickets für Listen und Berichte. Fügen Sie dem Ticket im Detailbereich den Tag „Angebot“ hinzu.';

  @override
  String get tutHelpdeskTimeTitle => 'Die aufgewendete Zeit erfassen';

  @override
  String get tutHelpdeskTimeBody =>
      'Fügen Sie einen Zeiteintrag von 15 Minuten mit einer kurzen Notiz hinzu. Markieren Sie ihn als abrechenbar, wenn er dem Kunden berechnet würde.';

  @override
  String get tutHelpdeskEscalateTitle => 'Das Ticket eskalieren';

  @override
  String get tutHelpdeskEscalateBody =>
      'Manche Tickets brauchen mehr Aufmerksamkeit, als Sie geben können. Eskalieren Sie dieses: nennen Sie einen Grund, wählen Sie eine Person oder ein Team und erhöhen Sie auf Wunsch die Priorität um eine Stufe. Sie werden sofort benachrichtigt.';

  @override
  String get tutHelpdeskEscalateHint =>
      'Scrollen Sie in den Ticketdetails zu Aktionen und wählen Sie Eskalieren. Öffnen Sie auf einem schmalen Bildschirm zuerst die Ticketdetails. Ein Grund ist Pflicht.';

  @override
  String get tutHelpdeskTourTitle => 'Vorbereitete Antworten';

  @override
  String get tutHelpdeskTourBody =>
      'Hier bewahrt das Team vorbereitete Antworten auf: wiederverwendbare Antworten pro Team und Sprache, die das Ticket beim Schreiben vorschlägt. Berichte, Automatisierungsregeln und Einstellungen (Geschäftszeiten, SLA, Postfächer) liegen daneben. Schauen Sie sich um und drücken Sie Weiter.';

  @override
  String get tutHelpdeskDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutHelpdeskDoneBody =>
      'Interne Notizen bleiben intern, Tags und Zeiteinträge machen die Arbeit in Listen und Berichten sichtbar, und eine Eskalation bringt das Ticket zur richtigen Person.';

  @override
  String get tutInvoicesOpenSecondTitle =>
      'Öffnen Sie die verdächtige Rechnung';

  @override
  String get tutInvoicesOpenSecondBody =>
      'Öffnen Sie die Rechnung TUT-INV-002, die Sie gerade erfasst haben, aus der Liste in Finanzen.';

  @override
  String get adminIdentityProviders => 'Identitätsanbieter';

  @override
  String get idpIntro =>
      'Identitätsanbieter bestimmen, wer sich bei TradoCraft anmelden kann. Personen werden weiterhin im ERP angelegt; der Anbieter belegt nur, wer jemand ist.';

  @override
  String idpPrimaryCompany(String name) {
    return 'Hauptfirma: $name';
  }

  @override
  String get idpPrimaryNote =>
      'Nur Administratoren der Hauptfirma der Installation können diese Einstellungen ändern.';

  @override
  String get idpReadOnlyNotice =>
      'Sie sind kein Administrator der Hauptfirma der Installation, daher sind diese Einstellungen für Sie nicht verfügbar. Fragen Sie einen Administrator dieser Firma.';

  @override
  String get idpAdd => 'Anbieter hinzufügen';

  @override
  String get idpNone => 'Noch keine Identitätsanbieter eingerichtet.';

  @override
  String get idpEnabled => 'Aktiv';

  @override
  String get idpDisabled => 'Deaktiviert';

  @override
  String get idpSourceEnv => 'Server-Umgebung';

  @override
  String get idpSourceDatabase => 'In der App gespeichert';

  @override
  String get idpEnvExplain =>
      'Vom Server über OIDC_ISSUER / OIDC_AUDIENCE gesetzt. Hier nicht änderbar; bleibt als Notlösung verfügbar.';

  @override
  String idpRuleVerified(String claim) {
    return 'Verknüpft Personen per E-Mail, wenn der Claim $claim wahr ist';
  }

  @override
  String get idpRuleTrust =>
      'Verknüpft Personen per E-Mail und vertraut der Adresse des Anbieters';

  @override
  String get idpRuleSubject =>
      'Nur vorhandene Subjects: keine Verknüpfung per E-Mail';

  @override
  String idpRuleDomains(String domains) {
    return 'nur für $domains';
  }

  @override
  String get idpAddTitle => 'Identitätsanbieter hinzufügen';

  @override
  String get idpEditTitle => 'Identitätsanbieter bearbeiten';

  @override
  String get idpPreset => 'Beginnen mit';

  @override
  String get idpPresetEntra => 'Microsoft Entra ID';

  @override
  String get idpPresetGoogle => 'Google';

  @override
  String get idpPresetGeneric => 'Generisches OpenID Connect';

  @override
  String get idpTenantId => 'Mandanten-ID (Verzeichnis-ID)';

  @override
  String get idpAudienceEntraHint =>
      'Die Anwendungs-ID (Client-ID) Ihrer Entra-App-Registrierung';

  @override
  String get idpFieldName => 'Name';

  @override
  String get idpFieldIssuer => 'Issuer-URL';

  @override
  String get idpFieldAudience => 'Audience';

  @override
  String get idpFieldClientId => 'Client-ID (öffentlicher Client, kein Secret)';

  @override
  String get idpFieldScopes => 'Scopes';

  @override
  String get idpFieldTokenUse =>
      'Zu sendendes Token (noch nicht für die Anmeldung verwendet)';

  @override
  String get idpTokenUseIdTitle => 'ID-Token';

  @override
  String get idpTokenUseIdBody =>
      'Standard. Funktioniert mit Keycloak und den meisten OpenID-Connect-Anbietern: Die Audience ist die Client-ID.';

  @override
  String get idpTokenUseAccessTitle => 'Zugriffstoken';

  @override
  String get idpTokenUseAccessBody =>
      'Für Microsoft Entra ID: das Zugriffstoken der eigenen API (Scope api://<client-id>/access_as_user).';

  @override
  String get idpFieldEmailClaim => 'E-Mail-Claim';

  @override
  String get idpFieldVerifiedClaim => 'Verifizierungs-Claim';

  @override
  String get idpFieldDomains => 'Erlaubte E-Mail-Domains';

  @override
  String get idpDomainsHint =>
      'Domain eingeben und Enter drücken, z. B. example.com';

  @override
  String get idpAdvanced => 'Erweitert';

  @override
  String get idpAlgorithms => 'Akzeptierte Signaturalgorithmen';

  @override
  String get idpEmailRuleTitle =>
      'Wie darf eine E-Mail-Adresse zum Verknüpfen einer Person verwendet werden?';

  @override
  String get idpRuleVerifiedTitle =>
      'Verifizierten Claim verlangen (empfohlen)';

  @override
  String get idpRuleVerifiedBody =>
      'Die erste Anmeldung wird nur dann mit dem ERP-Benutzer mit derselben E-Mail-Adresse verknüpft, wenn das Token einen Claim wie email_verified enthält, der besagt, dass der Anbieter die Adresse geprüft hat. Risiko: Prüft der Anbieter Adressen nicht wirklich, ist der Claim wertlos und ein Fremder könnte einen Benutzer übernehmen.';

  @override
  String get idpRuleTrustTitle => 'Der E-Mail-Adresse des Anbieters vertrauen';

  @override
  String get idpRuleTrustBody =>
      'Die Adresse im Token wird ohne Verifizierungs-Claim akzeptiert. Nur für ein Verzeichnis verwenden, in dem Ihre Firma jede Adresse kontrolliert, etwa ein einzelner Entra-Mandant, und erlaubte Domains angeben. Risiko: Können Personen ihre Adresse beim Anbieter selbst festlegen, können sie sich als beliebiger Benutzer anmelden.';

  @override
  String get idpRuleSubjectTitle => 'Nur vorhandene Subjects';

  @override
  String get idpRuleSubjectBody =>
      'Niemand wird per E-Mail verknüpft. Ein Administrator verknüpft jeden Benutzer mit einer Identität beim Anbieter (Benutzer, Identität verknüpfen). Am sichersten, aber mehr Aufwand.';

  @override
  String get idpEntraAdvice =>
      'Entra ID: entweder der E-Mail-Adresse des Anbieters vertrauen und Ihre erlaubten Domains angeben (ein Mandant enthält nur Ihre eigenen Leute) oder den Claim xms_edov verlangen, den Entra nur sendet, wenn Sie ihn in der App-Registrierung als optionalen Claim hinzufügen.';

  @override
  String get idpErrName => 'Ein Name ist erforderlich.';

  @override
  String get idpErrIssuer => 'Der Issuer muss eine https://-URL sein.';

  @override
  String get idpErrAudience => 'Die Audience ist erforderlich.';

  @override
  String idpErrDomain(String domain) {
    return '$domain sieht nicht wie eine Domain aus.';
  }

  @override
  String get idpErrAlgorithms => 'Wählen Sie mindestens einen Algorithmus.';

  @override
  String idpSaveRefused(String reason) {
    return 'Der Server hat diese Einstellungen abgelehnt: $reason';
  }

  @override
  String get idpSaved => 'Identitätsanbieter gespeichert';

  @override
  String get idpDeleted => 'Identitätsanbieter gelöscht';

  @override
  String idpDeleteConfirm(String name) {
    return 'Identitätsanbieter $name löschen? Personen, die sich darüber anmelden, können das dann nicht mehr.';
  }

  @override
  String get idpLockoutTitle => 'Das kann Personen aussperren';

  @override
  String get idpLockoutLast =>
      'Dies ist der letzte aktive Identitätsanbieter und der Server hat keinen OIDC_ISSUER-Fallback. Wenn Sie fortfahren, kann sich niemand anmelden, bis die Serverkonfiguration repariert ist.';

  @override
  String get idpLockoutOwn =>
      'Sie sind über diesen Anbieter angemeldet. Wenn Sie fortfahren, werden Sie abgemeldet und können sich nur wieder anmelden, wenn ein anderer Anbieter Sie akzeptiert.';

  @override
  String get idpLockoutContinue => 'Trotzdem fortfahren';

  @override
  String get idpTest => 'Testen';

  @override
  String get idpTestSampleToken => 'Beispiel-Token (optional)';

  @override
  String get idpTestSampleHint =>
      'Fügen Sie ein Zugriffstoken einer Person dieses Anbieters ein, um zu sehen, wie es behandelt würde.';

  @override
  String get idpTestNothing =>
      'Der Test liest nur den Anbieter und prüft das Token. Nichts wird verknüpft oder gespeichert.';

  @override
  String idpTestFailed(String error) {
    return 'Der Anbieter konnte nicht gelesen werden: $error';
  }

  @override
  String get idpTestDiscovery => 'Discovery-Dokument erreichbar';

  @override
  String get idpTestIssuerMatch =>
      'Issuer stimmt mit dem Discovery-Dokument überein';

  @override
  String idpTestKeys(int count, String algorithms) {
    return '$count Signaturschlüssel, Algorithmen: $algorithms';
  }

  @override
  String idpTestClaims(String claims) {
    return 'Claims, die der Anbieter nach eigenen Angaben unterstützt: $claims';
  }

  @override
  String get idpTestToken => 'Beispiel-Token';

  @override
  String get idpTestSignature => 'Signatur';

  @override
  String get idpTestAudience => 'Audience';

  @override
  String get idpTestExpiry => 'Nicht abgelaufen';

  @override
  String get idpTestOk => 'OK';

  @override
  String get idpTestNotOk => 'Fehlgeschlagen';

  @override
  String idpTestEmail(String email) {
    return 'Gefundene E-Mail: $email';
  }

  @override
  String get idpTestNoEmail => 'Keine E-Mail-Adresse im Token gefunden';

  @override
  String get idpTestVerified =>
      'Der Anbieter markiert die Adresse als verifiziert';

  @override
  String get idpTestNotVerified =>
      'Die Adresse ist nicht als verifiziert markiert';

  @override
  String idpBindWould(String email) {
    return 'Würde sich als $email anmelden';
  }

  @override
  String idpBindExisting(String email) {
    return 'Bereits verknüpft mit $email';
  }

  @override
  String idpBindRefused(String reason) {
    return 'Würde abgelehnt: $reason';
  }

  @override
  String get idpLinkIdentity => 'Identität verknüpfen';

  @override
  String idpLinkTitle(String name) {
    return 'Identität von $name verknüpfen';
  }

  @override
  String get idpLinkExplain =>
      'Nur nötig für Anbieter mit der Regel „Nur vorhandene Subjects“. Wählen Sie den Anbieter und geben Sie das Subject (den sub-Claim) dieser Person dort ein. Leer lassen, um die Verknüpfung zu entfernen.';

  @override
  String get idpLinkProvider => 'Anbieter';

  @override
  String get idpLinkSubject => 'Subject (sub)';

  @override
  String get idpLinkNoProviders =>
      'In der App sind noch keine Identitätsanbieter gespeichert.';

  @override
  String get idpLinkSaved => 'Identitätsverknüpfung gespeichert';

  @override
  String get idpLinkCleared => 'Identitätsverknüpfung entfernt';

  @override
  String tutActionFailed(String reason) {
    return 'Die simulierte E-Mail konnte nicht gesendet werden: $reason. Versuchen Sie es erneut.';
  }

  @override
  String get tutActionForbidden =>
      'Sie dürfen keine E-Mail in das Helpdesk importieren (dafür ist das Schreibrecht für das Helpdesk nötig). Fragen Sie einen Administrator oder melden Sie sich als solcher an und versuchen Sie es erneut.';

  @override
  String workerDownBanner(String since) {
    return 'Die Hintergrundverarbeitung läuft seit $since nicht mehr: E-Mails werden weder gesendet noch abgerufen und SLA-Verletzungen werden nicht eskaliert.';
  }

  @override
  String get workerNeverSeenBanner =>
      'Die Hintergrundverarbeitung ist noch nie gelaufen: E-Mails werden weder gesendet noch abgerufen und SLA-Verletzungen werden nicht eskaliert.';

  @override
  String get workerBannerSemantics => 'Hintergrundverarbeitung';

  @override
  String get vatLookup => 'In VIES nachschlagen';

  @override
  String get vatValid =>
      'Format und Prüfziffern stimmen. Das belegt nicht, dass die Nummer registriert ist.';

  @override
  String get vatFormatOk =>
      'Das Format stimmt. Die Prüfziffern dieses Landes werden hier nicht geprüft.';

  @override
  String get vatBadFormat =>
      'Das hat nicht die Form einer USt-IdNr. dieses Landes.';

  @override
  String get vatBadChecksum =>
      'Die Prüfziffern stimmen nicht: bitte auf Tippfehler prüfen.';

  @override
  String get vatNotChecked => 'Keine EU-USt-IdNr., daher nicht geprüft.';

  @override
  String vatDuplicates(String records) {
    return 'Auch verwendet bei: $records';
  }

  @override
  String vatInactive(String record) {
    return '$record (inaktiv)';
  }

  @override
  String get viesValid => 'In VIES registriert und aktiv.';

  @override
  String get viesInvalid => 'VIES kennt diese Nummer nicht.';

  @override
  String viesUnavailable(String reason) {
    return 'VIES konnte nicht antworten ($reason). Bitte die Angaben selbst eintragen.';
  }

  @override
  String get viesDisabled =>
      'Die VIES-Abfrage ist auf diesem Server abgeschaltet.';

  @override
  String get viesFilled => 'Leere Felder aus VIES übernommen.';

  @override
  String get viesNoDetails =>
      'Der Mitgliedstaat gibt weder Namen noch Adresse bekannt.';

  @override
  String get adminAuditTrail => 'Prüfprotokoll';

  @override
  String get auditRecordType => 'Datensatzart';

  @override
  String get auditAllRecords => 'Alle';

  @override
  String get auditAction => 'Aktion';

  @override
  String get auditFrom => 'Von';

  @override
  String get auditTo => 'Bis';

  @override
  String get auditClearDates => 'Datumsfilter zurücksetzen';

  @override
  String get auditSystem => 'System';

  @override
  String get auditNoEvents => 'Keine Ereignisse gefunden.';

  @override
  String get auditLoadMore => 'Ältere Ereignisse laden';

  @override
  String get auditHistory => 'Verlauf';

  @override
  String auditHistoryTitle(String name) {
    return 'Verlauf von $name';
  }

  @override
  String get auditNoDetails => 'Es wurden keine Details aufgezeichnet.';

  @override
  String get mailboxes => 'Postfächer';

  @override
  String get newMailbox => 'Neues Postfach';

  @override
  String get mailboxesEmpty =>
      'Noch keine Postfächer. E-Mails werden mit den Einstellungen der Hintergrundverarbeitung abgerufen und gesendet.';

  @override
  String get mailboxRefresh => 'Status aktualisieren';

  @override
  String get mailboxAddress => 'E-Mail-Adresse';

  @override
  String get mailboxKind => 'Verbindung';

  @override
  String get mailboxKindGraph => 'Microsoft 365 (Exchange Online)';

  @override
  String get mailboxKindImap => 'IMAP und SMTP';

  @override
  String get mailboxTenantId => 'Mandanten-ID (Tenant)';

  @override
  String get mailboxClientId => 'Anwendungs-ID (Client)';

  @override
  String get mailboxUsername => 'Benutzername';

  @override
  String get mailboxImapHost => 'IMAP-Server';

  @override
  String get mailboxImapPort => 'IMAP-Port';

  @override
  String get mailboxImapFolder => 'Ordner';

  @override
  String get mailboxImapTls => 'Verschlüsselte IMAP-Verbindung (TLS)';

  @override
  String get mailboxSmtpHost => 'SMTP-Server';

  @override
  String get mailboxSmtpPort => 'SMTP-Port';

  @override
  String get mailboxSmtpSecurity => 'SMTP-Verschlüsselung';

  @override
  String get mailboxSmtpNone => 'Keine';

  @override
  String get mailboxSecretRef => 'Name des Geheimnisses';

  @override
  String mailboxSecretHelp(String variable) {
    return 'Das Passwort oder der geheime Clientschlüssel wird hier nicht gespeichert. Legen Sie es auf dem Server in der Variable $variable der Hintergrundverarbeitung fest.';
  }

  @override
  String get mailboxTeam => 'Team für neue Tickets';

  @override
  String get mailboxTeamDefault => 'Das Standardteam';

  @override
  String get mailboxInbound => 'Eingehende E-Mails abrufen';

  @override
  String get mailboxDefault =>
      'Standardpostfach: für System-E-Mails und Tickets ohne Postfach';

  @override
  String get mailboxDefaultBadge => 'Standard';

  @override
  String get mailboxSendOnly => 'Nur Versand';

  @override
  String get mailboxNeverPolled => 'Noch keine E-Mails abgerufen';

  @override
  String mailboxLastOk(String when) {
    return 'E-Mails zuletzt abgerufen am $when';
  }

  @override
  String mailboxError(String error) {
    return 'Problem beim Abrufen der E-Mails: $error';
  }

  @override
  String mailboxDeleteConfirm(String name) {
    return 'Das Postfach $name entfernen? Die Tickets bleiben erhalten. Antworten darauf gehen dann über das Standardpostfach.';
  }

  @override
  String get productionWorkCentres => 'Arbeitsplätze';

  @override
  String get productionWorkCentreAdd => 'Arbeitsplatz hinzufügen';

  @override
  String get productionWorkCentreEdit => 'Arbeitsplatz bearbeiten';

  @override
  String get productionWorkCentreCapacity =>
      'Kapazität (gleichzeitig arbeitende Einheiten)';

  @override
  String get productionWorkCentreCost => 'Kosten pro Stunde';

  @override
  String productionWorkCentreOpenOps(String count) {
    return '$count offene Arbeitsgänge';
  }

  @override
  String get productionWorkCentreEmpty =>
      'Noch keine Arbeitsplätze. Fügen Sie die Maschinen und Werkbänke hinzu, auf denen Ihre Arbeitsgänge laufen.';

  @override
  String get productionWorkingHours => 'Arbeitszeiten';

  @override
  String get productionHoursDefault =>
      'Keine eigenen Zeiten: Montag bis Freitag 08:00–12:00 und 13:00–17:00.';

  @override
  String get productionHoursAddBlock => 'Block hinzufügen';

  @override
  String get productionClosures => 'Schließzeiten';

  @override
  String get productionClosureAdd => 'Schließzeit hinzufügen';

  @override
  String get productionClosureWholePlant => 'Gesamter Betrieb';

  @override
  String get productionClosureKind => 'Art';

  @override
  String get productionClosureMaintenance => 'Wartung';

  @override
  String get productionClosureHoliday => 'Feiertag';

  @override
  String get productionClosureOther => 'Sonstiges';

  @override
  String get productionClosureEmpty => 'Keine Schließzeiten.';

  @override
  String get productionCapacity => 'Kapazität';

  @override
  String get productionCapacityLegend =>
      'Last der offenen Arbeitsgänge gegenüber dem, was jeder Arbeitsplatz leisten kann. Rot: überlastet.';

  @override
  String get productionCapacityOverloaded => 'Überlastet';

  @override
  String get productionCapacityEmpty => 'Keine Arbeitsplätze anzuzeigen.';

  @override
  String get mrpTitle => 'Planungsvorschläge';

  @override
  String get mrpRun => 'Planung ausführen';

  @override
  String mrpRunDone(String count) {
    return 'Planung fertig: $count Vorschläge.';
  }

  @override
  String mrpHorizon(String days) {
    return '$days Tage';
  }

  @override
  String get mrpEmpty => 'Nichts zu kaufen oder zu fertigen.';

  @override
  String get mrpKindPurchase => 'Kaufen';

  @override
  String get mrpKindProduction => 'Fertigen';

  @override
  String get mrpReasonDemand => 'Benötigt';

  @override
  String get mrpReasonSafety => 'Sicherheitsbestand';

  @override
  String mrpOrderBy(String date) {
    return 'Bestellen bis $date';
  }

  @override
  String mrpNeededOn(String date) {
    return 'Benötigt am $date';
  }

  @override
  String get mrpLate => 'Verspätet';

  @override
  String get mrpConvert => 'Auftrag anlegen';

  @override
  String get mrpReschedule => 'Umplanen';

  @override
  String get mrpDismiss => 'Verwerfen';

  @override
  String mrpConverted(String number) {
    return 'Auftrag $number angelegt.';
  }

  @override
  String mrpRescheduled(String number) {
    return 'Auftrag $number umgeplant.';
  }

  @override
  String get mrpDismissed => 'Vorschlag verworfen.';

  @override
  String get mrpChooseSupplier => 'Lieferanten wählen';

  @override
  String get mrpNoSupplier =>
      'Dieses Produkt hat keinen bevorzugten Lieferanten.';

  @override
  String get mrpStatusOpen => 'Offen';

  @override
  String get mrpStatusConverted => 'Umgesetzt';

  @override
  String get mrpStatusDismissed => 'Verworfen';

  @override
  String get mrpStatusAll => 'Alle';

  @override
  String get mrpStatusSuperseded => 'Ersetzt';

  @override
  String get mrpLoadMore => 'Mehr anzeigen';

  @override
  String mrpPegSales(String number) {
    return 'Auftrag $number';
  }

  @override
  String mrpPegProduction(String number) {
    return 'Fertigungsauftrag $number';
  }

  @override
  String mrpPegPlanned(String number) {
    return 'Zur Fertigung von $number';
  }

  @override
  String mrpPegPurchase(String number) {
    return 'Bestellung $number';
  }

  @override
  String get productSafetyStock => 'Sicherheitsbestand';

  @override
  String get productOrderMultiple => 'Bestellvielfaches';

  @override
  String mrpLastRun(String number) {
    return 'Letzter Lauf: $number';
  }

  @override
  String get mrpForecasts => 'Absatzprognosen';

  @override
  String get mrpForecastsHelp =>
      'Wie viel Sie von einem Produkt in einem Zeitraum voraussichtlich verkaufen. Bestätigte Aufträge für diesen Zeitraum werden abgezogen; die Planung rechnet mit dem Rest, benötigt am ersten Tag des Zeitraums. Komponenten folgen von selbst.';

  @override
  String get mrpForecastNew => 'Neue Prognose';

  @override
  String get mrpForecastEmpty => 'Noch keine Prognosen.';

  @override
  String get mrpForecastPast => 'Auch vergangene Zeiträume';

  @override
  String get mrpForecastMonths => 'Pro Monat';

  @override
  String get mrpForecastWeeks => 'Pro Woche';

  @override
  String get mrpForecastFirst => 'Erster Zeitraum';

  @override
  String get mrpForecastCount => 'Anzahl Zeiträume';

  @override
  String get mrpForecastQuantity => 'Erwartet pro Zeitraum';

  @override
  String mrpForecastSold(String quantity) {
    return 'Bestellt: $quantity';
  }

  @override
  String mrpForecastRemaining(String quantity) {
    return 'Noch erwartet: $quantity';
  }

  @override
  String mrpForecastInvalid(int max) {
    return 'Wählen Sie ein Produkt, eine Menge über 0 und 1 bis $max Zeiträume.';
  }

  @override
  String get mrpForecastInvalidQuantity => 'Geben Sie eine Menge über 0 ein.';

  @override
  String mrpPegForecast(String period) {
    return 'Prognose $period';
  }

  @override
  String get mrpAutomatic => 'Automatische Planung';

  @override
  String get mrpAutomaticHelp =>
      'Die Planung wird dann zu diesen Zeiten von selbst ausgeführt. Offene Vorschläge für Produkte, bei denen sich etwas geändert hat, werden ersetzt; der erste Lauf eines Tages ersetzt alle. Es wird nichts bestellt.';

  @override
  String get mrpAutomaticActive => 'Automatisch planen';

  @override
  String get mrpAutomaticDays => 'Tage';

  @override
  String mrpAutomaticTimes(String zone) {
    return 'Uhrzeiten ($zone)';
  }

  @override
  String get mrpAutomaticAddTime => 'Uhrzeit hinzufügen';

  @override
  String get mrpAutomaticAhead => 'Wie weit voraus';

  @override
  String get mrpAutomaticInvalid =>
      'Wählen Sie mindestens einen Tag und eine Uhrzeit.';

  @override
  String mrpAutomaticNext(String when) {
    return 'Nächster automatischer Lauf: $when';
  }

  @override
  String mrpAutomaticFailed(String when, String error) {
    return 'Der automatische Lauf vom $when ist fehlgeschlagen: $error';
  }

  @override
  String mrpLastRunAutomatic(String number, String when) {
    return 'Letzter Lauf: $number (automatisch, $when)';
  }

  @override
  String get mrpNoRun => 'Die Planung wurde noch nicht ausgeführt.';

  @override
  String get productionBoardTitle => 'Arbeitsplatzplanung';

  @override
  String get productionBoardLate => 'Verspätete Arbeitsgänge';

  @override
  String get productionBoardNoLate => 'Nichts ist verspätet.';

  @override
  String productionBoardUtilisation(String percent) {
    return '$percent% ausgelastet';
  }

  @override
  String get productionBoardMoved => 'Arbeitsgang verschoben.';

  @override
  String get productionBoardConfirmTitle => 'Trotz Konflikten verschieben?';

  @override
  String get productionBoardConfirmBody => 'Diese Verschiebung hat Fehler:';

  @override
  String get productionBoardMoveAnyway => 'Trotzdem verschieben';

  @override
  String get productionBoardRefusedTitle =>
      'Dieser Arbeitsgang kann nicht verschoben werden';

  @override
  String get productionSlotFind => 'Freien Platz suchen';

  @override
  String productionSlotNotBefore(String day) {
    return 'Nicht vor $day';
  }

  @override
  String get productionSlotHelp =>
      'Die ersten freien Tage auf den Arbeitsplätzen derselben Abteilung, um die dort geplante Arbeit herum.';

  @override
  String get productionSlotMove => 'Hierher verschieben';

  @override
  String get productionSlotCurrent => 'Jetzt hier geplant';

  @override
  String get productionSlotNone =>
      'Auf diesen Arbeitsplätzen wurde innerhalb von zwei Jahren kein Platz gefunden.';

  @override
  String get productionQueue => 'Reihenfolge der Arbeit';

  @override
  String get productionQueueHelp =>
      'Ziehen Sie die Arbeit, die an diesem Tag beginnt, in die Reihenfolge, in der sie erledigt werden soll.';

  @override
  String get productionQueueEmpty => 'Hier ist diese Woche nichts geplant.';

  @override
  String productionQueueSince(String day) {
    return 'seit $day';
  }

  @override
  String get productionConflictInactiveWorkCentre =>
      'Der Arbeitsplatz ist nicht aktiv.';

  @override
  String get productionConflictOperationStarted =>
      'Der Arbeitsgang hat begonnen und kann nicht verschoben werden.';

  @override
  String productionConflictOnClosure(String day) {
    return 'Der Arbeitsplatz arbeitet am $day nicht.';
  }

  @override
  String productionConflictOverload(String day) {
    return 'Der $day wäre überlastet.';
  }

  @override
  String productionConflictBeforePredecessor(String day) {
    return 'Er würde beginnen, bevor der vorherige Arbeitsgang endet ($day).';
  }

  @override
  String productionConflictAfterSuccessor(String day) {
    return 'Er würde enden, nachdem der nächste Arbeitsgang beginnt ($day).';
  }

  @override
  String productionConflictLaterThanReady(String day) {
    return 'Er würde nach dem geplanten Fertigstellungstermin enden ($day).';
  }

  @override
  String get productionCapacityEarlier => 'Früher';

  @override
  String get productionCapacityLater => 'Später';

  @override
  String get productionCapacityToday => 'Heute';

  @override
  String productionWorkCentreUnits(String count) {
    return '$count Einheiten';
  }

  @override
  String get productionOperations => 'Arbeitsgänge';

  @override
  String get productionOperationPending => 'Nicht begonnen';

  @override
  String get productionOperationDone => 'Erledigt';

  @override
  String get productionOperationSkipped => 'Übersprungen';

  @override
  String get productionOperationStart => 'Arbeitsgang starten';

  @override
  String get productionOperationFinish => 'Arbeitsgang abschließen';

  @override
  String get productionOperationReopen => 'Arbeitsgang wieder öffnen';

  @override
  String get productionOperationMove => 'Arbeitsgang verschieben';

  @override
  String get productionOperationMinutes => 'Gearbeitete Minuten';

  @override
  String get productionOperationPlanned => 'Geplant';

  @override
  String get productionOperationWorked => 'Gearbeitet';

  @override
  String productionOperationBy(String name) {
    return 'von $name';
  }

  @override
  String get productionScheduleAgain => 'Neu einplanen';

  @override
  String get productionStartFrom => 'Beginnen ab';

  @override
  String productionBehindSchedule(String date) {
    return 'Im Verzug: der letzte Arbeitsgang ist für den $date geplant, nach dem geplanten Fertigstellungstermin.';
  }

  @override
  String get productionBehindScheduleShort => 'Im Verzug';

  @override
  String productionUseScheduledEnd(String date) {
    return '$date als geplanten Fertigstellungstermin übernehmen';
  }

  @override
  String get productionRemark => 'Hinweis für die Fertigung (intern)';

  @override
  String get productionSubOrders => 'Aufträge für Baugruppen';

  @override
  String productionSubassemblyOf(String number) {
    return 'Baugruppe von $number';
  }

  @override
  String get productionCost => 'Kosten';

  @override
  String get productionCostPlanned => 'Geplant';

  @override
  String get productionCostActual => 'Tatsächlich';

  @override
  String get productionCostMaterial => 'Material';

  @override
  String get productionCostLabour => 'Arbeit';

  @override
  String get productionCostIncomplete =>
      'Einige Kosten fehlen und sind nicht enthalten.';

  @override
  String productionOperationsOpenWarning(String count) {
    return '$count Arbeitsgänge sind noch offen. Tragen Sie die gearbeiteten Minuten ein, um sie abzuschließen; lassen Sie das Feld leer, um einen zu überspringen.';
  }

  @override
  String get productionAutoRelease =>
      'Auch die Baugruppen freigeben, die der Bestand nicht deckt';

  @override
  String get productionRouting => 'Arbeitsplan';

  @override
  String get productionRoutingNone =>
      'Kein Arbeitsplan: Fertigungsaufträge für dieses Produkt haben keine Arbeitsgänge.';

  @override
  String get productionRoutingAddOperation => 'Arbeitsgang hinzufügen';

  @override
  String get productionRoutingOperation => 'Arbeitsgang';

  @override
  String get productionRoutingSetup => 'Rüsten (Min.)';

  @override
  String get productionRoutingRun => 'Laufzeit pro Einheit (Min.)';

  @override
  String get productionRoutingNoWorkCentres =>
      'Legen Sie zuerst Arbeitsplätze an (Produktion, Arbeitsplätze).';

  @override
  String get productionCostRollup => 'Kostenzusammenstellung';

  @override
  String get productionCostRollupHint =>
      'Material zu Standardkosten und Arbeit zu den Stundensätzen der Arbeitsplätze, über alle Ebenen.';

  @override
  String get productionCostPerUnit => 'Kosten pro Einheit';

  @override
  String productionCostGapProduct(String code) {
    return 'Keine Standardkosten: $code';
  }

  @override
  String productionCostGapWorkCentre(String code) {
    return 'Kein Stundensatz: $code';
  }

  @override
  String get productionCostCalculate => 'Berechnen';

  @override
  String get productionOperationMinutesInvalid =>
      'Geben Sie die Minuten als ganze Zahl ein.';

  @override
  String get productionRoutingLoadFailed =>
      'Der Arbeitsplan konnte nicht geladen werden und kann deshalb jetzt nicht geändert werden.';

  @override
  String get productionRoutingChangedWhileSaving =>
      'Der Arbeitsplan wurde während des Speicherns geändert. Speichern Sie erneut, um die letzten Änderungen zu übernehmen.';

  @override
  String get shortcutBack => 'Zurück';

  @override
  String get shortcutCreate => 'Anlegen';

  @override
  String get shortcutHome => 'Startseite';

  @override
  String get shortcutDiscard => 'Änderungen verwerfen';

  @override
  String get shortcutSave => 'Speichern';

  @override
  String get shortcutNextPage => 'Mehr laden';

  @override
  String get shortcutSearch => 'Suchen';

  @override
  String get shortcutNewTodo => 'Neue Aufgabe';

  @override
  String get shortcutKbSearch => 'Artikel suchen';

  @override
  String get shortcutKbShare => 'Artikel teilen';

  @override
  String get shortcutPalette => 'Befehlspalette';

  @override
  String get shortcutHelp => 'Tastenkürzel';

  @override
  String shortcutMenuItem(int n) {
    return 'Menüeintrag $n';
  }

  @override
  String shortcutHint(String keys) {
    return 'Tastenkürzel: $keys';
  }

  @override
  String get shortcutConfirm => 'Bestätigen';

  @override
  String get shortcutCancel => 'Abbrechen oder verlassen';

  @override
  String get shortcutFind => 'Suchen';

  @override
  String get shortcutAddLine => 'Zeile hinzufügen';

  @override
  String get shortcutHelpStandard => 'Standardtasten';

  @override
  String get shortcutHelpNavigation => 'Navigation';

  @override
  String shortcutHelpAltKeys(String modifier) {
    return '$modifier gedrückt halten, um an jeder Schaltfläche eine Taste zu sehen; Taste drücken, um die Schaltfläche auszulösen.';
  }

  @override
  String get shortcutHelpEnter =>
      'Enter springt zum nächsten Feld. Hoch und Runter wechseln die Zeile, Strg mit Pfeil springt ans Ende.';

  @override
  String get moduleTodo => 'Aufgaben';

  @override
  String get todoTitle => 'Aufgaben';

  @override
  String get todoAdd => 'Aufgabe hinzufügen';

  @override
  String get todoAddSub => 'Unteraufgabe hinzufügen';

  @override
  String get todoWhat => 'Was ist zu tun?';

  @override
  String get todoNotes => 'Notizen';

  @override
  String get todoDueDate => 'Fällig am';

  @override
  String get todoSetDue => 'Fälligkeitsdatum setzen';

  @override
  String get todoClearDue => 'Fälligkeitsdatum entfernen';

  @override
  String todoDue(String date) {
    return 'Fällig $date';
  }

  @override
  String get todoOverdue => 'Überfällig';

  @override
  String get todoFilterOpen => 'Offen';

  @override
  String get todoFilterDone => 'Erledigt';

  @override
  String get todoFilterAll => 'Alle';

  @override
  String get todoEmpty => 'Nichts zu tun. Fügen Sie Ihre erste Aufgabe hinzu.';

  @override
  String get todoEmptyDone => 'Keine erledigten Aufgaben.';

  @override
  String get todoComplete => 'Als erledigt markieren';

  @override
  String get todoReopen => 'Wieder öffnen';

  @override
  String todoDeleteConfirm(String title) {
    return '„$title“ löschen? Die Unteraufgaben werden ebenfalls gelöscht.';
  }

  @override
  String get todoCompleteAllTitle => 'Unteraufgaben ebenfalls erledigen?';

  @override
  String todoCompleteAllBody(String title) {
    return '„$title“ hat noch offene Unteraufgaben. Beim Erledigen werden sie ebenfalls erledigt.';
  }

  @override
  String get todoCompleteAll => 'Alle erledigen';

  @override
  String get todoLinkedItem => 'Verknüpftes Element';

  @override
  String todoFromOwner(String name) {
    return 'Von $name';
  }

  @override
  String todoSubProgress(int done, int total) {
    return '$done von $total Unteraufgaben erledigt';
  }

  @override
  String get todoReorder => 'Zum Sortieren ziehen';

  @override
  String get changeProduct => 'Produkt ändern';

  @override
  String changeProductOf(String product) {
    return 'Neues Hauptprodukt für $product';
  }

  @override
  String get changeProductNew => 'Neues Produkt';

  @override
  String changeProductNetNote(String product) {
    return '$product hat einen Nettopreis: der Positionsrabatt wurde entfernt.';
  }

  @override
  String changeProductOnRequestNote(String product) {
    return '$product hat Preis auf Anfrage: Preis vor dem Versand eingeben.';
  }

  @override
  String optionsNotApplicable(int count, String product) {
    return '$count Option(en) gelten nicht für $product: bitte entfernen.';
  }

  @override
  String removeNamedLine(String code) {
    return '$code entfernen';
  }

  @override
  String optionNotOffered(String product) {
    return 'Nicht verfügbar mit $product';
  }

  @override
  String sentWithNotApplicable(int count) {
    return 'Versendet mit $count Option(en), die nicht zu ihrem Hauptprodukt passen.';
  }

  @override
  String get tabCustomer => 'Kunde';

  @override
  String get todoAdded => 'Aufgabe hinzugefügt';

  @override
  String get todoLinkToScreen => 'Mit aktuellem Bildschirm verknüpfen';

  @override
  String get todoLinkNotAvailable =>
      'Dieser Bildschirm hat keinen Datensatz zum Verknüpfen.';

  @override
  String get todoOpenLink => 'Verknüpften Datensatz öffnen';

  @override
  String get todoRemoveLink => 'Verknüpfung aus meinen To-dos entfernen';

  @override
  String get recordNotFound =>
      'Dieser Datensatz wurde nicht gefunden. Er wurde möglicherweise gelöscht, oder Sie haben keinen Zugriff darauf.';

  @override
  String get todoForObject => 'Aufgaben zu diesem Datensatz';

  @override
  String todoForObjectCount(int count) {
    return 'Aufgaben zu diesem Datensatz ($count offen)';
  }

  @override
  String get todoForObjectEmpty =>
      'Keine offenen Aufgaben zu diesem Datensatz.';

  @override
  String get todoEmailReminders => 'E-Mail-Erinnerungen';

  @override
  String get csvExportCsv => 'Als CSV exportieren';

  @override
  String get csvExportXlsx => 'Als Excel (XLSX) exportieren';

  @override
  String get csvExportOds => 'Als OpenDocument (ODS) exportieren';

  @override
  String get adminImport => 'Import';

  @override
  String get impNew => 'Neuer Import';

  @override
  String get impHistory => 'Verlauf';

  @override
  String get impStepFile => 'Datei';

  @override
  String get impStepWhat => 'Was und wohin';

  @override
  String get impStepColumns => 'Spalten';

  @override
  String get impStepCheck => 'Prüfung';

  @override
  String get impStepApply => 'Importieren';

  @override
  String get impFileHelp =>
      'CSV-, Excel- (XLSX) oder OpenDocument-Datei (ODS), höchstens 50 MiB. Die Datei wird eine Woche aufbewahrt.';

  @override
  String get impChooseFile => 'Datei auswählen';

  @override
  String get impChooseOther => 'Andere Datei auswählen';

  @override
  String get impUploading => 'Wird hochgeladen...';

  @override
  String get impFileTooLarge => 'Die Datei überschreitet das Limit von 50 MiB.';

  @override
  String impFileFormatSize(String format, String size) {
    return 'Format: $format, Größe: $size';
  }

  @override
  String get impEntity => 'Was möchten Sie importieren?';

  @override
  String get impNoEntities =>
      'Zum Importieren benötigen Sie die Schreibberechtigung für eine Entität, zum Beispiel Kunden oder Produkte.';

  @override
  String get impSheet => 'Tabellenblatt';

  @override
  String get impPreview => 'Vorschau';

  @override
  String impRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Datenzeilen',
      one: '1 Datenzeile',
    );
    return '$_temp0';
  }

  @override
  String impFirstRows(int count) {
    return 'Die ersten $count Zeilen werden angezeigt.';
  }

  @override
  String get impNoHeader => 'Die Datei hat keine Kopfzeile.';

  @override
  String get impColFile => 'Spalte in der Datei';

  @override
  String get impColSample => 'Beispiel';

  @override
  String get impColField => 'Feld';

  @override
  String get impIgnore => 'Ignorieren';

  @override
  String get impRequiredNew => 'Pflicht für neue Datensätze';

  @override
  String get impKeyBadge => 'Schlüssel';

  @override
  String impKeyMissing(String field) {
    return 'Schlüsselfeld ohne Spalte oder festen Wert: $field. Zeilen werden darüber zugeordnet: Wählen Sie eine Spalte der Datei oder fügen Sie unten einen festen Wert hinzu.';
  }

  @override
  String impDuplicateField(String field) {
    return 'Das Feld $field ist für mehr als eine Spalte gewählt.';
  }

  @override
  String impUnmapped(String fields) {
    return 'Felder ohne Spalte: $fields';
  }

  @override
  String impUnmappedRequired(String fields) {
    return 'Zum Anlegen neuer Datensätze nötig: $fields';
  }

  @override
  String get impAllMapped => 'Jedes Feld hat eine Spalte.';

  @override
  String get impFixedValues => 'Feste Werte';

  @override
  String get impFixedHelp =>
      'Ein fester Wert füllt ein Feld in jeder Zeile und wird wie eine Zelle der Datei gelesen (ein Datum als 2027-01-01).';

  @override
  String get impAddFixed => 'Festen Wert hinzufügen';

  @override
  String get impFixedValue => 'Wert';

  @override
  String impRemoveFixed(String field) {
    return 'Festen Wert von $field entfernen';
  }

  @override
  String impWaitStep(int step) {
    return 'Schließen Sie zuerst Schritt $step ab.';
  }

  @override
  String impWaitKeys(String fields) {
    return 'Fehlt für den Schlüssel: $fields (Spalte wählen oder festen Wert hinzufügen).';
  }

  @override
  String get impWaitCheck => 'Führen Sie zuerst die Prüfung in Schritt 4 aus.';

  @override
  String get impFixedDateHint => 'JJJJ-MM-TT, oder Datum wählen';

  @override
  String get impFixedDateInvalid => 'Datum im Format JJJJ-MM-TT eingeben.';

  @override
  String get impPickDate => 'Datum wählen';

  @override
  String get impSkipRows => 'Zeilen überspringen';

  @override
  String get impSkipHelp =>
      'Zeilen, für die eine der Bedingungen zutrifft, werden bei der Prüfung und beim Import ausgelassen.';

  @override
  String get impAddCondition => 'Bedingung hinzufügen';

  @override
  String get impConditionColumn => 'Spalte der Datei';

  @override
  String get impConditionOp => 'Bedingung';

  @override
  String get impOpEquals => 'ist';

  @override
  String get impOpNotEquals => 'ist nicht';

  @override
  String get impOpEmpty => 'ist leer';

  @override
  String get impOpNotEmpty => 'ist nicht leer';

  @override
  String impRemoveCondition(String column) {
    return 'Bedingung für $column entfernen';
  }

  @override
  String impConditionColumnMissing(String column) {
    return 'Die Datei hat hier keine Spalte $column: Entfernen Sie diese Bedingung vor der Prüfung.';
  }

  @override
  String get impDuplicateKeys => 'Doppelte Schlüssel';

  @override
  String get impDuplicateKeysHelp =>
      'Was geschieht, wenn mehrere Zeilen denselben Schlüssel haben.';

  @override
  String get impDupError => 'Als Fehler melden';

  @override
  String get impDupFirst => 'Die erste Zeile verwenden';

  @override
  String get impDupLast => 'Die letzte Zeile verwenden';

  @override
  String get impSkippedRows => 'Übersprungene Zeilen';

  @override
  String impNeedOneOf(String fields) {
    return 'Nötig für neue Datensätze: eines von $fields (eine Spalte oder ein fester Wert)';
  }

  @override
  String get impZonesTruncated =>
      'Die Datei hat mehr als 500 verschiedene Zonencodes: Nur die ersten 500 wurden verglichen, die Prüfung meldet weitere, die es nicht gibt.';

  @override
  String get impEntityZonePrices => 'Preise pro Zone';

  @override
  String get impEntityPriceListItems =>
      'Preislisteneinträge (Positionen und Gruppentitel)';

  @override
  String get impEntityStockOpeningBalances => 'Anfangsbestände';

  @override
  String get impEntityLotOpeningBalances => 'Anfangsbestände nach Charge';

  @override
  String get impEntityOpenHelpdeskTickets => 'Offene Helpdesk-Tickets';

  @override
  String get impEntityOpenQuotations => 'Offene Angebote';

  @override
  String get impEntityOpenSalesOrders => 'Offene Kundenaufträge';

  @override
  String get impEntitySerialOpeningBalances =>
      'Anfangsbestände nach Seriennummer';

  @override
  String get impEntityExchangeRates => 'Wechselkurse';

  @override
  String get impExtRefsHint =>
      'Diese Art von Datensatz speichert die IDs eines anderen Systems: Ordnen Sie die alte ID external_id zu und geben Sie external_source einen festen Wert, der das System benennt (zum Beispiel legacy). Spätere Importe finden die Datensätze nur dann über diese IDs, wenn Zeilen zuordnen über auf Externe ID steht.';

  @override
  String get impExtSourceMissing =>
      'external_id braucht external_source: Ordnen Sie eine Spalte zu oder geben Sie einen festen Wert an.';

  @override
  String get impMatchOn => 'Zeilen zuordnen über';

  @override
  String get impMatchOnKey => 'Schlüssel';

  @override
  String get impMatchOnExternalId => 'Externe ID';

  @override
  String get impMatchOnHelp =>
      'Eine Zeile, deren externe ID bereits bekannt ist, aktualisiert diesen Datensatz, auch wenn ihr Code in der Datei abweicht (der Datensatz behält seinen Code). Andere Zeilen werden über den Schlüssel zugeordnet und erhalten die ID.';

  @override
  String get extRefsTitle => 'Externe Referenzen';

  @override
  String extRefsDelete(String id) {
    return 'Referenz $id entfernen';
  }

  @override
  String extRefsDeleteConfirm(String id, String source) {
    return 'Die Referenz $id ($source) entfernen? Importe finden diesen Datensatz dann nicht mehr darüber.';
  }

  @override
  String get extRefsDeleted => 'Referenz entfernt';

  @override
  String get impQueuedNote =>
      'Wartet auf die Hintergrundverarbeitung: Dateien über 5 MB oder 20.000 Zeilen werden dort geprüft und importiert, kleinere sofort.';

  @override
  String get impNoWorker =>
      'Es läuft keine Hintergrundverarbeitung, daher startet diese Aufgabe erst, wenn eine läuft.';

  @override
  String impZonesMissing(String codes) {
    return 'Preiszonen in der Datei, die es noch nicht gibt: $codes. Zeilen damit scheitern an der Prüfung.';
  }

  @override
  String get impZonesCreate => 'Preiszonen anlegen…';

  @override
  String get impZonesNoPermission =>
      'Jemand mit dem Recht, Preise zu ändern, kann sie unter Verwaltung → Preiszonen anlegen.';

  @override
  String get impZonesDialogTitle => 'Preiszonen anlegen';

  @override
  String get impZonesNameColumn => 'Namen aus Spalte';

  @override
  String get impZonesNoNameColumn => 'Keine: Namen eingeben';

  @override
  String impZonesCreated(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Preiszonen angelegt',
      one: '1 Preiszone angelegt',
    );
    return '$_temp0';
  }

  @override
  String get impMappingsMenu => 'Gespeicherte Zuordnungen';

  @override
  String get impNoMappings =>
      'Noch keine gespeicherten Zuordnungen für diese Entität.';

  @override
  String get impSaveMapping => 'Zuordnung speichern';

  @override
  String get impMappingName => 'Name der Zuordnung';

  @override
  String get impOverwriteTitle => 'Zuordnung ersetzen?';

  @override
  String impOverwriteBody(String name) {
    return 'Eine Zuordnung namens $name existiert bereits. Durch die aktuelle ersetzen?';
  }

  @override
  String get impOverwriteAction => 'Ersetzen';

  @override
  String impMappingSaved(String name) {
    return 'Zuordnung $name gespeichert';
  }

  @override
  String impDeleteMapping(String name) {
    return 'Zuordnung $name löschen';
  }

  @override
  String impDeleteMappingConfirm(String name) {
    return 'Die gespeicherte Zuordnung $name löschen?';
  }

  @override
  String impMappingDeleted(String name) {
    return 'Zuordnung $name gelöscht';
  }

  @override
  String impProposalSaved(String name) {
    return 'Spalten aus der gespeicherten Zuordnung $name übernommen.';
  }

  @override
  String get impProposalByName =>
      'Spalten den gleichnamigen Feldern zugeordnet. Prüfen Sie sie, bevor Sie fortfahren.';

  @override
  String get impRunCheck => 'Datei prüfen';

  @override
  String get impChecking => 'Datei wird geprüft...';

  @override
  String get impBackgroundNote =>
      'Große Dateien laufen im Hintergrund. Sie können diese Seite verlassen: Der Auftrag erscheint im Verlauf.';

  @override
  String get impOutdated =>
      'Datei, Entität, Tabellenblatt oder Spalten wurden nach dieser Prüfung geändert. Führen Sie die Prüfung erneut aus.';

  @override
  String get impCheckClean =>
      'Keine Probleme gefunden. Es wurde noch nichts importiert.';

  @override
  String get impStatusQueued => 'In der Warteschlange';

  @override
  String get impStatusRunning => 'Läuft';

  @override
  String get impStatusDone => 'Fertig';

  @override
  String impStatusDoneErrors(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Fertig mit $count Fehlern',
      one: 'Fertig mit 1 Fehler',
    );
    return '$_temp0';
  }

  @override
  String get impStatusFailed => 'Fehlgeschlagen';

  @override
  String get impStatusCancelled => 'Abgebrochen';

  @override
  String get impPhaseReading => 'Datei wird gelesen';

  @override
  String get impPhaseValidating => 'Zeilen werden geprüft';

  @override
  String get impPhaseWriting => 'Datensätze werden geschrieben';

  @override
  String impProgress(int done, int total) {
    return '$done von $total Zeilen';
  }

  @override
  String get impCancelJob => 'Auftrag abbrechen';

  @override
  String get impDownloadErrors => 'Fehlerbericht herunterladen';

  @override
  String impErrorsTotal(int shown, int total) {
    return 'Die ersten $shown von $total Problemen werden angezeigt. Der Fehlerbericht listet dieselben Probleme auf. Bei einer Datei mit sehr vielen Problemen werden nur die ersten aufgeführt: Beheben Sie diese und prüfen Sie erneut.';
  }

  @override
  String get impApplyHint =>
      'Der Import ist nach einer Prüfung ohne Probleme möglich.';

  @override
  String get impApplyAction => 'Jetzt importieren';

  @override
  String impApplyConfirmTitle(String entity) {
    return '$entity importieren?';
  }

  @override
  String impApplyConfirmBody(int created, int updated) {
    return '$created werden angelegt und $updated aktualisiert. Dies ändert Daten.';
  }

  @override
  String get impImportAnother => 'Weitere Datei importieren';

  @override
  String get impHistoryEmpty => 'Noch keine Importe.';

  @override
  String get impDryRun => 'Nur Prüfung';

  @override
  String get impApplied => 'Importiert';

  @override
  String impCountsPlanned(int created, int updated, int unchanged) {
    return '$created neu anzulegen, $updated zu aktualisieren, $unchanged unverändert';
  }

  @override
  String impCountsDone(int created, int updated, int unchanged) {
    return '$created angelegt, $updated aktualisiert, $unchanged unverändert';
  }

  @override
  String impJobBy(String name) {
    return 'Von $name';
  }

  @override
  String get impJobDetails => 'Details des Imports';

  @override
  String get impJobMessage => 'Meldung';

  @override
  String impJobSheet(String sheet) {
    return 'Tabellenblatt $sheet';
  }

  @override
  String get impRefresh => 'Aktualisieren';

  @override
  String get actionSendEmail => 'E-Mail senden';

  @override
  String get mailRecipient => 'Empfänger';

  @override
  String get mailRecipientCustomer => 'Der Kunde';

  @override
  String get mailRecipientAssignee => 'Der Bearbeiter';

  @override
  String get mailRecipientTeam => 'Ein Team';

  @override
  String get mailRecipientAddress => 'Eine feste Adresse';

  @override
  String get mailAddress => 'E-Mail-Adresse';

  @override
  String get mailBody => 'Nachricht';

  @override
  String get mailPeriodHours =>
      'Höchstens eine Mail pro Ticket innerhalb von (Stunden)';

  @override
  String get mailPeriodInvalid =>
      'Der Zeitraum muss eine ganze Zahl von Stunden sein.';

  @override
  String mailPlaceholdersHint(String placeholders) {
    return 'Platzhalter: $placeholders';
  }

  @override
  String actionSendEmailSummary(String recipient, String subject) {
    return '$recipient: $subject';
  }

  @override
  String get slaNotices => 'Kundenbenachrichtigungen';

  @override
  String get slaNoticesHelp =>
      'Dem Kunden eine Eingangsbestätigung mit Ticketnummer und Zielzeit für die Antwort senden, wenn eine Anfrage per E-Mail oder Portal eingeht, und optional eine Nachricht, wenn die Zeit für die Erstantwort abgelaufen ist (nur während der Geschäftszeiten). Die spezifischste Regel gilt: Team und Priorität, dann Team, dann Priorität, dann alle. Ohne Regel wird nichts gesendet. Die Mails sind in der Sprache des Kunden.';

  @override
  String get slaNoticesNone =>
      'Es werden keine Benachrichtigungen an Kunden gesendet.';

  @override
  String get slaNoticesAllTeams => 'Alle Teams';

  @override
  String get slaNoticesAllPriorities => 'Alle Prioritäten';

  @override
  String get slaNoticeAck => 'Eingangsbestätigung';

  @override
  String get slaNoticeBreach => 'Verzugsmeldung';

  @override
  String get slaNoticesAdd => 'Regel hinzufügen';

  @override
  String get rsTitle => 'Geplante Berichtsmails';

  @override
  String get rsOpen => 'Geplante Mails';

  @override
  String get rsHelp =>
      'Einen gespeicherten Bericht, einen Helpdesk-Bericht oder einen Finanzbericht nach Zeitplan als Datei an Kollegen und andere Adressen mailen. Jede Mail wird mit den Rechten des Eigentümers des Zeitplans zum Zeitpunkt des Versands erstellt.';

  @override
  String get rsNew => 'Neuer Zeitplan';

  @override
  String get rsEdit => 'Zeitplan';

  @override
  String get rsEmpty => 'Es sind keine Berichte geplant.';

  @override
  String get rsSource => 'Berichtsart';

  @override
  String get rsSourceCustom => 'Gespeicherter Bericht';

  @override
  String get rsSourceHelpdesk => 'Helpdesk-Bericht';

  @override
  String get rsReport => 'Bericht';

  @override
  String get rsTable => 'Tabelle';

  @override
  String get rsPeriod => 'Zeitraum';

  @override
  String get rsPeriodYesterday => 'Gestern';

  @override
  String get rsPeriodLast7 => 'Die letzten 7 Tage';

  @override
  String get rsPeriodLastWeek => 'Letzte Woche (Montag bis Sonntag)';

  @override
  String get rsPeriodLast30 => 'Die letzten 30 Tage';

  @override
  String get rsPeriodLastMonth => 'Letzter Kalendermonat';

  @override
  String get rsFrequency => 'Häufigkeit';

  @override
  String get rsDaily => 'Täglich';

  @override
  String get rsWeekly => 'Wöchentlich';

  @override
  String get rsMonthly => 'Monatlich';

  @override
  String get rsWeekday => 'Wochentag';

  @override
  String get rsDayOfMonth => 'Tag des Monats (1-28)';

  @override
  String get rsTime => 'Uhrzeit (HH:MM)';

  @override
  String get rsFormat => 'Format';

  @override
  String get rsColleagues => 'Kollegen';

  @override
  String get rsAddresses => 'Weitere E-Mail-Adressen (durch Kommas getrennt)';

  @override
  String get rsMon => 'Montag';

  @override
  String get rsTue => 'Dienstag';

  @override
  String get rsWed => 'Mittwoch';

  @override
  String get rsThu => 'Donnerstag';

  @override
  String get rsFri => 'Freitag';

  @override
  String get rsSat => 'Samstag';

  @override
  String get rsSun => 'Sonntag';

  @override
  String rsSummary(String when, String format, int recipients) {
    return '$when · $format · $recipients Empfänger';
  }

  @override
  String rsNextRun(String when) {
    return 'Nächste Mail: $when';
  }

  @override
  String rsLastSent(String when) {
    return 'Zuletzt: eingereiht $when';
  }

  @override
  String rsLastFailed(String when, String reason) {
    return 'Zuletzt fehlgeschlagen ($when): $reason';
  }

  @override
  String get rsSendNow => 'Jetzt senden';

  @override
  String rsQueued(int count) {
    return '$count Mails eingereiht.';
  }

  @override
  String get rsPaused => 'Pausiert';

  @override
  String get rsNeedsRecipient => 'Wählen Sie mindestens einen Empfänger.';

  @override
  String get powerVoltageMin => 'Min. Spannung (V)';

  @override
  String get powerVoltageMax => 'Max. Spannung (V)';

  @override
  String get powerBoundsHint =>
      'Optionaler Spannungsbereich. Beide leer lassen, um die Nennspannung ± Toleranz zu verwenden.';

  @override
  String get powerBoundsIncomplete =>
      'Geben Sie Minimal- und Maximalspannung an oder keine von beiden.';

  @override
  String get powerBoundsInvalid =>
      'Spannungsgrenzen müssen ganze Zahlen von 1 bis 100000 sein.';

  @override
  String get powerBoundsOrder =>
      'Die Minimalspannung darf die Maximalspannung nicht überschreiten.';

  @override
  String get powerBoundsNominal =>
      'Die Nennspannung muss zwischen Minimum und Maximum liegen.';

  @override
  String get suitabilityTab => 'Eignung';

  @override
  String get suitabilityHelp =>
      'Wofür dieses Produkt geeignet ist. Leere Felder werden nicht gespeichert.';

  @override
  String get suitabilityEmpty =>
      'Es sind noch keine Produktattribute definiert. Ein Administrator kann sie unter Administration, Attribute anlegen.';

  @override
  String get attrMin => 'Min.';

  @override
  String get attrMax => 'Max.';

  @override
  String get attrEnterNumber => 'Geben Sie eine Zahl ein.';

  @override
  String get attrRangeIncomplete =>
      'Geben Sie Minimum und Maximum an oder keines von beiden.';

  @override
  String get attrRangeOrder =>
      'Das Minimum darf das Maximum nicht überschreiten.';

  @override
  String get attrNotInOptions => 'Wählen Sie eine der aufgeführten Optionen.';

  @override
  String get adminAttributes => 'Attribute';

  @override
  String get attrDefsTitle => 'Attributdefinitionen';

  @override
  String get attrDefsEmpty => 'Noch keine Attributdefinitionen.';

  @override
  String get newAttrDef => 'Neues Attribut';

  @override
  String get editAttrDef => 'Attribut bearbeiten';

  @override
  String get attrKey => 'Schlüssel';

  @override
  String get attrLabel => 'Bezeichnung';

  @override
  String get attrScope => 'Geltungsbereich';

  @override
  String get attrKindNumber => 'Zahl';

  @override
  String get attrKindRange => 'Bereich';

  @override
  String get attrKindSelect => 'Auswahl';

  @override
  String get attrKindText => 'Text';

  @override
  String get attrKindBoolean => 'Ja/Nein';

  @override
  String get attrOptions => 'Optionen';

  @override
  String get attrOptionValue => 'Wert';

  @override
  String get attrOptionLabel => 'Optionsbezeichnung';

  @override
  String get attrAddOption => 'Option hinzufügen';

  @override
  String get attrKeyInvalid =>
      'Der Schlüssel muss aus Kleinbuchstaben, Ziffern und Unterstrichen bestehen, mit einem Buchstaben beginnen und höchstens 64 Zeichen haben.';

  @override
  String get attrLabelRequired => 'Eine Bezeichnung ist erforderlich.';

  @override
  String get attrSelectNeedsOptions =>
      'Eine Auswahl braucht mindestens eine Option.';

  @override
  String get attrOptionBlank =>
      'Jede Option braucht einen Wert und eine Bezeichnung.';

  @override
  String get attrOptionDuplicate => 'Optionswerte müssen eindeutig sein.';

  @override
  String attrDefDeleteConfirm(String key) {
    return 'Attribut $key löschen? Wenn es verwendet wird, deaktivieren Sie es stattdessen.';
  }

  @override
  String get attrDefDeleted => 'Attribut gelöscht.';

  @override
  String get baselineTitle => 'Ist-Zustand vor Ort';

  @override
  String get baselineEmpty =>
      'Noch nichts erfasst. Erfassen Sie die Zifferblätter und Glocken vor Ort, damit passende Produkte gefunden werden können.';

  @override
  String get baselineAdd => 'Eintrag hinzufügen';

  @override
  String get baselineNewItem => 'Neuer Eintrag';

  @override
  String get baselineEditItem => 'Eintrag bearbeiten';

  @override
  String get baselineParent => 'Übergeordneter Eintrag';

  @override
  String get baselineTopLevel => 'Oberste Ebene';

  @override
  String get baselineNoTypes =>
      'Keine Eintragstypen verfügbar. Ein Administrator kann sie unter Verwaltung, Typen des Ist-Zustands anlegen.';

  @override
  String get baselineNoFields =>
      'Für diesen Typ sind keine Attribute definiert.';

  @override
  String get baselineTypeRequired => 'Wählen Sie einen Eintragstyp.';

  @override
  String get baselineParentRequired => 'Wählen Sie den übergeordneten Eintrag.';

  @override
  String get baselineQuantityInvalid =>
      'Die Menge muss eine ganze Zahl von mindestens 1 sein.';

  @override
  String baselineQty(int count) {
    return 'Menge $count';
  }

  @override
  String baselineDeleteConfirm(String name) {
    return '$name löschen?';
  }

  @override
  String get baselineDeleted => 'Eintrag gelöscht.';

  @override
  String get adminBaselineTypes => 'Typen des Ist-Zustands';

  @override
  String get baselineTypesTitle => 'Eintragstypen des Ist-Zustands';

  @override
  String get baselineTypesEmpty => 'Noch keine Eintragstypen.';

  @override
  String get newBaselineType => 'Neuer Eintragstyp';

  @override
  String get editBaselineType => 'Eintragstyp bearbeiten';

  @override
  String get baselineTypeParents => 'Erlaubte übergeordnete Typen';

  @override
  String get baselineTypeTopLevel => 'Darf auf oberster Ebene stehen';

  @override
  String get baselineTypeCodeInvalid =>
      'Der Code darf nur Kleinbuchstaben, Ziffern und Unterstriche enthalten, muss mit einem Buchstaben beginnen und höchstens 64 Zeichen haben.';

  @override
  String get baselineTypeCodeReserved =>
      'Der Code product ist für die Produktattribute reserviert; wählen Sie einen anderen Code.';

  @override
  String get baselineTypeNameRequired => 'Ein Name ist erforderlich.';

  @override
  String get baselineTypePlacement =>
      'Wählen Sie mindestens einen übergeordneten Typ oder erlauben Sie die oberste Ebene, sonst lassen sich Einträge dieses Typs nie platzieren.';

  @override
  String baselineTypeDeleteConfirm(String code) {
    return 'Typ $code löschen? Wird er verwendet, deaktivieren Sie ihn stattdessen.';
  }

  @override
  String get baselineTypeDeleted => 'Eintragstyp gelöscht.';

  @override
  String get attrScopeProduct => 'Produkt';

  @override
  String get matchesTitle => 'Produktzuordnung';

  @override
  String get matchesEmpty => 'Keine Produkte vorhanden.';

  @override
  String matchesShowing(int shown, int total) {
    return '$shown von $total Produkten angezeigt';
  }

  @override
  String get matchesSuggest => 'Produkte vorschlagen';

  @override
  String matchesForItem(String name) {
    return 'Produkte für $name';
  }

  @override
  String get matchesSuitable => 'Geeignet';

  @override
  String get matchesUnknown => 'Unbekannt';

  @override
  String get matchesUnsuitable => 'Nicht geeignet';

  @override
  String get matchesNoReason => 'Konnte nicht beurteilt werden.';

  @override
  String baselineUnknownSet(String label) {
    return '$label: unbekannt — eintragen';
  }

  @override
  String get baselineImportTower => 'Aus dem Turmkonfigurator importieren';

  @override
  String get baselineImportTitle => 'Importvorschau';

  @override
  String baselineImportCreates(int groups, int bells, int dials) {
    return 'Legt $groups Glockengruppe(n), $bells Glocke(n) und $dials Zifferblatt/-blätter an.';
  }

  @override
  String baselineImportReplaces(int count) {
    return 'Dies ersetzt $count Eintrag/Einträge eines früheren Imports derselben Quelle; von Hand erfasste Einträge bleiben erhalten.';
  }

  @override
  String get baselineImportFresh =>
      'Es gibt keinen früheren Import, der ersetzt wird.';

  @override
  String get baselineImportWarnings => 'Warnungen';

  @override
  String baselineImportWarning(String bell, String field, String message) {
    return '$bell, $field: $message';
  }

  @override
  String get baselineImportUnmapped =>
      'Nicht zugeordnete Felder (beim importierten Eintrag gespeichert)';

  @override
  String baselineImportUnmappedRow(String field, int count) {
    return '$field ($count)';
  }

  @override
  String get baselineImportConfirm => 'Importieren';

  @override
  String get baselineImportDone => 'Ist-Zustand importiert.';

  @override
  String get baselineImportBadFile => 'Diese Datei ist kein gültiges JSON.';

  @override
  String get baselineImportReadFailed =>
      'Die Datei konnte nicht gelesen werden.';

  @override
  String get baselineImported => 'importiert';

  @override
  String get plTitle => 'Preislisten';

  @override
  String get plNew => 'Neue Preisliste';

  @override
  String get plEdit => 'Preisliste bearbeiten';

  @override
  String get plNone => 'Noch keine Preislisten.';

  @override
  String plDeleteConfirm(String code) {
    return 'Preisliste $code mit Gruppen und Positionen löschen? Produkte und Preise bleiben unverändert.';
  }

  @override
  String get plDeleted => 'Preisliste gelöscht';

  @override
  String get plShowLogo => 'Firmenlogo drucken';

  @override
  String get plImportSettings => 'Import';

  @override
  String get plImportSettingsHelp =>
      'Wie ein Import der Preislistenartikel Positionen und Gruppentitel liest.';

  @override
  String get plImportLevels => 'Gruppenebenen in einer Position';

  @override
  String get plImportTitles =>
      'Wenn Zeilen einer Gruppe verschiedene Titel geben';

  @override
  String get plImportTitlesLowest =>
      'Die Zeile mit der niedrigsten Position gilt';

  @override
  String get plImportTitlesFirst => 'Die erste Zeile der Datei gilt';

  @override
  String get plImportTitlesError => 'Einen Fehler melden';

  @override
  String get plImportShort => 'Eine Position mit weniger Gruppenebenen';

  @override
  String get plImportShortShallower =>
      'Den Artikel in die genannte Gruppe stellen';

  @override
  String get plImportShortError => 'Einen Fehler melden';

  @override
  String plProductCount(int count) {
    return '$count Produkte';
  }

  @override
  String get plOpen => 'Layout bearbeiten';

  @override
  String get plBack => 'Preislisten';

  @override
  String get plGroups => 'Gruppen';

  @override
  String get plAddGroup => 'Gruppe hinzufügen';

  @override
  String get plAddSubgroup => 'Untergruppe hinzufügen';

  @override
  String get plGroupTitle => 'Gruppentitel';

  @override
  String get plGroupTitleRequired =>
      'Geben Sie einen Titel in mindestens einer Sprache ein.';

  @override
  String get plPageBreak => 'Seitenumbruch davor';

  @override
  String get plShowTitle => 'Titel drucken';

  @override
  String get plGapMm => 'Abstand (mm)';

  @override
  String get plGapInvalid => 'Der Abstand muss eine Zahl von 0 bis 50 sein.';

  @override
  String get plIndent => 'Zur Untergruppe der Gruppe darüber machen';

  @override
  String get plOutdent => 'Eine Ebene höher';

  @override
  String get plDepthMax =>
      'Gruppen können höchstens vier Ebenen tief verschachtelt werden.';

  @override
  String plDeleteGroupConfirm(String title) {
    return 'Gruppe „$title“ löschen? Nur leere Gruppen können gelöscht werden.';
  }

  @override
  String get plNoGroups =>
      'Fügen Sie zuerst eine Gruppe hinzu, danach Produkte.';

  @override
  String get plTitleHidden => 'Titel nicht gedruckt';

  @override
  String get plItems => 'Produkte';

  @override
  String get plAddProduct => 'Produkt hinzufügen';

  @override
  String get plSortKey => 'Sortierschlüssel';

  @override
  String get plSortKeyInvalid =>
      'Verwenden Sie Buchstaben und Ziffern mit Punkten, z. B. 2.10.3.';

  @override
  String get plGroup => 'Gruppe';

  @override
  String get plPriceOnRequest => 'Preis auf Anfrage';

  @override
  String get plNet => 'Netto';

  @override
  String get plIndicative => 'Richtpreis';

  @override
  String get plHidden => 'Ausgeblendet';

  @override
  String get plDescriptionOverride => 'Beschreibung (ersetzt den Produktnamen)';

  @override
  String get plNoItems => 'Noch keine Produkte in dieser Liste.';

  @override
  String get plNotPrintedNote =>
      'Ausgeblendete Produkte und Produkte ohne Zonenpreis, die nicht „Preis auf Anfrage“ sind, werden nicht gedruckt.';

  @override
  String get plNotPrinted => 'nicht gedruckt';

  @override
  String get plGenerate => 'Erstellen';

  @override
  String get plGeneratePdf => 'PDF';

  @override
  String get plGenerateXlsx => 'Excel';

  @override
  String get adminCompany => 'Unternehmen';

  @override
  String get logoTitle => 'Firmenlogo';

  @override
  String get logoHint =>
      'PNG, JPEG oder SVG, höchstens 512 KB. Wird im Kopf der Preislisten gedruckt.';

  @override
  String get logoNone => 'Kein Logo hochgeladen.';

  @override
  String get logoChoose => 'Datei wählen';

  @override
  String get logoRemove => 'Logo entfernen';

  @override
  String get logoRemoveConfirm => 'Das Firmenlogo entfernen?';

  @override
  String get logoTooBig => 'Die Datei ist größer als 512 KB.';

  @override
  String get logoBadType =>
      'Nur PNG-, JPEG- oder SVG-Dateien werden akzeptiert.';

  @override
  String get logoSaved => 'Logo gespeichert';

  @override
  String get logoRemoved => 'Logo entfernt';

  @override
  String get open => 'Öffnen';

  @override
  String fileSavedTo(String path) {
    return 'Gespeichert in $path';
  }

  @override
  String get plZones => 'Zonen und Sprachen';

  @override
  String get plZonesHint =>
      'Die Preisliste wird für diese Zonen in dieser Reihenfolge veröffentlicht, jeweils in eigenen Sprachen. Die erste Sprache einer Zone ist die Standardsprache.';

  @override
  String get plNoZones =>
      'Noch keine Zonen. Fügen Sie eine Zone hinzu, um Dateien erstellen zu können.';

  @override
  String get plAddZone => 'Zone hinzufügen';

  @override
  String get plExports => 'Exportprofile';

  @override
  String get plExportsHint =>
      'Jedes Profil ergibt eine Datei pro Zone und Sprache mit den gewählten Kapiteln. Die gesamte Liste wird immer zusätzlich erstellt.';

  @override
  String get plNoExports => 'Noch keine Exportprofile.';

  @override
  String get plAddExport => 'Profil hinzufügen';

  @override
  String get plEditExport => 'Exportprofil bearbeiten';

  @override
  String get plPerChapter => 'Ein Profil pro Kapitel';

  @override
  String get plPerLevelTitle => 'Ein Profil pro Ebene';

  @override
  String get plPerLevelHint =>
      'Wählen Sie die Ebene der Gruppen, die je ein Profil erhalten (Ebene 1 = oberste Ebene). Gruppen mit eigenem Profil werden übersprungen.';

  @override
  String plLevelN(int n) {
    return 'Ebene $n';
  }

  @override
  String get plWholeList => 'Gesamte Liste';

  @override
  String plExportDeleteConfirm(String name) {
    return 'Exportprofil „$name“ löschen?';
  }

  @override
  String get plExportCodeLength => 'Der Code darf höchstens 32 Zeichen haben.';

  @override
  String get plChapters => 'Kapitel';

  @override
  String get plChaptersHint =>
      'Haken Sie die Gruppen dieser Datei an, auf jeder Ebene. Alles unterhalb einer angehakten Gruppe wird automatisch einbezogen. Keine Auswahl bedeutet die gesamte Liste.';

  @override
  String get plFileName => 'Vorlage für den Dateinamen (optional)';

  @override
  String plFileNameHint(String placeholders) {
    return 'Platzhalter: $placeholders. Ohne Vorlage wird der Profilname verwendet.';
  }

  @override
  String get plGroupInUseTitle => 'Gruppe wird verwendet';

  @override
  String plGenSummary(int written, int total) {
    return '$written von $total Dateien gespeichert';
  }

  @override
  String plGenTargetFolder(String folder) {
    return 'Ordner: $folder';
  }

  @override
  String get plGenSentToBrowser =>
      'Die Dateien wurden an den Browser oder das Teilen-Menü übergeben.';

  @override
  String get plGenDownloads => 'Ordner: Downloads';

  @override
  String get plGenChooseFolder => 'Ordner wählen';

  @override
  String get plGenNothing =>
      'Nichts zu erstellen: Fügen Sie zuerst Zonen und Kapitel hinzu.';

  @override
  String plGenProgress(int current, int total, String file) {
    return 'Datei $current von $total: $file';
  }

  @override
  String get plGenOpenFolder => 'Ordner öffnen';

  @override
  String get plGenBack => 'Zurück zum Plan';

  @override
  String get vatRegimeDomesticReverseCharge =>
      'Inländisches Reverse-Charge (Bauleistungen)';

  @override
  String get vatRegimeOverride => 'MwSt.-Regime überschreiben';

  @override
  String get vatRegimeAuto => 'Automatisch (Standard)';

  @override
  String get domesticReverseChargeNotice =>
      'Steuerschuldnerschaft des Leistungsempfängers (Bauleistungen)';

  @override
  String get buildingConstructionYear => 'Baujahr des Gebäudes';

  @override
  String get buildingConstructionYearHint =>
      'Optional (800–2200) für Renovierungs-MwSt.';

  @override
  String get buildingConstructionYearError =>
      'Jahr zwischen 800 und 2200 eingeben';

  @override
  String get vatCategory => 'MwSt.-Kategorie';

  @override
  String get vatCategoryStandard => 'Regelsatz';

  @override
  String get vatCategoryIntermediate => 'Zwischensatz';

  @override
  String get vatCategoryReduced => 'Ermäßigt';

  @override
  String get vatCategoryZero => 'Nullsatz';

  @override
  String get vatCategoryConstruction => 'Bau (Renovierung)';

  @override
  String get vatRateOverride => 'Abweichender MwSt.-Satz (%)';

  @override
  String get vatRateOverrideHint =>
      'Leer lassen für den Landessatz des Unternehmens';

  @override
  String get adminVatRates => 'MwSt.-Sätze';

  @override
  String get vatRatesTitle => 'Länderspezifische MwSt.-Sätze';

  @override
  String get vatRateAdd => 'MwSt.-Satz hinzufügen';

  @override
  String get vatRateEdit => 'MwSt.-Satz bearbeiten';

  @override
  String get vatRateCountry => 'Ländercode';

  @override
  String get vatRateCategory => 'Kategorie';

  @override
  String get vatRatePercent => 'Satz (%)';

  @override
  String get vatRateMinBuildingAge => 'Mindestalter Gebäude (Jahre)';

  @override
  String get vatRateStartDate => 'Startdatum (JJJJ-MM-TT)';

  @override
  String get vatRateEndDate => 'Enddatum (optional)';

  @override
  String get vatRateNotes => 'Notizen';

  @override
  String get vatRateClosePrevious =>
      'Vorherige offene Regel automatisch schließen';

  @override
  String get vatRateOverlapError =>
      'Zeitraum überschneidet sich mit einer bestehenden Regel';

  @override
  String vatRateDeleteConfirm(String country, String category) {
    return 'MwSt.-Regel für $country ($category) löschen?';
  }

  @override
  String get vatRateOngoing => 'Unbefristet';

  @override
  String get reloadRecord => 'Neu laden';

  @override
  String recordUpdatedBy(String name) {
    return 'Aktualisiert von $name. Laden Sie neu, um die neuesten Änderungen zu sehen.';
  }

  @override
  String get recordConflictMessage =>
      'Jemand anderes hat Änderungen an diesem Datensatz gespeichert. Laden Sie neu, um diese Änderungen vor dem erneuten Speichern zu sehen.';

  @override
  String ticketLiveChange(String kind, String name) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'note': '$name hat eine Nachricht hinzugefügt.',
      'escalated': '$name hat dieses Ticket eskaliert.',
      'delegated': '$name hat dieses Ticket übergeben.',
      'tag': '$name hat die Tags geändert.',
      'timeEntry': '$name hat Zeit erfasst.',
      'merge': '$name hat Tickets zusammengeführt.',
      'split': '$name hat dieses Ticket aufgeteilt.',
      'attachment': '$name hat einen Anhang hinzugefügt.',
      'checklist': '$name hat die Checkliste geändert.',
      'links': '$name hat die verknüpften Tickets geändert.',
      'other': '$name hat dieses Ticket geändert.',
    });
    return '$_temp0';
  }

  @override
  String ticketLiveUnsaved(String name) {
    return '$name hat dieses Ticket geändert, während Sie ungespeicherte Änderungen haben. Vergleichen Sie vor dem Speichern.';
  }

  @override
  String ticketLiveMerged(String name) {
    return '$name hat dieses Ticket geändert. Die Änderungen wurden in Ihr Formular übernommen.';
  }

  @override
  String get ticketMergeSomeone => 'Jemand';

  @override
  String get linksTitle => 'Verknüpfte Tickets';

  @override
  String get linksNone => 'Keine verknüpften Tickets.';

  @override
  String get linksAdd => 'Verknüpfung hinzufügen…';

  @override
  String get linksAddAction => 'Verknüpfen';

  @override
  String get linksParent => 'Teil des Bündels von';

  @override
  String get linksChildren => 'Bündel';

  @override
  String linksBundleProgress(int open, int total) {
    return '$open von $total noch offen';
  }

  @override
  String get linksRelated => 'Verwandt';

  @override
  String get linksDuplicateOf => 'Duplikat von';

  @override
  String get linksDuplicates => 'Duplikate';

  @override
  String get linksMerged => 'Zusammengeführt';

  @override
  String get linksRemove => 'Verknüpfung entfernen';

  @override
  String get linksSearch => 'Tickets suchen';

  @override
  String get linksNoMatches => 'Keine Tickets gefunden.';

  @override
  String get linksRelationChild =>
      'Das andere Ticket zu diesem Bündel hinzufügen';

  @override
  String get linksRelationParent => 'Dem Bündel des anderen Tickets beitreten';

  @override
  String get linksRelationRelated => 'Verwandt mit dem anderen Ticket';

  @override
  String get linksRelationDuplicateOf =>
      'Dieses Ticket ist ein Duplikat des anderen';

  @override
  String get linksRelationDuplicatedBy =>
      'Das andere Ticket ist ein Duplikat dieses Tickets';

  @override
  String get bundleFilter => 'Gebündelte Tickets';

  @override
  String get bundleCloseTitle => 'Übergeordnetes Ticket schließen';

  @override
  String get bundleCloseHelp =>
      'Schließen Sie nur das übergeordnete Ticket oder prüfen Sie vorab, welche untergeordneten Tickets ebenfalls geschlossen werden können.';

  @override
  String get bundleCloseParentOnly => 'Nur übergeordnetes Ticket schließen';

  @override
  String get bundleCloseSelected =>
      'Übergeordnetes und ausgewählte Tickets schließen';

  @override
  String get bundleParentClosed => 'Übergeordnetes Ticket geschlossen.';

  @override
  String get bundleUpdate => 'Bündel aktualisieren…';

  @override
  String get bundleUpdateTitle => 'Das Bündel aktualisieren';

  @override
  String get bundleUpdateHelp =>
      'Senden Sie dieselbe Antwort, Notiz oder denselben Status an jedes Ticket im Bündel. Sie sehen zuerst, was passieren würde; erst mit „Anwenden“ ändert sich etwas.';

  @override
  String get bundleActionReply => 'Kunden antworten';

  @override
  String get bundleActionNote => 'Interne Notiz';

  @override
  String get bundleActionStatus => 'Status ändern';

  @override
  String get bundleStatusAfter => 'Status danach';

  @override
  String get bundleStatusUnchanged => 'Unverändert';

  @override
  String get bundlePreview => 'Vorschau';

  @override
  String get bundleEdit => 'Bearbeiten';

  @override
  String bundleApply(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Auf $count Tickets anwenden',
      one: 'Auf 1 Ticket anwenden',
    );
    return '$_temp0';
  }

  @override
  String bundleDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Tickets aktualisiert.',
      one: '1 Ticket aktualisiert.',
    );
    return '$_temp0';
  }

  @override
  String get bundleOutcomeWouldApply => 'Wird aktualisiert';

  @override
  String get bundleOutcomeApplied => 'Aktualisiert';

  @override
  String get bundleOutcomeSkipped => 'Ausgelassen';

  @override
  String get bundleOutcomeFailed => 'Abgelehnt';

  @override
  String bundleRecipient(String email) {
    return 'an $email';
  }

  @override
  String get ticketMergeCompare => 'Vergleichen';

  @override
  String get ticketMergeTitle => 'Ihre Änderungen und die der anderen Person';

  @override
  String ticketMergeIntro(String name) {
    return '$name hat Änderungen in Feldern gespeichert, die Sie ebenfalls bearbeitet haben. Wählen Sie für jedes Feld den Wert, den Sie behalten.';
  }

  @override
  String get ticketMergeMine => 'Mein Wert';

  @override
  String ticketMergeTheirs(String name) {
    return 'Wert von $name';
  }

  @override
  String get ticketMergeApply => 'Übernehmen';

  @override
  String get ticketMergeEmpty => '(leer)';

  @override
  String ticketMergeTakenOver(String fields) {
    return 'Außerdem aus deren Änderung übernommen: $fields';
  }

  @override
  String get checklistTitle => 'Checkliste';

  @override
  String checklistProgress(int done, int total) {
    return '$done/$total';
  }

  @override
  String get checklistAddItem => 'Checklistenpunkt hinzufügen';

  @override
  String get checklistApplyTemplate => 'Vorlage anwenden';

  @override
  String get checklistNoTemplates => 'Keine Checklistenvorlagen verfügbar';

  @override
  String get checklistEmpty => 'Noch keine Checklistenpunkte';

  @override
  String get checklistTemplatesTitle => 'Checklistenvorlagen';

  @override
  String get checklistTemplateNew => 'Neue Checklistenvorlage';

  @override
  String get checklistTemplateName => 'Vorlagenname';

  @override
  String get checklistTemplateItemsHint => 'Punkte (einer pro Zeile)';

  @override
  String get teamRequireChecklistDone =>
      'Checkliste vor dem Schließen abschließen';

  @override
  String get ticketCloseBlockedChecklist =>
      'Schließen Sie alle Checklistenpunkte ab, bevor Sie dieses Ticket schließen';

  @override
  String get automationActionApplyChecklist => 'Checkliste anwenden';

  @override
  String get automationTemplateLabel => 'Checklistenvorlage';

  @override
  String get answerUnavailable => 'Nicht verfügbar';

  @override
  String get themeMenu => 'Darstellung';

  @override
  String get themeSystem => 'System';

  @override
  String get themeLight => 'Hell';

  @override
  String get themeDark => 'Dunkel';

  @override
  String get appSwitcherTitle => 'Anwendungen';

  @override
  String get appSwitcherTooltip => 'Anwendung wechseln';

  @override
  String get breadcrumbLabel => 'Brotkrumennavigation';

  @override
  String get appGroupSales => 'Verkauf';

  @override
  String get appGroupService => 'Service';

  @override
  String get appGroupOperations => 'Betrieb';

  @override
  String get appGroupMasterData => 'Stammdaten';

  @override
  String get appGroupBackOffice => 'Backoffice';

  @override
  String get appGroupInsight => 'Auswertung';

  @override
  String globalSearchTooltip(String shortcut) {
    return 'Suchen ($shortcut)';
  }

  @override
  String get globalSearchHint => 'Datensätze und Bereiche suchen';

  @override
  String get globalSearchGoTo => 'Gehe zu';

  @override
  String get globalSearchStart =>
      'Tippen, um Kunden, Aufträge, Tickets und mehr zu suchen.';

  @override
  String globalSearchEmpty(String query) {
    return 'Keine Ergebnisse für \"$query\"';
  }

  @override
  String globalSearchFailed(String entity) {
    return '$entity konnte nicht durchsucht werden';
  }

  @override
  String get globalSearchSuppliers => 'Lieferanten';

  @override
  String get globalSearchSupplierInvoices => 'Lieferantenrechnungen';

  @override
  String get notificationsTooltip => 'Benachrichtigungen';

  @override
  String get notificationsEmpty => 'Nichts erfordert Ihre Aufmerksamkeit';

  @override
  String notificationsOverdueTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count überfällige Aufgaben',
      one: '1 überfällige Aufgabe',
    );
    return '$_temp0';
  }

  @override
  String notificationsOpenTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count offene Aufgaben',
      one: '1 offene Aufgabe',
    );
    return '$_temp0';
  }

  @override
  String notificationsTodosDueToday(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count heute fällig',
      one: '1 heute fällig',
    );
    return '$_temp0';
  }

  @override
  String get notificationsWorkerDown => 'Der Hintergrunddienst ist ausgefallen';

  @override
  String get notificationsWorkerNeverSeen =>
      'Der Hintergrunddienst hat sich noch nie gemeldet';

  @override
  String get notificationsWorkerSubtitle =>
      'E-Mails werden weder gesendet noch abgerufen';

  @override
  String get listColumns => 'Spalten';

  @override
  String get listResetLayout => 'Layout zurücksetzen';

  @override
  String listSortBy(String column) {
    return 'Sortieren nach $column';
  }

  @override
  String get listSortedAscending => 'aufsteigend sortiert';

  @override
  String get listSortedDescending => 'absteigend sortiert';

  @override
  String get listNotSorted => 'nicht sortiert';

  @override
  String listResizeColumn(String column) {
    return 'Spalte $column in der Breite ändern';
  }

  @override
  String get listSelectAll => 'Alle geladenen Zeilen auswählen';

  @override
  String listSelectRow(String name) {
    return '$name auswählen';
  }

  @override
  String listSelectedCount(int count) {
    return '$count ausgewählt';
  }

  @override
  String get listClearSelection => 'Auswahl aufheben';

  @override
  String get listConfirm => 'Bestätigen';

  @override
  String get listFilters => 'Filter';

  @override
  String get listClearFilters => 'Filter zurücksetzen';

  @override
  String get listOr => 'oder';

  @override
  String listRemoveFilter(String filter) {
    return 'Filter $filter entfernen';
  }

  @override
  String listFiltersActive(int count) {
    return '$count aktiv';
  }

  @override
  String get listFavourites => 'Favoriten';

  @override
  String get listSaveFavourite => 'Aktuelle Ansicht als Favorit speichern';

  @override
  String get listFavouriteName => 'Name des Favoriten';

  @override
  String get listNoFavourites => 'Noch keine Favoriten';

  @override
  String listDeleteFavourite(String name) {
    return 'Favorit $name löschen';
  }

  @override
  String listApplyFavourite(String name) {
    return 'Favorit $name anwenden';
  }

  @override
  String get formChooseFromList => 'Wählen Sie einen Eintrag aus der Liste';

  @override
  String get formClearValue => 'Leeren';

  @override
  String formOpenRecord(String name) {
    return '$name öffnen';
  }

  @override
  String formStatusCurrent(String status) {
    return 'Status: $status';
  }

  @override
  String get formUnsavedChanges => 'Ungespeicherte Änderungen';

  @override
  String get chatterTitle => 'Chatter';

  @override
  String get chatterNoteHint => 'Notiz schreiben…';

  @override
  String get chatterPost => 'Senden';

  @override
  String get chatterEmpty => 'Noch keine Nachrichten.';

  @override
  String get chatterEdited => 'bearbeitet';

  @override
  String get chatterEditNote => 'Bearbeiten';

  @override
  String get chatterDeleteNote => 'Löschen';

  @override
  String get chatterSaveNote => 'Speichern';

  @override
  String get chatterLoadOlder => 'Ältere anzeigen';

  @override
  String get chatterFollow => 'Folgen';

  @override
  String get chatterFollowing => 'Folge ich';

  @override
  String chatterFollowers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Follower',
      one: '1 Follower',
      zero: 'Keine Follower',
    );
    return '$_temp0';
  }

  @override
  String get chatterActivities => 'Aktivitäten';

  @override
  String get chatterSchedule => 'Aktivität planen';

  @override
  String get chatterKindTodo => 'Aufgabe';

  @override
  String get chatterKindCall => 'Anruf';

  @override
  String get chatterKindEmail => 'E-Mail';

  @override
  String get chatterKindMeeting => 'Besprechung';

  @override
  String get chatterSummary => 'Zusammenfassung';

  @override
  String get chatterAssignee => 'Zugewiesen an';

  @override
  String get chatterDueDate => 'Fällig';

  @override
  String get chatterNote => 'Notiz';

  @override
  String get chatterMarkDone => 'Erledigt';

  @override
  String get chatterDoneNote => 'Was ist daraus geworden? (optional)';

  @override
  String get chatterOverdue => 'Überfällig';

  @override
  String chatterDueOn(String date) {
    return 'Fällig am $date';
  }

  @override
  String get chatterSystemActor => 'System';

  @override
  String chatterChanged(String who, String field, String from, String to) {
    return '$who hat $field geändert: $from → $to';
  }

  @override
  String chatterActivityDone(String who, String kind, String summary) {
    return '$who hat $kind erledigt: $summary';
  }

  @override
  String get chatterFieldName => 'Name';

  @override
  String get chatterFieldVatNumber => 'USt-IdNr.';

  @override
  String get chatterFieldVatRegime => 'Umsatzsteuerregelung';

  @override
  String get chatterFieldEmail => 'E-Mail';

  @override
  String get chatterFieldPhone => 'Telefon';

  @override
  String get chatterFieldLanguage => 'Sprache';

  @override
  String get chatterFieldActive => 'Aktiv';

  @override
  String get chatterFieldDiscount => 'Rabatt %';

  @override
  String get chatterFieldStatus => 'Status';

  @override
  String get chatterFieldStage => 'Phase';

  @override
  String get chatterFieldRevision => 'Revision';

  @override
  String get chatterFieldOrderSent => 'Auftrag gesendet';

  @override
  String get chatterFieldOrderConfirmed => 'Auftrag bestätigt';

  @override
  String get chatterLoadFailed =>
      'Die Nachrichten konnten nicht geladen werden.';

  @override
  String get chatterRetry => 'Erneut versuchen';

  @override
  String notificationsChatterUnread(int count, String label) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count neue Nachrichten bei $label',
      one: '1 neue Nachricht bei $label',
    );
    return '$_temp0';
  }

  @override
  String notificationsActivityDue(String kind, String summary) {
    return '$kind: $summary';
  }

  @override
  String get kanbanMoveTo => 'Verschieben nach…';

  @override
  String kanbanMoveToColumn(String column) {
    return 'Nach $column verschieben';
  }

  @override
  String get kanbanEmpty => 'Nichts hier';

  @override
  String kanbanMore(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count weitere anzeigen',
      one: '1 weitere anzeigen',
    );
    return '$_temp0';
  }

  @override
  String get kanbanColumnFailed => 'Diese Spalte konnte nicht geladen werden.';

  @override
  String kanbanAdd(String column) {
    return 'Zu $column hinzufügen';
  }

  @override
  String get kanbanViewList => 'Liste';

  @override
  String get kanbanViewBoard => 'Board';

  @override
  String get kanbanLostCancelled =>
      'Zurückgesetzt: Für eine verlorene Chance ist ein Grund nötig.';

  @override
  String get ticketsBoardCloseTitle => 'Dieses Ticket schließen?';

  @override
  String ticketsBoardCloseBody(String number) {
    return 'Beim Schließen von $number kann der Kunde eine Zufriedenheitsumfrage erhalten; das lässt sich nicht zurücknehmen.';
  }

  @override
  String get ticketsBoardClose => 'Ticket schließen';

  @override
  String get documentLibrary => 'Dokumente';

  @override
  String get documentNew => 'Neues Dokument';

  @override
  String get documentTitle => 'Dokumenttitel';

  @override
  String get documentMemo => 'Technische Mitteilung';

  @override
  String get documentPresentation => 'Produktpräsentation';

  @override
  String get documentKeywords => 'Schlagwörter (durch Kommas getrennt)';

  @override
  String get documentProductCodes => 'Produktcodes (durch Kommas getrennt)';

  @override
  String get documentUpload => 'PDF hochladen';

  @override
  String get documentPublish => 'Revision veröffentlichen';

  @override
  String get documentShareInHelpdesk => 'In Antworten an Kunden zulassen';

  @override
  String documentRevision(int revision) {
    return 'Revision $revision';
  }

  @override
  String get documentDraft => 'Entwurf';

  @override
  String get documentDownload => 'PDF herunterladen';

  @override
  String get documentPreview => 'PDF-Vorschau';

  @override
  String get attachFromDocuments => 'Aus Dokumenten anhängen';

  @override
  String get noLibraryPdfs => 'Keine veröffentlichten PDFs gefunden.';

  @override
  String get libraryLanguageUnavailable =>
      'Kein PDF in der Ticketsprache. Wählen Sie eine verfügbare Sprache.';

  @override
  String get mailMerge => 'Serienmail';

  @override
  String get mergeRevision => 'Veröffentlichte Revision';

  @override
  String get mergeSavePreview => 'Speichern und Vorschau';

  @override
  String get mergePreviewStale =>
      'Speichern Sie, um die Vorschau zu aktualisieren.';

  @override
  String get mergeAudience => 'Empfängervorschau';

  @override
  String get mergeSelectContact => 'Kontakt auswählen';

  @override
  String get mergeMissingAddress => 'E-Mail-Adresse fehlt';

  @override
  String get mergeMissingTranslation =>
      'Übersetzung von Betreff oder Nachricht fehlt';

  @override
  String get mergeMissingPdf => 'PDF in dieser Sprache fehlt';

  @override
  String get mergeDuplicateAddress => 'Doppelte E-Mail-Adresse';

  @override
  String get mergeConfirm => 'Serienmail bestätigen';

  @override
  String mergeConfirmBody(int count) {
    return 'Für jeden der $count geeigneten Empfänger in dieser Vorschau eine E-Mail einreihen?';
  }

  @override
  String get mergeQueue => 'Serienmail einreihen';

  @override
  String get mergeHistory => 'Versandverlauf';

  @override
  String get mergeRefresh => 'Status aktualisieren';

  @override
  String get mergeQueued => 'In Warteschlange';

  @override
  String get mergeSent => 'Gesendet';

  @override
  String get mergeFailed => 'Fehlgeschlagen';

  @override
  String get mergeOptedOut => 'Von Mailings abgemeldet';

  @override
  String get mergeOptOuts => 'Abgemeldete Adressen';

  @override
  String get mergeOptOutsHelp =>
      'Diese Adressen erhalten keine Mailings von diesem Unternehmen. Fügen Sie eine Adresse hinzu, wenn jemand keine Mailings mehr wünscht; entfernen Sie sie nur, wenn die Person sie wieder erhalten möchte.';

  @override
  String get mergeOptOutsEmpty => 'Keine abgemeldeten Adressen.';

  @override
  String get mergeOptOutViaLink => 'Über den Abmeldelink';

  @override
  String mergeOptOutViaStaff(String name) {
    return 'Hinzugefügt von $name';
  }

  @override
  String get mergeUnsubscribeFooter =>
      'Jede E-Mail endet mit einem Abmeldelink in der Sprache des Empfängers.';

  @override
  String get unsubscribeTitle => 'Von Mailings abmelden';

  @override
  String unsubscribeQuestion(String company, String email) {
    return 'Keine Mailings von $company mehr an $email erhalten?';
  }

  @override
  String get unsubscribeAction => 'Abmelden';

  @override
  String get unsubscribeDone =>
      'Sie wurden abgemeldet. Sie erhalten diese Mailings nicht mehr.';

  @override
  String get unsubscribeAlready => 'Diese Adresse ist bereits abgemeldet.';

  @override
  String get unsubscribeInvalid => 'Dieser Abmeldelink ist ungültig.';

  @override
  String get productMedia => 'Bilder & Videos';

  @override
  String get addPictureOrVideo => 'Bilder oder Videos hinzufügen';

  @override
  String get noMedia => 'Noch keine Bilder oder Videos.';

  @override
  String get makeDefault => 'Als Standard festlegen';

  @override
  String get defaultMedia => 'Standard';

  @override
  String get tutAttributesTitle => 'Eigene Produkteigenschaften';

  @override
  String get tutAttributesSummary =>
      'Legen Sie unternehmensspezifische Produktattribute in der Verwaltung an und pflegen Sie diese am Produkt.';

  @override
  String get tutAttributesNeedsTitle => 'Tutorial-Controller erforderlich';

  @override
  String get tutAttributesNeedsBody =>
      'Dieses Kapitel erfasst technische Eigenschaften für PLC-BASE (Standard-SPS). Erstellen Sie PLC-BASE in Kapitel 2 (SPS, Parallellizenzen & Netzwerk) oder nutzen Sie die Hilfe, um sie jetzt anzulegen.';

  @override
  String get tutAttributesIntroTitle => 'Warum generische Produkteigenschaften';

  @override
  String get tutAttributesIntroBody =>
      'Jedes Unternehmen hat Eigenschaften für seine eigenen Produktlinien—etwa Anzahl Relais, FETs, digitale Eingänge oder 24V gepolten 2-Draht-Ausgang—die für andere Firmen irrelevant sind. Ein Administrator definiert sie einmalig unter Verwaltung → Attribute, und sie erscheinen sofort an jedem Produkt.';

  @override
  String get tutAttributesOpenAdminTitle => 'Verwaltung → Attribute öffnen';

  @override
  String get tutAttributesOpenAdminBody =>
      'Öffnen Sie Verwaltung in der Navigationsleiste und wählen Sie den Tab Attribute.';

  @override
  String get tutAttributesRelaysTitle => 'Relais-Anzahl definieren';

  @override
  String get tutAttributesRelaysBody =>
      'Klicken Sie auf Neues Attribut und erstellen Sie eine Zahl-Eigenschaft mit Schlüssel relay_count, Bezeichnung Relays, Typ Zahl und Bereich Produkt.';

  @override
  String get tutAttributesRelaysHint =>
      'Schlüssel verwenden snake_case (Kleinbuchstaben, Ziffern und Unterstriche), damit Konfiguratoren und Regeln sie eindeutig ansprechen können.';

  @override
  String get tutAttributesFetsTitle => 'FET-Anzahl definieren';

  @override
  String get tutAttributesFetsBody =>
      'Klicken Sie auf Neues Attribut und erstellen Sie eine Zahl-Eigenschaft mit Schlüssel fet_count, Bezeichnung FETs, Typ Zahl und Bereich Produkt.';

  @override
  String get tutAttributesDigitalInputsTitle => 'Digitale Eingänge definieren';

  @override
  String get tutAttributesDigitalInputsBody =>
      'Klicken Sie auf Neues Attribut und erstellen Sie eine Zahl-Eigenschaft mit Schlüssel digital_inputs, Bezeichnung Digital inputs, Typ Zahl und Bereich Produkt.';

  @override
  String get tutAttributesOpenControllerTitle => 'Produkt Controller öffnen';

  @override
  String get tutAttributesOpenControllerBody =>
      'Öffnen Sie Produkte und wählen Sie PLC-BASE (Controller).';

  @override
  String get tutAttributesSuitabilityTabTitle => 'Tab Eignung öffnen';

  @override
  String get tutAttributesSuitabilityTabBody =>
      'Wechseln Sie zum Tab Eignung. Alle aktiven Produktattribute aus der Verwaltung erscheinen hier als typisierte Felder.';

  @override
  String get tutAttributesFillPropertiesTitle =>
      'Controller-Eigenschaften erfassen';

  @override
  String get tutAttributesFillPropertiesBody =>
      'Füllen Sie die Felder für die Schlüssel relay_count = 4, fet_count = 6, digital_inputs = 8 und analog_4_20ma_inputs = 2, rs485_ports = 2, i2c_bus = Ja, licensed_outputs_tier = 10 aus (falls ein angezeigtes Label abweicht, nutzen Sie das vorhandene Feld mit diesem Schlüssel), und klicken Sie auf Speichern.';

  @override
  String get tutAttributesFillPropertiesHint =>
      'Lassen Sie nicht zutreffende Felder einfach leer; nur ausgefüllte Werte werden gespeichert.';

  @override
  String get tutAttributesDoneTitle =>
      'Firmenspezifische Eigenschaften gespeichert';

  @override
  String get tutAttributesDoneBody =>
      'PLC-BASE speichert nun typisierte, geprüfte Eigenschaften Ihrer Produktlinie. Konfiguratorformeln und CRM-Regeln können sie direkt nutzen, ohne das Datenbankschema zu ändern.';

  @override
  String get tutDeliveringTitle => 'Liefern und fakturieren';

  @override
  String get tutDeliveringSummary =>
      'Hüte: Lager und Buchhaltung. Reservieren Sie die Förderbänder, versenden Sie sie an Brightwheel und fakturieren Sie das Versandte.';

  @override
  String get tutDeliveringNeedsTitle => 'Zuerst Kapitel 12';

  @override
  String get tutDeliveringNeedsBody =>
      'Dieses Kapitel braucht den Auftrag von Brightwheel aus Kapitel 12, mit der Kundenreferenz TUT-PO-1 und vollständig produziert, und hat ihn nicht gefunden. Schließen Sie zuerst Kapitel 12 ab.';

  @override
  String get tutDeliveringOpenOrderTitle =>
      'Zurück zum Auftrag von Brightwheel';

  @override
  String get tutDeliveringOpenOrderBody =>
      'Zehn Förderbänder sind gebaut und stehen im Lager bereit. Öffnen Sie den Auftrag: Sein Status sagt, dass er versandbereit ist.';

  @override
  String get tutDeliveringReserveTitle => 'Reservieren Sie den Bestand';

  @override
  String get tutDeliveringReserveBody =>
      'Unter Lagerverfügbarkeit sehen Sie, was vorhanden und was noch frei ist. Drücken Sie Reservieren: Ab jetzt sind diese zehn Förderbänder für Brightwheel zurückgelegt, und niemand kann sie einem anderen Kunden zusagen.';

  @override
  String get tutDeliveringReserveHint =>
      'Eine Lieferung schlägt vor, was für den Auftrag reserviert ist. Ohne Reservierung ist die Kommissionierliste leer.';

  @override
  String get tutDeliveringPlanTitle => 'Planen Sie die Lieferung';

  @override
  String get tutDeliveringPlanBody =>
      'Drücken Sie unter Lieferungen auf Neue Lieferung. Es öffnet sich ein Lieferschein mit der Adresse des Kunden und einer Kommissionierliste: was, wie viel und von welchem Lagerort.';

  @override
  String get tutDeliveringShipTitle => 'Versenden Sie sie';

  @override
  String get tutDeliveringShipBody =>
      'Prüfen Sie die Kommissionierliste und drücken Sie Versenden. Die Förderbänder verlassen den Bestand, die Reservierung ist verbraucht und der Auftrag gilt als versandt.';

  @override
  String get tutDeliveringShipHint =>
      'Spediteur und Sendungsnummer sind freiwillig. Eine falsche Menge korrigieren Sie hier, vor dem Versand.';

  @override
  String get tutDeliveringTurnoverTitle => 'Eine Frage vor der ersten Rechnung';

  @override
  String get tutDeliveringTurnoverBody =>
      'Kunden können einen Rabatt auf ihre Jahreseinkäufe bekommen. Deshalb muss jedes Produkt sagen, ob es zählt. Öffnen Sie CONV-BELT-1M, drücken Sie Bearbeiten, setzen Sie Zählt zum rabattberechtigten Umsatz auf Ja und speichern Sie.';

  @override
  String get tutDeliveringTurnoverHint =>
      'Das stellen Sie einmal pro Produkt ein. Eine Rechnung mit einem Produkt ohne diese Angabe lässt sich nicht buchen.';

  @override
  String get tutDeliveringDraftTitle => 'Entwerfen Sie die Rechnung';

  @override
  String get tutDeliveringDraftBody =>
      'Wählen Sie in Finanzen Kundenrechnungen und drücken Sie Neue Kundenrechnung. Wählen Sie die versandte Lieferung von Brightwheel und drücken Sie Entwurf speichern. Positionen und Preise kommen aus Lieferung und Auftrag.';

  @override
  String get tutDeliveringDraftHint =>
      'Tippen Sie Brightwheel in das Feld Versandte Lieferung, um sie zu finden. Sie fakturieren, was versandt wurde, nicht was bestellt wurde.';

  @override
  String get tutDeliveringPostTitle => 'Buchen Sie die Rechnung';

  @override
  String get tutDeliveringPostBody =>
      'Öffnen Sie den Entwurf in der Liste, prüfen Sie ihn und drücken Sie Beleg buchen. Die Rechnung bekommt ihre Nummer und eine Zahlungsreferenz: Der Kunde gibt sie bei der Zahlung an, und Sie brauchen sie in Kapitel 17.';

  @override
  String get tutDeliveringPostHint =>
      'Eine gebuchte Rechnung lässt sich nicht mehr ändern. Einen Fehler korrigieren Sie mit einer Gutschrift.';

  @override
  String get tutDeliveringDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutDeliveringDoneBody =>
      'Eine Reservierung hält die Ware für einen Kunden fest, eine Lieferung nimmt sie aus dem Bestand, und die Rechnung folgt dem Versand. Als Nächstes: die Buchhaltung starten.';

  @override
  String get tutBooksTitle => 'Die Buchhaltung starten';

  @override
  String get tutBooksSummary =>
      'Hut: Buchhaltung. Richten Sie einen Kontenplan ein, lassen Sie Belege automatisch buchen und lesen Sie die Buchung Ihrer Rechnung.';

  @override
  String get tutBooksNeedsTitle => 'Zuerst Kapitel 15';

  @override
  String get tutBooksNeedsBody =>
      'Dieses Kapitel braucht die gebuchte Rechnung an Brightwheel aus Kapitel 15 und hat sie nicht gefunden. Schließen Sie zuerst Kapitel 15 ab.';

  @override
  String get tutBooksOpenTitle => 'Öffnen Sie Buchhaltung';

  @override
  String get tutBooksOpenBody =>
      'Sie haben eingekauft, produziert, versandt und fakturiert. Das Hauptbuch hält das alles in Euro fest. Noch ist es leer: Öffnen Sie Buchhaltung unter Backoffice.';

  @override
  String get tutBooksSetupTitle => 'Richten Sie die Konten ein';

  @override
  String get tutBooksSetupBody =>
      'Wählen Sie Buchung und drücken Sie Buchhaltung einrichten. Sie erhalten einen Kontenplan, die Journale und für jede Art von Vorgang das passende Konto.';

  @override
  String get tutBooksSetupHint =>
      'Das ist ein allgemeiner Anfang. Lassen Sie in Ihrem Unternehmen die Konten von Ihrer Buchhaltung prüfen, bevor Sie sie verwenden.';

  @override
  String get tutBooksAutomaticTitle => 'Belege automatisch buchen lassen';

  @override
  String get tutBooksAutomaticBody =>
      'Schalten Sie Automatische Buchung ein. Ab jetzt erzeugt eine Rechnung, ein Wareneingang oder eine Lieferung ihre Buchung selbst, und niemand muss sie abtippen.';

  @override
  String get tutBooksEarlierTitle => 'Buchen Sie, was vorher war';

  @override
  String get tutBooksEarlierBody =>
      'Die Belege der früheren Kapitel stehen noch nicht in den Büchern. Drücken Sie bei Frühere Belege buchen auf Buchen. Sie sehen zuerst, was gebucht würde; drücken Sie noch einmal Buchen, um es zu tun.';

  @override
  String get tutBooksEarlierHint =>
      'Jeder Beleg wird an seinem eigenen Datum gebucht. Ein Entwurf oder eine beanstandete Rechnung bleibt außen vor.';

  @override
  String get tutBooksEntryTitle => 'Öffnen Sie die Buchung Ihrer Rechnung';

  @override
  String get tutBooksEntryBody =>
      'Wählen Sie Buchungen. Da sind sie: die Wareneingänge, die Lieferantenrechnung, die Lieferung und Ihre Kundenrechnung. Öffnen Sie die des Verkaufsjournals, deren Nummer mit SAL beginnt.';

  @override
  String get tutBooksEntryHint =>
      'Die ersten Buchstaben sind das Journal: PUR für Einkäufe, SAL für Verkäufe, STK für den Bestand.';

  @override
  String get tutBooksReadTitle => 'Lesen Sie die Buchung';

  @override
  String get tutBooksReadBody =>
      'Jede Buchung hat zwei gleiche Seiten. Hier sagt Soll, dass Brightwheel Ihnen das Geld schuldet, und Haben, dass Sie es mit einem Verkauf verdient haben. Mit einer Differenz ließe sie sich nicht buchen. Drücken Sie Weiter.';

  @override
  String get tutBooksDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutBooksDoneBody =>
      'Die Einrichtung gibt Ihnen die Konten, die automatische Buchung hält die Bücher aktuell, während andere arbeiten, und jede Buchung führt zu ihrem Beleg zurück. Als Nächstes: bezahlt werden.';

  @override
  String get tutBankTitle => 'Bezahlt werden';

  @override
  String get tutBankSummary =>
      'Hut: Buchhaltung. Fügen Sie Ihr Bankkonto hinzu, empfangen Sie einen Auszug und ordnen Sie die Zahlung der Rechnung zu.';

  @override
  String get tutBankNeedsTitle => 'Zuerst Kapitel 16';

  @override
  String get tutBankNeedsBody =>
      'Dieses Kapitel braucht die Rechnung an Brightwheel in den Büchern, und dort ist sie (noch) nicht. Schließen Sie zuerst Kapitel 16 ab.';

  @override
  String get tutBankAccountTitle => 'Fügen Sie Ihr Bankkonto hinzu';

  @override
  String get tutBankAccountBody =>
      'Wählen Sie in Buchhaltung Bank und drücken Sie Bankkonten, dann Neues Bankkonto. Tippen Sie die IBAN BE68 5390 0754 7034 und speichern Sie. Das Bankjournal ist schon ausgefüllt.';

  @override
  String get tutBankAccountHint =>
      'Das ist eine Beispielnummer. Ein Auszug eines Kontos, das Sie nicht hinzugefügt haben, wird abgelehnt.';

  @override
  String get tutBankStatementTitle => 'Die Bank schickt einen Auszug';

  @override
  String get tutBankStatementBody =>
      'Schließen Sie das Fenster mit den Konten. Normalerweise laden Sie einen Auszug bei Ihrer Bank herunter (CODA oder CAMT.053) und drücken Auszug importieren. Hier macht es die Schaltfläche unten für Sie: Brightwheel hat bezahlt.';

  @override
  String get tutBankStatementAction => 'Kontoauszug simulieren';

  @override
  String get tutBankConfirmTitle => 'Bestätigen Sie die Zuordnung';

  @override
  String get tutBankConfirmBody =>
      'Öffnen Sie den Auszug unter Bank. Die Zahlung trägt die Referenz Ihrer Rechnung und genau deren Betrag, also ist TradoCraft sicher, wofür sie ist. Drücken Sie 1 sichere bestätigen.';

  @override
  String get tutBankConfirmHint =>
      'Nichts wird gebucht, bevor es jemand bestätigt. Fehlt die Referenz, ordnen Sie die Zahlung selbst zu.';

  @override
  String get tutBankPaidTitle => 'Die Rechnung ist bezahlt';

  @override
  String get tutBankPaidBody =>
      'Sehen Sie sich in Finanzen noch einmal Kundenrechnungen an. Bei der Rechnung von Brightwheel steht jetzt bezahlt. Niemand hat das von Hand gesetzt: Es folgt aus der Zahlung. Drücken Sie Weiter.';

  @override
  String get tutBankDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutBankDoneBody =>
      'Die Zahlungsreferenz der Rechnung kommt auf dem Auszug zurück, und so finden die beiden zueinander. Von Mayas erster E-Mail bis zum Geld auf der Bank haben Sie einen Auftrag ganz verfolgt. Als Nächstes: Lieferanten bezahlen.';

  @override
  String get tutPayingTitle => 'Lieferanten bezahlen';

  @override
  String get tutPayingSummary =>
      'Hut: Buchhaltung. Erfassen Sie das Bankkonto Ihres Lieferanten, lassen Sie es prüfen und bereiten Sie einen Zahllauf für die fälligen Rechnungen vor.';

  @override
  String get tutPayingNeedsTitle => 'Zuerst Kapitel 7 und 16';

  @override
  String get tutPayingNeedsBody =>
      'Dieses Kapitel braucht die freigegebene Rechnung TUT-INV-001 von Voltaic Drives in den Büchern, und dort ist sie (noch) nicht. Schließen Sie zuerst die Kapitel 7 und 16 ab.';

  @override
  String get tutPayingAccountTitle => 'Wohin geht das Geld?';

  @override
  String get tutPayingAccountBody =>
      'Sie müssen Voltaic Drives noch die Teile bezahlen. Wählen Sie in Finanzen Bankkonten der Lieferanten und drücken Sie Bankkonto hinzufügen. Suchen Sie Voltaic, geben Sie die IBAN DE89 3704 0044 0532 0130 00 ein und speichern Sie.';

  @override
  String get tutPayingAccountHint =>
      'Das ist eine Beispielnummer. Übernehmen Sie eine neue Kontonummer nie ungeprüft aus einer E-Mail: Genau so funktionieren gefälschte Rechnungen.';

  @override
  String get tutPayingAloneTitle => 'Zu zweit oder allein';

  @override
  String get tutPayingAloneBody =>
      'Das Konto wartet jetzt auf Bestätigung. Normalerweise macht das jemand anderes im Team: Wer ein Konto erfasst, kann es nicht selbst bestätigen. Hier sind Sie allein. Wählen Sie also in Finanzen Einstellungen, schalten Sie Eine Person darf allein zahlen ein und speichern Sie.';

  @override
  String get tutPayingAloneHint =>
      'Das ist nur für ein Unternehmen mit einer einzigen Person in der Buchhaltung. Zu zweit lassen Sie es ausgeschaltet: Es schützt das Unternehmen und Sie beide.';

  @override
  String get tutPayingCheckTitle => 'Bestätigen Sie das Konto';

  @override
  String get tutPayingCheckBody =>
      'Gehen Sie zurück zu Bankkonten der Lieferanten und drücken Sie bei Voltaic Drives Bestätigen. Vergleichen Sie die Nummer im eigenen Unternehmen zuerst mit einer anderen Quelle, zum Beispiel durch einen Anruf unter einer Nummer, die Sie schon hatten.';

  @override
  String get tutPayingPrepareTitle => 'Bereiten Sie den Zahllauf vor';

  @override
  String get tutPayingPrepareBody =>
      'Wählen Sie Zahlläufe und drücken Sie Neuer Zahllauf. Die Rechnung von Voltaic ist 30 Tage nach ihrem Datum fällig. Stellen Sie Rechnungen fällig bis also auf einen Tag in mehr als einem Monat. Drücken Sie dann Vorbereiten.';

  @override
  String get tutPayingPrepareHint =>
      'Jede freigegebene Rechnung, die bis zu diesem Tag fällig ist, wird übernommen, abzüglich der Gutschriften, mit einer Überweisung je Lieferant. Die beanstandete Rechnung TUT-INV-002 bleibt draußen. Kein Konto, von dem Sie zahlen können? Legen Sie es zuerst in Kapitel 17 an.';

  @override
  String get tutPayingApproveTitle => 'Geben Sie den Zahllauf frei';

  @override
  String get tutPayingApproveBody =>
      'Sehen Sie sich Lieferant, Konto und Betrag an und drücken Sie Freigeben. Auch das ist normalerweise die Arbeit einer zweiten Person.';

  @override
  String get tutPayingFileTitle => 'Die Datei für die Bank';

  @override
  String get tutPayingFileBody =>
      'Im eigenen Unternehmen drücken Sie jetzt Datei erstellen und laden diese Datei bei Ihrer Bank hoch. Eine Datei bezahlt alle Lieferanten auf einmal. Dies ist eine Übungsumgebung, und dort weigert sich TradoCraft, sie zu erstellen, damit keine Übung je zu einer Bank gelangt. Drücken Sie Weiter.';

  @override
  String get tutPayingFileHint =>
      'Wenn die Bank bezahlt hat, steht der Zahllauf als ein Betrag auf Ihrem Auszug. Bestätigen Sie ihn, und alle seine Rechnungen sind bezahlt.';

  @override
  String get tutPayingStateTitle => 'Die Rechnung ist in Zahlung';

  @override
  String get tutPayingStateBody =>
      'Wählen Sie Eingangsrechnungen. Bei TUT-INV-001 steht jetzt In Zahlung, ein zweiter Zahllauf kann sie also nicht noch einmal bezahlen. Bezahlt steht dort, sobald Sie die Zahlung auf dem Kontoauszug bestätigen. Drücken Sie Weiter.';

  @override
  String get tutPayingDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutPayingDoneBody =>
      'Eine Person erfasst ein Konto, eine andere bestätigt es. Eine Person bereitet einen Zahllauf vor, eine andere gibt ihn frei. So bezahlen Sie viele Rechnungen auf einmal, und nur die richtigen. Als Nächstes: die Zahlen lesen.';

  @override
  String get tutFiguresTitle => 'Die Zahlen lesen';

  @override
  String get tutFiguresSummary =>
      'Hut: Geschäftsführung. Sehen Sie, was Sie verdient haben, was hinter einem Betrag steckt, was Sie besitzen und schulden und wohin das Geld ging.';

  @override
  String get tutFiguresNeedsTitle => 'Zuerst Kapitel 16';

  @override
  String get tutFiguresNeedsBody =>
      'Dieses Kapitel liest die Bücher, und dort ist (noch) keine Kundenrechnung. Schließen Sie zuerst Kapitel 16 ab.';

  @override
  String get tutFiguresProfitTitle => 'Haben wir etwas verdient?';

  @override
  String get tutFiguresProfitBody =>
      'Wählen Sie in Buchhaltung Finanzberichte. Gewinn und Verlust sehen Sie als Erstes.';

  @override
  String get tutFiguresMarginTitle => 'Lesen Sie von oben nach unten';

  @override
  String get tutFiguresMarginBody =>
      'Die Umsatzerlöse sind, was Sie Brightwheel berechnet haben. Darunter stehen die Kosten der Förderbänder, die das Lager verlassen haben. Was übrig bleibt, ist Ihr Bruttoergebnis. Drücken Sie Weiter.';

  @override
  String get tutFiguresMarginHint =>
      'Löhne, Miete und Strom sind noch nicht in diesen Büchern. Deshalb sieht das Ergebnis so gut aus.';

  @override
  String get tutFiguresBehindTitle => 'Was steckt hinter einem Betrag?';

  @override
  String get tutFiguresBehindBody =>
      'Klicken Sie auf den Betrag von Konto 5000, Cost of goods sold (die Kosten der verkauften Waren). Sie sehen die Buchungen, aus denen er besteht.';

  @override
  String get tutFiguresBehindHint =>
      'Das geht bei jedem Betrag eines Kontos. Jede Buchung führt zu ihrem Beleg, also gibt es auf eine Frage zu einer Zahl immer eine Antwort.';

  @override
  String get tutFiguresBalanceTitle =>
      'Was besitzen wir, und was schulden wir?';

  @override
  String get tutFiguresBalanceBody =>
      'Gehen Sie zurück zu Finanzberichte und wählen Sie Bilanz.';

  @override
  String get tutFiguresSidesTitle => 'Zwei Seiten, eine Summe';

  @override
  String get tutFiguresSidesBody =>
      'Oben steht, was das Unternehmen besitzt, etwa Bestand und Geld auf der Bank. Darunter steht, woher das kommt: der Gewinn, den Sie gemacht haben, und was Sie Voltaic noch schulden. Beide Seiten haben dieselbe Summe. Drücken Sie Weiter.';

  @override
  String get tutFiguresSidesHint =>
      'Voltaic steht noch da, obwohl die Rechnung in Zahlung ist. Das verschwindet, wenn die Bank wirklich bezahlt hat.';

  @override
  String get tutFiguresCashTitle => 'Wohin ging das Geld?';

  @override
  String get tutFiguresCashBody =>
      'Gewinn ist nicht dasselbe wie Geld auf der Bank. Wählen Sie Kapitalfluss, um den Unterschied zu sehen.';

  @override
  String get tutFiguresMovedTitle => 'Vom Gewinn zum Geld';

  @override
  String get tutFiguresMovedBody =>
      'Er beginnt mit Ihrem Ergebnis und endet bei Ihrem Bankkonto. Gekaufter Bestand kostet Geld. Bei einer Rechnung, die Sie noch nicht bezahlt haben, haben Sie das Geld noch. So kann ein Unternehmen Gewinn machen und trotzdem kein Geld mehr haben. Drücken Sie Weiter.';

  @override
  String get tutFiguresAgedTitle => 'Was müssen wir bezahlen, und wann?';

  @override
  String get tutFiguresAgedBody =>
      'Wählen Sie Altersstruktur und dann Lieferanten. Voltaic Drives steht unter Nicht fällig. Warten Sie zu lange, wandert der Betrag in die Spalten rechts.';

  @override
  String get tutFiguresAgedHint =>
      'Dieselbe Liste für Kunden zeigt, wer Ihnen noch Geld schuldet. Wählen Sie dort einen Kunden, um ihm eine Übersicht zu senden.';

  @override
  String get tutFiguresDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutFiguresDoneBody =>
      'Gewinn und Verlust zeigt, was Sie verdient haben, die Bilanz, wo Sie stehen, und der Kapitalfluss, wohin das Geld ging. Mit PDF oder Excel bekommen Sie denselben Bericht als Datei, zum Beispiel für Ihre Steuerberatung. Von Mayas erster E-Mail bis zu den Zahlen des Unternehmens: Das ist die ganze Geschichte. Weiter geht es mit der täglichen Arbeit, zuerst mit dem Scanner im Lager.';

  @override
  String get tutScanningTitle => 'Barcodes und Inventur';

  @override
  String get tutScanningSummary =>
      'Hut: Lager. Geben Sie dem Förderband einen Barcode und zählen Sie es mit einem Scanner.';

  @override
  String get tutScanningNeedsTitle => 'Zuerst Kapitel 1 bis 15';

  @override
  String get tutScanningNeedsBody =>
      'Dieses Kapitel zählt CONV-BELT-1M und hat dieses Produkt nicht gefunden. Schließen Sie zuerst Kapitel 1 bis 15 ab.';

  @override
  String get tutScanningBarcodeTitle =>
      'Geben Sie dem Förderband einen Barcode';

  @override
  String get tutScanningBarcodeBody =>
      'Öffnen Sie CONV-BELT-1M und drücken Sie Bearbeiten. Tippen Sie unter Barcodes bei Barcode hinzufügen 2000000000015 ein und drücken Sie die Eingabetaste. Speichern Sie dann.';

  @override
  String get tutScanningBarcodeHint =>
      'Kein Scanner zur Hand? Sie brauchen keinen: Ein Scanner tippt den Code und drückt die Eingabetaste, und das können Sie auch. Diese Nummer ist für den Gebrauch innerhalb eines Unternehmens gedacht. Bei Ihren eigenen Produkten scannen Sie den Code auf der Schachtel.';

  @override
  String get tutScanningCountTitle => 'Starten Sie eine Inventur';

  @override
  String get tutScanningCountBody =>
      'Liegt der Bestand auf dem Bildschirm auch wirklich im Regal? Öffnen Sie Lager, wählen Sie Inventuren und drücken Sie Neue Inventur. Wählen Sie das Lager MAIN und unter Nur ein Artikel CONV-BELT-1M. Drücken Sie dann Inventur starten.';

  @override
  String get tutScanningCountHint =>
      'Ohne Artikel zählen Sie das ganze Lager oder einen einzelnen Lagerplatz.';

  @override
  String get tutScanningScanTitle => 'Zählen Sie mit dem Scanner';

  @override
  String get tutScanningScanBody =>
      'Gehen Sie zum Regal: Dort steht ein Förderband weniger, als der Bildschirm sagt. Scannen Sie jedes Förderband, das Sie sehen: Tippen Sie 2000000000015 in das Feld Scannen und drücken Sie die Eingabetaste, einmal pro Förderband. Wenn bei Gezählt eins weniger steht als bei Erwartet, drücken Sie Inventur buchen und bestätigen Sie.';

  @override
  String get tutScanningScanHint =>
      'Lieber nicht scannen? Tippen Sie die Zahl unter Gezählt ein. Nichts im Regal? Dann tippen Sie 0. Bewegen Sie keine Ware, während Sie zählen: Sobald die Inventur gebucht ist, gilt das Gezählte als Bestand.';

  @override
  String get tutScanningDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutScanningDoneBody =>
      'Ein Barcode findet das Produkt, und eine Inventur berichtigt den Bestand. Scannen geht schneller als Tippen, und Tippfehler gibt es nicht. Weiter geht es mit dem Scanner zu den Regalen, für zwei Aufträge zugleich.';

  @override
  String get tutPickingTitle => 'Kommissionieren, verpacken und versenden';

  @override
  String get tutPickingSummary =>
      'Hut: Lager. Holen Sie die Ware von zwei Aufträgen in einem Rundgang, verpacken Sie sie und schicken Sie sie auf den Weg.';

  @override
  String get tutPickingOrdersTitle => 'Zwei Aufträge zugleich';

  @override
  String get tutPickingOrdersBody =>
      'In Kapitel 15 haben Sie einen Auftrag direkt versandt. In einem vollen Lager holen Sie die Ware mehrerer Aufträge in einem Rundgang. Die Schaltfläche unten bereitet zwei Aufträge mit Ersatzteilen vor: Rollen für Alpha Installaties sowie Kugellager und Riemen für Bêta Industrie.';

  @override
  String get tutPickingOrdersHint =>
      'Die Schaltfläche legt das Lager TUT mit drei Plätzen an, bringt die Teile dorthin und reserviert sie für zwei bestätigte Aufträge. Jeder Auftrag bekommt eine Lieferung mit dem Spediteur Demo Express.';

  @override
  String get tutPickingOrdersAction => 'Zwei Aufträge vorbereiten';

  @override
  String get tutPickingPlanTitle => 'Den Rundgang planen';

  @override
  String get tutPickingPlanBody =>
      'Öffnen Sie Lieferungen, drücken Sie Picklisten und dann Kommissionierung planen. Wählen Sie die zwei Lieferungen von Demo Express, drücken Sie Picklisten erstellen und im Fenster noch einmal. Lassen Sie Eine Liste pro Zone aus.';

  @override
  String get tutPickingPlanHint =>
      'Sie brauchen eine Liste mit beiden Lieferungen. Haben Sie eine andere erstellt? Öffnen Sie sie, drücken Sie Liste schließen und planen Sie neu.';

  @override
  String get tutPickingOpenTitle => 'Die Pickliste öffnen';

  @override
  String get tutPickingOpenBody =>
      'Öffnen Sie die neue Pickliste. Sie zeigt immer eine Entnahme, in der Reihenfolge des Weges: zuerst A-01, dann A-02, dann B-01. Auf einem Telefon oder Handscanner sehen Sie denselben Bildschirm.';

  @override
  String get tutPickingPlaceTitle => 'Den Platz scannen';

  @override
  String get tutPickingPlaceBody =>
      'Sie stehen vor A-01. Scannen Sie das Etikett des Platzes, damit TradoCraft weiß, dass Sie richtig stehen. Kein Scanner? Tippen Sie TUT-A-01 in das Scanfeld und drücken Sie die Eingabetaste.';

  @override
  String get tutPickingPlaceHint =>
      'Ein Scanner macht genau dasselbe: Er tippt den Code und drückt die Eingabetaste. Scannen Sie einen anderen Platz, sagt der Bildschirm das.';

  @override
  String get tutPickingGoodsTitle => 'Die Ware scannen';

  @override
  String get tutPickingGoodsBody =>
      'Nehmen Sie zwei Rollen und scannen Sie jede: Tippen Sie zweimal TUT-ROLLER und drücken Sie die Eingabetaste. Nach der zweiten ist die Entnahme bestätigt, und die nächste erscheint.';

  @override
  String get tutPickingGoodsHint =>
      'Jeder Scan zählt ein Stück. Ein falsches Produkt wird abgelehnt, so kommt nie die falsche Ware in den Karton.';

  @override
  String get tutPickingButtonTitle => 'Oder die Schaltfläche';

  @override
  String get tutPickingButtonBody =>
      'Das Etikett der Kugellager auf A-02 ist beschädigt. Das kommt vor. Zählen Sie vier Kugellager und drücken Sie die große Schaltfläche, die sie als gepickt meldet.';

  @override
  String get tutPickingButtonHint =>
      'Alles geht auch ohne Scannen. Ein Scan ist sicherer, denn er prüft den Platz und das Produkt.';

  @override
  String get tutPickingShortTitle => 'Ein Riemen zu wenig';

  @override
  String get tutPickingShortBody =>
      'Auf B-01 sollen Sie drei Antriebsriemen nehmen, aber dort liegen nur zwei. Drücken Sie Weniger gefunden, geben Sie 2 ein, lassen Sie Zu wenig vorhanden und Später liefern stehen und drücken Sie Bestätigen.';

  @override
  String get tutPickingShortHint =>
      'Mit Woanders suchen sucht TradoCraft den fehlenden Riemen auf einem anderen Platz und fügt ihn Ihrem Rundgang hinzu. Diese Riemen liegen nur auf einem Platz.';

  @override
  String get tutPickingPackTitle => 'Die erste Lieferung verpacken';

  @override
  String get tutPickingPackBody =>
      'Alle Ware liegt auf Ihrem Wagen. Drücken Sie Verpacken bei der Lieferung von Alpha Installaties, der mit den Rollen. Scannen Sie TUT-ROLLER oder drücken Sie Rest in Packstück 1, bis beide Rollen verpackt sind.';

  @override
  String get tutPickingPackHint =>
      'Der erste Scan legt Packstück 1 an. Für einen zweiten Karton drücken Sie Neues Packstück. Dorthin gehen öffnet die richtige Lieferung.';

  @override
  String get tutPickingWeightTitle => 'Das Packstück wiegen';

  @override
  String get tutPickingWeightBody =>
      'Drücken Sie Bearbeiten bei Packstück 1, geben Sie das Gewicht ein, zum Beispiel 3,5 kg, und speichern Sie.';

  @override
  String get tutPickingWeightHint =>
      'Der Spediteur fragt oft nach Gewicht und Maßen. Die SSCC ist eine Nummer, die ein Packstück weltweit kennzeichnet. Sie können sie leer lassen.';

  @override
  String get tutPickingPapersTitle => 'Die Papiere';

  @override
  String get tutPickingPapersBody =>
      'Oben rechts erstellen Sie die Packzettel und die Packstücketiketten als PDF. Der Packzettel kommt in den Karton, das Etikett darauf. Sehen Sie sich das gern an und drücken Sie Weiter.';

  @override
  String get tutPickingShipTitle => 'Versenden';

  @override
  String get tutPickingShipBody =>
      'Alles ist verpackt. Drücken Sie Versenden, geben Sie die Sendungsnummer des Spediteurs ein, zum Beispiel DEMO-0001, und drücken Sie noch einmal Versenden. Jetzt verlassen die Rollen den Bestand.';

  @override
  String get tutPickingShipHint =>
      'Versenden bleibt aus, solange etwas nicht verpackt oder ein Packstück leer ist.';

  @override
  String get tutPickingSecondTitle => 'Jetzt Sie allein';

  @override
  String get tutPickingSecondBody =>
      'Machen Sie dasselbe für Bêta Industrie: Verpacken Sie die vier Kugellager und die zwei Riemen und versenden Sie die Lieferung. Dorthin gehen öffnet sie.';

  @override
  String get tutPickingSecondHint =>
      'Scannen Sie TUT-BEARING und TUT-BELT oder nutzen Sie die Schaltfläche, die den Rest in Packstück 1 legt. Beide Produkte dürfen in ein Packstück.';

  @override
  String get tutPickingRestTitle => 'Der dritte Riemen';

  @override
  String get tutPickingRestBody =>
      'Öffnen Sie den Auftrag von Bêta Industrie. Er ist teilweise versandt: Ein Riemen fehlt noch. Sobald Sie ihn haben, plant Neue Lieferung den Rest. Sie müssen nichts neu eintippen. Drücken Sie Weiter.';

  @override
  String get tutPickingRestHint =>
      'Der Bestand zählt den fehlenden Riemen auf B-01 noch mit, denn eine unvollständige Entnahme korrigiert den Bestand nicht. Zählen Sie den Platz, um das zu berichtigen.';

  @override
  String get tutPickingDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutPickingDoneBody =>
      'Ein Rundgang für mehrere Aufträge, eine Prüfung bei jedem Scan, ein Grund, wenn etwas fehlt, und eine Lieferung mit dem, was wirklich im Karton war. Der Rest bleibt im Auftrag, bis Sie ihn liefern. Weiter geht es mit einem Termin mit Maya.';

  @override
  String get tutCalendarTitle => 'Der Kalender';

  @override
  String get tutCalendarSummary =>
      'Hut: Kundendienst. Planen Sie aus Mayas Ticket einen Termin, der allen passt, und buchen Sie einen Raum dafür.';

  @override
  String get tutCalendarNeedsTitle => 'Zuerst Kapitel 10';

  @override
  String get tutCalendarNeedsBody =>
      'Dieses Kapitel plant einen Termin aus dem Ticket zu Mayas E-Mail und hat dieses Ticket nicht gefunden. Schließen Sie zuerst Kapitel 10 ab.';

  @override
  String get tutCalendarOpenTitle => 'Wer macht was, und wann?';

  @override
  String get tutCalendarOpenBody =>
      'Maya möchte über die Installation ihrer Förderbänder sprechen. Öffnen Sie den Kalender im Menü.';

  @override
  String get tutCalendarRoomTitle => 'Ein Raum für das Treffen';

  @override
  String get tutCalendarRoomBody =>
      'Drücken Sie das Zahnrad, Kalendereinstellungen. Tippen Sie unter Räume und Ressourcen den Namen Besprechungsraum und 8 Plätze ein und drücken Sie Hinzufügen. Speichern Sie danach die Einstellungen.';

  @override
  String get tutCalendarRoomHint =>
      'Das machen Sie nur einmal. Ein Transporter oder ein Projektor funktioniert genauso: Was in der Liste steht, kann immer nur von einem Termin gebucht werden.';

  @override
  String get tutCalendarPlanTitle => 'Planen Sie den Termin aus dem Ticket';

  @override
  String get tutCalendarPlanBody =>
      'Öffnen Sie Mayas Ticket und drücken Sie oben den Kalenderknopf. Tippen Sie einen Titel ein, etwa Installation bei Brightwheel. Drücken Sie Kollegen hinzufügen und wählen Sie jemanden. Haken Sie den Besprechungsraum oder einen anderen Raum an. Drücken Sie dann Termin finden, wählen Sie eine der Zeiten und speichern Sie.';

  @override
  String get tutCalendarPlanHint =>
      'Termin finden sucht Zeiten, zu denen Sie, Ihre Kollegen und der Raum alle frei sind, innerhalb der Arbeitszeit. Keine Kollegen in dieser Umgebung? Fügen Sie stattdessen eine E-Mail-Adresse hinzu.';

  @override
  String get tutCalendarLookTitle => 'Da steht er';

  @override
  String get tutCalendarLookBody =>
      'Gehen Sie zurück zum Kalender. Der Termin steht an seinem Tag. Klicken Sie darauf, um zu sehen, wer eingeladen ist und um welches Ticket es geht. Drücken Sie Weiter.';

  @override
  String get tutCalendarLookHint =>
      'Nicht auf dem Bildschirm? Drücken Sie den Pfeil für die nächste Woche oder wählen Sie Monat. Im echten Betrieb bekommen alle Eingeladenen eine Nachricht, sofern sie das nicht ausgeschaltet haben, und können antworten.';

  @override
  String get tutCalendarMoveTitle => 'Maya ruft an: Geht es auch später?';

  @override
  String get tutCalendarMoveBody =>
      'Öffnen Sie den Termin, drücken Sie Ändern, wählen Sie mit Termin finden eine andere Zeit und speichern Sie. Im echten Betrieb bekommen alle Eingeladenen von selbst eine Nachricht, sofern sie das nicht ausgeschaltet haben.';

  @override
  String get tutCalendarMoveHint =>
      'Sie können einen Termin auch auf eine andere Zeit ziehen: Halten Sie ihn gedrückt und verschieben Sie ihn.';

  @override
  String get tutCalendarPeopleTitle => 'Hat Ihr Kollege Zeit?';

  @override
  String get tutCalendarPeopleBody =>
      'Drücken Sie Nur ich und haken Sie die eingeladene Person an. Drücken Sie Anzeigen: Sie sehen jetzt beide Kalender in einem. Drücken Sie Weiter.';

  @override
  String get tutCalendarPeopleHint =>
      'Haben Sie nur eine E-Mail-Adresse eingeladen? Dann drücken Sie einfach Weiter. Sie sehen, dass jemand mit einem privaten Termin belegt ist, aber nicht womit. In den Kalendereinstellungen können Sie diesen Kalender auch auf Ihrem Telefon abonnieren.';

  @override
  String get tutCalendarDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutCalendarDoneBody =>
      'Sie haben einen Termin aus einem Ticket geplant, also wissen alle davon, die das Ticket lesen. TradoCraft hat die Zeit gefunden und den Raum freigehalten. Weiter geht es mit dem Einkauf zum richtigen Preis.';

  @override
  String get tutOffersTitle => 'Zum richtigen Preis einkaufen';

  @override
  String get tutOffersSummary =>
      'Hut: Einkauf. Halten Sie fest, was ein Lieferant je Menge und ab welchem Datum verlangt, und bestellen Sie zum gültigen Preis.';

  @override
  String get tutOffersNeedsTitle => 'Zuerst Kapitel 5';

  @override
  String get tutOffersNeedsBody =>
      'Dieses Kapitel kauft beim Lieferanten Ironbridge Frames, TUT-SUP-B, und hat ihn nicht gefunden. Schließen Sie zuerst Kapitel 5 ab.';

  @override
  String get tutOffersProductTitle => 'Ein zweites Angebot für die Antriebe';

  @override
  String get tutOffersProductBody =>
      'Sie kaufen Ihre Antriebe bei Voltaic für 45 Euro. Jetzt bietet auch Ironbridge sie an. Öffnen Sie Ironbridge Frames und drücken Sie Produkt hinzufügen. Wählen Sie VFD-3P-055, lassen Sie den Einzelpreis leer und tippen Sie 5 Tage als Lieferzeit und 1 als Mindestbestellmenge ein. Speichern Sie dann.';

  @override
  String get tutOffersProductHint =>
      'Der Preis bleibt leer, weil Ironbridge zwei davon hat, je nachdem, wie viel Sie kaufen. Diese tragen Sie im nächsten Schritt ein.';

  @override
  String get tutOffersBreaksTitle => 'Je mehr Sie kaufen, desto günstiger';

  @override
  String get tutOffersBreaksBody =>
      'Drücken Sie bei VFD-3P-055 den Kalenderknopf, Preise nach Datum, und dann Neue Preise ab einem Datum. Wählen Sie heute. Tragen Sie 46 ab Menge 1 ein, drücken Sie Mengenstaffel hinzufügen und tragen Sie 41 ab Menge 25 ein. Speichern Sie dann.';

  @override
  String get tutOffersBreaksHint =>
      'Steht bei den Preisen Geplant? Dann gelten sie erst später. Fügen Sie dieselben Preise mit dem heutigen Datum hinzu.';

  @override
  String get tutOffersLaterTitle => 'Die Preise des nächsten Monats';

  @override
  String get tutOffersLaterBody =>
      'Ironbridge hat neue Preise angekündigt. Drücken Sie noch einmal Neue Preise ab einem Datum und wählen Sie einen Tag im nächsten Monat. Tragen Sie 48 ab Menge 1 und 43 ab Menge 25 ein und speichern Sie.';

  @override
  String get tutOffersLaterHint =>
      'Diese Preise sind Geplant: Sie gelten von selbst ab ihrem Tag. Bis dahin können Sie sie noch ändern. Die alten Preise bleiben in der Liste, so sehen Sie immer, was Sie bezahlt haben.';

  @override
  String get tutOffersOrderTitle => 'Bestellen Sie zum richtigen Preis';

  @override
  String get tutOffersOrderBody =>
      'Schließen Sie das Fenster, öffnen Sie Bestellungen und drücken Sie Neue Bestellung. Wählen Sie Ironbridge, haken Sie VFD-3P-055 an und tippen Sie 25 als Menge ein. Der Preis geht von 46 auf 41. Speichern Sie dann.';

  @override
  String get tutOffersOrderHint =>
      'Für 24 Antriebe zahlen Sie 1.104 Euro, für 25 nur 1.025. Der eine zusätzliche Antrieb spart Ihnen also Geld. Gelten die Preise des nächsten Monats schon? Dann sehen Sie 48 und 43.';

  @override
  String get tutOffersReadTitle => 'Sehen Sie sich die Bestellung an';

  @override
  String get tutOffersReadBody =>
      'In der Bestellung stehen 25 Antriebe zum Preis ab 25 Stück. TradoCraft hat den heutigen Preis für diese Menge genommen, und Sie mussten nichts nachschlagen. Drücken Sie Weiter.';

  @override
  String get tutOffersReadHint =>
      'Von hier geht es weiter wie in Kapitel 6: genehmigen, senden, empfangen.';

  @override
  String get tutOffersDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutOffersDoneBody =>
      'Preise ändern sich an ihrem eigenen Tag, und eine Bestellung nimmt den gültigen. Als Nächstes: eine eigene Maschine.';

  @override
  String get tutAssetsTitle => 'Eine eigene Maschine';

  @override
  String get tutAssetsSummary =>
      'Hut: Buchhaltung. Kaufen Sie eine Maschine, machen Sie daraus eine Anlage und verteilen Sie den Preis auf die Jahre der Nutzung.';

  @override
  String get tutAssetsNeedsTitle => 'Zuerst Kapitel 16';

  @override
  String get tutAssetsNeedsBody =>
      'Dieses Kapitel braucht die Buchhaltung aus Kapitel 16 mit eingeschalteter automatischer Buchung. Schließen Sie zuerst Kapitel 16 ab.';

  @override
  String get tutAssetsCategoryTitle => 'Was für ein Gegenstand ist es?';

  @override
  String get tutAssetsCategoryBody =>
      'Eine Maschine nutzen Sie jahrelang, also ist sie kein Aufwand eines einzelnen Monats. Wählen Sie in Buchhaltung Anlagevermögen, drücken Sie Anlagenkategorien und dann Neue Kategorie. Nennen Sie sie Maschinen. Wählen Sie 1500 als Anlagenkonto, 1510 als Konto der kumulierten Abschreibungen und 6100 als Aufwandskonto. Lassen Sie 60 Monate stehen und speichern Sie.';

  @override
  String get tutAssetsCategoryHint =>
      '60 Monate sind fünf Jahre. Im eigenen Unternehmen weiß Ihre Buchhaltung, wie lange man für eine Maschine, ein Auto oder einen Computer rechnet. Die zwei Konten für Gewinn und Verlust sind für den Tag, an dem Sie etwas verkaufen.';

  @override
  String get tutAssetsInvoiceTitle => 'Die Rechnung der Maschine';

  @override
  String get tutAssetsInvoiceBody =>
      'Ironbridge Frames hat eine Montagemaschine geliefert. Legen Sie in Finanzen eine Eingangsrechnung für Ironbridge an, Nummer TUT-INV-003, lassen Sie die Bestellung leer und fügen Sie eine Position hinzu: Beschreibung Montagemaschine, Menge 1, Einzelpreis 12000, und Investitionsgüter als Art des Einkaufs. Speichern Sie dann.';

  @override
  String get tutAssetsInvoiceHint =>
      'Warum keine Bestellung? Was Sie bestellen, geht ins Lager, und diese Maschine ist nicht zu verkaufen. Die Art des Einkaufs bringt die Maschine an die richtige Stelle der MwSt.-Erklärung.';

  @override
  String get tutAssetsApproveTitle => 'Mit einem Grund freigeben';

  @override
  String get tutAssetsApproveBody =>
      'Wie in Kapitel 7 schlägt der Abgleich fehl, denn es gibt keine Bestellung zum Vergleichen. Diesmal wissen Sie, dass die Rechnung stimmt: Drücken Sie Freigeben und geben Sie einen Grund an, zum Beispiel Maschine mit Ironbridge vereinbart.';

  @override
  String get tutAssetsApproveHint =>
      'Der Grund bleibt bei der Rechnung, damit alle später sehen, wer sie warum freigegeben hat.';

  @override
  String get tutAssetsCreateTitle => 'Machen Sie daraus eine Anlage';

  @override
  String get tutAssetsCreateBody =>
      'Die ganzen 12.000 sind jetzt Aufwand dieses Monats. Das passt nicht: Die Maschine arbeitet fünf Jahre. Drücken Sie bei der Position Anlage erstellen, wählen Sie Maschinen als Kategorie und drücken Sie Anlage erstellen.';

  @override
  String get tutAssetsCreateHint =>
      'Die Schaltfläche ist da, sobald die Rechnung freigegeben und gebucht ist.';

  @override
  String get tutAssetsActivateTitle => 'Aktivieren Sie sie';

  @override
  String get tutAssetsActivateBody =>
      'Die Anlage ist ein Entwurf, Sie können sie also noch prüfen. Stimmt alles? Drücken Sie Aktivieren und bestätigen Sie. Die 12.000 wechseln vom Aufwand zu dem, was dem Unternehmen gehört.';

  @override
  String get tutAssetsPlanTitle => 'Jeden Monat ein Stück';

  @override
  String get tutAssetsPlanBody =>
      'Unten sehen Sie den Plan: 200 im Monat, 60 Monate lang. Der Buchwert ist, was die Maschine in Ihren Büchern noch wert ist. Drücken Sie Weiter.';

  @override
  String get tutAssetsPlanHint =>
      '12.000 geteilt durch 60 ist 200. Der Monat, in dem sie beginnt, zählt ganz.';

  @override
  String get tutAssetsMonthTitle => 'Buchen Sie den ersten Monat';

  @override
  String get tutAssetsMonthBody =>
      'Gehen Sie zurück zu Anlagevermögen und drücken Sie Abschreibung. Vorgeschlagen ist der letzte abgelaufene Monat, aber die Maschine ist neu. Drücken Sie auf das Datum, wählen Sie einen Tag dieses Monats und drücken Sie dann Buchen.';

  @override
  String get tutAssetsMonthHint =>
      'Mit Jeden Monat automatisch buchen macht TradoCraft das selbst, sobald ein Monat vorbei ist.';

  @override
  String get tutAssetsProfitTitle => 'Was macht das mit dem Gewinn?';

  @override
  String get tutAssetsProfitBody =>
      'Schließen Sie das Fenster. Wählen Sie Finanzberichte und sehen Sie sich Gewinn und Verlust an.';

  @override
  String get tutAssetsReadTitle => '200 statt 12.000';

  @override
  String get tutAssetsReadBody =>
      'Suchen Sie Konto 6100, Depreciation: 200. Die übrigen 11.800 stehen in der Bilanz, denn die Maschine gehört Ihnen noch. Drücken Sie Weiter.';

  @override
  String get tutAssetsReadHint =>
      'Nächsten Monat folgen weitere 200, und so weiter, bis die Maschine in den Büchern nichts mehr wert ist.';

  @override
  String get tutAssetsDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutAssetsDoneBody =>
      'Was Sie jahrelang nutzen, bezahlen Sie einmal und rechnen es in Stücken. Verkaufen Sie die Maschine eines Tages, oder geht sie kaputt, drücken Sie bei der Anlage Verkaufen oder ausbuchen. Als Nächstes: ein Plan für das Geld.';

  @override
  String get tutBudgetsTitle => 'Ein Plan für das Geld';

  @override
  String get tutBudgetsSummary =>
      'Hut: Buchhaltung. Erstellen Sie ein Budget für das Jahr, sehen Sie eine Bestellung darüber hinausgehen, und ändern Sie den Plan.';

  @override
  String get tutBudgetsNeedsTitle => 'Zuerst Kapitel 16';

  @override
  String get tutBudgetsNeedsBody =>
      'Dieses Kapitel braucht die Buchhaltung aus Kapitel 16 mit eingeschalteter automatischer Buchung. Schließen Sie zuerst Kapitel 16 ab.';

  @override
  String get tutBudgetsCentreTitle => 'Wer gibt das Geld aus?';

  @override
  String get tutBudgetsCentreBody =>
      'Die Werkstatt bekommt ein eigenes Budget, also muss TradoCraft die Werkstatt kennen. Wählen Sie in der Buchhaltung Kostenstellen und drücken Sie Neue Kostenstelle oder neues Projekt. Wählen Sie Cost centre als Art, WORK als Code und Werkstatt als Name. Speichern Sie dann.';

  @override
  String get tutBudgetsCentreHint =>
      'Eine Kostenstelle ist ein Teil des Unternehmens, der Geld ausgibt. Ein Projekt funktioniert genauso, endet aber eines Tages.';

  @override
  String get tutBudgetsBudgetTitle => 'Ein Budget erstellen';

  @override
  String get tutBudgetsBudgetBody =>
      'Wählen Sie Budgets und drücken Sie Neues Budget. Nennen Sie es Plan, lassen Sie dieses Jahr stehen und speichern Sie.';

  @override
  String get tutBudgetsBudgetHint =>
      'Ein Budget ist das, was Sie in einem Jahr einzunehmen und auszugeben erwarten.';

  @override
  String get tutBudgetsYearTitle => 'Was Sie schon wissen';

  @override
  String get tutBudgetsYearBody =>
      'Die Maschine kostet 200 im Monat: 2.400 in einem ganzen Jahr. Drücken Sie Zeile hinzufügen, wählen Sie Konto 6100 und tippen Sie 2400 als Betrag des Jahres ein. Speichern Sie dann.';

  @override
  String get tutBudgetsYearHint =>
      'TradoCraft verteilt den Betrag auf die zwölf Monate. Mit Pro Periode füllen Sie jeden Monat selbst aus. Kapitel 24 nicht gemacht? Die Zeile funktioniert auch ohne die Maschine.';

  @override
  String get tutBudgetsWorkshopTitle => 'Geld für die Werkstatt';

  @override
  String get tutBudgetsWorkshopBody =>
      'Drücken Sie noch einmal Zeile hinzufügen. Wählen Sie Konto 6000, wählen Sie die Kostenstelle Werkstatt und tippen Sie 500 als Betrag des Jahres ein. Speichern Sie dann.';

  @override
  String get tutBudgetsApproveTitle => 'Das Budget genehmigen';

  @override
  String get tutBudgetsApproveBody =>
      'Stimmt der Plan? Drücken Sie Genehmigen und bestätigen Sie. Ab jetzt vergleichen die Berichte mit diesem Budget.';

  @override
  String get tutBudgetsApproveHint =>
      'Ein genehmigtes Budget kann sich nicht mehr ändern, also sehen alle denselben Plan.';

  @override
  String get tutBudgetsCompareTitle => 'Plan und Wirklichkeit';

  @override
  String get tutBudgetsCompareBody =>
      'Gehen Sie zurück zur Buchhaltung, wählen Sie Finanzberichte und dann Budget und Ist.';

  @override
  String get tutBudgetsReadTitle => '200 von 2.400';

  @override
  String get tutBudgetsReadBody =>
      'Suchen Sie Konto 6100: geplant 2.400, gebucht 200. Die Abweichung ist das, was dieses Jahr noch kommt. Drücken Sie Weiter.';

  @override
  String get tutBudgetsReadHint =>
      'Konten ohne Plan stehen auch in der Liste, mit leerem Budget.';

  @override
  String get tutBudgetsOrderTitle => 'Die Werkstatt möchte Ersatzumrichter';

  @override
  String get tutBudgetsOrderBody =>
      'Öffnen Sie im Einkauf die Bestellungen und drücken Sie Neue Bestellung. Wählen Sie Ironbridge, wählen Sie die Kostenstelle Werkstatt, haken Sie VFD-3P-055 an und tippen Sie 15 als Menge ein. Speichern Sie dann.';

  @override
  String get tutBudgetsOrderHint =>
      'Die Kostenstelle sagt, für wen die Bestellung ist. Ohne sie kann TradoCraft die Bestellung nicht mit dem Budget der Werkstatt vergleichen.';

  @override
  String get tutBudgetsWarningTitle => 'Zu viel für den Plan';

  @override
  String get tutBudgetsWarningBody =>
      'Die Bestellung sagt in Rot, dass die Werkstatt über ihr Budget geht: 500 sind geplant, und die Bestellung ist höher. Das sehen Sie vor dem Kauf, nicht erst, wenn die Rechnung kommt. Drücken Sie Weiter.';

  @override
  String get tutBudgetsWarningHint =>
      '15 Umrichter zu 46 sind 690, also 190 zu viel. Gilt der nächste Preis aus Kapitel 23 schon? Dann sind es 220.';

  @override
  String get tutBudgetsCopyTitle => 'Ein zweiter Plan';

  @override
  String get tutBudgetsCopyBody =>
      'Die Umrichter werden wirklich gebraucht, also muss sich der Plan ändern. Öffnen Sie das Budget Plan und drücken Sie Kopieren. Nennen Sie die Kopie Plan 2, lassen Sie den Prozentsatz leer und speichern Sie.';

  @override
  String get tutBudgetsCopyHint =>
      'Mit einem Prozentsatz steigen alle Beträge auf einmal. Das ist praktisch für das Budget des nächsten Jahres.';

  @override
  String get tutBudgetsRaiseTitle => 'Mehr für die Werkstatt';

  @override
  String get tutBudgetsRaiseBody =>
      'Klicken Sie auf die Zeile der Werkstatt. Wählen Sie Pro Jahr, tippen Sie 1000 ein und speichern Sie.';

  @override
  String get tutBudgetsRaiseHint =>
      'Die Zeile öffnet sich mit einem Betrag pro Monat. Mit Pro Jahr bekommen Sie wieder einen einzigen Betrag.';

  @override
  String get tutBudgetsAgainTitle => 'Den zweiten Plan genehmigen';

  @override
  String get tutBudgetsAgainBody =>
      'Drücken Sie Genehmigen und bestätigen Sie. Es zählt das Budget, das zuletzt genehmigt wurde.';

  @override
  String get tutBudgetsAgainHint =>
      'Der erste Plan bleibt bestehen, also können Sie immer sehen, was Sie vorher erwartet haben.';

  @override
  String get tutBudgetsBuyTitle => 'Jetzt passt es';

  @override
  String get tutBudgetsBuyBody =>
      'Gehen Sie zurück zur Bestellung und drücken Sie Genehmigen. TradoCraft prüft das Budget noch einmal und fragt diesmal nichts.';

  @override
  String get tutBudgetsDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutBudgetsDoneBody =>
      'Sie machen einen Plan, Sie sehen rechtzeitig, wenn etwas nicht passt, und dann entscheiden Sie. Die Warnung ist ein Rat: Mit einem guten Grund können Sie eine zu teure Bestellung trotzdem genehmigen. Als Nächstes: Was brauchen wir für einen sehr großen Auftrag?';

  @override
  String get tutPlanningTitle => 'Was brauchen wir?';

  @override
  String get tutPlanningSummary =>
      'Hut: Planung. Ein großer Auftrag kommt herein. Lassen Sie TradoCraft ausrechnen, was Sie fertigen, was Sie kaufen und was früher kommen muss.';

  @override
  String get tutPlanningOrderTitle => 'Ein sehr großer Auftrag';

  @override
  String get tutPlanningOrderBody =>
      'Brightwheel eröffnet ein zweites Lager und bestellt 32 Förderbänder auf einmal. Sind genug da? Und genug Motoren? Die Schaltfläche unten legt den Auftrag in TradoCraft an.';

  @override
  String get tutPlanningOrderHint =>
      'Die Schaltfläche erstellt ein Angebot, macht daraus einen Auftrag und bestätigt ihn. Das haben Sie in Kapitel 11 und 12 selbst gemacht.';

  @override
  String get tutPlanningOrderAction => 'Den großen Auftrag annehmen';

  @override
  String get tutPlanningRunTitle => 'Lassen Sie TradoCraft rechnen';

  @override
  String get tutPlanningRunBody =>
      'Öffnen Sie die Produktion und drücken Sie oben auf Planungsvorschläge, die Schaltfläche mit der Liste. Drücken Sie dann Planung ausführen.';

  @override
  String get tutPlanningRunHint =>
      'Die Schaltfläche gibt es auch in der Liste der Bestellungen. 90 Tage heißt: alles ansehen, was in den nächsten 90 Tagen gebraucht wird.';

  @override
  String get tutPlanningReadTitle => 'Drei Vorschläge';

  @override
  String get tutPlanningReadBody =>
      '24 Förderbänder fertigen: 32 sind bestellt, und 8 sind auf Lager oder in Arbeit. 13 Motoren kaufen: TradoCraft sieht in die Stückliste und zählt auch die Teile. Und 15 Umrichter sind unterwegs, kommen aber zu spät. Drücken Sie Weiter.';

  @override
  String get tutPlanningReadHint =>
      'Sehen Sie andere Zahlen? Dann haben Sie mehr gefertigt, gekauft oder verbraucht als in der Geschichte. Das macht nichts. Ein Vorschlag ist nur ein Rat: Mit dem Kreuz legen Sie ihn beiseite.';

  @override
  String get tutPlanningBuildTitle => 'Die Förderbänder fertigen';

  @override
  String get tutPlanningBuildBody =>
      'Suchen Sie die Zeile CONV-BELT-1M und drücken Sie Auftrag anlegen. Die Werkstatt bekommt einen Fertigungsauftrag für 24 Förderbänder.';

  @override
  String get tutPlanningBuildHint =>
      'Der Fertigungsauftrag ist sofort freigegeben und behält die Teile für sich. Sie finden ihn in der Produktion.';

  @override
  String get tutPlanningBuyTitle => 'Die Motoren kaufen';

  @override
  String get tutPlanningBuyBody =>
      'Suchen Sie die Zeile MOT-3P-055 und drücken Sie Auftrag anlegen. TradoCraft fragt, bei wem Sie kaufen. Wählen Sie Voltaic Drives Ltd und drücken Sie noch einmal Auftrag anlegen.';

  @override
  String get tutPlanningBuyHint =>
      'Geben Sie einem Produkt einen bevorzugten Lieferanten, dann fragt TradoCraft nicht mehr. Der Preis kommt aus der Preisliste dieses Lieferanten.';

  @override
  String get tutPlanningApproveTitle => 'Erst ansehen, dann kaufen';

  @override
  String get tutPlanningApproveBody =>
      'Die Planung hat einen Entwurf für eine Bestellung gemacht: 13 Motoren bei Voltaic. Prüfen Sie ihn und drücken Sie Genehmigen.';

  @override
  String get tutPlanningApproveHint =>
      'Ein Entwurf zählt noch nicht. Führen Sie die Planung noch einmal aus, bevor Sie genehmigen, dann verlangt sie dieselben Motoren wieder.';

  @override
  String get tutPlanningSoonerTitle => 'Die Umrichter müssen früher kommen';

  @override
  String get tutPlanningSoonerBody =>
      'Gehen Sie zurück zu den Planungsvorschlägen. Die Zeile VFD-3P-055 zeigt eine Bestellung, die zu spät kommt. Drücken Sie Umplanen.';

  @override
  String get tutPlanningSoonerHint =>
      'Das ändert das erwartete Datum der Bestellung in TradoCraft. In Wirklichkeit rufen Sie auch den Lieferanten an. Es sind die Umrichter aus Kapitel 25.';

  @override
  String get tutPlanningAgainTitle => 'Ist alles geregelt?';

  @override
  String get tutPlanningAgainBody =>
      'Drücken Sie noch einmal Planung ausführen. Nichts zu kaufen oder zu fertigen: Für jedes Förderband des großen Auftrags ist gesorgt.';

  @override
  String get tutPlanningAgainHint =>
      'Steht noch eine Zeile da? Dann fehlt noch etwas. Legen Sie den Auftrag an, oder legen Sie die Zeile mit dem Kreuz beiseite.';

  @override
  String get tutPlanningDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutPlanningDoneBody =>
      'TradoCraft rechnet, und Sie entscheiden. Führen Sie die Planung jeden Tag oder jede Woche aus, dann merken Sie nie zu spät, dass ein Teil fehlt. Als Nächstes: Ein Förderband kommt zurück.';

  @override
  String get tutRepairsTitle => 'Ein Förderband kommt zurück';

  @override
  String get tutRepairsSummary =>
      'Hut: Reparaturen. Ein Förderband läuft nicht mehr. Nehmen Sie das Paket an, geben Sie es in die Werkstatt und schicken Sie es repariert zurück.';

  @override
  String get tutRepairsAnnounceTitle => 'Maya ruft an';

  @override
  String get tutRepairsAnnounceBody =>
      'Ein Förderband bei Brightwheel bleibt nach zehn Minuten stehen. Maya schickt es Ihnen zurück. Die Schaltfläche unten kündigt die Reparatur in TradoCraft an.';

  @override
  String get tutRepairsAnnounceHint =>
      'Eine angekündigte Reparatur wartet auf ihr Produkt. Sie sehen sie unter Reparaturen, in der Anwendung Service.';

  @override
  String get tutRepairsAnnounceAction => 'Die Reparatur ankündigen';

  @override
  String get tutRepairsRegisterTitle => 'Das Paket kommt an';

  @override
  String get tutRepairsRegisterBody =>
      'Ein paar Tage später steht das Paket an der Tür. Wechseln Sie zu Service und öffnen Sie den Wareneingang. Wählen Sie Brightwheel als Kunden, wählen Sie einen Spediteur und drücken Sie Paket erfassen.';

  @override
  String get tutRepairsRegisterHint =>
      'An der Tür notieren Sie nur, was Sie am Karton sehen. Mit einem Scanner scannen Sie die Sendungsnummer. Ist der Karton beschädigt? Sagen Sie es hier, mit einem Foto.';

  @override
  String get tutRepairsOpenTitle => 'Was ist im Karton?';

  @override
  String get tutRepairsOpenBody =>
      'Jetzt sind Sie die Reparaturannahme. Öffnen Sie die Reparaturannahme und drücken Sie Paket öffnen. Es ist eine Reparatur, drücken Sie also noch einmal Paket öffnen.';

  @override
  String get tutRepairsOpenHint =>
      'Ist es etwas anderes? Dann wählen Sie das und schreiben eine Notiz, und das Paket ist sofort erledigt.';

  @override
  String get tutRepairsMatchTitle => 'Die Reparatur finden';

  @override
  String get tutRepairsMatchBody =>
      'Wählen Sie den Reiter Zu bearbeiten und drücken Sie Reparatur zuordnen. TradoCraft schlägt die Reparatur vor, die Maya angekündigt hat. Drücken Sie dort Reparatur zuordnen und dann Bestätigen und zuordnen.';

  @override
  String get tutRepairsMatchHint =>
      'Die Punktzahl sagt, wie gut es passt: der Kunde, die Seriennummer, das Produkt. Ist nichts angekündigt? Dann legen Sie aus dem Paket eine neue Reparatur an.';

  @override
  String get tutRepairsRouteTitle => 'Zu den richtigen Leuten';

  @override
  String get tutRepairsRouteBody =>
      'Wählen Sie den Reiter Weiterzuleiten und drücken Sie An Abteilung weiterleiten. Wählen Sie Mechanical workshop und drücken Sie noch einmal An Abteilung weiterleiten.';

  @override
  String get tutRepairsRouteHint =>
      'Sie können auch eine Person auswählen und einen Hinweis schreiben. Nur Leute einer Abteilung können an ihren Reparaturen arbeiten. Die Abteilungen legt ein Administrator an.';

  @override
  String get tutRepairsStartTitle => 'An die Arbeit';

  @override
  String get tutRepairsStartBody =>
      'Jetzt sind Sie in der Werkstatt. Öffnen Sie die Reparatur und drücken Sie Arbeit beginnen.';

  @override
  String get tutRepairsStartHint =>
      'Sie finden sie auch unter Reparaturen. Der Verlauf unten sagt, wer was wann gemacht hat.';

  @override
  String get tutRepairsFindingsTitle => 'Was war kaputt?';

  @override
  String get tutRepairsFindingsBody =>
      'Tippen Sie unter Befunde ein, was Sie gefunden haben, zum Beispiel: Das Band ist abgenutzt. Tippen Sie unter Diagnose ein, was Sie getan haben. Drücken Sie dann Befunde speichern.';

  @override
  String get tutRepairsFindingsHint =>
      'Kommt dieses Förderband wieder einmal zurück, können alle lesen, was passiert ist.';

  @override
  String get tutRepairsReadyTitle => 'Es läuft wieder';

  @override
  String get tutRepairsReadyBody =>
      'Drücken Sie Als abgeschlossen markieren. Sie können eine Notiz eintippen. Drücken Sie dann OK.';

  @override
  String get tutRepairsReadyHint =>
      'Brauchen Sie ein Teil oder eine Antwort des Kunden? Dann setzen Sie die Reparatur auf Warten und machen später weiter.';

  @override
  String get tutRepairsShipTitle => 'Zurück zu Brightwheel';

  @override
  String get tutRepairsShipBody =>
      'Packen Sie das Förderband ein und drücken Sie Als zurückgesendet markieren.';

  @override
  String get tutRepairsDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutRepairsDoneBody =>
      'Jede Reparatur hat einen Platz, vom ersten Anruf bis zum Rückweg. Unter Garantie sehen Sie, ob der Kunde zahlen muss, wenn das Produkt eine Seriennummer hat. Als Nächstes: Tom stellt das Förderband wieder auf.';

  @override
  String get tutServiceTitle => 'Tom fährt zu Brightwheel';

  @override
  String get tutServiceSummary =>
      'Hut: Technik. Planen Sie einen Einsatz beim Kunden, erledigen Sie die Arbeit und lassen Sie den Kunden unterschreiben.';

  @override
  String get tutServicePlanTitle => 'Den Einsatz planen';

  @override
  String get tutServicePlanBody =>
      'Das reparierte Förderband ist wieder bei Brightwheel. Jemand muss es aufstellen. Wechseln Sie zu Service, öffnen Sie Einsätze und drücken Sie Neuer Einsatz. Tippen Sie einen Titel ein, wählen Sie Brightwheel als Kunden und drücken Sie Tom Technician. Tippen Sie unter Aufgaben zwei Zeilen ein: Förderband aufstellen und Testen. Drücken Sie dann Speichern.';

  @override
  String get tutServicePlanHint =>
      'Jede Zeile unter Aufgaben ist eine Aufgabe, die Sie später abhaken. Sie können auch einen Beginn und ein Ende wählen. Sonst steht dort Nicht geplant, und Sie planen den Einsatz später auf der Plantafel.';

  @override
  String get tutServiceStartTitle => 'Tom ist da';

  @override
  String get tutServiceStartBody =>
      'Jetzt sind Sie Tom. Tom ist zu Brightwheel gefahren. Drücken Sie Einsatz starten.';

  @override
  String get tutServiceStartHint =>
      'Tom sieht nur die eigenen Einsätze. Das geht auch auf einem Telefon, sogar ohne Verbindung: TradoCraft sendet alles später.';

  @override
  String get tutServiceTasksTitle => 'Die Arbeit erledigen';

  @override
  String get tutServiceTasksBody =>
      'Stellen Sie das Förderband auf und testen Sie es. Haken Sie die zwei Aufgaben unter Aufgaben ab.';

  @override
  String get tutServiceTimeTitle => 'Wie lange hat es gedauert?';

  @override
  String get tutServiceTimeBody =>
      'Drücken Sie Arbeit erfassen. TradoCraft trägt die letzte Stunde ein. Drücken Sie Speichern.';

  @override
  String get tutServiceTimeHint =>
      'Wählen Sie Fahrt für die Zeit im Wagen. Die Seite zählt Arbeit und Fahrt für Sie zusammen.';

  @override
  String get tutServicePartTitle => 'Was haben Sie gebraucht?';

  @override
  String get tutServicePartBody =>
      'Drücken Sie unter Verwendete Teile auf Teil hinzufügen. Tippen Sie Bodenschrauben als Beschreibung und 4 als Menge ein und drücken Sie Speichern.';

  @override
  String get tutServicePartHint =>
      'Sie können auch eines Ihrer Produkte wählen. Diese Liste ist nur für den Bericht: Aus Ihrem Lager geht nichts ab.';

  @override
  String get tutServiceSignTitle => 'Der Kunde unterschreibt';

  @override
  String get tutServiceSignBody =>
      'Drücken Sie unter Unterschrift des Kunden auf Unterschrift erfassen. Tippen Sie den Namen Maya Okafor ein, zeichnen Sie mit der Maus oder einem Finger eine Unterschrift und drücken Sie Speichern.';

  @override
  String get tutServiceSignHint =>
      'Möchte der Kunde nicht unterschreiben? Dann wählen Sie das und notieren, warum. Auch das zählt.';

  @override
  String get tutServiceCompleteTitle => 'Der Einsatz ist fertig';

  @override
  String get tutServiceCompleteBody =>
      'Drücken Sie oben Einsatz abschließen. Schreiben Sie, was Sie getan haben, zum Beispiel: Förderband steht, läuft gut. Drücken Sie dann noch einmal Einsatz abschließen.';

  @override
  String get tutServiceCompleteHint =>
      'Ist noch eine Aufgabe offen? Sie können den Einsatz abschließen, aber TradoCraft zeigt es an, also notieren Sie, warum.';

  @override
  String get tutServiceReportTitle => 'Der Bericht';

  @override
  String get tutServiceReportBody =>
      'Drücken Sie unter Servicebericht auf Bericht ansehen. Sie erhalten ein PDF mit den Aufgaben, der Zeit, den Teilen und der Unterschrift.';

  @override
  String get tutServiceReportHint =>
      'Bericht per E-Mail senden schickt ihn an den Kunden. Danach kann niemand mehr die Unterschrift ändern.';

  @override
  String get tutServiceDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutServiceDoneBody =>
      'Ein Einsatz enthält alles: wer dort war, was getan wurde, wie lange es dauerte und wer unterschrieben hat. Als Nächstes: 200 Euro zurück für einen verlorenen Tag.';

  @override
  String get tutCreditTitle => 'Entschuldigung per Gutschrift';

  @override
  String get tutCreditSummary =>
      'Hut: Finanzen. Brightwheel hat wegen des kaputten Förderbands einen Tag verloren. Geben Sie 200 Euro zurück, mit den richtigen Papieren.';

  @override
  String get tutCreditOpenTitle => 'Die Rechnung finden';

  @override
  String get tutCreditOpenBody =>
      'Brightwheel konnte einen Tag nicht arbeiten, und Sie möchten 200 Euro zurückgeben. Wechseln Sie zu Backoffice, öffnen Sie Finanzen und wählen Sie Kundenrechnungen. Öffnen Sie die bezahlte Rechnung von Brightwheel.';

  @override
  String get tutCreditOpenHint =>
      'Eine gebuchte Rechnung kann niemand ändern oder löschen, auch Sie nicht. Dafür gibt es die Gutschrift: einen zweiten Beleg, der einen Teil zurücknimmt.';

  @override
  String get tutCreditDraftTitle => 'Die Gutschrift anlegen';

  @override
  String get tutCreditDraftBody =>
      'Drücken Sie Neue Gutschrift. Tippen Sie einen Grund ein: ein Tag ohne Förderband. Ändern Sie die Menge von 10 auf 1 und tippen Sie unter Ohne MwSt. 200 ein. Drücken Sie dann Entwurf speichern.';

  @override
  String get tutCreditDraftHint =>
      'Lassen Sie Ohne MwSt. leer? Dann schreiben Sie den vollen Preis dieser Menge gut. Sie können nie mehr gutschreiben, als auf der Rechnung stand.';

  @override
  String get tutCreditPostTitle => 'Buchen';

  @override
  String get tutCreditPostBody =>
      'Schließen Sie die Rechnung. Der Entwurf steht oben in der Liste. Öffnen Sie ihn, prüfen Sie ihn und drücken Sie Beleg buchen.';

  @override
  String get tutCreditPostHint =>
      'Erst jetzt bekommt die Gutschrift eine Nummer und eine Buchung im Hauptbuch. Stimmt etwas nicht? Drücken Sie dann Entwurf löschen und legen Sie einen neuen an.';

  @override
  String get tutCreditOwedTitle => 'Wer schuldet wem?';

  @override
  String get tutCreditOwedBody =>
      'Öffnen Sie Buchhaltung und wählen Sie Altersstruktur und dann Kunden. Brightwheel steht bei minus 200 Euro: Dieses Mal schulden Sie dem Kunden Geld.';

  @override
  String get tutCreditOwedHint =>
      'Ein Minus in der Liste der Kunden ist Geld, das der Kunde noch bekommt. Klicken Sie auf den Kunden, um die Belege dahinter zu sehen.';

  @override
  String get tutCreditSettleTitle => 'Begleichen';

  @override
  String get tutCreditSettleBody =>
      'Es gibt zwei Wege. Brightwheel zahlt bei der nächsten Rechnung 200 Euro weniger, oder Sie überweisen das Geld zurück. Sehen Sie sich die Liste an und drücken Sie Weiter.';

  @override
  String get tutCreditSettleHint =>
      'Wählen Sie bei der nächsten Rechnung Offene Posten und ordnen Sie die Rechnung der Gutschrift zu. Bis dahin bleibt der Betrag in dieser Liste, und niemand vergisst ihn.';

  @override
  String get tutCreditDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutCreditDoneBody =>
      'Die Rechnung ist noch dieselbe, die Gutschrift sagt, warum, und die Bücher stimmen. Als Nächstes: die MwSt.-Erklärung.';

  @override
  String get tutVatTitle => 'Was bekommt das Finanzamt?';

  @override
  String get tutVatSummary =>
      'Hut: Finanzen. Alles, was Sie gekauft und verkauft haben, auf einer Seite für die Steuerbehörde.';

  @override
  String get tutVatNeedsTitle => 'Nur für Belgien';

  @override
  String get tutVatNeedsBody =>
      'Diesen Bericht gibt es für Unternehmen in Belgien mit gebuchten Rechnungen. Schließen Sie zuerst Kapitel 16 ab. Ist Ihr Unternehmen in einem anderen Land? Dann überspringen Sie dieses Kapitel.';

  @override
  String get tutVatOpenTitle => 'Die MwSt.-Erklärung öffnen';

  @override
  String get tutVatOpenBody =>
      'Wählen Sie in Buchhaltung Finanzberichte und dann MwSt.-Erklärung (Belgien).';

  @override
  String get tutVatOpenHint =>
      'Sie haben für diesen Bericht nichts eingetippt. TradoCraft hat die MwSt. jeder Rechnung behalten, die Sie gebucht haben.';

  @override
  String get tutVatMonthTitle => 'Den Monat wählen';

  @override
  String get tutVatMonthBody =>
      'Oben steht eine Warnung: Eine Erklärung gilt für einen Monat oder ein Quartal. Wählen Sie den Monat der Rechnung an Brightwheel, zuerst unter Ab Periode und dann unter Bis Periode.';

  @override
  String get tutVatMonthHint =>
      'Sind Ihre Rechnungen in zwei Monaten desselben Quartals? Dann wählen Sie seinen ersten und seinen letzten Monat. Ist die Rechnung vom letzten Jahr? Dann wählen Sie zuerst dieses Geschäftsjahr.';

  @override
  String get tutVatSalesTitle => 'Was Sie verkauft haben';

  @override
  String get tutVatSalesBody =>
      'Kennziffer 45 ist die Rechnung an Brightwheel: 14.500 Euro. Kennziffer 49 ist Ihre Gutschrift. Sehen Sie sich beide an und drücken Sie Weiter.';

  @override
  String get tutVatSalesHint =>
      'Es ist keine MwSt. darauf. Sie haben bei einem Unternehmen in Belgien gearbeitet, und dann meldet der Kunde die MwSt. Das heißt Umkehrung der Steuerschuld. Keine Kennziffer 49? Dann haben Sie die Gutschrift in einem anderen Monat erstellt.';

  @override
  String get tutVatBehindTitle => 'Was steckt dahinter?';

  @override
  String get tutVatBehindBody =>
      'Kennziffer 59 ist die MwSt., die Sie abziehen dürfen. Klicken Sie auf diese Zeile, um zu sehen, woher sie kommt.';

  @override
  String get tutVatBehindHint =>
      'Sie sehen die Rechnungen von Voltaic Drives und von Ironbridge Frames. Keine Kennziffer 59 oder nur eine Rechnung? Dann sind die anderen Einkäufe in einem anderen Monat.';

  @override
  String get tutVatResultTitle => 'Das Ergebnis';

  @override
  String get tutVatResultBody =>
      'Schließen Sie das Fenster. Die letzte Zeile ist Kennziffer 72: Diese MwSt. bekommen Sie zurück. Das Finanzamt schuldet Ihnen Geld! Drücken Sie Weiter.';

  @override
  String get tutVatResultHint =>
      'Steht dort Kennziffer 71? Dann müssen Sie zahlen. TradoCraft sendet die Erklärung nicht: „Datei für Intervat“ erstellt die Datei, die Sie dort hochladen. Lassen Sie die erste von Ihrer Buchhaltung prüfen.';

  @override
  String get tutVatClientsTitle => 'Die Kundenliste';

  @override
  String get tutVatClientsBody =>
      'Einmal im Jahr will die Steuerbehörde auch Ihre Kunden in Belgien kennen. Wählen Sie Kundenliste (Belgien) und unter Kalenderjahr das Jahr der Rechnung an Brightwheel.';

  @override
  String get tutVatClientsHint =>
      'Zuerst sehen Sie das letzte Jahr, denn dieses reichen Sie normalerweise ein. Ein Kunde steht darauf, wenn er im Jahr mehr als 250 Euro gekauft hat.';

  @override
  String get tutVatListingTitle => 'Brightwheel steht darauf';

  @override
  String get tutVatListingBody =>
      'Es gibt eine Zeile: Brightwheel, mit 14.300 Euro. Das ist die Rechnung über 14.500 minus die Gutschrift über 200. Drücken Sie Weiter.';

  @override
  String get tutVatListingHint =>
      'Steht oben eine Warnung? Dann ist das Jahr noch nicht vorbei. Sie reichen die Liste bis zum 31. März des nächsten Jahres ein. Stehen dort 14.500? Dann haben Sie die Gutschrift im nächsten Jahr erstellt.';

  @override
  String get tutVatDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutVatDoneBody =>
      'Sie haben dafür keinen einzigen MwSt.-Betrag eingetippt: Das haben die Rechnungen getan. Als Nächstes: der Jahresabschluss.';

  @override
  String get tutYearEndTitle => 'Wie war das Jahr?';

  @override
  String get tutYearEndSummary =>
      'Hut: Finanzen. Bereiten Sie den Jahresabschluss vor und sehen Sie den Gewinn.';

  @override
  String get tutYearEndNeedsTitle => 'Zuerst Kapitel 16';

  @override
  String get tutYearEndNeedsBody =>
      'Dieses Kapitel liest die Bücher, und dort ist (noch) keine Kundenrechnung. Schließen Sie zuerst Kapitel 16 ab.';

  @override
  String get tutYearEndOpenTitle => 'Die Geschäftsjahre öffnen';

  @override
  String get tutYearEndOpenBody =>
      'Wählen Sie in Buchhaltung Geschäftsjahre. Ein Geschäftsjahr ist das Jahr Ihrer Buchhaltung.';

  @override
  String get tutYearEndOpenHint =>
      'Oft läuft es von Januar bis Dezember, aber es kann auch in einem anderen Monat beginnen.';

  @override
  String get tutYearEndNextTitle => 'Das nächste Jahr anlegen';

  @override
  String get tutYearEndNextBody =>
      'Drücken Sie Neues Geschäftsjahr. TradoCraft schlägt den ersten Tag nach dem letzten Jahr vor. Drücken Sie OK.';

  @override
  String get tutYearEndNextHint =>
      'Ohne nächstes Jahr können Sie nach dem letzten Tag dieses Jahres keine Rechnung mehr buchen.';

  @override
  String get tutYearEndOfficialTitle => 'Ihre offizielle Buchhaltung';

  @override
  String get tutYearEndOfficialBody =>
      'Schalten Sie TradoCraft ist unsere offizielle Buchhaltung ein und drücken Sie Speichern.';

  @override
  String get tutYearEndOfficialHint =>
      'Fragen Sie im eigenen Unternehmen zuerst Ihre Buchhaltung. Führt ein anderes Programm Ihre offiziellen Bücher, dann schließen Sie das Jahr dort ab.';

  @override
  String get tutYearEndCloseTitle => 'Das Jahr abschließen';

  @override
  String get tutYearEndCloseBody =>
      'Klicken Sie auf das Jahr Ihrer Rechnungen, um es zu öffnen, und drücken Sie Jahr abschließen. Es passiert noch nichts: Zuerst sehen Sie, was es tun wird.';

  @override
  String get tutYearEndCloseHint =>
      'Nicht sicher, welches Jahr? Das andere hat keine Erträge.';

  @override
  String get tutYearEndResultTitle => 'Der Gewinn';

  @override
  String get tutYearEndResultBody =>
      'Sie sehen, was hereinkam, was es gekostet hat und welcher Gewinn übrig bleibt: mehr als 12.000 Euro. Er geht an Retained earnings, den Gewinn, der im Unternehmen bleibt. Drücken Sie Abbrechen und dann Weiter.';

  @override
  String get tutYearEndResultHint =>
      'Ist das Jahr noch nicht zu Ende? Dann können Sie es jetzt nicht abschließen, und das ist richtig so. Drücken Sie nach dem letzten Tag denselben Knopf: Ihre Monate werden geschlossen, und niemand ändert sie mehr aus Versehen.';

  @override
  String get tutYearEndDoneTitle => 'Was Sie gelernt haben';

  @override
  String get tutYearEndDoneBody =>
      'Ein Knopf, und das Jahr ist bereit für Ihre Buchhaltung. Als Nächstes: was Ihre Ware wirklich kostet.';

  @override
  String get tutLandedTitle => 'Was hat es wirklich gekostet?';

  @override
  String get tutLandedSummary =>
      'Hut: Einkäufer. Machen Sie die Rechnung für den Transport zu einem Teil der Kosten Ihrer Ware, und sehen Sie, was Ihr Lager wert ist.';

  @override
  String get tutLandedNeedsTitle => 'Zuerst Kapitel 6';

  @override
  String get tutLandedNeedsBody =>
      'Dieses Kapitel braucht die Ware aus Kapitel 6 in Ihrem Lager, und die ist (noch) nicht da. Schließen Sie zuerst Kapitel 6 ab.';

  @override
  String get tutLandedInvoiceTitle => 'Eine Rechnung für den Transport';

  @override
  String get tutLandedInvoiceBody =>
      'Voltaic Drives schickt eine Rechnung für den Transport Ihrer Bestellung. Legen Sie in Finanzen eine Eingangsrechnung für Voltaic an, Nummer TUT-INV-004, lassen Sie die Bestellung leer und fügen Sie eine Position hinzu: Beschreibung Transport, Menge 1, Einzelpreis 180. Speichern Sie dann.';

  @override
  String get tutLandedInvoiceHint =>
      'Schickt Ihnen die Spedition eine Rechnung, oder der Zoll? Das geht genauso: Die Rechnung kann von jedem Lieferanten kommen.';

  @override
  String get tutLandedApproveTitle => 'Mit einem Grund freigeben';

  @override
  String get tutLandedApproveBody =>
      'Auch hier gibt es keine Bestellung zum Vergleichen. Drücken Sie Freigeben und geben Sie einen Grund an, zum Beispiel Transport unserer Bestellung.';

  @override
  String get tutLandedChooseTitle => 'Welche Ware kam damit?';

  @override
  String get tutLandedChooseBody =>
      'Drücken Sie in der Position der Rechnung auf Auf Wareneingänge verteilen. Haken Sie beide Lieferungen an, wählen Sie Menge und drücken Sie Verteilung anzeigen.';

  @override
  String get tutLandedChooseHint =>
      'Wert gibt teurer Ware am meisten, und Gewicht schwerer Ware. Für Gewicht braucht jedes Produkt ein Gewicht. Schon anders verteilt? Drücken Sie zuerst Zurücknehmen in der Rechnung.';

  @override
  String get tutLandedBookTitle => 'Zwei Euro pro Stück';

  @override
  String get tutLandedBookBody =>
      '180 Euro für 90 Stück: Jedes Stück trägt 2 Euro. Sehen Sie sich die Spalten an und drücken Sie Auf Wareneingänge verteilen.';

  @override
  String get tutLandedBookHint =>
      'Nicht 2 Euro pro Stück? Drücken Sie Zurück, haken Sie beide Lieferungen an und wählen Sie Menge. Schon gebucht? Drücken Sie Zurücknehmen in der Rechnung und verteilen Sie neu.';

  @override
  String get tutLandedResultTitle => 'Noch im Lager, oder schon weg?';

  @override
  String get tutLandedResultBody =>
      'Die Ware, die noch in Ihrem Lager ist, ist jetzt mehr wert. Für die Ware, die schon weg ist, ist der Betrag eine Preisdifferenz: ein Aufwand, denn ihr Bestand ist weg. Drücken Sie Weiter.';

  @override
  String get tutLandedResultHint =>
      'Falsche Lieferungen? Drücken Sie Zurücknehmen. Der Betrag ist dann wieder ein Aufwand, und Sie können ihn anders verteilen.';

  @override
  String get tutLandedValueTitle => 'Was ist Ihr Lager wert?';

  @override
  String get tutLandedValueBody =>
      'Gehen Sie zu Lager und drücken Sie Lagerwert. Diese Seite zeigt, was die Ware in Ihrem Lager gekostet hat, je Produkt und insgesamt.';

  @override
  String get tutLandedValueHint =>
      'Sehen Sie die Schaltfläche nicht? Dann dürfen Sie keine Einstandspreise sehen. Ein Administrator kann das ändern.';

  @override
  String get tutLandedMotorTitle => 'Ein Motor kostet 122 Euro';

  @override
  String get tutLandedMotorBody =>
      'Oben steht der Gesamtwert Ihres Lagers. Suchen Sie darunter den 3-Phase AC Motor: Seine Durchschnittskosten sind jetzt 122 Euro, nicht die 120 der Bestellung. Drücken Sie darauf, um zu sehen, warum.';

  @override
  String get tutLandedMotorHint =>
      'Ihr Buchhalter fragt nach dem Lagerwert am Ende des Jahres? Drücken Sie oben auf das Datum und wählen Sie den letzten Tag des letzten Jahres. Wählen Sie danach wieder heute: Der Motor war damals noch nicht da.';

  @override
  String get tutLandedWhyTitle => 'Was hat die Kosten geändert?';

  @override
  String get tutLandedWhyBody =>
      'Unter Einstandspreis sehen Sie alles, was ihn geändert hat, das Neueste zuerst. Zusätzliche Kosten, von Ihrer Rechnung TUT-INV-004, brachten die Durchschnittskosten von 120 auf 122 Euro. Drücken Sie Weiter.';

  @override
  String get tutLandedDoneTitle => 'Der ganze Preis';

  @override
  String get tutLandedDoneBody =>
      'Der Preis in der Bestellung ist nicht der ganze Preis, und jetzt wissen Sie, wo Sie den Rest sehen. Als Nächstes kommt das Lager: Die Motoren, die Sie in Kapitel 26 bestellt haben, sind unterwegs.';

  @override
  String get tutPutAwayTitle => 'Wohin mit der Ware?';

  @override
  String get tutPutAwaySummary =>
      'Hut: Lager. Nehmen Sie die Motoren an der Tür an, und lassen Sie eine Regel sagen, in welches Regal sie gehören.';

  @override
  String get tutPutAwayNeedsTitle => 'Zuerst Kapitel 26';

  @override
  String get tutPutAwayNeedsBody =>
      'Dieses Kapitel braucht die Motoren, die Sie in Kapitel 26 bestellt haben, und dafür gibt es (noch) keine genehmigte Bestellung. Schließen Sie zuerst Kapitel 26 ab.';

  @override
  String get tutPutAwayPlacesTitle => 'Eine Tür und ein Regal';

  @override
  String get tutPutAwayPlacesBody =>
      'Bisher lag alles an einem großen Platz: MAIN. Gehen Sie zu Lager und drücken Sie Lager und Fahrzeuge. Drücken Sie beim Lager MAIN auf das Symbol Neuer Lagerplatz und legen Sie den Platz IN an. Machen Sie das noch einmal für M-01, das Regal für die Motoren.';

  @override
  String get tutPutAwayPlacesHint =>
      'Der Code muss genau IN und M-01 sein: Die nächsten Schritte verwenden sie. Jeder Lagerplatz bekommt einen eigenen Barcode, den Sie als Etikett drucken können.';

  @override
  String get tutPutAwayReceivingTitle => 'Hier kommt Ware an';

  @override
  String get tutPutAwayReceivingBody =>
      'Drücken Sie auf den Lagerplatz IN. Wählen Sie Wareneingang als Typ und speichern Sie. TradoCraft weiß jetzt, dass dort Ware ankommt, die noch eingelagert werden muss.';

  @override
  String get tutPutAwayReceivingHint =>
      'M-01 bleibt Lagerung: Dort wird Ware aufbewahrt. Haben Sie auch M-01 zum Wareneingang gemacht? Drücken Sie darauf, wählen Sie Lagerung und speichern Sie.';

  @override
  String get tutPutAwayRuleTitle => 'Motoren kommen nach M-01';

  @override
  String get tutPutAwayRuleBody =>
      'Gehen Sie zurück zu Lager, drücken Sie Einlagern und dann Einlagerungsregeln. Drücken Sie Neue Regel. Wählen Sie Produkt bei Für, suchen Sie MOT-3P-055, wählen Sie M-01 bei Nach und speichern Sie.';

  @override
  String get tutPutAwayRuleHint =>
      'Eine Regel kann auch für eine ganze Produktfamilie gelten oder für alles. Die Regel für das Produkt geht vor. Sehen Sie ein anderes Lager? Wählen Sie oben MAIN.';

  @override
  String get tutPutAwayReceiveTitle => 'Die Motoren sind da';

  @override
  String get tutPutAwayReceiveBody =>
      'Der Lkw steht vor der Tür mit den 13 Motoren aus Kapitel 26. Öffnen Sie die Bestellung, drücken Sie Ware annehmen und sehen Sie sich das Ziel an: TradoCraft hat schon IN gewählt. Drücken Sie noch einmal Ware annehmen.';

  @override
  String get tutPutAwayReceiveHint =>
      'Ist das Ziel leer, wählen Sie MAIN/IN. TradoCraft wählt es nur selbst, wenn es genau einen Platz für den Wareneingang gibt.';

  @override
  String get tutPutAwayListTitle => 'Was muss noch eingelagert werden?';

  @override
  String get tutPutAwayListBody =>
      'Gehen Sie zu Lager und drücken Sie Einlagern. Da sind die Motoren: Sie stehen in IN, und die Regel sagt, dass sie nach M-01 kommen.';

  @override
  String get tutPutAwayListHint =>
      'Nichts da? Dann wurden die Motoren an einem anderen Platz angenommen. Bringen Sie sie mit Umlagern auf der Bestandsseite des Motors nach IN, und öffnen Sie Einlagern noch einmal.';

  @override
  String get tutPutAwayGoodsTitle => 'Scannen Sie die Motoren';

  @override
  String get tutPutAwayGoodsBody =>
      'Nehmen Sie die Motoren und scannen Sie einen: Tippen Sie MOT-3P-055 in das Scanfeld und drücken Sie die Eingabetaste. TradoCraft sagt, wohin Sie gehen.';

  @override
  String get tutPutAwayGoodsHint =>
      'Sie können die Motoren auch in der Liste anklicken. Lagern Sie weniger ein, ändern Sie die Menge.';

  @override
  String get tutPutAwayRackTitle => 'Scannen Sie das Regal';

  @override
  String get tutPutAwayRackBody =>
      'Sie stehen vor M-01. Scannen Sie das Etikett: Tippen Sie MAIN-M-01 und drücken Sie die Eingabetaste. Damit ist die Umlagerung gebucht, mehr müssen Sie nicht drücken.';

  @override
  String get tutPutAwayRackHint =>
      'Ist das Regal voll? Scannen Sie ein anderes. TradoCraft zeigt es zuerst und bucht, wenn Sie es ein zweites Mal scannen.';

  @override
  String get tutPutAwayStockTitle => 'Jeder findet sie';

  @override
  String get tutPutAwayStockBody =>
      'Das ist die Bestandsseite des Motors. Bei Bestand je Lagerplatz sehen Sie, welche Motoren in M-01 liegen und welche noch in MAIN. Drücken Sie Weiter.';

  @override
  String get tutPutAwayDoneTitle => 'Alles an seinem Platz';

  @override
  String get tutPutAwayDoneBody =>
      'Niemand muss sich merken, wohin die Motoren kommen: Die Regel weiß es. Aber das Regal ist weit weg von der Produktion, und das kostet viele Wege. Das nächste Kapitel ändert das.';

  @override
  String get tutReplenishTitle => 'Das Fach ist fast leer';

  @override
  String get tutReplenishSummary =>
      'Hut: Lager. Legen Sie ein Fach mit Motoren nahe an der Produktion an, und füllen Sie es aus dem Regal auf, bevor es leer ist.';

  @override
  String get tutReplenishNeedsTitle => 'Zuerst Kapitel 33';

  @override
  String get tutReplenishNeedsBody =>
      'Dieses Kapitel braucht Motoren, die auf einem Lagerplatz vom Typ Lagerung im Lager MAIN frei sind, und die gibt es (noch) nicht. Schließen Sie zuerst Kapitel 33 ab.';

  @override
  String get tutReplenishShelfTitle => 'Ein Fach in der Nähe';

  @override
  String get tutReplenishShelfBody =>
      'Das Regal M-01 ist weit weg, und die Produktion braucht den ganzen Tag Motoren. Ein kleines Fach in der Nähe spart viele Wege. Gehen Sie zu Lager und drücken Sie Lager und Fahrzeuge. Drücken Sie beim Lager MAIN auf das Symbol Neuer Lagerplatz und legen Sie den Platz P-01 an.';

  @override
  String get tutReplenishShelfHint =>
      'Der Code muss genau P-01 sein: Die nächsten Schritte verwenden ihn.';

  @override
  String get tutReplenishPickingTitle => 'Ein Platz zum Kommissionieren';

  @override
  String get tutReplenishPickingBody =>
      'Drücken Sie auf den Lagerplatz P-01. Wählen Sie Kommissionierung als Typ und speichern Sie. Aufträge nehmen ihre Ware jetzt zuerst aus diesem Fach.';

  @override
  String get tutReplenishPickingHint =>
      'Das gilt bei Ware mit demselben Verfallsdatum: Was zuerst abläuft, geht weiterhin zuerst.';

  @override
  String get tutReplenishLevelTitle => 'Mindestens 4, höchstens 10';

  @override
  String get tutReplenishLevelBody =>
      'Gehen Sie zurück zu Lager, drücken Sie Kommissionierplätze auffüllen und dann Minimum und Maximum. Drücken Sie Produkt hinzufügen. Suchen Sie MOT-3P-055, wählen Sie P-01 als Kommissionierplatz, 4 als Minimum und 10 als Maximum, und speichern Sie.';

  @override
  String get tutReplenishLevelHint =>
      'Unter dem Minimum schlägt TradoCraft vor, das Fach bis zum Maximum aufzufüllen. So läuft niemand für einen einzigen Motor. Sehen Sie ein anderes Lager? Wählen Sie oben MAIN.';

  @override
  String get tutReplenishListTitle => 'Was muss aufgefüllt werden?';

  @override
  String get tutReplenishListBody =>
      'Gehen Sie zu Lager und drücken Sie Kommissionierplätze auffüllen. Das Fach ist leer, also steht es auf der Liste: 10 Motoren, von M-01 nach P-01.';

  @override
  String get tutReplenishListHint =>
      'Steht dort, dass im Lagerbereich nicht genug frei ist? Dann sind die Motoren für Aufträge reserviert, oder sie müssen noch eingelagert werden.';

  @override
  String get tutReplenishGoodsTitle => 'Nehmen Sie die Motoren';

  @override
  String get tutReplenishGoodsBody =>
      'Gehen Sie zum Regal und scannen Sie einen Motor: Tippen Sie MOT-3P-055 in das Scanfeld und drücken Sie die Eingabetaste. TradoCraft sagt, woher Sie ihn nehmen und wohin Sie ihn bringen.';

  @override
  String get tutReplenishGoodsHint =>
      'Sie stehen an einem Regal und fragen sich, was Sie dort nehmen sollen? Scannen Sie das Regal: TradoCraft zeigt es. Sie können die Motoren auch in der Liste anklicken.';

  @override
  String get tutReplenishFillTitle => 'Füllen Sie das Fach';

  @override
  String get tutReplenishFillBody =>
      'Bringen Sie sie zum Fach und scannen Sie das Etikett: Tippen Sie MAIN-P-01 und drücken Sie die Eingabetaste. Damit ist die Umlagerung gebucht.';

  @override
  String get tutReplenishFillHint =>
      'Nehmen Sie mehr oder weniger? Ändern Sie die Menge, bevor Sie das Fach scannen. Solange weniger als 4 darin liegen, bleibt es auf der Liste.';

  @override
  String get tutReplenishStockTitle => 'Griffbereit';

  @override
  String get tutReplenishStockBody =>
      'Das ist die Bestandsseite des Motors. Bei Bestand je Lagerplatz sehen Sie die Motoren in P-01. Die Summe ist gleich geblieben: Sie sind nur umgezogen. Drücken Sie Weiter.';

  @override
  String get tutReplenishDoneTitle => 'Nie ein leeres Fach';

  @override
  String get tutReplenishDoneBody =>
      'Sehen Sie einmal am Tag in die Liste Kommissionierplätze auffüllen, und das Fach ist gefüllt, bevor jemand umsonst davor steht. Aber nicht nur hier werden Motoren gebraucht: Auch das andere Lager bittet um einige. Das ist das nächste Kapitel.';

  @override
  String get tutTransferTitle => 'Unterwegs';

  @override
  String get tutTransferSummary =>
      'Hut: Lager. Schicken Sie Motoren in das andere Lager, und nehmen Sie sie dort in zwei Teilen an.';

  @override
  String get tutTransferNeedsTitle => 'Motoren und zwei Lager';

  @override
  String get tutTransferNeedsBody =>
      'Dieses Kapitel braucht sechs Motoren, die an einem Platz im Lager MAIN frei sind, und das Ersatzteillager TUT aus Kapitel 21. Eines davon gibt es (noch) nicht. Schließen Sie zuerst die Kapitel 21 und 33 ab.';

  @override
  String get tutTransferCreateTitle => 'Von MAIN nach TUT';

  @override
  String get tutTransferCreateBody =>
      'Das Ersatzteillager TUT bittet um sechs Motoren. Gehen Sie zu Lager, drücken Sie Umlagerungen zwischen Lagern und dann Neue Umlagerung. Wählen Sie MAIN bei Von und TUT bei Nach, und drücken Sie Neue Umlagerung.';

  @override
  String get tutTransferCreateHint =>
      'Eine Umlagerung ist eine Liste von Ware, die zusammen reist. Erwartet am ist keine Pflicht, aber mit einem Datum zeigt TradoCraft, welche Ware sich verspätet.';

  @override
  String get tutTransferGoodsTitle => 'Sechs Motoren';

  @override
  String get tutTransferGoodsBody =>
      'Drücken Sie Ware hinzufügen und suchen Sie MOT-3P-055. Wählen Sie bei Entnommen aus einen Platz mit mindestens 6 Stück, geben Sie 6 ein und drücken Sie Ware hinzufügen.';

  @override
  String get tutTransferGoodsHint =>
      'Scannen geht auch: zuerst den Lagerplatz, dann jeden Motor. Ist es eine andere Zahl als 6? Entfernen Sie die Zeile mit dem Papierkorb und fügen Sie die Motoren neu hinzu.';

  @override
  String get tutTransferSendTitle => 'Der Lieferwagen fährt ab';

  @override
  String get tutTransferSendBody =>
      'Drücken Sie Versenden, und noch einmal Versenden. Die Motoren verlassen jetzt das Lager.';

  @override
  String get tutTransferSendHint =>
      'Solange Sie nicht versenden, können Sie alles ändern oder die Umlagerung stornieren.';

  @override
  String get tutTransferUnderwayTitle => 'Weder hier noch dort';

  @override
  String get tutTransferUnderwayBody =>
      'Das ist die Bestandsseite des Motors. Die verschickten Motoren sind nicht mehr in MAIN und noch nicht in TUT. Oben, bei Unterwegs, sehen Sie sie. So geht zwischen zwei Gebäuden nichts verloren. Drücken Sie Weiter.';

  @override
  String get tutTransferPartTitle => 'Nur fünf im Karton';

  @override
  String get tutTransferPartBody =>
      'Der Lieferwagen kommt an, und Sie zählen fünf Motoren. Öffnen Sie die Umlagerung, geben Sie bei den Motoren 5 ein, wählen Sie MAIN bei Empfangen in, und drücken Sie Wareneingang.';

  @override
  String get tutTransferPartHint =>
      'MAIN heißt auch ein Platz im Lager TUT. Sie können auch jeden Motor scannen: TradoCraft zählt mit.';

  @override
  String get tutTransferRestTitle => 'Der letzte';

  @override
  String get tutTransferRestBody =>
      'Der sechste Motor ist noch unterwegs: TradoCraft merkt sich das. Einen Tag später kommt er an. Drücken Sie Alles ist angekommen und dann Wareneingang.';

  @override
  String get tutTransferRestHint =>
      'Etwas kommt nie an? Dann buchen Sie es mit dem Grund als verloren aus. Und mit Zurückschicken geht es an den Platz zurück, von dem es kam.';

  @override
  String get tutTransferStockTitle => 'Sicher angekommen';

  @override
  String get tutTransferStockBody =>
      'Auf der Bestandsseite sehen Sie die angekommenen Motoren jetzt in TUT/MAIN, und nichts ist mehr unterwegs. Drücken Sie Weiter.';

  @override
  String get tutTransferDoneTitle => 'Unterwegs geht nichts verloren';

  @override
  String get tutTransferDoneBody =>
      'Zwischen Abfahrt und Ankunft hat Ware auch einen Platz: unterwegs. Wer sie sucht, findet sie. Aber liegt das, was das System sagt, auch wirklich im Regal? Das sehen Sie im nächsten Kapitel.';

  @override
  String get tutCycleTitle => 'Jeden Tag ein wenig zählen';

  @override
  String get tutCycleSummary =>
      'Lassen Sie TradoCraft die Zählungen planen, zählen Sie eine falsche Zahl zweimal, und sehen Sie, wie genau der Bestand ist.';

  @override
  String get tutCycleNeedsTitle => 'Zuerst: Motoren in MAIN';

  @override
  String get tutCycleNeedsBody =>
      'Dieses Kapitel braucht Motoren im Lager MAIN. Sie sind (noch) nicht da. Schließen Sie zuerst Kapitel 33 ab.';

  @override
  String get tutCyclePlanTitle => 'Kein Zähltag mehr';

  @override
  String get tutCyclePlanBody =>
      'Einmal im Jahr das ganze Lager zu zählen, hält alle Arbeit auf. Jeden Tag ein wenig ist besser. Gehen Sie zu Lager und drücken Sie Inventuren, dann Geplante Zählungen und Einstellungen. Prüfen Sie, dass der Schalter oben an ist und bei % des Bestands 5 steht, und speichern Sie.';

  @override
  String get tutCyclePlanHint =>
      'Sehen Sie ein anderes Lager? Wählen Sie zuerst oben MAIN. Die Einstellungen sagen, wie oft jede Klasse gezählt wird und ab welcher Differenz etwas erneut gezählt wird.';

  @override
  String get tutCycleClassesTitle => 'A, B und C';

  @override
  String get tutCycleClassesBody =>
      'TradoCraft hat drei Klassen gebildet, nach dem Wert dessen, was verbraucht wurde. In Klasse A sind die Motoren und die Förderbänder: das meiste Geld, also alle 30 Tage gezählt. Die Antriebe sind B. Die SPS ist C: einmal im Jahr genügt. Drücken Sie Weiter.';

  @override
  String get tutCycleClassesHint =>
      'Sie können die Klasse eines Produkts auch selbst wählen, in der Liste auf dieser Seite.';

  @override
  String get tutCycleNowTitle => 'Die Zählung von heute';

  @override
  String get tutCycleNowBody =>
      'Ab jetzt schaut TradoCraft an jedem Arbeitstag, was gezählt werden muss, und legt dafür eine Zählung an. Sie müssen nicht darauf warten: Drücken Sie Jetzt eine Zählung anlegen.';

  @override
  String get tutCycleNowHint =>
      'Auf der Liste steht etwas von jeder Klasse, die an der Reihe ist. Die nächste geplante Zählung kommt erst, wenn diese gebucht ist.';

  @override
  String get tutCycleFirstTitle => 'Zwei Motoren?';

  @override
  String get tutCycleFirstBody =>
      'Im Regal sehen Sie nur 2 Motoren. Geben Sie bei den Motoren 2 ein. Geben Sie bei den anderen Produkten die Zahl unter Erwartet ein. Drücken Sie dann Prüfen.';

  @override
  String get tutCycleFirstHint =>
      'Weichen 2 Motoren nicht von der erwarteten Zahl ab? Dann geben Sie eine Zahl ein, die deutlich zu niedrig ist. Kollegen, die den Bestand nicht verwalten, sehen nicht, was erwartet wird, und müssen also wirklich zählen.';

  @override
  String get tutCycleSecondTitle => 'Erneut zählen';

  @override
  String get tutCycleSecondBody =>
      'Das weicht zu stark ab, also verlangt TradoCraft eine zweite Zählung. Sie schauen hinter den Karton, und da steht der dritte Motor. Geben Sie bei den Motoren die erwartete Zahl ein, drücken Sie Inventur buchen und bestätigen Sie.';

  @override
  String get tutCycleSecondHint =>
      'Die zweite Zählung gilt. Gibt es noch immer eine Differenz? Dann berichtigt das Buchen den Bestand.';

  @override
  String get tutCycleAccuracyTitle => 'Wie genau ist der Bestand?';

  @override
  String get tutCycleAccuracyBody =>
      'Gehen Sie zurück zu Inventuren und drücken Sie Bestandsgenauigkeit. Hier sehen Sie, wie viele der gezählten Zeilen richtig waren. Die Motoren gelten als richtig, dank der zweiten Zählung. Unten steht das Förderband, das in Kapitel 20 fehlte. Drücken Sie Weiter.';

  @override
  String get tutCycleDoneTitle => 'Bestand, auf den Sie sich verlassen können';

  @override
  String get tutCycleDoneBody =>
      'Jeden Tag ein wenig zählen, und am häufigsten dort, wo das Geld steckt: So bleibt der Bestand das ganze Jahr richtig. Im nächsten Kapitel ruft ein Lieferant mit schlechten Nachrichten über Waren an, die Sie schon verkauft haben.';

  @override
  String get tutRecallTitle => 'Eine schlechte Charge zurückrufen';

  @override
  String get tutRecallSummary =>
      'Eine Charge ist schlecht: Sperren Sie sie, sehen Sie, welche Kunden sie haben, und erreichen Sie alle.';

  @override
  String get tutRecallGoodsTitle => 'Schlechte Nachrichten über eine Charge';

  @override
  String get tutRecallGoodsBody =>
      'Voltaic ruft an. Die Lichtsensoren der Charge LS-2024-07 fallen aus, wenn sie warm werden. Ein Teil ist schon verkauft. Die Schaltfläche unten legt diese Sensoren in TradoCraft an: 20 kamen herein, 6 gingen an Brightwheel und 4 an Alpha Installaties.';

  @override
  String get tutRecallGoodsHint =>
      'Die Schaltfläche legt das Produkt TUT-SENSOR an, das nach Chargen geführt wird, und lagert eine Charge davon im Lager TUT ein. Eine Charge ist eine Gruppe von Waren, die zusammen hergestellt wurden und eine Nummer teilen. Danach versendet sie zwei Aufträge.';

  @override
  String get tutRecallGoodsAction => 'Sensoren vorbereiten';

  @override
  String get tutRecallOpenTitle => 'Die Charge finden';

  @override
  String get tutRecallOpenBody =>
      'Gehen Sie zu Lager und klicken Sie auf Chargen. Öffnen Sie die Charge LS-2024-07. Sie sehen, dass noch 10 Sensoren da sind.';

  @override
  String get tutRecallOpenHint =>
      'Sie sehen sie nicht? Geben Sie LS-2024 in das Suchfeld ein.';

  @override
  String get tutRecallBlockTitle => 'Zuerst aufhalten';

  @override
  String get tutRecallBlockBody =>
      'Niemand darf die 10 übrigen Sensoren versenden. Klicken Sie auf Sperren, geben Sie Fällt bei Wärme aus als Grund ein, und klicken Sie noch einmal auf Sperren.';

  @override
  String get tutRecallBlockHint =>
      'Eine gesperrte Charge kann nicht reserviert, versendet oder verwendet werden, wo sie auch liegt. Nur ein Lagerverwalter kann sie wieder freigeben.';

  @override
  String get tutRecallTraceTitle => 'Wer hat die anderen?';

  @override
  String get tutRecallTraceBody =>
      'Klicken Sie auf Rückverfolgung. TradoCraft folgt der Charge: was hereinkam, was hinausging, und welche Kunden sie erhielten. Sie sehen Alpha Installaties und Brightwheel. Klicken Sie auf Weiter.';

  @override
  String get tutRecallTraceHint =>
      'Wurden die Sensoren in etwas mit eigener Chargen- oder Seriennummer eingebaut? Dann geht die Spur von dort weiter, bis zu dem, der es hat. Wenn jemand fehlen kann, steht es dabei.';

  @override
  String get tutRecallCallTitle => 'Rufen Sie sie zurück';

  @override
  String get tutRecallCallBody =>
      'Klicken Sie auf dieser Seite auf Zurückrufen. Geben Sie Fällt bei Wärme aus als Grund ein und klicken Sie noch einmal auf Zurückrufen. TradoCraft legt einen Rückruf an, mit beiden Kunden und dem, was jeder erhielt.';

  @override
  String get tutRecallCallHint =>
      'Ein Rückruf bewahrt diese Liste, damit niemand vergessen wird. Eine einzelne Seriennummer rufen Sie auf dieselbe Weise zurück.';

  @override
  String get tutRecallPhoneTitle => 'Alpha am Telefon';

  @override
  String get tutRecallPhoneBody =>
      'Sie rufen Alpha Installaties an, und die 4 Sensoren kommen heute zurück. Klicken Sie auf den Stift neben Alpha Installaties. Geben Sie Angerufen, schickt sie zurück als Bemerkung ein, schalten Sie Erledigt ein, und speichern Sie.';

  @override
  String get tutRecallPhoneHint =>
      'Haben Sie versehentlich Brightwheel gewählt? Klicken Sie auf den Stift neben Brightwheel und schalten Sie Erledigt wieder aus.';

  @override
  String get tutRecallWriteTitle => 'Eine E-Mail an die anderen';

  @override
  String tutRecallWriteBody(String goods) {
    return 'Brightwheel geht nicht ans Telefon. Klicken Sie auf Den Kunden schreiben. Geben Sie als Betreff Please send back your sensors ein. Geben Sie als Nachricht You received: $goods ein und klicken Sie auf Speichern und Vorschau.';
  }

  @override
  String tutRecallWriteHint(String goods) {
    return 'TradoCraft ersetzt $goods durch das, was jeder Kunde erhielt. Sagt die Vorschau, dass etwas fehlt? Brightwheel bekommt den Text in der eigenen Sprache, also wählen Sie diese zuerst bei Sprache.';
  }

  @override
  String get tutRecallSendTitle => 'Erst lesen, dann senden';

  @override
  String get tutRecallSendBody =>
      'Öffnen Sie Brightwheel in der Vorschau: Da stehen die 6 Sensoren, mit Charge und Lieferschein. Alpha steht nicht in der Liste, weil es erledigt ist. Klicken Sie auf Serienmail bestätigen und dann auf Serienmail einreihen.';

  @override
  String get tutRecallSendHint =>
      'Aus dieser Übungsumgebung geht nichts wirklich hinaus. Ein Rückruf geht auch an Kunden, die Serienmails abbestellt haben, denn sie müssen es wissen.';

  @override
  String get tutRecallAnswerTitle => 'Brightwheel antwortet';

  @override
  String get tutRecallAnswerBody =>
      'Auch Brightwheel schickt die Sensoren zurück. Eine gesendete E-Mail sagt das nicht, also tun Sie es. Gehen Sie zurück zum Rückruf, klicken Sie auf den Stift neben Brightwheel, schalten Sie Erledigt ein, und speichern Sie.';

  @override
  String get tutRecallAnswerHint =>
      'Der Rückruf zeigt für jeden Kunden, ob die E-Mail gesendet wurde und was vereinbart ist.';

  @override
  String get tutRecallCloseTitle => 'Alle sind erreicht';

  @override
  String get tutRecallCloseBody =>
      '2 von 2 erledigt. Erst jetzt können Sie auf Rückruf abschließen klicken.';

  @override
  String get tutRecallCloseHint =>
      'Solange ein Kunde wartet, lässt sich der Rückruf nicht abschließen. Steht da, dass die E-Mail an Brightwheel nicht gesendet wurde? Diese Übungsumgebung sendet selbst keine E-Mails, und TradoCraft hält eine wartende E-Mail zurück, wenn der Kunde schon erledigt ist.';

  @override
  String get tutRecallDoneTitle => 'Niemand wurde vergessen';

  @override
  String get tutRecallDoneBody =>
      'Von einem Anruf zu zwei Kunden, die wissen, was zu tun ist, in wenigen Minuten. Als Nächstes: vorausschauen auf das, was Sie verkaufen werden.';

  @override
  String get tutAheadTitle => 'Vorausschauen';

  @override
  String get tutAheadSummary =>
      'Hut: Planung. Noch hat niemand bestellt, aber Sie wissen, dass es kommt. Kaufen und fertigen Sie rechtzeitig, auch wenn der Lieferant geschlossen hat.';

  @override
  String get tutAheadForecastTitle => 'Was werden Sie verkaufen?';

  @override
  String get tutAheadForecastBody =>
      'Brightwheel wächst weiter. Sie erwarten, im übernächsten Monat 20 Förderbänder zu verkaufen. Öffnen Sie Planungsvorschläge, klicken Sie auf Absatzprognosen und dann auf Neue Prognose. Wählen Sie CONV-BELT-1M, nehmen Sie als ersten Zeitraum den übernächsten Monat, geben Sie 20 ein und speichern Sie.';

  @override
  String get tutAheadForecastHint =>
      'Eine Prognose ist, was Sie erwarten, kein Auftrag. Haben Sie einen anderen Monat oder eine andere Menge gewählt? Entfernen Sie die Prognose mit dem Papierkorb und fügen Sie eine neue hinzu.';

  @override
  String get tutAheadRunTitle => 'TradoCraft rechnen lassen';

  @override
  String get tutAheadRunBody =>
      'Gehen Sie zurück zu den Planungsvorschlägen und klicken Sie auf Planung ausführen. TradoCraft rechnet jetzt auch mit, was Sie zu verkaufen erwarten.';

  @override
  String get tutAheadRunHint =>
      'Die Planung schaut 90 Tage voraus, und der Monat Ihrer Prognose liegt darin.';

  @override
  String get tutAheadReadTitle => 'Bevor jemand bestellt';

  @override
  String get tutAheadReadBody =>
      '20 Förderbänder fertigen, dazu 20 Motoren und 18 Umrichter kaufen: 2 Umrichter liegen noch auf Lager. Aber sehen Sie sich die Motoren an. Bestelltag und Bedarfstag sind derselbe, denn TradoCraft weiß noch nicht, wer sie liefert. Klicken Sie auf Weiter.';

  @override
  String get tutAheadReadHint =>
      'Sehen Sie andere Mengen? Dann haben Sie etwas mehr gefertigt, gekauft oder verbraucht als in der Geschichte. Das ist in Ordnung.';

  @override
  String get tutAheadSupplierTitle => 'Wer liefert die Motoren?';

  @override
  String get tutAheadSupplierBody =>
      'Sie kaufen die Motoren bei Voltaic. Öffnen Sie Einkauf, dann Lieferanten, und wählen Sie Voltaic Drives Ltd.';

  @override
  String get tutAheadSupplierHint =>
      'Zwei Lieferanten verkaufen diesen Motor. Voltaic ist günstiger, und Ironbridge ist schneller.';

  @override
  String get tutAheadPreferredTitle => 'Immer Voltaic';

  @override
  String get tutAheadPreferredBody =>
      'Klicken Sie in der Preisliste auf den Stift neben MOT-3P-055. Die Lieferzeit beträgt 14 Tage. Schalten Sie Bevorzugter Lieferant ein und speichern Sie.';

  @override
  String get tutAheadPreferredHint =>
      'Ein Produkt hat einen bevorzugten Lieferanten. Die Planung übernimmt von dort die Lieferzeit und den Preis und fragt nicht mehr, bei wem Sie kaufen.';

  @override
  String get tutAheadAgainTitle => 'Noch einmal rechnen';

  @override
  String get tutAheadAgainBody =>
      'Gehen Sie zurück zu den Planungsvorschlägen und klicken Sie noch einmal auf Planung ausführen. Achten Sie auf das Datum in der Zeile der Motoren.';

  @override
  String get tutAheadAgainHint =>
      'Die Lieferzeit zählt die Tage, an denen der Lieferant arbeitet. 14 Tage sind also fast drei Wochen.';

  @override
  String get tutAheadClosedTitle => 'Voltaic schließt eine Woche';

  @override
  String get tutAheadClosedBody =>
      'Die Motoren sind jetzt etwa drei Wochen früher zu bestellen. Aber Voltaic schreibt, dass in diesem Monat vom 10. bis zum 16. geschlossen ist. Öffnen Sie Voltaic, klicken Sie auf Schließzeit hinzufügen, wählen Sie diese Tage im Monat vor Ihrer Prognose, und speichern Sie.';

  @override
  String get tutAheadClosedHint =>
      'Haben Sie andere Tage gespeichert? Entfernen Sie die Schließzeit mit dem Papierkorb und fügen Sie sie neu hinzu.';

  @override
  String get tutAheadEarlierTitle => 'Um die geschlossene Woche herum';

  @override
  String get tutAheadEarlierBody =>
      'Führen Sie die Planung noch einmal aus. Eine geschlossene Woche zählt nicht mit, also müssen die Motoren eine Woche früher bestellt werden.';

  @override
  String get tutAheadEarlierHint =>
      'Beim Lieferanten können Sie auch die Tage wählen, an denen er Bestellungen annimmt. Die Planung schlägt nie vor, an einem anderen Tag zu bestellen.';

  @override
  String get tutAheadOrderTitle => 'Der erste echte Auftrag';

  @override
  String get tutAheadOrderBody =>
      'Die Motoren sind eine Woche nach vorne gerückt, und Sie wissen es rechtzeitig. Und da ist Brightwheel schon, mit einem Auftrag über 5 Förderbänder im Monat Ihrer Prognose. Die Schaltfläche unten legt ihn in TradoCraft an.';

  @override
  String get tutAheadOrderHint =>
      'Die Schaltfläche erstellt ein Angebot, macht daraus einen Auftrag und bestätigt ihn. Die Förderbänder müssen am 10. dieses Monats da sein.';

  @override
  String get tutAheadOrderAction => 'Auftrag annehmen';

  @override
  String get tutAheadSoldTitle => 'Nichts zählt doppelt';

  @override
  String get tutAheadSoldBody =>
      'Öffnen Sie die Absatzprognosen noch einmal. Bestellt: 5, noch erwartet: 15. Der Auftrag verbraucht einen Teil der Prognose, also fertigen Sie weiterhin 20 und nicht 25. Klicken Sie auf Weiter.';

  @override
  String get tutAheadSoldHint =>
      'Ein Auftrag zählt für den Zeitraum, in dem er geliefert werden muss.';

  @override
  String get tutAheadAutomaticTitle => 'Jeden Morgen von selbst';

  @override
  String get tutAheadAutomaticBody =>
      'Öffnen Sie Planungsvorschläge und klicken Sie auf Automatische Planung. Schalten Sie Automatisch planen ein und speichern Sie. Ab jetzt rechnet TradoCraft an jedem Arbeitstag, bevor Sie kommen.';

  @override
  String get tutAheadAutomaticHint =>
      'Die Seite zeigt, wann es das nächste Mal so weit ist. In dieser Übungsumgebung passiert dann vielleicht nichts, weil das Programm dafür hier meistens nicht läuft.';

  @override
  String get tutAheadDoneTitle => 'Sie sind voraus';

  @override
  String get tutAheadDoneBody =>
      'Was Sie erwarten, was bestellt ist und wann ein Lieferant geschlossen hat: TradoCraft berücksichtigt alles, und Sie entscheiden. Als Nächstes: Wer baut das alles, und was kostet diese Arbeit?';

  @override
  String get tutBenchesTitle => 'Werkbänke und Arbeitsschritte';

  @override
  String get tutBenchesSummary =>
      'Hut: Fertigungsplaner. Sagen Sie TradoCraft, wo ein Förderband gebaut wird, in welchen Schritten und wie lange das dauert. Dann wissen Sie, was die Arbeit kostet.';

  @override
  String get tutBenchesNeedsTitle => 'Zuerst Kapitel 1';

  @override
  String get tutBenchesNeedsBody =>
      'Dieses Kapitel braucht das Förderband CONV-BELT-1M mit seiner Stückliste und hat es nicht gefunden. Schließen Sie zuerst Kapitel 1 (Förderbänder & Motoren) ab.';

  @override
  String get tutBenchesFirstTitle => 'Die erste Werkbank';

  @override
  String get tutBenchesFirstBody =>
      'Die Teile eines Förderbands kosten Geld, aber die Arbeit auch. Öffnen Sie Produktion, dann Arbeitsplätze, und drücken Sie Arbeitsplatz hinzufügen. Code BENCH-1, Name Montagebank 1, Kosten pro Stunde 45. Speichern Sie.';

  @override
  String get tutBenchesFirstHint =>
      'Ein Arbeitsplatz ist ein Ort, an dem gearbeitet wird: eine Werkbank, eine Maschine oder ein Team. Haben Sie einen anderen Code oder andere Kosten gespeichert? Korrigieren Sie das mit dem Stift.';

  @override
  String get tutBenchesSecondTitle => 'Und eine zweite';

  @override
  String get tutBenchesSecondBody =>
      'In der Werkstatt stehen zwei Werkbänke. Fügen Sie die andere genauso hinzu: Code BENCH-2, Name Montagebank 2, Kosten pro Stunde 45.';

  @override
  String get tutBenchesSecondHint =>
      'Ohne eigene Zeiten arbeitet eine Werkbank von Montag bis Freitag, acht Stunden am Tag. Mit der Uhr in der Zeile ändern Sie das.';

  @override
  String get tutBenchesRevisionTitle => 'Eine neue Revision';

  @override
  String get tutBenchesRevisionBody =>
      'Öffnen Sie CONV-BELT-1M, gehen Sie zu Stückliste und drücken Sie Neue Revision. Sie beginnt mit demselben Motor und demselben Umrichter.';

  @override
  String get tutBenchesRevisionHint =>
      'Eine Revision, die in Gebrauch ist, lässt sich nicht ändern. So zeigt ein Auftrag immer, wie er wirklich gebaut wurde. Sie arbeiten deshalb in einem Entwurf.';

  @override
  String get tutBenchesStepsTitle => 'Wie baut man eines?';

  @override
  String get tutBenchesStepsBody =>
      'Drücken Sie unter Arbeitsplan zweimal Arbeitsgang hinzufügen. Zuerst Montieren: Rüsten 60, Laufzeit pro Einheit 60. Dann Probelauf: Rüsten 0, Laufzeit pro Einheit 15. Beide auf BENCH-1. Drücken Sie Entwurf speichern.';

  @override
  String get tutBenchesStepsHint =>
      'Rüsten ist die Zeit, um die Werkbank vorzubereiten, einmal pro Auftrag. Laufzeit pro Einheit ist die Zeit für jedes Förderband. Der Schritt ist fertig, wenn diese Zahlen und die Werkbank stimmen.';

  @override
  String get tutBenchesActivateTitle => 'Von jetzt an';

  @override
  String get tutBenchesActivateBody =>
      'Drücken Sie Aktivieren. Jeder neue Fertigungsauftrag für dieses Förderband bekommt diese zwei Schritte.';

  @override
  String get tutBenchesActivateHint =>
      'Aufträge, die schon freigegeben waren, behalten die Revision, mit der sie begonnen haben.';

  @override
  String get tutBenchesCostTitle => 'Was kostet die Arbeit?';

  @override
  String get tutBenchesCostBody =>
      'Drücken Sie Kostenzusammenstellung. Die Arbeit für ein Förderband kostet 101,25 Euro. Geben Sie jetzt 10 als Menge ein und drücken Sie Berechnen: nur noch 60,75 Euro Arbeit pro Stück, denn Sie rüsten die Werkbank nur einmal. Schließen Sie das Fenster und drücken Sie Weiter.';

  @override
  String get tutBenchesCostHint =>
      'Der Motor und der Umrichter zählen erst mit, wenn sie Standardkosten haben. Sonst steht das Material auf 0, und die Liste unten sagt es.';

  @override
  String get tutBenchesBuildTitle => 'Bauen Sie eines';

  @override
  String get tutBenchesBuildBody =>
      'Öffnen Sie Produktion und drücken Sie Auf Lager fertigen. Wählen Sie CONV-BELT-1M, lassen Sie die Menge auf 1 und geben Sie frei.';

  @override
  String get tutBenchesBuildHint =>
      'Dieses Kapitel rechnet mit einem Förderband. Haben Sie eine andere Menge freigegeben? Dann geben Sie noch einen Auftrag frei, für 1.';

  @override
  String get tutBenchesStartTitle => 'Starten Sie den ersten Schritt';

  @override
  String get tutBenchesStartBody =>
      'Der Auftrag zeigt jetzt zwei Arbeitsgänge, jeweils mit Werkbank, Minuten und Tag. Drücken Sie die Starttaste bei Montieren.';

  @override
  String get tutBenchesStartHint =>
      'Der erste Schritt, der beginnt, startet auch den Auftrag.';

  @override
  String get tutBenchesFinishTitle => 'Es hat länger gedauert';

  @override
  String get tutBenchesFinishBody =>
      'Zwei Stunden waren geplant, aber eine Schraube saß fest. Drücken Sie das Häkchen bei Montieren, ändern Sie die Minuten auf 150 und schließen Sie den Schritt ab.';

  @override
  String get tutBenchesFinishHint =>
      'Haben Sie ihn mit anderen Minuten abgeschlossen? Drücken Sie den Pfeil, um den Schritt wieder zu öffnen, und schließen Sie ihn noch einmal ab.';

  @override
  String get tutBenchesCompareTitle => 'Geplant und tatsächlich';

  @override
  String get tutBenchesCompareBody =>
      'Sehen Sie bei Kosten nach, weiter unten auf der Seite. Geplant: 101,25 Euro Arbeit für das ganze Förderband. Tatsächlich: schon 112,50, und der Probelauf kommt noch. Drücken Sie Weiter.';

  @override
  String get tutBenchesCompareHint =>
      'Ein Schritt, der länger dauert, sagt wenig. Passiert es immer wieder, ist die Zeit im Arbeitsplan zu kurz und Ihr Preis damit zu niedrig.';

  @override
  String get tutBenchesDoneTitle => 'Jetzt zählt auch die Arbeit';

  @override
  String get tutBenchesDoneBody =>
      'Die Werkbänke, die Schritte und die Minuten: TradoCraft weiß jetzt, was es braucht, um ein Förderband zu bauen. Als Nächstes: Was tun Sie, wenn eine Werkbank zu viel Arbeit hat?';

  @override
  String get tutFullBenchTitle => 'Eine volle Werkbank';

  @override
  String get tutFullBenchSummary =>
      'Hut: Fertigungsplaner. Eine Werkbank bekommt mehr Arbeit, als an einem Tag möglich ist. Finden Sie Platz auf der anderen, und entscheiden Sie, was zuerst gemacht wird.';

  @override
  String get tutFullBenchNeedsTitle => 'Zuerst Kapitel 39';

  @override
  String get tutFullBenchNeedsBody =>
      'Dieses Kapitel braucht die Werkbänke BENCH-1 und BENCH-2, beide aktiv und in derselben Abteilung, und hat sie nicht gefunden. Schließen Sie zuerst Kapitel 39 (Werkbänke und Arbeitsschritte) ab, oder korrigieren Sie die Werkbänke mit dem Stift unter Arbeitsplätze.';

  @override
  String get tutFullBenchRoutingTitle => 'Zuerst Kapitel 39';

  @override
  String get tutFullBenchRoutingBody =>
      'Das Förderband CONV-BELT-1M hat nicht die zwei Arbeitsschritte aus Kapitel 39 auf BENCH-1: Montieren (Rüsten 60, Laufzeit pro Einheit 60) und Probelauf (Rüsten 0, Laufzeit pro Einheit 15). Legen Sie eine neue Revision mit diesen Schritten an und aktivieren Sie sie.';

  @override
  String get tutFullBenchOrdersTitle => 'Zwei Aufträge für einen Montag';

  @override
  String get tutFullBenchOrdersBody =>
      'Zwei Kunden wollen in derselben Woche Förderbänder. Drücken Sie den Knopf unten: Er gibt einen Auftrag für 5 Förderbänder frei und einen für 2, beide ab dem ersten freien Montag.';

  @override
  String get tutFullBenchOrdersHint =>
      'TradoCraft plant die Schritte auf der Werkbank aus der Stückliste. Es verschiebt nicht selbst Arbeit, wenn ein Tag zu voll wird: Das entscheiden Sie.';

  @override
  String get tutFullBenchOrdersAction => 'Die zwei Aufträge freigeben';

  @override
  String get tutFullBenchNoFreeDay =>
      'In den nächsten acht Wochen gibt es keinen Montag, an dem beide Werkbänke 8 Stunden frei sind. Es wurde nichts freigegeben. Prüfen Sie unter Produktion › Arbeitsplätze, ob BENCH-1 und BENCH-2 montags 8 Stunden mit einer Kapazität von 1 geöffnet sind, oder schließen Sie erst die dort geplante Arbeit ab.';

  @override
  String get tutFullBenchOpenTitle => 'Öffnen Sie die Planung';

  @override
  String get tutFullBenchOpenBody =>
      'Öffnen Sie Produktion, dann Kapazität, dann Arbeitsplatzplanung. Drücken Sie den Pfeil nach rechts, bis Sie die Woche dieses Montags sehen.';

  @override
  String get tutFullBenchOpenHint =>
      'Dorthin gehen öffnet sofort die richtige Woche.';

  @override
  String get tutFullBenchFullTitle => 'Zu viel für einen Tag';

  @override
  String get tutFullBenchFullBody =>
      'Hinter den Blöcken von BENCH-1 ist der Montag rot: zu viel Arbeit. Die zwei Aufträge brauchen dort zusammen 645 Minuten, und ein Tag hat 480. BENCH-2 hat nichts zu tun. Sehen Sie sich die vier Blöcke an und drücken Sie Weiter.';

  @override
  String get tutFullBenchFullHint =>
      'Der Prozentsatz neben einer Werkbank gilt für die ganze Woche. Er kann also niedrig sein, während ein Tag zu voll ist.';

  @override
  String get tutFullBenchMoveTitle => 'Suchen Sie einen freien Platz';

  @override
  String get tutFullBenchMoveBody =>
      'Drücken Sie die nummerierte Liste neben BENCH-1. Suchen Sie das Montieren von 3 Stunden und drücken Sie die Lupe daneben. Drücken Sie Nicht vor und wählen Sie diesen Montag. BENCH-2 ist am selben Tag frei, BENCH-1 erst später: Drücken Sie bei BENCH-2 Hierher verschieben.';

  @override
  String get tutFullBenchMoveHint =>
      'Sie können den Block in der Planung auch in die Zeile von BENCH-2 ziehen. Wenn das ein Problem gibt, sagt TradoCraft es, bevor Sie loslassen.';

  @override
  String get tutFullBenchQueueTitle => 'Was kommt zuerst?';

  @override
  String get tutFullBenchQueueBody =>
      'Der Montag passt wieder in einen Tag. Die 2 Förderbänder sind um 11 Uhr auf BENCH-2 fertig, während BENCH-1 noch beschäftigt ist, testen Sie sie also zuerst. Ziehen Sie in der Liste von BENCH-1 den Probelauf von 30 Minuten über den von 75 Minuten. Drücken Sie dann Schließen.';

  @override
  String get tutFullBenchQueueHint =>
      'Liste geschlossen? Drücken Sie noch einmal die nummerierte Liste neben BENCH-1. Ein Probelauf kann nicht vor der Montage desselben Auftrags auf derselben Werkbank kommen: Das lehnt TradoCraft ab.';

  @override
  String get tutFullBenchDoneTitle => 'Der Tag passt';

  @override
  String get tutFullBenchDoneBody =>
      'Keine Werkbank ist zu voll, und alle wissen, was zuerst kommt. Als Nächstes: Was passiert, bevor ein Kunde ein Angebot verlangt?';

  @override
  String get tutFullBenchDoneHint =>
      'Arbeit, die vor dieser Woche hätte fertig sein sollen, steht rechts neben der Planung unter Verspätete Arbeitsgänge. Vielleicht sehen Sie dort den Probelauf aus Kapitel 39.';

  @override
  String get tutChancesTitle => 'Werden sie kaufen?';

  @override
  String get tutChancesSummary =>
      'Hut: Verkäufer. Brightwheel will vielleicht eine zweite Halle voller Förderbänder, aber nichts ist sicher. Verfolgen Sie die Chance, bis sie Ja sagen.';

  @override
  String get tutChancesNeedsTitle => 'Zuerst frühere Kapitel';

  @override
  String get tutChancesNeedsBody =>
      'Dieses Kapitel braucht den Kunden Brightwheel Logistics BV (Kapitel 10) und das Förderband CONV-BELT-1M (Kapitel 1) und hat nicht beide gefunden. Schließen Sie zuerst diese Kapitel ab.';

  @override
  String get tutChancesOpenTitle => 'Verkäufe, die vielleicht kommen';

  @override
  String get tutChancesOpenBody =>
      'Ein Verkauf beginnt lange vor dem Angebot. Einen möglichen Verkauf nennt TradoCraft eine Verkaufschance. Öffnen Sie Verkaufschancen und wählen Sie oben rechts Board.';

  @override
  String get tutChancesAddTitle => 'Eine zweite Halle';

  @override
  String get tutChancesAddBody =>
      'Brightwheel denkt über eine zweite Halle nach. Drücken Sie das + der Spalte „Lead“. Titel: Förderbänder für die zweite Halle. Kunde: Brightwheel Logistics BV. Erwarteter Wert: 29000. Lassen Sie den Rest und drücken Sie Speichern.';

  @override
  String get tutChancesAddHint =>
      'Ein Lead hat eine Chance von 10 %. Diese 29.000 Euro zählen also mit 2.900 im gewichteten Betrag über der Spalte: was Sie wirklich erwarten können.';

  @override
  String get tutChancesCallTitle => 'Anrufen nicht vergessen';

  @override
  String get tutChancesCallBody =>
      'Öffnen Sie die neue Karte. Die Aktivitäten stehen ganz unten: Bedienelement zeigen bringt Sie hin. Drücken Sie Aktivität planen. Wählen Sie Anruf, mit der Zusammenfassung: Wie viele Förderbänder brauchen sie? Das Datum steht schon auf morgen. Drücken Sie Aktivität planen.';

  @override
  String get tutChancesCallHint =>
      'Alle, die diese Verkaufschance sehen dürfen, sehen auch den Anruf. Sie können ihn auch jemand anderem geben.';

  @override
  String get tutChancesCalledTitle => 'Sie haben angerufen';

  @override
  String get tutChancesCalledBody =>
      'Einen Tag später haben Sie angerufen. Drücken Sie das Häkchen neben der Aktivität. Schreiben Sie, was daraus geworden ist, zum Beispiel: Zwanzig, in zwei Monaten. Drücken Sie dann Erledigt.';

  @override
  String get tutChancesCalledHint =>
      'Die Notiz bleibt im Verlauf dieser Verkaufschance. Wer sie übernimmt, liest, was gesagt wurde.';

  @override
  String get tutChancesQualifyTitle => 'Sie meinen es ernst';

  @override
  String get tutChancesQualifyBody =>
      'Zwanzig Förderbänder: Das ist ein echter Plan. Gehen Sie zurück zum Board. Halten Sie die Karte kurz fest und ziehen Sie sie in die Spalte „qualifiziert“.';

  @override
  String get tutChancesQualifyHint =>
      'Keine Maus? Nehmen Sie die drei Punkte auf der Karte. Die Chance ist jetzt 25 %. Mit Bearbeiten in der Verkaufschance können Sie einen anderen Prozentsatz eintragen.';

  @override
  String get tutChancesQuoteTitle => 'Jetzt ein Angebot';

  @override
  String get tutChancesQuoteBody =>
      'Öffnen Sie die Karte wieder und drücken Sie ganz oben Neues Angebot. Der Kunde ist schon eingetragen. Fügen Sie 20 CONV-BELT-1M hinzu und drücken Sie Entwurf speichern.';

  @override
  String get tutChancesQuoteHint =>
      'Beginnen Sie das Angebot hier, nicht unter Angebote: Dann gehört es zu dieser Verkaufschance.';

  @override
  String get tutChancesProposalTitle => 'Von selbst verschoben';

  @override
  String get tutChancesProposalBody =>
      'Gehen Sie zurück zum Board. Die Karte steht jetzt in „Angebot“, und Sie haben sie nicht verschoben: Das war das Angebot. Die Chance ist 50 %, also zählt sie mit 14.500 Euro. Drücken Sie Weiter.';

  @override
  String get tutChancesProposalHint =>
      'Die nächste Spalte, „Verhandlung“, ist für den Fall, dass Sie noch über den Preis sprechen. Sie dürfen Spalten überspringen.';

  @override
  String get tutChancesLostTitle => 'Nicht jede Chance klappt';

  @override
  String get tutChancesLostBody =>
      'Bêta Industrie hat seine Pumpen woanders gekauft. Verschieben Sie die Karte Pump retrofit nach „verloren“. TradoCraft fragt nach dem Grund, zum Beispiel: Wählte einen günstigeren Lieferanten.';

  @override
  String get tutChancesLostHint =>
      '„Verloren“ ist die letzte Spalte: Schieben Sie das Board nach rechts, oder nehmen Sie die drei Punkte auf der Karte. Sie sehen Pump retrofit nicht? Nehmen Sie eine andere Karte, aber nicht die von Brightwheel.';

  @override
  String get tutChancesAcceptTitle => 'Sie sagen Ja';

  @override
  String get tutChancesAcceptBody =>
      'Öffnen Sie das Angebot für Brightwheel. Drücken Sie Als versendet markieren. Eine Woche später sind sie einverstanden: Drücken Sie Angenommen.';

  @override
  String get tutChancesAcceptHint =>
      'In Auftrag umwandeln tut dasselbe und legt auch den Auftrag an. Wir hören beim Ja auf: Kapitel 12 und 15 haben gezeigt, was danach kommt.';

  @override
  String get tutChancesDoneTitle => 'Gewonnen!';

  @override
  String get tutChancesDoneBody =>
      'Sehen Sie auf das Board: Die Karte steht in „gewonnen“, wieder von selbst. Als Nächstes: Wer sind Ihre besten Kunden?';

  @override
  String get tutChancesDoneHint =>
      'Gewonnene und verlorene Verkaufschancen bleiben auf dem Board. Die Gründe der verlorenen zeigen, was Sie nächstes Mal besser machen können.';

  @override
  String get tutReportTitle => 'Wer kauft am meisten?';

  @override
  String get tutReportSummary =>
      'Hut: Geschäftsleitung. Sie haben eine Frage, und keine fertige Seite beantwortet sie. Erstellen Sie Ihren eigenen Bericht und erhalten Sie ihn jeden Montag per E-Mail.';

  @override
  String get tutReportNeedsTitle => 'Zuerst frühere Kapitel';

  @override
  String get tutReportNeedsBody =>
      'Dieses Kapitel vergleicht Kunden und braucht daher Aufträge von mindestens zwei Kunden. Schließen Sie zuerst die Kapitel 12 und 21 ab.';

  @override
  String get tutReportOpenTitle => 'Ihre eigene Frage';

  @override
  String get tutReportOpenBody =>
      'Wer sind Ihre besten Kunden? Öffnen Sie Berichte in der Gruppe Auswertung und drücken Sie Neuer Bericht.';

  @override
  String get tutReportCountTitle => 'Wie viele Aufträge pro Kunde?';

  @override
  String get tutReportCountBody =>
      'Wählen Sie bei Bericht über Aufträge. Drücken Sie Gruppierung hinzufügen und wählen Sie Kunde. Drücken Sie dann Spalte hinzufügen: Anzahl Datensätze ist schon gewählt. Drücken Sie unten Ausführen.';

  @override
  String get tutReportCountHint =>
      'Gruppieren stellt alle Aufträge eines Kunden in eine Zeile. Ohne Gruppierung sehen Sie jeden Auftrag einzeln.';

  @override
  String get tutReportTotalTitle => 'Wie viel Geld?';

  @override
  String get tutReportTotalBody =>
      'Die Anzahl der Aufträge sagt nicht alles. Drücken Sie noch einmal Spalte hinzufügen. Feld: Gesamtbetrag. Zusammenfassung: Summe. Drücken Sie dann Sortierung hinzufügen, wählen Sie Gesamtbetrag (Summe) und schalten Sie Absteigend ein. Drücken Sie Ausführen.';

  @override
  String get tutReportTotalHint =>
      'Absteigend heißt: der höchste Betrag zuerst. Seite vor dem Speichern geschlossen? Dann beginnen Sie den Bericht noch einmal.';

  @override
  String get tutReportChartTitle => 'Auf einen Blick';

  @override
  String get tutReportChartBody =>
      'Wählen Sie bei Diagramm Kreis. Kategorien bleibt Kunde. Wählen Sie bei Werte Gesamtbetrag (Summe). Drücken Sie Ausführen. Brightwheel bringt fast alles ein.';

  @override
  String get tutReportChartHint =>
      'TradoCraft zeichnet die Anteile als Balken, mit dem Prozentsatz daneben. Ein sehr großer Kunde ist schön, aber auch ein Risiko: Was, wenn er geht?';

  @override
  String get tutReportSaveTitle => 'Behalten Sie ihn';

  @override
  String get tutReportSaveBody =>
      'Gehen Sie an den Anfang der Seite. Name: Wer kauft am meisten? Schalten Sie Mit allen im Unternehmen teilen ein. Drücken Sie dann Speichern.';

  @override
  String get tutReportSaveHint =>
      'TradoCraft behält die Frage, nicht die Antwort. Jedes Mal, wenn Sie den Bericht öffnen, wird neu gezählt. Wer keine Aufträge sehen darf, sieht auch diesen Bericht nicht.';

  @override
  String get tutReportPdfTitle => 'Auf Papier';

  @override
  String get tutReportPdfBody =>
      'Das ist Ihr Bericht. Drücken Sie PDF exportieren, um ihn in eine Besprechung mitzunehmen.';

  @override
  String get tutReportPdfHint =>
      'CSV exportieren ergibt eine Datei für eine Tabellenkalkulation wie Excel.';

  @override
  String get tutReportMailTitle => 'Jeden Montag im Postfach';

  @override
  String get tutReportMailBody =>
      'Gehen Sie zurück zu Berichte, drücken Sie Geplante Mails und dann Neuer Zeitplan. Name: Beste Kunden. Bericht: Wer kauft am meisten? Wöchentlich, Montag, 07:00 und PDF sind schon ausgefüllt. Wählen Sie, wer ihn bekommt, zum Beispiel Sie selbst, und drücken Sie Speichern.';

  @override
  String get tutReportMailHint =>
      'Die Datei entsteht am Montagmorgen, mit den Zahlen dieses Augenblicks.';

  @override
  String get tutReportDoneTitle => 'Sie fragen, TradoCraft antwortet';

  @override
  String get tutReportDoneBody =>
      'Sie haben einen Bericht erstellt, ohne jemanden um Hilfe zu bitten, und er kommt jeden Montag zu Ihnen. Am selben Montag füllt sich das Postfach des Kundendienstes. Als Nächstes: Was kommt zuerst?';

  @override
  String get tutReportDoneHint =>
      'Probieren Sie eine andere Frage, zum Beispiel: Wie viele Angebote haben Sie pro Monat erstellt? Wählen Sie Angebote und gruppieren Sie nach Angebotsdatum, Pro Monat.';

  @override
  String get tutUrgentTitle => 'Das Dringendste zuerst';

  @override
  String get tutUrgentSummary =>
      'Hut: Leitung des Kundendienstes. Am Montagmorgen füllt sich das Postfach. Erstellen Sie eine Regel, die die dringende E-Mail von selbst nach oben stellt.';

  @override
  String get tutUrgentNoRule =>
      'Noch sortiert keine Regel diese E-Mails, deshalb wurde nichts gesendet. Gehen Sie zu Automatisierungsregeln und prüfen Sie Ihre Regel: Sie ist eingeschaltet, bei Betreff enthält steht gestoppt, die anderen Bedingungen sind leer, und es gibt drei Aktionen: Priorität dringend, ein Tag und eine E-Mail an den Kunden.';

  @override
  String get tutUrgentNeedsTitle => 'Zuerst Kapitel 10';

  @override
  String get tutUrgentNeedsBody =>
      'Sie testen Ihre Regel am Ticket aus Kapitel 10, und dieses Ticket ist nicht da. Schließen Sie zuerst Kapitel 10 ab.';

  @override
  String get tutUrgentOpenTitle =>
      'Der Kundendienst sortiert seine Post selbst';

  @override
  String get tutUrgentOpenBody =>
      'Ein Kunde mit einem stehenden Förderband darf nicht hinter einer Frage zu den Öffnungszeiten warten. Öffnen Sie Kundendienst in der Gruppe Service. Drücken Sie Helpdesk-Einstellungen, dann Automatisierungsregeln.';

  @override
  String get tutUrgentOpenHint =>
      'Eine Regel tut, was Sie bei jedem neuen Ticket von Hand tun würden, aber sofort, und auch nachts.';

  @override
  String get tutUrgentRuleTitle => 'Wann gilt die Regel?';

  @override
  String get tutUrgentRuleBody =>
      'Drücken Sie Neue Regel. Name: Steht still. Bei Wann ist Ein Ticket wird erstellt schon gewählt. Scrollen Sie zu Betreff enthält und tippen Sie: gestoppt. Lassen Sie das Fenster offen und drücken Sie hier Weiter.';

  @override
  String get tutUrgentRuleHint =>
      'Alle ausgefüllten Bedingungen müssen zutreffen. Lassen Sie die anderen leer. Groß- und Kleinschreibung ist egal.';

  @override
  String get tutUrgentActionsTitle => 'Was soll passieren?';

  @override
  String get tutUrgentActionsBody =>
      'Scrollen Sie nach unten und drücken Sie Aktion hinzufügen. Priorität setzen ist schon gewählt: Wählen Sie daneben dringend. Drücken Sie noch einmal Aktion hinzufügen, wählen Sie Tag hinzufügen und tippen Sie: Störung. Lassen Sie das Fenster offen und drücken Sie hier Weiter.';

  @override
  String get tutUrgentActionsHint =>
      'Eine Regel kann mehrere Dinge tun. Sie geschehen von oben nach unten.';

  @override
  String get tutUrgentMailTitle => 'Sagen Sie es dem Kunden';

  @override
  String tutUrgentMailBody(String code) {
    return 'Drücken Sie noch einmal Aktion hinzufügen und wählen Sie E-Mail senden. Der Kunde ist schon gewählt. Betreff: Wir kümmern uns darum: $code. Nachricht: Wir rufen Sie innerhalb einer Stunde an. Drücken Sie dann Speichern.';
  }

  @override
  String tutUrgentMailHint(String code) {
    return 'TradoCraft ersetzt $code durch die echte Nummer. Sie haben gespeichert, und dieser Schritt bleibt stehen? Drücken Sie den Stift neben Ihrer Regel und prüfen Sie sie: eine Bedingung und drei Aktionen.';
  }

  @override
  String get tutUrgentDryRunTitle => 'Erst ausprobieren';

  @override
  String get tutUrgentDryRunBody =>
      'Drücken Sie An einem Ticket testen. Tippen Sie bei Ticket CONV und wählen Sie das Ticket aus Kapitel 10. Drücken Sie dann Test ausführen. In dieser E-Mail ging es um ein Angebot, also sehen Sie: trifft nicht zu.';

  @override
  String get tutUrgentDryRunHint =>
      'Ein Test ändert nichts und sendet nichts. So sehen Sie ohne Risiko, was eine Regel tun würde.';

  @override
  String get tutUrgentMondayTitle => 'Montagmorgen, 8 Uhr';

  @override
  String get tutUrgentMondayBody =>
      'Ihre Regel ist fertig. Schließen Sie das Testfenster. Drücken Sie die Schaltfläche: Drei Kunden schreiben Ihnen, einer nach dem anderen. Die zweite Nachricht kommt von Maya.';

  @override
  String get tutUrgentMondayHint =>
      'Die Schaltfläche spielt die Kunden. Bei einem echten Postfach kommen E-Mails von selbst an.';

  @override
  String get tutUrgentMondayAction => 'Drei E-Mails eintreffen lassen';

  @override
  String get tutUrgentListTitle => 'Was steht oben?';

  @override
  String tutUrgentListBody(String subject) {
    return 'Öffnen Sie Kundendienst und drücken Sie Alle. $subject steht über den beiden anderen neuen E-Mails, obwohl es nicht zuletzt ankam. Öffnen Sie das Ticket.';
  }

  @override
  String get tutUrgentListHint =>
      'Die Liste zeigt dringende Tickets zuerst. Ohne Ihre Regel stünde die neueste E-Mail oben.';

  @override
  String get tutUrgentReadTitle => 'Sortiert, bevor Sie hinsahen';

  @override
  String get tutUrgentReadBody =>
      'Sehen Sie sich die Eigenschaften an: Die Priorität ist dringend, und der Tag ist da. Bei Erstreaktion haben Sie 1 Stunde, nicht die üblichen 8. Auch die Antwort an Maya ist fertig. Schauen Sie sich um und drücken Sie Weiter.';

  @override
  String get tutUrgentReadHint =>
      'Die Antwort wartet auf den Versand. In diesem Tutorial geht keine E-Mail wirklich hinaus.';

  @override
  String get tutUrgentDoneTitle => 'Der Kundendienst sortiert seine Post';

  @override
  String get tutUrgentDoneBody =>
      'Niemand musste drei E-Mails lesen, um die eine zu finden, die nicht warten konnte. Aber Maya wartet noch auf eine Antwort. Im nächsten Kapitel schreiben Sie sie, ein für alle Mal.';

  @override
  String get tutUrgentDoneHint =>
      'Probieren Sie eine zweite Regel, zum Beispiel: Wenn der Betreff Rechnung enthält, fügen Sie den Tag Buchhaltung hinzu.';

  @override
  String get tutOnceTitle => 'Einmal schreiben';

  @override
  String get tutOnceSummary =>
      'Hut: Mitarbeiter im Kundendienst. Maya wartet noch auf eine Antwort. Schreiben Sie sie einmal auf, und der Kundendienst bietet sie beim nächsten Kunden wieder an, in dessen Sprache.';

  @override
  String get tutOnceNoArticle =>
      'Noch kein Artikel passt, also wurde nichts gesendet. Öffnen Sie Wissensdatenbank und prüfen Sie Ihren Artikel: Er handelt von einem Förderband, in zwei Sprachen, die Zielgruppe ist Kundenportal, und er ist veröffentlicht.';

  @override
  String get tutOnceNeedsTitle => 'Zuerst Kapitel 43';

  @override
  String get tutOnceNeedsBody =>
      'Mayas E-Mail über das stehende Förderband stammt aus Kapitel 43, und sie ist nicht da. Schließen Sie zuerst Kapitel 43 ab.';

  @override
  String get tutOnceLanguagesTitle => 'Zwei Sprachen';

  @override
  String get tutOnceLanguagesBody =>
      'Sie schreiben einen Artikel auf Deutsch und auf Englisch, und Ihr Unternehmen verwendet nicht beide. Öffnen Sie Verwaltung, Reiter Unternehmen. Drücken Sie bei Inhaltssprachen auf Sprache hinzufügen, wählen Sie die fehlende Sprache und drücken Sie Speichern.';

  @override
  String get tutOnceLanguagesHint =>
      'Nach dem Speichern geht dieser Schritt von selbst weiter.';

  @override
  String get tutOnceOpenTitle => 'Maya wartet noch';

  @override
  String get tutOnceOpenBody =>
      'Mayas Förderband steht still, und die Antwort sind drei einfache Prüfungen. Andere werden dasselbe fragen, also schreiben Sie es einmal auf. Öffnen Sie Wissensdatenbank in der Gruppe Service und drücken Sie Neuer Artikel.';

  @override
  String get tutOnceOpenHint =>
      'Ein Artikel ist eine Antwort, die der ganze Kundendienst findet.';

  @override
  String get tutOnceWriteTitle => 'Schreiben Sie die Antwort';

  @override
  String get tutOnceWriteBody =>
      'Zielgruppe: Kundenportal. Titel: Mein Förderband steht still. Text: Lösen Sie den roten Knopf. Entfernen Sie, was klemmt. Schalten Sie es aus und wieder ein. Drücken Sie dann Speichern.';

  @override
  String get tutOnceWriteHint =>
      'Lassen Sie den Rest leer. Sie haben gespeichert, und dieser Schritt bleibt stehen? Das Wort Förderband muss im Titel stehen, und die Zielgruppe darf nicht Intern sein.';

  @override
  String get tutOnceTranslateTitle => 'Eine zweite Sprache hinzufügen';

  @override
  String get tutOnceTranslateBody =>
      'Über dem Titel gibt es für jede Sprache einen Reiter. Drücken Sie English. Title: My conveyor has stopped. Text: Release the red button. Remove what is stuck. Switch it off and on again. Drücken Sie dann Speichern.';

  @override
  String get tutOnceTranslateHint =>
      'Es ist immer noch ein Artikel, jetzt in zwei Sprachen.';

  @override
  String get tutOncePublishTitle => 'Veröffentlichen';

  @override
  String get tutOncePublishBody =>
      'Ihr Artikel ist noch ein Entwurf, also bietet der Kundendienst ihn noch nicht an. Drücken Sie Veröffentlichen.';

  @override
  String get tutOncePublishHint =>
      'Sie können ihn später noch ändern. TradoCraft bewahrt die früheren Versionen auf.';

  @override
  String get tutOnceInsertTitle => 'Für Sie gefunden';

  @override
  String tutOnceInsertBody(String subject) {
    return 'Öffnen Sie Mayas Ticket: $subject. Ihr Artikel steht jetzt unter den Nachrichten bei Vorgeschlagene Artikel. Drücken Sie Text einfügen.';
  }

  @override
  String get tutOnceInsertHint =>
      'TradoCraft vergleicht die Wörter der E-Mail mit Ihren Artikeln. Ihrer ist nicht dabei? Drücken Sie Artikel einfügen und wählen Sie ihn selbst.';

  @override
  String get tutOnceSendTitle => 'Die Antwort senden';

  @override
  String get tutOnceSendBody =>
      'Die drei Prüfungen stehen in Ihrer Antwort, ohne dass Sie sie noch einmal tippen mussten. Hat Ihr Unternehmen eine Portaladresse, führt ein Link darunter zum Artikel im Kundenportal. Ändern Sie, was Sie möchten, und drücken Sie Senden.';

  @override
  String get tutOnceSendHint =>
      'In diesem Tutorial funktioniert der Link nicht, und keine E-Mail geht wirklich hinaus.';

  @override
  String get tutOnceNextTitle => 'Der nächste Kunde';

  @override
  String get tutOnceNextBody =>
      'Eine Woche später hat Robin Claes dasselbe Problem und schreibt in einer anderen Sprache. Drücken Sie die Schaltfläche.';

  @override
  String get tutOnceNextHint =>
      'Die Schaltfläche spielt den Kunden. Bei einem echten Postfach kommen E-Mails von selbst an.';

  @override
  String get tutOnceNextAction => 'Die E-Mail eintreffen lassen';

  @override
  String get tutOnceFindTitle => 'Zurück zum Kundendienst';

  @override
  String tutOnceFindBody(String subject) {
    return 'Öffnen Sie Kundendienst und drücken Sie Alle. Es gibt ein neues Ticket: $subject. Öffnen Sie es.';
  }

  @override
  String get tutOnceFindHint =>
      'Es steht nicht in der Liste? Drücken Sie Dorthin gehen.';

  @override
  String get tutOnceAgainTitle => 'Gleiche Antwort, andere Sprache';

  @override
  String get tutOnceAgainBody =>
      'Ihr Artikel wird wieder vorgeschlagen, jetzt in der Sprache dieses Kunden. Drücken Sie Text einfügen und sehen Sie sich die Antwort an.';

  @override
  String get tutOnceAgainHint =>
      'TradoCraft erkennt die Sprache der E-Mail. Gibt es keinen Text in dieser Sprache, erhalten Sie den englischen, oder einen anderen, wenn es keinen englischen gibt.';

  @override
  String get tutOnceDoneTitle => 'Einmal geschrieben, immer genutzt';

  @override
  String get tutOnceDoneBody =>
      'Zwei Kunden, zwei Sprachen, ein Artikel. Den Kunden ist geholfen. Aber haben auch alle bezahlt? Das sehen Sie im nächsten Kapitel.';

  @override
  String get tutOnceDoneHint =>
      'Schreiben Sie einen zweiten Artikel, zum Beispiel über Ihre Öffnungszeiten. In Kapitel 43 fragte Tom nach dem Samstag.';

  @override
  String get tutLateTitle => 'Wer muss noch zahlen?';

  @override
  String get tutLateSummary =>
      'Hut: Buchhaltung. Zwei Kunden sind im Verzug. Sehen Sie, wer, schicken Sie eine freundliche Erinnerung, und buchen Sie, was sie zahlen.';

  @override
  String get tutLateNeedsTitle => 'Zuerst Kapitel 17';

  @override
  String get tutLateNeedsBody =>
      'Dieses Kapitel braucht ein Bankkonto in Euro, um eine Zahlung zu empfangen, und es gibt noch keines. Schließen Sie zuerst Kapitel 17 ab.';

  @override
  String get tutLateOldTitle => 'Alte Rechnungen kommen mit';

  @override
  String get tutLateOldBody =>
      'Eine Rechnung zu senden heißt noch nicht, bezahlt zu werden. Als Sie mit TradoCraft begannen, waren zwei Rechnungen aus Ihrem alten Programm noch offen. Drücken Sie die Schaltfläche, um sie in die Bücher zu übernehmen.';

  @override
  String get tutLateOldHint =>
      'In einem echten Unternehmen erfassen Sie diese einmal, als Eröffnungssalden.';

  @override
  String get tutLateOldAction => 'Alte Rechnungen erfassen';

  @override
  String get tutLateAgedTitle => 'Wer schuldet Ihnen Geld?';

  @override
  String get tutLateAgedBody =>
      'Öffnen Sie Buchhaltung unter Backoffice, und wählen Sie Altersstruktur.';

  @override
  String get tutLateAgedHint =>
      'Ist die Liste schon offen, ohne Bêta? Wählen Sie einen anderen Reiter, und dann wieder Altersstruktur.';

  @override
  String get tutLateReadTitle => 'Weiter rechts ist später';

  @override
  String get tutLateReadBody =>
      'Bêta ist mit 1.240 Euro 45 Tage im Verzug. Alpha ist mit 310 Euro 5 Tage im Verzug. Jede Spalte weiter rechts ist einen Monat später. Beginnen Sie also mit Bêta.';

  @override
  String get tutLateReadHint =>
      'Steht bei Brightwheel ein Minus? Das sind die 200 Euro der Gutschrift aus Kapitel 29. Diesmal schulden Sie ihnen Geld.';

  @override
  String get tutLatePdfTitle => 'Alles auf einer Seite';

  @override
  String get tutLatePdfBody =>
      'Klicken Sie auf Bêta. Sie sehen, was noch offen ist. Drücken Sie dann Übersicht als PDF, und sehen Sie sich die Seite an, die Ihr Kunde bekommt.';

  @override
  String get tutLatePdfHint =>
      'Sie ist auf Französisch, der Sprache von Bêta, mit den Tagen im Verzug und Ihrem Bankkonto. Das erste Datum ist der Tag, an dem Sie die Rechnung in TradoCraft übernommen haben.';

  @override
  String get tutLateMailTitle => 'Schicken Sie eine Erinnerung';

  @override
  String get tutLateMailBody =>
      'Drücken Sie Übersicht mailen. Die Adresse von Bêta steht schon da. Drücken Sie Senden.';

  @override
  String get tutLateMailHint =>
      'In diesem Tutorial geht keine echte E-Mail hinaus.';

  @override
  String get tutLatePaysTitle => 'Bêta zahlt einen Teil';

  @override
  String get tutLatePaysBody =>
      'Schließen Sie das Fenster. Ein paar Tage später gehen 500 Euro bei Ihrer Bank ein. Drücken Sie die Schaltfläche, um den Kontoauszug zu bekommen.';

  @override
  String get tutLatePaysHint =>
      'Die Schaltfläche spielt die Bank. Normalerweise drücken Sie Auszug importieren.';

  @override
  String get tutLatePaysAction => 'Zahlung empfangen';

  @override
  String get tutLateBookTitle => 'Prüfen und bestätigen';

  @override
  String get tutLateBookBody =>
      'Wählen Sie Bank und öffnen Sie den obersten Auszug. Bêta hat die Nummer der Rechnung eingetippt, aber der Betrag ist anders. Deshalb macht TradoCraft einen Vorschlag und bittet Sie, ihn zu prüfen. Stimmt er? Drücken Sie Bestätigen.';

  @override
  String get tutLateBookHint =>
      'TradoCraft ist nur dann sicher, wenn Ihre Zahlungsreferenz und der Betrag beide stimmen.';

  @override
  String get tutLateAgainTitle => 'Was bleibt übrig?';

  @override
  String get tutLateAgainBody =>
      'Wählen Sie wieder Altersstruktur, und sehen Sie sich Bêta an.';

  @override
  String get tutLateAgainHint =>
      'Alles, was Sie buchen, steht sofort in dieser Liste.';

  @override
  String get tutLateDoneTitle => 'Sie wissen, wer noch zahlen muss';

  @override
  String get tutLateDoneBody =>
      'Bêta schuldet noch 740 Euro, und das wissen Sie, ohne zu suchen. Von der ersten Idee bis zur letzten Schraube und bis zum letzten Euro: Sie haben jetzt das ganze Unternehmen bei der Arbeit gesehen. Alles, was Sie hier angelegt haben, bleibt bestehen, also sehen Sie sich in Ruhe um.';

  @override
  String get tutLateDoneHint =>
      'Schicken Sie auch Alpha eine Übersicht. Sie ist auf Niederländisch, ohne dass Sie das wählen.';

  @override
  String get cbAddLine => 'Zeile hinzufügen';

  @override
  String get cbAddSchedule => 'Staffel hinzufügen';

  @override
  String get cbAddTier => 'Stufe hinzufügen';

  @override
  String get cbAnnualRebates => 'Jahresrabatte';

  @override
  String get cbApproveRate => 'Rabatt freigeben';

  @override
  String get cbApprovedRate => 'Freigegebener Rabatt';

  @override
  String get cbAssignedSchedule => 'Zugewiesene Staffel';

  @override
  String get cbConversionBlocked =>
      'Versandt, bevor Einheitenumrechnungen erfasst wurden: kann erst berechnet werden, wenn die bestellte Menge in der Lagereinheit erfasst ist.';

  @override
  String cbConversionIntro(
    String product,
    String ordered,
    String orderUnit,
    String shipped,
    String stockUnit,
  ) {
    return '$product: bestellt $ordered $orderUnit, versandt $shipped $stockUnit. Geben Sie die gesamte bestellte Menge in $stockUnit ein, wie in einem Quelldokument geprüft. Sie kann danach nicht mehr geändert werden.';
  }

  @override
  String get cbConversionNote => 'Notiz: wie die Umrechnung geprüft wurde';

  @override
  String get cbCredit => 'Gutschrift';

  @override
  String get cbCreditReason => 'Gutschriftgrund';

  @override
  String get cbCurrency => 'Währung';

  @override
  String get cbCustomerInvoices => 'Kundenrechnungen';

  @override
  String get cbCutoff => 'Stichtag';

  @override
  String get cbDate => 'Belegdatum';

  @override
  String get cbDescription => 'Beschreibung';

  @override
  String get cbDiscard => 'Entwurf löschen';

  @override
  String get cbDomestic => 'Inland';

  @override
  String get cbDraft => 'Entwurf';

  @override
  String get cbEligible => 'Zählt zum rabattfähigen Umsatz';

  @override
  String get cbEligibleSales => 'Rabattfähiger Umsatz';

  @override
  String get cbEvidence => 'Belegreferenz der Buchhaltung';

  @override
  String get cbHidden => 'Auf Rechnungen ausgeblendet';

  @override
  String get cbHighestTierWording => 'Text für höchste Stufe';

  @override
  String get cbImportBalance => 'Geprüften Saldo importieren';

  @override
  String get cbIntraEu => 'Innergemeinschaftlich';

  @override
  String get cbInvoice => 'Rechnung';

  @override
  String get cbInvoiceWording => 'Rechnungstext';

  @override
  String get cbLegacyInvoice => 'Historische Rechnung';

  @override
  String get cbNet => 'Ohne MwSt.';

  @override
  String get cbNewCredit => 'Neue Gutschrift';

  @override
  String get cbNewInvoice => 'Neue Kundenrechnung';

  @override
  String get cbNextTierWording => 'Text für nächste Stufe';

  @override
  String get cbNoDocuments => 'Keine Kundenrechnungen oder Gutschriften';

  @override
  String get cbNoSchedule => 'Keine Staffel';

  @override
  String get cbOpeningBalances => 'Geprüfte Anfangssalden';

  @override
  String get cbOrderedStockQuantity => 'Bestellte Menge in Lagereinheit';

  @override
  String get cbOriginal => 'Ursprüngliche Rechnungsnummer';

  @override
  String get cbOutsideEu => 'Außerhalb der EU';

  @override
  String get cbPost => 'Beleg buchen';

  @override
  String get cbProductCode => 'Produktcode';

  @override
  String get cbQuantity => 'Menge';

  @override
  String get cbRate => 'Rabatt (%)';

  @override
  String get cbRateUnavailable => 'Erreichter Rabatt nicht verfügbar';

  @override
  String get cbRateYear => 'Rabattjahr';

  @override
  String get cbRecordConversion => 'Geprüfte Umrechnung erfassen';

  @override
  String get cbRegisterLegacy => 'Historische Rechnung erfassen';

  @override
  String get cbRemoveLine => 'Entfernen';

  @override
  String get cbReverseCharge => 'Inländische Steuerschuldumkehr';

  @override
  String get cbReviewRate => 'Erreichten Rabatt prüfen';

  @override
  String get cbSalesYear => 'Umsatzjahr';

  @override
  String get cbSave => 'Speichern';

  @override
  String get cbSaveDraft => 'Entwurf speichern';

  @override
  String get cbScheduleName => 'Name der Staffel';

  @override
  String get cbSchedules => 'Rabattstaffeln';

  @override
  String get cbShippedDelivery => 'Versandte Lieferung';

  @override
  String get cbShowProgress => 'Rabattfortschritt auf Rechnungen zeigen';

  @override
  String get cbStockUnit => 'Lagereinheit';

  @override
  String get cbThreshold => 'Umsatzschwelle';

  @override
  String get cbTotal => 'Gesamt';

  @override
  String get cbUnit => 'Einheit';

  @override
  String get cbVatRate => 'MwSt.-Satz (%)';

  @override
  String get cbVatRegime => 'MwSt.-Regelung';

  @override
  String get cbVatTotal => 'MwSt.-Betrag';

  @override
  String get cbVisible => 'Auf Rechnungen sichtbar';

  @override
  String get cbWordingHelp =>
      'Verwenden Sie diese Platzhalter im Rechnungstext.';

  @override
  String get defaultMultiplier => 'Standard-Multiplikator';

  @override
  String get defaultMultiplierHelp =>
      'Relativ zur ersten Zone (z. B. 1.15 = +15 %)';

  @override
  String get defaultMultiplierInvalid =>
      'Multiplikator muss eine positive Zahl sein';

  @override
  String get defaultRounding => 'Rundung';

  @override
  String get roundingNone => 'Keine';

  @override
  String get baseZone => 'Basis';

  @override
  String get formula => 'Formel';

  @override
  String get enterAtLeastOnePrice => 'Mindestens einen Preis eingeben';

  @override
  String get resetToFormula => 'Auf Formel zurücksetzen';

  @override
  String get applyFormulas => 'Formeln anwenden';

  @override
  String get copyFromProduct => 'Von Produkt kopieren...';

  @override
  String copiedFromProduct(String code) {
    return 'Kopiert von $code';
  }

  @override
  String get selectProductToCopy =>
      'Produkt zum Kopieren der Eigenschaften auswählen';

  @override
  String get filterSelectAll => 'Alle auswählen';

  @override
  String get listDeselectAll => 'Alle abwählen';

  @override
  String get userPreferences => 'Einstellungen';

  @override
  String get shortcutsTab => 'Tastenkürzel';

  @override
  String get shortcutSelectAll => 'Alle auswählen / abwählen';

  @override
  String get shortcutResetDefaults => 'Alle zurücksetzen';

  @override
  String get shortcutReset => 'Zurücksetzen';

  @override
  String get shortcutPressKeys => 'Tastenkombination drücken...';

  @override
  String shortcutConflict(String action, String keys) {
    return 'Konflikt mit: $action ($keys)';
  }

  @override
  String get shortcutNeedsModifier =>
      'Strg, Alt oder Cmd mit einer Taste verwenden';

  @override
  String get shortcutCustom => 'Benutzerdefiniert';

  @override
  String get tutConveyorsTitle => 'Förderbänder & Motoren';

  @override
  String get tutConveyorsSummary =>
      'Erstellen Sie Einphasen- und Drehstrommotoren, einen Frequenzumrichter und eine Förderband-Baugruppe mit SVG-Schema und Stückliste.';

  @override
  String get tutConveyorsOpenTitle => 'Produkte';

  @override
  String get tutConveyorsOpenBody =>
      'Öffnen Sie den Bereich Produkte für Förderbänder und Motoren.';

  @override
  String get tutConveyorsMotor1pTitle => 'Einphasen-Wechselstrommotor';

  @override
  String get tutConveyorsMotor1pBody =>
      'Erstellen Sie Code MOT-1P-037, Name Single-Phase AC Motor, Typ Eingekauft.';

  @override
  String get tutConveyorsMotorTitle => 'Drehstrommotor (3-Phasen)';

  @override
  String get tutConveyorsMotorBody =>
      'Erstellen Sie Code MOT-3P-055, Name 3-Phase AC Motor, Typ Eingekauft.';

  @override
  String get tutConveyorsMotorHint =>
      'Produktcodes benötigen kein Präfix; halten Sie sie klar und beschreibend.';

  @override
  String get tutConveyorsVfdTitle => 'Frequenzumrichter (VFD)';

  @override
  String get tutConveyorsVfdBody =>
      'Erstellen Sie Code VFD-3P-055, Name Variable Frequency Drive, Typ Eingekauft.';

  @override
  String get tutConveyorsConveyorTitle => 'Förderband-Baugruppe';

  @override
  String get tutConveyorsConveyorBody =>
      'Erstellen Sie Code CONV-BELT-1M, Name Conveyor Belt Assembly, Typ Gefertigt.';

  @override
  String get tutConveyorsOpenConveyorTitle => 'Förderband öffnen';

  @override
  String get tutConveyorsOpenConveyorBody =>
      'Öffnen Sie CONV-BELT-1M für die SVG-Vorschau und Stückliste.';

  @override
  String get tutConveyorsSvgPreviewTitle =>
      'SVG-Baugruppenvorschau (mit/ohne Motor)';

  @override
  String get tutConveyorsSvgPreviewBody =>
      'Schalten Sie unten zwischen mit und ohne Motor (1-Phase oder 3-Phasen + VFD) um. Sie können auch image/svg+xml-Dateien unter Medien hochladen.';

  @override
  String get tutConveyorsBomTabTitle => 'Stückliste';

  @override
  String get tutConveyorsBomTabBody =>
      'Öffnen Sie den Tab Stückliste bei CONV-BELT-1M und klicken Sie auf Weiter.';

  @override
  String get tutConveyorsRevisionTitle => 'Neue Revision erstellen';

  @override
  String get tutConveyorsRevisionBody =>
      'Klicken Sie auf Neue Revision für einen Entwurf.';

  @override
  String get tutConveyorsLinesTitle => 'Motor und VFD hinzufügen';

  @override
  String get tutConveyorsLinesBody =>
      'Fügen Sie MOT-3P-055 und VFD-3P-055 hinzu und speichern Sie den Entwurf.';

  @override
  String get tutConveyorsLinesHint =>
      'Suchen Sie nach MOT-3P-055 und VFD-3P-055 in der Komponentenauswahl.';

  @override
  String get tutConveyorsActivateTitle => 'Stückliste aktivieren';

  @override
  String get tutConveyorsActivateBody =>
      'Klicken Sie auf Aktivieren, damit Produktion und Konfiguratoren diese Revision nutzen.';

  @override
  String get tutConveyorsDoneTitle => 'Förderband bereit';

  @override
  String get tutConveyorsDoneBody =>
      'Sie haben Förderband, Motoren, VFD, SVG-Vorschau und aktive Stückliste erstellt.';

  @override
  String get tutPlcTitle => 'SPS, Parallellizenzen & Netzwerk';

  @override
  String get tutPlcSummary =>
      'Modellieren Sie Standard-SPS (10 Ausgänge), Parallellizenzen (30/50/100), RS-485-Erweiterung und Master-Controller.';

  @override
  String get tutPlcOpenTitle => 'Produkte öffnen';

  @override
  String get tutPlcOpenBody =>
      'Öffnen Sie Produkte für die SPS-Familie und Lizenz-SKUs.';

  @override
  String get tutPlcBaseTitle => 'Standard-SPS (10 Ausgänge)';

  @override
  String get tutPlcBaseBody =>
      'Erstellen Sie Code PLC-BASE, Name Standard PLC (10 Outputs), Typ Eingekauft.';

  @override
  String get tutPlcBaseHint =>
      'Standardmäßig sind 10 Ausgänge aktiv; Parallellizenzen schalten 30, 50 oder 100 Ausgänge frei.';

  @override
  String get tutPlcLic30Title => '30-Ausgänge-Parallellizenz';

  @override
  String get tutPlcLic30Body =>
      'Erstellen Sie Code PLC-LIC-30, Name PLC 30-Output Parallel License, Typ Dienstleistung.';

  @override
  String get tutPlcLic50Title => '50-Ausgänge-Parallellizenz';

  @override
  String get tutPlcLic50Body =>
      'Erstellen Sie Code PLC-LIC-50, Name PLC 50-Output Parallel License, Typ Dienstleistung.';

  @override
  String get tutPlcLic100Title => '100-Ausgänge-Parallellizenz';

  @override
  String get tutPlcLic100Body =>
      'Erstellen Sie Code PLC-LIC-100, Name PLC 100-Output Parallel License, Typ Dienstleistung.';

  @override
  String get tutPlcExpansionTitle => 'RS-485-E/A-Erweiterungsmodul';

  @override
  String get tutPlcExpansionBody =>
      'Erstellen Sie Code PLC-EXP-RS485, Name RS-485 I/O Expansion Module, Typ Eingekauft.';

  @override
  String get tutPlcMasterTitle => 'Master-Netzwerkcontroller';

  @override
  String get tutPlcMasterBody =>
      'Erstellen Sie Code PLC-MASTER, Name Master Network Controller, Typ Eingekauft.';

  @override
  String get tutPlcDoneTitle => 'SPS- & Lizenzkatalog bereit';

  @override
  String get tutPlcDoneBody =>
      'Der Konfigurator PLC-CONVEYOR-LINE prüft benötigte Ausgänge gegen die 10/30/50/100-Lizenz.';

  @override
  String get tutDisplaysTitle => 'RS-485-Displays & I2C-Peripherie';

  @override
  String get tutDisplaysSummary =>
      'Fügen Sie RS-485-Bediendisplays mit I2C-Kartenleser und Temperatursensor hinzu.';

  @override
  String get tutDisplaysOpenTitle => 'Produkte öffnen';

  @override
  String get tutDisplaysOpenBody =>
      'Öffnen Sie Produkte für das RS-485-Display und die I2C-Module.';

  @override
  String get tutDisplaysDisplayTitle => 'RS-485-Bediendisplay';

  @override
  String get tutDisplaysDisplayBody =>
      'Erstellen Sie Code DISP-RS485, Name RS-485 Operator Display, Typ Eingekauft.';

  @override
  String get tutDisplaysDisplayHint =>
      'DISP-RS485 kommuniziert über RS-485 und bietet einen I2C-Bus für Peripherie.';

  @override
  String get tutDisplaysSwipeTitle => 'I2C-Kartenleser';

  @override
  String get tutDisplaysSwipeBody =>
      'Erstellen Sie Code MOD-I2C-SWIPE, Name I2C Swipe Card Reader, Typ Eingekauft.';

  @override
  String get tutDisplaysTempTitle => 'I2C-Temperatursensor';

  @override
  String get tutDisplaysTempBody =>
      'Erstellen Sie Code SENS-I2C-TEMP, Name I2C Temperature Sensor, Typ Eingekauft.';

  @override
  String get tutDisplaysDoneTitle => 'Displays & I2C-Bus bereit';

  @override
  String get tutDisplaysDoneBody =>
      'Bediener können sich per Karte anmelden und Temperaturen über den I2C-Bus erfassen.';

  @override
  String get tutSensorsTitle => 'Sensoren & PowerFET-Aktoren';

  @override
  String get tutSensorsSummary =>
      'Fügen Sie IR-Sensoren, 4-20-mA-Sensoren und PowerFET-gesteuerte Magnetventile/-Aktoren hinzu.';

  @override
  String get tutSensorsOpenTitle => 'Produkte öffnen';

  @override
  String get tutSensorsOpenBody =>
      'Öffnen Sie Produkte für Sensoren und PowerFET-Aktoren.';

  @override
  String get tutSensorsIrTitle => 'IR-Lichtschranke';

  @override
  String get tutSensorsIrBody =>
      'Erstellen Sie Code SENS-IR-24V, Name IR Photoelectric Sensor, Typ Eingekauft.';

  @override
  String get tutSensorsIrHint =>
      'Erkennt passierende Produkte auf dem Förderband über einen digitalen SPS-Eingang.';

  @override
  String get tutSensorsAnalogTitle => '4-20-mA-Analogsensor';

  @override
  String get tutSensorsAnalogBody =>
      'Erstellen Sie Code SENS-420MA, Name 4-20 mA Analog Sensor, Typ Eingekauft.';

  @override
  String get tutSensorsPusherTitle => 'PowerFET-Auswerfer';

  @override
  String get tutSensorsPusherBody =>
      'Erstellen Sie Code SOL-PUSH, Name PowerFET Solenoid Pusher, Typ Eingekauft.';

  @override
  String get tutSensorsLabelerTitle => 'PowerFET-Etikettenstempler';

  @override
  String get tutSensorsLabelerBody =>
      'Erstellen Sie Code SOL-LABEL, Name PowerFET Label Stamper, Typ Eingekauft.';

  @override
  String get tutSensorsDoneTitle => 'Sensoren & Aktoren bereit';

  @override
  String get tutSensorsDoneBody =>
      'Ihr Katalog umfasst nun Förderbänder, Motoren, SPS, Busse, Sensoren und PowerFET-Geräte.';

  @override
  String get tutAttributesAnalog420Title => '4-20-mA-Analogeingänge definieren';

  @override
  String get tutAttributesAnalog420Body =>
      'Erstellen Sie eine Zahl-Eigenschaft mit Schlüssel analog_4_20ma_inputs, Bezeichnung 4-20 mA analog inputs, Bereich Produkt.';

  @override
  String get tutAttributesRs485PortsTitle => 'RS-485-Ports definieren';

  @override
  String get tutAttributesRs485PortsBody =>
      'Erstellen Sie eine Zahl-Eigenschaft mit Schlüssel rs485_ports, Bezeichnung RS-485 ports, Bereich Produkt.';

  @override
  String get tutAttributesI2cBusTitle => 'I2C-Bus definieren';

  @override
  String get tutAttributesI2cBusBody =>
      'Erstellen Sie eine Ja/Nein-Eigenschaft mit Schlüssel i2c_bus, Bezeichnung I2C peripheral bus, Bereich Produkt.';

  @override
  String get tutAttributesLicensedOutputsTitle =>
      'Lizenzierte Ausgänge definieren';

  @override
  String get tutAttributesLicensedOutputsBody =>
      'Erstellen Sie eine Zahl-Eigenschaft mit Schlüssel licensed_outputs_tier, Bezeichnung Licensed outputs tier, Bereich Produkt.';

  @override
  String get tutConveyorsSvgWithMotor => 'Mit Motor';

  @override
  String get tutConveyorsSvgThreePhase => '3-Phasen + VFD';

  @override
  String get tutConveyorsSvgOnePhase => '1-Phase';

  @override
  String get tutConveyorsSvgWithoutMotor => 'ohne Motor';

  @override
  String get quotationLineLayoutTitle => 'Angebotszeilen-Layout';

  @override
  String get quotationSingleLineLabel => 'Eine Zeile pro Position';

  @override
  String get quotationSingleLineHelp =>
      'Jede Position in einer kompakten Zeile mit Bemerkungen im Dialog anzeigen; deaktivieren für Bemerkungsfelder in einer zweiten Zeile.';

  @override
  String get quotationSettingsSaved => 'Unternehmenseinstellungen gespeichert';

  @override
  String get remarks => 'Bemerkungen';

  @override
  String get autosaveTitle => 'Automatisches Speichern';

  @override
  String get autosaveOff => 'Aus';

  @override
  String autosaveMinutes(int minutes) {
    return '$minutes Min.';
  }

  @override
  String autosaveDefault(int minutes) {
    return 'Unternehmensstandard ($minutes Min.)';
  }

  @override
  String get autosaveDefaultOff => 'Unternehmensstandard (Aus)';

  @override
  String get autosaveUserHelp =>
      'Abweichendes Intervall für das automatische Speichern offener Entwürfe.';

  @override
  String get autosaveAdminHelp =>
      'Standardintervall für das automatische Speichern offener Entwürfe (Benutzer können dies in ihren Einstellungen überschreiben).';

  @override
  String get listGroupBy => 'Gruppieren nach';

  @override
  String get listGroupNone => 'Keine';

  @override
  String listGroupChip(String group) {
    return 'Gruppe: $group';
  }

  @override
  String listRemoveGrouping(String group) {
    return 'Gruppierung $group entfernen';
  }

  @override
  String listGroupExpanded(String label, int count) {
    return '$label, $count Zeilen, aufgeklappt';
  }

  @override
  String listGroupCollapsed(String label, int count) {
    return '$label, $count Zeilen, zugeklappt';
  }

  @override
  String get adminLanguagesTitle => 'Inhaltssprachen';

  @override
  String get adminLanguagesHelp =>
      'Die Sprachen, in denen Ihr Unternehmen schreibt und druckt: Produkttexte, Preislisten, Wissensdatenbank, Antworten, E-Mails und Dokumente. Sprachauswahlen bieten diese Sprachen in dieser Reihenfolge an.';

  @override
  String get adminLanguagesDefault => 'Standard';

  @override
  String get adminLanguagesMakeDefault => 'Als Standard';

  @override
  String get adminLanguagesRemove => 'Sprache entfernen';

  @override
  String get adminLanguagesAdd => 'Sprache hinzufügen';

  @override
  String get adminLanguagesSearch => 'Nach Name oder Code suchen';

  @override
  String get adminLanguagesSaved => 'Sprachen gespeichert';

  @override
  String get adminTranslations => 'Übersetzungen';

  @override
  String get translationsTitle => 'Übersetzungen';

  @override
  String get translationsHelp =>
      'Fügen Sie eine Oberflächensprache hinzu oder korrigieren Sie Texte ohne neue Version: Exportieren Sie die englische Vorlage, übersetzen Sie sie und importieren Sie die Datei. Fehlende Texte erscheinen auf Englisch.';

  @override
  String get translationsDomainApp => 'Oberfläche';

  @override
  String get translationsDomainDocuments => 'Dokumente';

  @override
  String get translationsDomainMail => 'System-E-Mails';

  @override
  String get translationsExportTemplate => 'Englische Vorlage exportieren';

  @override
  String get translationsImport => 'Datei importieren';

  @override
  String get translationsExport => 'Exportieren';

  @override
  String get translationsDelete => 'Firmentexte entfernen';

  @override
  String get translationsShipped => 'Mitgeliefert';

  @override
  String translationsCompanyTexts(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Firmentexte',
      one: '1 Firmentext',
      zero: 'keine Firmentexte',
    );
    return '$_temp0';
  }

  @override
  String get translationsSaved => 'Übersetzungen gespeichert';

  @override
  String get translationsDeleted => 'Firmentexte entfernt';

  @override
  String get translationsExported => 'Datei exportiert';

  @override
  String get translationsBadFile =>
      'Die Datei ist keine ARB- oder JSON-Datei mit Texten.';

  @override
  String translationsBadKeys(String keys) {
    return 'Unbekannte Schlüssel oder ungültige Meldungen: $keys';
  }

  @override
  String get translationsMissingOnly => 'Nur fehlende';

  @override
  String get adminServiceAccounts => 'Dienstkonten';

  @override
  String get saHelp =>
      'Ein Dienstkonto ist eine Anmeldung für ein externes Werkzeug, nicht für eine Person. Geben Sie ihm Rollen und einen Zugangsschlüssel; das Werkzeug sendet den Schlüssel mit jeder Anfrage. Unabhängig von seinen Rollen kann ein Dienstkonto keine Benutzer, Zugangsschlüssel oder Anmeldung verwalten.';

  @override
  String get saNew => 'Neues Dienstkonto';

  @override
  String get saEdit => 'Dienstkonto bearbeiten';

  @override
  String get saNone => 'Noch keine Dienstkonten.';

  @override
  String get saRolesHelp =>
      'Geben Sie nur die Rollen, die das Werkzeug braucht.';

  @override
  String get saActiveHelp =>
      'Ein deaktiviertes Konto kann sich nicht anmelden; seine Zugangsschlüssel bleiben erhalten.';

  @override
  String get saNewKey => 'Neuer Zugangsschlüssel';

  @override
  String get saKeyLabel => 'Wofür ist er?';

  @override
  String get saKeyDays => 'Gültig für (Tage, 1 bis 366)';

  @override
  String get saKeyCreate => 'Zugangsschlüssel erstellen';

  @override
  String get saKeyShownOnce =>
      'Kopieren Sie den Zugangsschlüssel jetzt und legen Sie ihn im Geheimnisspeicher des Werkzeugs ab. Er wird nur dieses eine Mal angezeigt.';

  @override
  String get saCopy => 'Kopieren';

  @override
  String get saCopied => 'Kopiert';

  @override
  String get saRevoke => 'Widerrufen';

  @override
  String get saRevokeConfirm =>
      'Diesen Zugangsschlüssel widerrufen? Das Werkzeug, das ihn verwendet, kann sich nicht mehr anmelden.';

  @override
  String get saNoKeys =>
      'Keine Zugangsschlüssel: Dieses Konto kann sich noch nicht anmelden.';

  @override
  String saKeyExpires(String date) {
    return 'läuft ab am $date';
  }

  @override
  String saKeyExpired(String date) {
    return 'abgelaufen am $date';
  }

  @override
  String saKeyRevoked(String date) {
    return 'widerrufen am $date';
  }

  @override
  String saKeyLastUsed(String date) {
    return 'zuletzt verwendet am $date';
  }

  @override
  String get saKeyNeverUsed => 'nie verwendet';

  @override
  String get adminPacks => 'Pakete';

  @override
  String get packHelp =>
      'Ein Paket ist eine Datei Ihres Integrators mit Produktfamilien, Preiszonen und ihren Aufschlägen, Typen des Ist-Zustands, Attributen, Abgleichregeln, Importzuordnungen, Konfiguratoren und Dokumentvorlagen. Wählen Sie die Datei, um zu sehen, was das Laden bewirken würde; gespeichert wird erst beim Laden. Das Laden legt Fehlendes an und aktualisiert Abweichendes. Was nicht im Paket steht, bleibt erhalten, mit einer Ausnahme: Für jede Preiszone, die das Paket unter den Aufschlägen aufführt, werden ihre Aufschläge ersetzt, Aufschläge, die das Paket für diese Zone nicht aufführt, werden also entfernt. Das Laden von Aufschlägen ändert keine Preise. Ein erneutes Laden desselben Pakets ändert nichts.';

  @override
  String get packChoose => 'Paketdatei wählen';

  @override
  String get packChooseOther => 'Andere Paketdatei wählen';

  @override
  String get packNotJson => 'Diese Datei ist kein JSON-Dokument.';

  @override
  String get packNotObject =>
      'Diese Datei ist kein Paket: Sie muss ein JSON-Objekt enthalten.';

  @override
  String get packTooLarge =>
      'Die Datei ist zu groß: Ein Paket darf höchstens 50 MiB haben.';

  @override
  String packSubtitle(String code, String version, String file) {
    return '$code · Version $version · $file';
  }

  @override
  String get packCanLoad =>
      'Das Paket kann geladen werden. Noch ist nichts gespeichert.';

  @override
  String get packInPlace =>
      'Alles in diesem Paket ist bereits vorhanden. Das Laden ändert nichts.';

  @override
  String get packHasProblems =>
      'Das Paket hat Probleme und kann nicht geladen werden. Es wurde nichts gespeichert.';

  @override
  String get packWasLoaded => 'Das Paket wurde geladen.';

  @override
  String packCounts(int created, int updated, int unchanged, int errors) {
    return 'Neu: $created · Geändert: $updated · Unverändert: $unchanged · Probleme: $errors';
  }

  @override
  String packUnchangedHidden(int count) {
    return 'Unveränderte Einträge werden nicht aufgeführt ($count).';
  }

  @override
  String get packLoad => 'Paket laden';

  @override
  String get packKindFamily => 'Produktfamilie';

  @override
  String get packKindAttribute => 'Attribut';

  @override
  String get packKindMapping => 'Importzuordnung';

  @override
  String get packKindConfigurator => 'Konfigurator';

  @override
  String get packOutcomeCreated => 'Neu';

  @override
  String get packOutcomeUpdated => 'Geändert';

  @override
  String get packOutcomeUnchanged => 'Unverändert';

  @override
  String get packOutcomeError => 'Problem';

  @override
  String get packLoadedTitle => 'Geladene Pakete';

  @override
  String get packNoneLoaded => 'Es wurde noch kein Paket geladen.';

  @override
  String packLoadedLine(String code, String version, String date) {
    return '$code · Version $version · geladen am $date';
  }

  @override
  String packLastLoad(int created, int updated, int unchanged) {
    return 'Letztes Laden: $created neu, $updated geändert, $unchanged unverändert';
  }

  @override
  String get packExportTitle => 'Als Paket exportieren';

  @override
  String get packExportHelp =>
      'Schreibt die Konfiguration dieses Unternehmens in eine Paketdatei: alle Produktfamilien, Preiszonen mit ihren Aufschlägen, Typen des Ist-Zustands, Attribute, Abgleichregeln und gespeicherten Importzuordnungen die aktive Revision jedes verwendeten Konfigurators sowie die eigenen Dokumentvorlagen des Unternehmens. Bewahren Sie die Datei in einem Repository auf oder laden Sie sie in eine andere Installation. Ein erneutes Laden hier ändert nichts, es sei denn, ein Konfigurator in der Datei hat einen Entwurf: Dann wird das Laden abgelehnt, damit der Entwurf nicht überschrieben wird.';

  @override
  String get packExportCode => 'Code (Kleinbuchstaben, Ziffern, . _ -)';

  @override
  String get packExportName => 'Name (leer: der Code)';

  @override
  String get packExportVersion => 'Version (leer: das heutige Datum)';

  @override
  String get packExport => 'Exportieren';

  @override
  String packExportSaved(String file) {
    return 'Gespeichert als $file';
  }

  @override
  String get packKindZone => 'Preiszone';

  @override
  String get packKindBaselineType => 'Typ des Ist-Zustands';

  @override
  String get packKindMatchRule => 'Abgleichregel';

  @override
  String get packKindZoneMarkups => 'Aufschläge der Preiszone';

  @override
  String get packKindDocumentTemplate => 'Dokumentvorlage';

  @override
  String get adminTemplates => 'Dokumentvorlagen';

  @override
  String get tplHelp =>
      'Dokumente werden von Vorlagen in der Sprache Typst gestaltet. Dieses Unternehmen kann für jedes Dokument eine eigene Vorlage haben; die übrigen werden mit der Vorlage erstellt, die mit TradoCraft geliefert wird. Eine Vorlage wird beim Speichern nicht geprüft. Die Vorschau erstellt aus dem Text im Editor ein PDF mit Beispieldaten, bevor etwas gespeichert wird. Ein echtes Dokument kann Daten enthalten, die dem Beispiel fehlen; erstellen Sie deshalb nach dem Speichern auch eines. Schlägt es fehl, korrigieren Sie die Vorlage oder kehren Sie zur mitgelieferten zurück.';

  @override
  String get tplShipped => 'Mitgelieferte Vorlage';

  @override
  String get tplOwn => 'Eigene Vorlage';

  @override
  String tplOwnChanged(String date) {
    return 'Eigene Vorlage, geändert am $date';
  }

  @override
  String get tplEdit => 'Bearbeiten';

  @override
  String get tplIsOwn => 'Dies ist die eigene Vorlage des Unternehmens.';

  @override
  String get tplIsOwnDirty =>
      'Die eigene Vorlage des Unternehmens, mit nicht gespeicherten Änderungen.';

  @override
  String get tplIsShipped =>
      'Dies ist die mitgelieferte Vorlage. Ändern und speichern Sie sie, um dem Unternehmen eine eigene zu geben.';

  @override
  String get tplIsShippedDirty =>
      'Die mitgelieferte Vorlage, mit nicht gespeicherten Änderungen.';

  @override
  String get tplSource => 'Typst-Quelltext';

  @override
  String get tplSave => 'Als Vorlage des Unternehmens speichern';

  @override
  String get tplSaved =>
      'Gespeichert. Das nächste Dokument dieser Art wird mit dieser Vorlage erstellt: Erstellen Sie eines zur Kontrolle.';

  @override
  String get tplChooseFile => 'Aus einer Datei übernehmen (.typ)';

  @override
  String get tplDownload => 'Herunterladen';

  @override
  String get tplUndo => 'Änderungen verwerfen';

  @override
  String get tplReset => 'Wieder die mitgelieferte Vorlage verwenden';

  @override
  String get tplResetBody =>
      'Die eigene Vorlage des Unternehmens wird entfernt und lässt sich von hier nicht zurückholen. Falls Sie sie noch brauchen könnten, laden Sie sie vorher herunter. Heruntergeladen wird der Text im Editor: Um die gespeicherte Vorlage zu sichern, verwerfen Sie vorher Ihre Änderungen, die damit verloren gehen.';

  @override
  String get tplResetConfirm => 'Eigene Vorlage entfernen';

  @override
  String get tplResetDone => 'Die mitgelieferte Vorlage wird wieder verwendet.';

  @override
  String get tplDiscardTitle => 'Änderungen verwerfen?';

  @override
  String tplDiscardBody(String document) {
    return 'Ihre Änderungen an der Vorlage für $document sind nicht gespeichert.';
  }

  @override
  String get tplDiscard => 'Änderungen verwerfen';

  @override
  String get tplKeep => 'Weiter bearbeiten';

  @override
  String get tplEmpty => 'Die Vorlage ist leer.';

  @override
  String get tplTooLarge =>
      'Die Vorlage ist zu groß: Sie darf bis zu 256 KiB groß sein.';

  @override
  String get tplNotText =>
      'Diese Datei ist kein reiner Text (UTF-8) und damit keine Typst-Vorlage.';

  @override
  String get tplDocCustomerInvoice => 'Kundenrechnung und Gutschrift';

  @override
  String get tplDocDeliveryNote => 'Lieferschein';

  @override
  String get tplDocOrderConfirmation => 'Auftragsbestätigung';

  @override
  String get tplDocPriceList => 'Preisliste';

  @override
  String get tplDocProductionOrder => 'Fertigungsauftrag';

  @override
  String get tplDocQuotation => 'Angebot';

  @override
  String get tplDocReport => 'Bericht';

  @override
  String get tplDocServiceReport => 'Serviceeinsatzbericht';

  @override
  String get tplPreviewSaved =>
      'Vorschau gespeichert: ein PDF mit Beispieldaten. Es wurde nichts gespeichert.';

  @override
  String get loginErrInsecure =>
      'Ein Zugriffstoken wird nicht über eine unverschlüsselte Verbindung an einen anderen Rechner gesendet. Verwenden Sie eine https://-Adresse (reines http ist nur für localhost erlaubt).';

  @override
  String get portalSignOutNotForgotten =>
      'Sie sind abgemeldet, aber dieses Gerät konnte die Anmeldung nicht vergessen. Sie kann nach einem Neustart zurückkehren; löschen Sie die Websitedaten dieses Browsers, um sicherzugehen.';

  @override
  String get portalSessionEnded =>
      'Ihre Sitzung ist beendet: Sie werden nach einer Stunde ohne Aktivität abgemeldet, spätestens nach einem Tag. Fordern Sie einen neuen Anmeldelink an, um fortzufahren.';

  @override
  String get portalSignOutEverywhere => 'Überall abmelden';

  @override
  String get portalSignOutEverywhereHelp =>
      'Auf einem Gerät angemeldet, das Sie nicht mehr verwenden? Damit werden Sie auf jedem Gerät und in jedem Browser abgemeldet, auch in diesem.';

  @override
  String get signOutNotForgotten =>
      'Sie sind abgemeldet, aber dieses Gerät konnte die Anmeldung nicht vergessen. Sie kann beim nächsten Start der App zurückkehren.';

  @override
  String get signOutEverywhere => 'Überall abmelden';

  @override
  String get signOutEverywhereBody =>
      'Auf jedem Gerät und in jedem Browser abmelden, wo Sie jetzt angemeldet sind, auch hier? Um irgendwo weiterzuarbeiten, melden Sie sich dort erneut an.';

  @override
  String signOutEverywhereFailed(String error) {
    return 'Die Abmeldung überall konnte nicht bestätigt werden: $error';
  }

  @override
  String get baselineItemChangedElsewhere =>
      'Jemand anderes hat dieses Element inzwischen geändert. Schließen Sie dieses Fenster, um die Änderung zu sehen, und nehmen Sie Ihre dann erneut vor.';

  @override
  String get plGenCancelled => 'nicht gespeichert (abgebrochen)';

  @override
  String cbSavedNotRefreshed(String error) {
    return 'Gespeichert. Die Liste konnte nicht aktualisiert werden: $error';
  }

  @override
  String get rsDayOfMonthInvalid =>
      'Geben Sie einen Tag des Monats von 1 bis 28 ein.';

  @override
  String get adminCustomFields => 'Zusatzfelder';

  @override
  String get cfEntityCustomer => 'Kunden';

  @override
  String get cfEntityContact => 'Kontakte';

  @override
  String get cfEntitySupplier => 'Lieferanten';

  @override
  String get cfEntityProduct => 'Produkte';

  @override
  String get cfEntityLabel => 'Felder von';

  @override
  String get cfKindText => 'Text';

  @override
  String get cfKindNumber => 'Zahl';

  @override
  String get cfKindBoolean => 'Ja/Nein';

  @override
  String get cfKindDate => 'Datum';

  @override
  String get cfKindChoice => 'Auswahl';

  @override
  String get cfNew => 'Neues Feld';

  @override
  String get cfEdit => 'Zusatzfeld bearbeiten';

  @override
  String get cfEmpty => 'Noch keine Zusatzfelder definiert.';

  @override
  String get cfKey => 'Schlüssel';

  @override
  String get cfKeyInvalid =>
      'Der Schlüssel besteht aus Kleinbuchstaben, Ziffern und Unterstrichen, beginnt mit einem Buchstaben und hat höchstens 64 Zeichen.';

  @override
  String cfLabelIn(String language) {
    return 'Bezeichnung ($language)';
  }

  @override
  String get cfLabelRequired =>
      'Geben Sie dem Feld in mindestens einer Sprache eine Bezeichnung.';

  @override
  String get cfOptionsNeeded =>
      'Eine Auswahl braucht zwischen 1 und 200 Optionen.';

  @override
  String get cfOptionValueBlank => 'Jede Option braucht einen Wert.';

  @override
  String get cfOptionDuplicate => 'Optionswerte müssen eindeutig sein.';

  @override
  String get cfOptionsTooMany =>
      'Eine Auswahl kann höchstens 200 Optionen haben.';

  @override
  String cfDeleteConfirm(String key) {
    return 'Das Zusatzfeld \"$key\" löschen? Haben Datensätze bereits einen Wert dafür, deaktivieren Sie es stattdessen (Aktiv abwählen).';
  }

  @override
  String get cfDeleted => 'Zusatzfeld gelöscht.';

  @override
  String cfLoadFailed(String error) {
    return 'Die Zusatzfelder konnten nicht geladen werden: $error';
  }

  @override
  String get cfSection => 'Zusatzfelder';

  @override
  String cfSectionFor(String name) {
    return 'Zusatzfelder · $name';
  }

  @override
  String get cfLoading => 'Zusatzfelder werden geladen...';

  @override
  String get cfSave => 'Zusatzfelder speichern';

  @override
  String get cfSaved => 'Zusatzfelder gespeichert.';

  @override
  String get cfChanged =>
      'Diese Felder wurden von jemand anderem geändert. Die neuesten Werte werden angezeigt; nehmen Sie Ihre Änderung erneut vor.';

  @override
  String get cfFix =>
      'Korrigieren Sie die markierten Felder und speichern Sie erneut.';

  @override
  String get cfErrNumber => 'Geben Sie eine Zahl ein, zum Beispiel 12,5.';

  @override
  String get cfErrText => 'Verwenden Sie höchstens 2000 Zeichen.';

  @override
  String get cfErrDate => 'Geben Sie ein Datum als JJJJ-MM-TT ein.';

  @override
  String get cfUnset => 'Nicht gesetzt';

  @override
  String get cfYes => 'Ja';

  @override
  String get cfNo => 'Nein';

  @override
  String cfInactiveLabel(String label) {
    return '$label (inaktiv)';
  }

  @override
  String get cfPickDate => 'Datum wählen';

  @override
  String get cfClear => 'Leeren';

  @override
  String get cfReload => 'Neu laden';

  @override
  String get cfUnsavedTitle => 'Nicht gespeicherte Zusatzfelder';

  @override
  String get cfUnsavedBody =>
      'Die Zusatzfelder enthalten Änderungen, die nicht gespeichert sind. Gehen Sie zurück, um sie mit \"Zusatzfelder speichern\" zu speichern, oder verwerfen Sie sie.';

  @override
  String get cfGoBack => 'Zurück';

  @override
  String get cfDiscard => 'Verwerfen';

  @override
  String impCustomMissing(String fields) {
    return 'Die gespeicherte Zuordnung verwendet Zusatzfelder, die nicht mehr existieren oder inaktiv sind: $fields. Diese zugeordneten Spalten werden ignoriert, und feste Werte für diese Felder werden nicht importiert.';
  }

  @override
  String impCustomUnknown(String fields) {
    return 'Unbekanntes Zusatzfeld: $fields. Wählen Sie ein anderes Feld oder Ignorieren.';
  }

  @override
  String impCustomLoadFailed(String error) {
    return 'Die Zusatzfelder konnten nicht geladen werden und lassen sich daher nicht zuordnen: $error';
  }

  @override
  String get custMobile => 'Mobil';

  @override
  String get custFax => 'Fax';

  @override
  String get custWebsite => 'Website';

  @override
  String get custDeliveryAddress => 'Lieferadresse';

  @override
  String get custDeliverySame => 'Wie die Hauptadresse';

  @override
  String get custDeliveryCountryRequired =>
      'Ein Lieferland ist erforderlich, wenn eine Lieferadresse angegeben ist.';

  @override
  String get custBlocked => 'Gesperrt';

  @override
  String get custNotBlocked => 'Nicht gesperrt';

  @override
  String get custBlockedReason => 'Grund der Sperre';

  @override
  String get custBlockedHelp =>
      'Keine neuen Angebote oder Aufträge. Bestehende Dokumente bleiben verfügbar.';

  @override
  String custMaxChars(int max) {
    return 'Höchstens $max Zeichen';
  }

  @override
  String get impChangeValues => 'Werte ändern';

  @override
  String impChangeTranslate(int count) {
    return 'Übersetzen ($count)';
  }

  @override
  String impChangeDate(String pattern) {
    return 'Datum $pattern';
  }

  @override
  String impChangeLookup(String entity) {
    return '$entity nachschlagen';
  }

  @override
  String impChangeTitle(String column) {
    return 'Werte von $column ändern';
  }

  @override
  String get impChangeKind => 'Was mit den Werten geschehen soll';

  @override
  String get impChangeNone => 'Werte unverändert lassen';

  @override
  String get impChangeKindTranslate => 'Werte übersetzen';

  @override
  String get impChangeKindDate => 'Datumsformat';

  @override
  String get impChangeKindLookup => 'Anderen Datensatz nachschlagen';

  @override
  String get impChangeSuggestDate =>
      'Dieses Feld ist ein Datum, daher wird ein Datumsformat vorgeschlagen.';

  @override
  String get impTrFrom => 'In der Datei';

  @override
  String get impTrTo => 'Wird zu';

  @override
  String get impTrAdd => 'Wert hinzufügen';

  @override
  String impTrRemove(int n) {
    return 'Zeile $n entfernen';
  }

  @override
  String get impTrLoad => 'Werte aus der Datei laden';

  @override
  String impTrLoaded(int count) {
    return '$count Werte aus der Datei hinzugefügt.';
  }

  @override
  String get impTrTruncated =>
      'Die Datei hat mehr als 500 verschiedene Werte: nur die ersten 500 wurden geladen.';

  @override
  String impTrRowCount(int count) {
    return '$count Zeilen';
  }

  @override
  String get impTrCompareHelp =>
      'Werte werden ohne umgebende Leerzeichen und ohne Beachtung der Groß-/Kleinschreibung verglichen. Lassen Sie das erste Feld leer, um leeren Zellen einen Standardwert zu geben.';

  @override
  String get impTrOtherwise => 'Andere Werte';

  @override
  String get impTrKeep => 'Unverändert lassen';

  @override
  String get impTrMakeEmpty => 'Leeren';

  @override
  String get impTrReportError => 'Als Fehler melden';

  @override
  String get impTrOtherwiseHelp =>
      'Gilt für nicht leere Werte außerhalb der Liste. Leere Zellen bleiben ohne Standardwert leer.';

  @override
  String get impTrNoEntries => 'Fügen Sie mindestens einen Wert hinzu.';

  @override
  String impTrTooMany(int max) {
    return 'Höchstens $max Werte.';
  }

  @override
  String impTrFromLong(int max) {
    return 'Höchstens $max Zeichen.';
  }

  @override
  String impTrToLong(int max) {
    return 'Höchstens $max Zeichen.';
  }

  @override
  String get impTrDuplicate =>
      'Dieser Wert steht zweimal in der Liste (Leerzeichen und Groß-/Kleinschreibung zählen nicht).';

  @override
  String get impDateHelp =>
      'Wählen Sie, wie die Datei Datumsangaben schreibt, z. B. 31/01/2026 ist DD/MM/YYYY. Die Zellen werden zu YYYY-MM-DD. Datumszellen einer Tabelle brauchen kein Format.';

  @override
  String get impDatePattern => 'Datumsmuster';

  @override
  String get impDateOther => 'Anderes Muster';

  @override
  String get impDateCustom => 'Ihr Muster';

  @override
  String get impDateCustomHelp =>
      'Verwenden Sie YYYY oder YY, MM oder M, DD oder D und Trennzeichen.';

  @override
  String get impDateTime => 'Werte können eine Uhrzeit enthalten';

  @override
  String get impDateTimeHelp =>
      'Uhrzeiten im Text werden geprüft und entfernt. Datumszellen mit Uhrzeit behalten ihre Uhrzeit.';

  @override
  String get impDatePreview => 'Vorschau';

  @override
  String get impDateNotRecognised => 'nicht erkannt';

  @override
  String get impDateNoSamples => 'Keine Beispielwerte zur Vorschau.';

  @override
  String get impDateErrEmpty => 'Geben Sie ein Datumsmuster ein.';

  @override
  String impDateErrTooLong(int max) {
    return 'Höchstens $max Zeichen.';
  }

  @override
  String impDateErrToken(String token) {
    return 'Unbekannter Teil „$token“ im Muster.';
  }

  @override
  String get impDateErrParts =>
      'Ein Muster braucht ein Jahr (YYYY oder YY), einen Monat (MM oder M) und einen Tag (DD oder D), je einmal.';

  @override
  String get impDateErrAdjacent =>
      'M und D müssen durch ein Trennzeichen von der nächsten Zahl getrennt sein, z. B. D/M/YYYY.';

  @override
  String get impLkHelp =>
      'Die Zellen enthalten die ID, die ein anderes System einem Datensatz gab. Sie werden zum Schlüssel dieses Datensatzes. Importieren Sie diese Datensätze zuerst, mit ihren externen IDs und derselben Quelle; Sie brauchen auch Leserechte dafür.';

  @override
  String get impLkEntity => 'Nachschlagen in';

  @override
  String get impLkSource => 'Quelle';

  @override
  String get impLkSourceHelp =>
      'Die Bezeichnung des anderen Systems, wie beim Import dieser Datensätze angegeben.';

  @override
  String get impLkNoEntities =>
      'Keine Entität, die Sie lesen dürfen, speichert externe Verweise.';

  @override
  String get impLkNoSources =>
      'Es wurden noch keine Datensätze dieser Art mit einer externen ID importiert. Importieren Sie sie zuerst, mit ihrer externen ID und einer Quelle.';

  @override
  String impLkSourcesInUse(String sources) {
    return 'In Verwendung: $sources';
  }

  @override
  String impLkNamesLong(int max) {
    return 'Die Quelle hat höchstens $max Zeichen.';
  }

  @override
  String get impSkipRaw =>
      'Bedingungen betrachten die Werte so, wie sie in der Datei stehen, vor jeder Änderung der Werte.';

  @override
  String get impProfExport => 'Profil exportieren…';

  @override
  String get impProfImport => 'Profil importieren…';

  @override
  String get impProfExportTitle => 'Ein Importprofil exportieren';

  @override
  String get impProfExportHelp =>
      'Ein Profil ist eine Datei mit den gespeicherten Zuordnungen, die Sie auswählen (Spalten, Änderungen von Werten, feste Werte, Bedingungen und Regeln), und den Zusatzfeldern, die sie verwenden. Es enthält keine importierten Datensätze und keine Angaben zum Unternehmen, aber feste Werte, Bedingungen und übersetzte Werte werden unverändert übernommen: Prüfen Sie diese, bevor Sie die Datei weitergeben.';

  @override
  String get impProfName => 'Name des Profils';

  @override
  String get impProfChoose => 'Gespeicherte Zuordnungen für das Profil';

  @override
  String get impProfNoMappings =>
      'Es gibt noch keine gespeicherten Zuordnungen. Speichern Sie zuerst eine Zuordnung im Schritt Spalten.';

  @override
  String impProfTooMany(int max) {
    return 'Ein Profil enthält höchstens $max Zuordnungen.';
  }

  @override
  String get impProfExportAction => 'Exportieren';

  @override
  String get impProfSaved => 'Profil gespeichert.';

  @override
  String get impProfWarnings => 'Gut zu wissen:';

  @override
  String get impProfImportTitle => 'Ein Importprofil importieren';

  @override
  String get impProfImportHelp =>
      'Wählen Sie eine Profildatei, um zu sehen, was ihr Import bewirken würde. Es wird nichts gespeichert, bis Sie Importieren wählen. Fehlende Zusatzfelder werden angelegt; vorhandene Felder und Zuordnungen werden nie ohne Ihre Zustimmung geändert.';

  @override
  String get impProfChooseFile => 'Profildatei wählen';

  @override
  String get impProfNotJson => 'Diese Datei ist kein JSON-Dokument.';

  @override
  String get impProfNotObject =>
      'Diese Datei ist kein Importprofil: Sie muss ein JSON-Objekt enthalten.';

  @override
  String get impProfApply => 'Importieren';

  @override
  String get impProfExisting =>
      'Gespeicherte Zuordnungen gleichen Namens, die abweichen';

  @override
  String get impProfExistingSkip =>
      'Die Zuordnungen dieses Unternehmens behalten';

  @override
  String get impProfExistingReplace =>
      'Durch die Zuordnungen des Profils ersetzen';

  @override
  String get impProfFields => 'Zusatzfelder';

  @override
  String get impProfMappings => 'Gespeicherte Zuordnungen';

  @override
  String get impProfCreated => 'Angelegt';

  @override
  String get impProfReplaced => 'Ersetzt';

  @override
  String get impProfSkipped => 'Behalten (weicht vom Profil ab)';

  @override
  String get impProfUnchanged => 'Bereits gleich';

  @override
  String get impProfExists => 'Besteht bereits, bleibt unverändert';

  @override
  String get impProfConflict => 'Problem';

  @override
  String get impProfWouldCreate => 'Wird angelegt';

  @override
  String get impProfWouldReplace => 'Wird ersetzt';

  @override
  String get impProfVerdictApplied => 'Das Profil wurde importiert.';

  @override
  String get impProfVerdictConflicts =>
      'Das Profil hat Probleme und kann nicht importiert werden. Es wurde nichts gespeichert.';

  @override
  String get impProfVerdictReady =>
      'Das Profil kann importiert werden. Es ist noch nichts gespeichert.';

  @override
  String get impProfVerdictNothing =>
      'Der Import dieses Profils mit den gewählten Optionen ändert nichts.';

  @override
  String get impSuggested => 'Vorgeschlagen';

  @override
  String get impNewField => 'Neues Zusatzfeld…';

  @override
  String impNewFieldFor(String column) {
    return 'Neues Zusatzfeld für $column';
  }

  @override
  String get impNewFields => 'Neue Zusatzfelder für nicht zugeordnete Spalten…';

  @override
  String get impNewFieldsTitle =>
      'Neue Zusatzfelder für nicht zugeordnete Spalten';

  @override
  String get impNewFieldLabel => 'Bezeichnung';

  @override
  String get impNewFieldKind => 'Art';

  @override
  String get impNewFieldOptions => 'Optionen, eine pro Zeile';

  @override
  String get impNewFieldReading => 'Die Werte der Spalte werden gelesen…';

  @override
  String impNewFieldValuesFailed(String error) {
    return 'Die Werte der Spalte konnten nicht gelesen werden, daher wird keine Art vorgeschlagen: $error';
  }

  @override
  String impNewFieldDateFormat(String pattern) {
    return 'Die Daten sind als $pattern geschrieben: Die Spalte wird mit diesem Muster gelesen.';
  }

  @override
  String get impNewFieldCreate => 'Anlegen';

  @override
  String get impNewFieldKeyTaken =>
      'Ein anderes Zusatzfeld dieser Entität hat diesen Schlüssel.';

  @override
  String get impNewFieldLabelInvalid =>
      'Geben Sie eine Bezeichnung mit 1 bis 200 Zeichen an.';

  @override
  String get impNewFieldOptionsInvalid =>
      'Eine Auswahl braucht 1 bis 200 Optionen mit je höchstens 200 Zeichen.';

  @override
  String impNewFieldCreated(String key, String column) {
    return 'Zusatzfeld $key angelegt und für $column gewählt.';
  }

  @override
  String impNewFieldExisted(String key, String column) {
    return 'Zusatzfeld $key gab es schon; es wurde für $column gewählt.';
  }

  @override
  String impNewFieldNotPaired(String key, String column) {
    return 'Zusatzfeld $key ist vorhanden, aber $column wurde ihm nicht zugeordnet: Wählen Sie es in der Liste der Spalte.';
  }

  @override
  String get impNewFieldsHelp =>
      'Markieren Sie die Spalten, für die ein Zusatzfeld angelegt werden soll. Jedes Feld wird nacheinander angelegt und für seine Spalte gewählt.';

  @override
  String get impNewFieldsNone => 'Jede Spalte hat ein Feld.';

  @override
  String get impNewFieldsCreateChecked => 'Markierte Felder anlegen';

  @override
  String impNewFieldsSelect(String column) {
    return 'Ein Zusatzfeld für $column anlegen';
  }

  @override
  String get impColLanguage => 'Sprache';

  @override
  String get impNewFieldsUndo => 'Rückgängig (dieses Feld löschen)';

  @override
  String get impNewFieldsRowCreated => 'Angelegt';

  @override
  String get impNewFieldsRowExisted => 'Gab es schon, für die Spalte gewählt';

  @override
  String get impNewFieldsRowNotPaired =>
      'Vorhanden, aber nicht für die Spalte gewählt: Wählen Sie es in der Liste';

  @override
  String impNewFieldsRowFailed(String error) {
    return 'Fehlgeschlagen: $error';
  }

  @override
  String impNewFieldsDone(int created, int failed) {
    return '$created angelegt, $failed fehlgeschlagen.';
  }

  @override
  String get impLeaveRow => 'Diese Zeile auslassen';

  @override
  String impLeaveRowHelp(String column, String value) {
    return 'Fügt unter Zeilen überspringen eine Bedingung hinzu: Jede Zeile, in der $column „$value“ ist, wird ausgelassen.';
  }

  @override
  String get impBlankValue => 'Ohne diesen Wert importieren';

  @override
  String impBlankValueHelp(String column, String value) {
    return 'Ändert die Werte von $column: „$value“ wird als leere Zelle gelesen. Bei einem vorhandenen Datensatz wird das Feld geleert oder behält seinen Wert, wenn es nicht leer sein darf.';
  }

  @override
  String get scanWithCamera => 'Mit der Kamera scannen';

  @override
  String get scanTorch => 'Licht';

  @override
  String scanCameraUnavailable(String error) {
    return 'Die Kamera kann nicht verwendet werden: $error';
  }

  @override
  String get scanFieldLabel => 'Scannen';

  @override
  String get scanFieldHint =>
      'Scannen, oder einen Code eingeben und Enter drücken';

  @override
  String get scanSettings => 'Scanner-Einstellungen';

  @override
  String get scanSettingsHelp =>
      'Diese Einstellungen gelten nur für dieses Gerät. Ein Scanner im Tastaturmodus sollte jeden Code mit Enter abschließen.';

  @override
  String get scanSettingsMaxGap =>
      'Längste Pause zwischen zwei Zeichen eines Scans (ms)';

  @override
  String get scanSettingsMinLength => 'Kürzester Code';

  @override
  String get scanSettingsSeparator =>
      'Zeichen, das der Scanner für das GS1-Trennzeichen sendet';

  @override
  String get scanSettingsIntentAction => 'Intent-Aktion (Android-Handheld)';

  @override
  String get scanSettingsIntentExtras =>
      'Intent-Extras mit dem Code, durch Kommas getrennt';

  @override
  String scanLocationSet(String location) {
    return 'Lagerplatz $location';
  }

  @override
  String scanAmbiguous(String code) {
    return '$code steht für mehrere Datensätze: bitte von Hand wählen.';
  }

  @override
  String scanDoesNotFit(String code) {
    return '$code passt hier nicht.';
  }

  @override
  String scanClearQuantityFirst(String code) {
    return '$code: Löschen Sie zuerst die Menge, die für einen anderen Artikel, eine andere Charge oder Einheit ist.';
  }

  @override
  String scanNotInStock(String code) {
    return '$code ist nicht auf Lager: keine solche Charge oder Serieneinheit zum Entnehmen.';
  }

  @override
  String productBarcodeGs1WithoutGtin(String code) {
    return '$code ist ein GS1-Code ohne GTIN; scannen oder tippen Sie den eigenen Barcode des Artikels.';
  }

  @override
  String scanNothingFound(String code) {
    return 'Unter dem Code $code ist nichts bekannt.';
  }

  @override
  String scanOtherProduct(String code, String product) {
    return '$code ist der Artikel $product, nicht der Artikel dieser Bewegung.';
  }

  @override
  String get productBarcodes => 'Barcodes';

  @override
  String get productBarcodeAdd => 'Barcode hinzufügen';

  @override
  String productBarcodeCheckDigit(String code, String kind, String digit) {
    return '$code sieht wie ein $kind aus, aber die Prüfziffer ist falsch: die letzte Ziffer müsste $digit sein.';
  }

  @override
  String productBarcodeTwice(String code) {
    return '$code ist bereits ein Barcode dieses Artikels.';
  }

  @override
  String countScanAt(String location) {
    return 'Scannen bei $location';
  }

  @override
  String countScanCounted(String product, String quantity, String location) {
    return '$product: $quantity gezählt bei $location';
  }

  @override
  String countScanWhichLocation(String product) {
    return '$product wird an mehreren Lagerplätzen gezählt: zuerst den Lagerplatz scannen.';
  }

  @override
  String countScanNoLine(String product) {
    return '$product hat hier noch keine Zeile: bitte hinzufügen.';
  }

  @override
  String get labelsPrint => 'Etiketten drucken';

  @override
  String get labelsSize => 'Etikettengröße';

  @override
  String get labelsSizeSheet => 'A4-Bogen, 3 × 8 Etiketten';

  @override
  String get locationBarcode => 'Code zum Scannen';

  @override
  String get tplDocLabels =>
      'Etiketten für Lagerplätze, Chargen, Seriennummern und Artikel';

  @override
  String get calTitle => 'Kalender';

  @override
  String get moduleCalendar => 'Kalender';

  @override
  String get moduleAccounting => 'Buchhaltung';

  @override
  String get calToday => 'Heute';

  @override
  String get calDay => 'Tag';

  @override
  String get calWeek => 'Woche';

  @override
  String get calMonth => 'Monat';

  @override
  String get calPrevious => 'Zurück';

  @override
  String get calNext => 'Weiter';

  @override
  String get calNewMeeting => 'Neuer Termin';

  @override
  String get calPlanMeeting => 'Termin planen';

  @override
  String get calPeople => 'Personen';

  @override
  String get calMe => 'Ich';

  @override
  String get calOnlyMe => 'Nur ich';

  @override
  String calPeopleCount(int count) {
    return '$count Personen';
  }

  @override
  String get calColleagues => 'Kollegen';

  @override
  String get calTeams => 'Teams';

  @override
  String get calShow => 'Anzeigen';

  @override
  String get calTruncated =>
      'Nicht alles wird angezeigt. Wählen Sie weniger Personen oder einen kürzeren Zeitraum.';

  @override
  String get calEmptyDay => 'Nichts geplant';

  @override
  String get calBusy => 'Belegt';

  @override
  String get calKindMeeting => 'Termin';

  @override
  String get calKindFieldJob => 'Einsatz';

  @override
  String get calKindActivity => 'Aktivität';

  @override
  String get calKindAbsence => 'Abwesenheit';

  @override
  String get calLoadFailed => 'Der Kalender konnte nicht geladen werden.';

  @override
  String get calRetry => 'Erneut versuchen';

  @override
  String get calAllDay => 'Ganztägig';

  @override
  String get calSettings => 'Kalendereinstellungen';

  @override
  String get calSettingsTimeZone => 'Meine Zeitzone';

  @override
  String calSettingsTimeZoneHint(String zone) {
    return 'Ohne eigene Zeitzone gilt die der Firma ($zone)';
  }

  @override
  String get calSettingsReminder => 'Erinnerung vor einem Termin';

  @override
  String get calReminderOff => 'Keine Erinnerung';

  @override
  String calReminderMinutes(int minutes) {
    return '$minutes Minuten vorher';
  }

  @override
  String get calSettingsMail =>
      'Mich per E-Mail über Einladungen und Änderungen informieren';

  @override
  String get calSettingsActivities => 'Mir meine fälligen Aktivitäten mailen';

  @override
  String get calSettingsCompanyZone => 'Zeitzone der Firma';

  @override
  String get calSettingsSaved => 'Einstellungen gespeichert';

  @override
  String get calMeetingNew => 'Neuer Termin';

  @override
  String get calMeetingEdit => 'Termin ändern';

  @override
  String get calFieldTitle => 'Titel';

  @override
  String get calStartDate => 'Erster Tag';

  @override
  String get calEndDate => 'Letzter Tag';

  @override
  String get calFrom => 'Von';

  @override
  String get calUntilTime => 'Bis';

  @override
  String get calDate => 'Datum';

  @override
  String get calTimeZone => 'Zeitzone';

  @override
  String calTimesIn(String zone) {
    return 'Zeiten in $zone';
  }

  @override
  String get calZoneHint =>
      'Der Kalender zeigt Zeiten in dieser Zeitzone. Ändern Sie sie in den Kalendereinstellungen.';

  @override
  String calMovedTo(String when) {
    return 'Besprechung verschoben auf $when';
  }

  @override
  String get calMoveHint =>
      'Halten Sie eine Ihrer Besprechungen gedrückt, um sie zu verschieben.';

  @override
  String get calZonePick => 'Zeitzone wählen';

  @override
  String get calZoneSearch => 'Nach Stadt oder Region suchen';

  @override
  String get calZoneNoMatch => 'Keine passende Zeitzone.';

  @override
  String calZoneCompany(String zone) {
    return 'Zeitzone der Firma ($zone)';
  }

  @override
  String get calRepeat => 'Wiederholen';

  @override
  String get calRepeatNone => 'Keine Wiederholung';

  @override
  String get calRepeatDaily => 'Täglich';

  @override
  String get calRepeatWeekly => 'Wöchentlich';

  @override
  String get calRepeatMonthly => 'Monatlich';

  @override
  String get calRepeatCustom => 'Eigene Regel (bleibt unverändert)';

  @override
  String get calRepeatEvery => 'Alle';

  @override
  String get calUnitDays => 'Tag(e)';

  @override
  String get calUnitWeeks => 'Woche(n)';

  @override
  String get calUnitMonths => 'Monat(e)';

  @override
  String get calRepeatOn => 'Am';

  @override
  String get calRepeatEnds => 'Endet';

  @override
  String get calEndsNever => 'Nie';

  @override
  String get calEndsOnDate => 'An einem Datum';

  @override
  String get calEndsAfter => 'Nach einer Anzahl';

  @override
  String get calCount => 'Mal';

  @override
  String get calLocation => 'Ort';

  @override
  String get calOnlineUrl => 'Link zur Online-Besprechung';

  @override
  String get calDescription => 'Beschreibung';

  @override
  String get calVisibility => 'Sichtbarkeit';

  @override
  String get calPublic => 'Öffentlich: Kollegen sehen die Details';

  @override
  String get calPrivate => 'Privat: andere sehen nur „belegt“';

  @override
  String get calAbout => 'Betrifft';

  @override
  String get calNoRecord => 'Nichts';

  @override
  String get calAttendees => 'Eingeladen';

  @override
  String get calAddColleague => 'Kollegen hinzufügen';

  @override
  String get calAddTeam => 'Team hinzufügen';

  @override
  String get calAddContact => 'Kontakt hinzufügen';

  @override
  String get calAddEmail => 'E-Mail-Adresse hinzufügen';

  @override
  String get calEmail => 'E-Mail-Adresse';

  @override
  String get calRequired => 'Erforderlich';

  @override
  String get calOptional => 'Optional';

  @override
  String get calRemove => 'Entfernen';

  @override
  String calConflict(String names) {
    return 'Zu dieser Zeit belegt: $names';
  }

  @override
  String get calNoConflict =>
      'Die eingeladenen Kolleginnen und Kollegen sind zu dieser Zeit frei.';

  @override
  String calOutsideHours(String names) {
    return 'Außerhalb der Arbeitszeit: $names';
  }

  @override
  String get calFindTime => 'Termin finden';

  @override
  String get calFindLength =>
      'Freie Zeiten werden für Termine von 5 Minuten bis zu einem Tag gesucht.';

  @override
  String get calNoFreeTime =>
      'Keine Termine innerhalb der Arbeitszeit in den zwei Wochen ab dem gewählten Tag gefunden.';

  @override
  String get calResources => 'Räume und Ressourcen';

  @override
  String get calResourcesHint =>
      'Räume, Fahrzeuge und Geräte, die mit einem Termin gebucht werden können. Jede wird jeweils von nur einem Termin gebucht; schalten Sie eine aus, um neue Buchungen zu verhindern.';

  @override
  String get calResourceRoom => 'Raum';

  @override
  String get calResourceVehicle => 'Fahrzeug';

  @override
  String get calResourceEquipment => 'Gerät';

  @override
  String get calResourceName => 'Name';

  @override
  String get calResourceCapacity => 'Plätze';

  @override
  String get calResourceAdd => 'Hinzufügen';

  @override
  String calResourceSeats(int count) {
    return '$count Plätze';
  }

  @override
  String get calErrTitle => 'Geben Sie einen Titel ein';

  @override
  String get calErrEnd => 'Das Ende muss nach dem Beginn liegen';

  @override
  String get calErrUrl => 'Der Link muss mit http:// oder https:// beginnen';

  @override
  String get calErrEmail => 'Keine gültige E-Mail-Adresse';

  @override
  String get calErrCount => 'Geben Sie eine Zahl ab 1 ein';

  @override
  String get calErrWeekdays => 'Wählen Sie mindestens einen Wochentag';

  @override
  String get calErrUntil =>
      'Der letzte Tag darf nicht vor dem ersten Termin liegen';

  @override
  String calOrganizer(String name) {
    return 'Organisator: $name';
  }

  @override
  String get calYourAnswer => 'Ihre Antwort';

  @override
  String get calAccept => 'Zusagen';

  @override
  String get calTentative => 'Vielleicht';

  @override
  String get calDecline => 'Absagen';

  @override
  String get calRespNeedsAction => 'Noch keine Antwort';

  @override
  String get calRespAccepted => 'Zugesagt';

  @override
  String get calRespDeclined => 'Abgesagt';

  @override
  String get calRespTentative => 'Vielleicht';

  @override
  String get calEdit => 'Ändern';

  @override
  String get calCancelMeeting => 'Termin absagen';

  @override
  String calCancelConfirm(String title) {
    return '„$title“ absagen? Kunden und externe Gäste mit E-Mail-Adresse erhalten eine Absage für ihren Kalender; Kolleginnen und Kollegen werden informiert, wenn sie Termin-E-Mails erhalten.';
  }

  @override
  String get calKeep => 'Behalten';

  @override
  String get calScopeTitle => 'Wiederkehrender Termin';

  @override
  String get calScopeChange => 'Welche Termine möchten Sie ändern?';

  @override
  String get calScopeCancel => 'Welche Termine möchten Sie absagen?';

  @override
  String get calScopeThis => 'Nur diesen Termin';

  @override
  String get calScopeFollowing => 'Diesen und die folgenden';

  @override
  String get calScopeAll => 'Alle Termine';

  @override
  String calOpenRecord(String label) {
    return '$label öffnen';
  }

  @override
  String get calJoin => 'Online teilnehmen';

  @override
  String get calSaved => 'Termin gespeichert';

  @override
  String get calCancelled => 'Termin abgesagt';

  @override
  String get calAnswered => 'Antwort gesendet';

  @override
  String get calClose => 'Schließen';

  @override
  String get calSave => 'Speichern';

  @override
  String get calRepeating => 'Wiederkehrend';

  @override
  String get calOrganizerShort => 'Organisator';

  @override
  String get calPickDate => 'Datum wählen';

  @override
  String get calPickTime => 'Uhrzeit wählen';

  @override
  String chatterMeetingScheduled(String who, String title) {
    return '$who hat den Termin „$title“ angesetzt';
  }

  @override
  String chatterMeetingRescheduled(String who, String title) {
    return '$who hat die Zeit des Termins „$title“ geändert';
  }

  @override
  String chatterMeetingCancelled(String who, String title) {
    return '$who hat den Termin „$title“ abgesagt';
  }

  @override
  String get calSettingsInvites => 'Einladungen als Kalenderdatei';

  @override
  String get calSettingsInvitesHint =>
      'Erhalten Sie eine echte Einladung, die Ihr Kalenderprogramm einträgt und beantwortet, statt einer einfachen E-Mail';

  @override
  String get calFeedTitle => 'In Ihrer Kalender-App abonnieren';

  @override
  String get calFeedHint =>
      'Ein privater Link zu Ihren Terminen, von vor 30 Tagen bis ein Jahr im Voraus. Wer den Link hat, kann sie lesen.';

  @override
  String get calFeedNone => 'Sie haben noch keinen Link.';

  @override
  String calFeedActive(String date) {
    return 'Link erstellt am $date.';
  }

  @override
  String get calFeedCreate => 'Link erstellen';

  @override
  String get calFeedRotate => 'Neuer Link';

  @override
  String get calFeedRevoke => 'Link widerrufen';

  @override
  String get calFeedCopy => 'Link kopieren';

  @override
  String get calFeedCopied => 'Kopiert';

  @override
  String get calFeedShownOnce =>
      'Kopieren Sie den Link jetzt und fügen Sie ihn in Ihrer Kalender-App als Abonnement hinzu: Er wird nur einmal angezeigt. Ein neuer Link ersetzt den alten.';

  @override
  String get calFeedRevoked => 'Der Link funktioniert nicht mehr.';

  @override
  String chatterMeetingAnswered(String who, String answer, String title) {
    return '$who hat auf die Einladung zu „$title“ mit „$answer“ geantwortet';
  }

  @override
  String get calErrInterval => 'Geben Sie ein Intervall ab 1 ein';

  @override
  String get calErrOccurrenceOnly =>
      'Nur für diesen Termin können Sie Zeit, Titel, Ort, Link und Beschreibung ändern. Um ganztägig, die Gäste, die Sichtbarkeit, die Zeitzone oder die Wiederholung zu ändern, wählen Sie die folgenden oder alle Termine.';

  @override
  String calRepeatOnZone(String zone) {
    return 'Am (Tage in $zone)';
  }

  @override
  String get calSettingsMicrosoft =>
      'Meine Termine in meinen Microsoft 365-Kalender übernehmen';

  @override
  String get calSettingsMicrosoftHint =>
      'Termine, die Sie ab jetzt organisieren, kommen in den Outlook-Kalender Ihrer E-Mail-Adresse in TradoCraft; Outlook verschickt die Einladungen und sammelt die Antworten. Ein Termin, der sich so wiederholt, wie Outlook es nicht kann (zum Beispiel am 31.), behält seine Einladungen per E-Mail.';

  @override
  String get calMicrosoftTitle => 'Microsoft 365-Kalender';

  @override
  String get calMicrosoftHint =>
      'Die Entra-Anwendung des Unternehmens (Anwendungsberechtigung Calendars.ReadWrite). Der Worker liest ihr Geheimnis aus MAILBOX_SECRET_<Name>, freigegeben durch MAILBOX_BIND_<Name>, wie bei einem Helpdesk-Postfach.';

  @override
  String get calMicrosoftTenant => 'Mandant (Verzeichnis-ID oder Domäne)';

  @override
  String get calMicrosoftClient => 'Anwendungs-ID (Client)';

  @override
  String get calMicrosoftSecretRef => 'Name des Geheimnisses';

  @override
  String get calMicrosoftActive => 'Synchronisierung eingeschaltet';

  @override
  String get calMicrosoftSave => 'Verbindung speichern';

  @override
  String get calMicrosoftRemove => 'Verbindung entfernen';

  @override
  String get calMicrosoftSaved => 'Verbindung gespeichert.';

  @override
  String calMicrosoftError(String error) {
    return 'Letzter Versuch fehlgeschlagen: $error';
  }

  @override
  String calMicrosoftOk(String at) {
    return 'Zuletzt synchronisiert: $at';
  }

  @override
  String get calMicrosoftWaiting => 'Noch nicht synchronisiert.';

  @override
  String get calSettingsGoogle =>
      'Meine Termine in meinen Google-Kalender übernehmen';

  @override
  String get calSettingsGoogleHint =>
      'Termine, die Sie ab jetzt organisieren, kommen in den Google-Kalender Ihrer E-Mail-Adresse in TradoCraft; Google verschickt die Einladungen und sammelt die Antworten. Ihre Termine gehen in einen Kalender: Microsoft 365 oder Google.';

  @override
  String get calGoogleTitle => 'Google-Kalender';

  @override
  String get calGoogleHint =>
      'Das Dienstkonto des Unternehmens in Google Workspace, mit domänenweiter Delegierung für den Bereich https://www.googleapis.com/auth/calendar.events. Der Worker liest seinen Schlüssel (die JSON-Schlüsseldatei) aus MAILBOX_SECRET_<Name>, freigegeben durch MAILBOX_BIND_<Name>.';

  @override
  String get calGoogleAccount => 'Dienstkonto (Adresse)';

  @override
  String get accTitle => 'Buchhaltung';

  @override
  String get accEntries => 'Buchungen';

  @override
  String get accEntry => 'Buchungssatz';

  @override
  String get accChart => 'Kontenplan';

  @override
  String get accJournals => 'Journale';

  @override
  String get accJournal => 'Journal';

  @override
  String get accKind => 'Art';

  @override
  String get accKindAsset => 'Aktiva';

  @override
  String get accKindLiability => 'Passiva';

  @override
  String get accKindEquity => 'Eigenkapital';

  @override
  String get accKindIncome => 'Ertrag';

  @override
  String get accKindExpense => 'Aufwand';

  @override
  String get accKindFixedWhenUsed =>
      'Die Art kann nicht mehr geändert werden, sobald das Konto Buchungen hat.';

  @override
  String get accSubkind => 'Unterart';

  @override
  String get accSubkindHint =>
      'Zum Beispiel receivable, payable, bank, cash, stock oder vat';

  @override
  String get accReconcilable => 'Abstimmbar';

  @override
  String get accNewAccount => 'Neues Konto';

  @override
  String get accLedger => 'Kontoblatt';

  @override
  String get accNewJournal => 'Neues Journal';

  @override
  String get accJournalGeneral => 'Allgemein';

  @override
  String get accJournalSales => 'Verkauf';

  @override
  String get accJournalPurchase => 'Einkauf';

  @override
  String get accJournalBank => 'Bank';

  @override
  String get accJournalCash => 'Kasse';

  @override
  String get accJournalStock => 'Lager';

  @override
  String get accJournalOpening => 'Eröffnung';

  @override
  String get accJournalClosing => 'Abschluss';

  @override
  String get accDraft => 'Entwurf';

  @override
  String get accPosted => 'Gebucht';

  @override
  String get accNumber => 'Nummer';

  @override
  String get accReference => 'Referenz';

  @override
  String get accMemo => 'Buchungstext';

  @override
  String get accDebit => 'Soll';

  @override
  String get accCredit => 'Haben';

  @override
  String get accBalance => 'Saldo';

  @override
  String get accAccount => 'Konto';

  @override
  String get accAccountHint => 'Nummer oder Name';

  @override
  String get accLabel => 'Bezeichnung';

  @override
  String get accNewEntry => 'Neue Buchung';

  @override
  String get accAddLine => 'Zeile hinzufügen';

  @override
  String get accRemoveLine => 'Zeile entfernen';

  @override
  String get accSaveDraft => 'Entwurf speichern';

  @override
  String get accPost => 'Buchen';

  @override
  String get accEntryPosted => 'Die Buchung ist gebucht.';

  @override
  String get accReverse => 'Stornieren';

  @override
  String get accReversalOf => 'Storno von';

  @override
  String get accReversedBy => 'Storniert durch';

  @override
  String get accSourceDocument => 'Ursprungsbeleg';

  @override
  String get accDeleteDraft => 'Entwurf löschen';

  @override
  String get accDeleteDraftConfirm =>
      'Diesen Buchungsentwurf löschen? Das kann nicht rückgängig gemacht werden.';

  @override
  String get accEntryChangedElsewhere =>
      'Diese Buchung wurde von jemand anderem geändert. Laden Sie sie neu, um die aktuelle Fassung zu sehen.';

  @override
  String get accJournalRequired => 'Wählen Sie ein Journal.';

  @override
  String get accDateInvalid => 'Geben Sie ein Datum als TT/MM/JJJJ ein.';

  @override
  String get accAccountRequired =>
      'Jede Zeile mit einem Betrag braucht ein Konto.';

  @override
  String get accAmountInvalid =>
      'Ein Betrag ist keine Zahl; korrigieren oder leeren Sie ihn.';

  @override
  String get accBalanced => 'Ausgeglichen';

  @override
  String get accEntryShortcuts =>
      'Strg+S speichert den Entwurf, Strg+Enter bucht ihn, Strg+L fügt eine Zeile hinzu; Enter im letzten Haben-Feld ebenfalls.';

  @override
  String get accOpening => 'Anfangssaldo';

  @override
  String get accClosing => 'Endsaldo';

  @override
  String get accLedgerEmpty => 'Keine gebuchten Zeilen.';

  @override
  String get accLedgerTruncated =>
      'Es werden nur die ersten Zeilen gezeigt; schränken Sie den Zeitraum ein, um den Rest zu sehen.';

  @override
  String accOutOfBalance(String amount) {
    return 'Nicht ausgeglichen, Differenz $amount';
  }

  @override
  String get accPosting => 'Buchung';

  @override
  String get accAutomaticPosting => 'Automatische Buchung';

  @override
  String get accAutomaticPostingHint =>
      'Ausgangsrechnungen und Gutschriften werden beim Buchen des Belegs ins Hauptbuch übernommen, Wareneingänge beim Erfassen und Eingangsrechnungen bei der Freigabe. Sie lässt sich erst einschalten, wenn jede Buchungsrolle ein Konto hat.';

  @override
  String get accSetupTitle => 'Mit einem Standardsatz von Konten beginnen';

  @override
  String get accSetupHint =>
      'Fügt einen allgemeinen Kontenplan, die Journale, ein Konto für jede Buchungsrolle, die Steuersätze Ihres Landes und ein Geschäftsjahr für dieses Kalenderjahr hinzu. Was schon da ist, bleibt unverändert.';

  @override
  String get accSetupRun => 'Buchhaltung einrichten';

  @override
  String accSetupDone(int accounts, int journals) {
    return 'Die Buchhaltung ist eingerichtet: $accounts Konten und $journals Journale hinzugefügt.';
  }

  @override
  String get accBackfill => 'Frühere Belege buchen';

  @override
  String get accBackfillHint =>
      'Bucht, was erfasst wurde, während die automatische Buchung aus war, jeden Beleg an seinem eigenen Datum, mit den Konten, die jetzt zugeordnet sind: prüfen Sie diese zuerst. Sie sehen zuerst, was gebucht würde.';

  @override
  String accBackfillPreview(int count) {
    return '$count Buchungen würden erstellt. Ihre Daten brauchen offene Perioden.';
  }

  @override
  String accBackfillDone(int count) {
    return '$count Buchungen erstellt.';
  }

  @override
  String get accBackfillNothing => 'Es gibt keine früheren Belege zu buchen.';

  @override
  String get accBackfillBlocked =>
      'Diese können nicht automatisch gebucht werden, weil die Buchung des Belegs in Klammern storniert wurde oder auf einem anderen Konto steht. Buchen Sie sie von Hand:';

  @override
  String get accBackfillRun => 'Buchen';

  @override
  String accBackfillKind(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'customer_invoice': 'Ausgangsrechnungen',
      'customer_credit_note': 'Gutschriften',
      'goods_receipt': 'Wareneingänge',
      'stock_opening_value': 'Anfangswert des Bestands',
      'delivery_note': 'Lieferungen',
      'production_order': 'Fertigungsaufträge',
      'stock_count': 'Inventuren',
      'stock_move': 'Lagerbewegungen',
      'supplier_invoice': 'Eingangsrechnungen',
      'replaced_invoice_lines': 'Neubewertungen ersetzter Rechnungszeilen',
      'landed_cost': 'Bezugsnebenkosten',
      'deleted_landed_cost':
          'Zurückgenommene Bezugsnebenkosten gelöschter Rechnungen',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get accExports => 'Exporte';

  @override
  String get accExportHint =>
      'Exportiert die gebuchten, noch nicht exportierten Buchungssätze für Ihr Buchhaltungsprogramm, als CSV oder XML. Jeder Buchungssatz kommt in genau einen Export; eine frühere Datei kann erneut heruntergeladen werden.';

  @override
  String accExportPending(int count, String total) {
    return '$count Buchungssätze zu exportieren, $total im Soll.';
  }

  @override
  String get accExportNothing =>
      'Es sind keine gebuchten Buchungssätze mehr zu exportieren.';

  @override
  String get accExportRun => 'Exportieren';

  @override
  String get accExportAllJournals => 'Alle Journale';

  @override
  String accExportDone(int number, int count) {
    return 'Export $number enthält $count Buchungssätze.';
  }

  @override
  String accExportNumber(int number) {
    return 'Export $number';
  }

  @override
  String accExportLine(int count, String total, String name, String date) {
    return '$count Buchungssätze, $total, von $name am $date';
  }

  @override
  String get accExportNone => 'Noch keine Exporte.';

  @override
  String get accExportDownload => 'Herunterladen';

  @override
  String get accBank => 'Bank';

  @override
  String get accBankHint =>
      'Importieren Sie die Auszüge Ihrer Bank und geben Sie an, was jede Bewegung ist. Es wird nichts gebucht, bevor Sie es bestätigen.';

  @override
  String get accBankImport => 'Auszug importieren';

  @override
  String accBankImported(int count) {
    return 'Importierte Auszüge: $count';
  }

  @override
  String get accBankAccounts => 'Bankkonten';

  @override
  String get accBankNoAccounts =>
      'Fügen Sie zuerst Ihr Bankkonto hinzu und importieren Sie dann die Auszüge.';

  @override
  String get accBankNewAccount => 'Neues Bankkonto';

  @override
  String get accBankJournalNeeded => 'Bankjournal';

  @override
  String get accBankNoJournal =>
      'Es gibt kein Bankjournal mit einem Standardkonto. Fügen Sie zuerst eines unter Journale hinzu.';

  @override
  String get accBankJournalOff =>
      'Dieses Journal ist deaktiviert oder hat kein Standardkonto. Wählen Sie ein anderes oder deaktivieren Sie das Bankkonto.';

  @override
  String get accBankNone => 'Noch keine Auszüge.';

  @override
  String accBankToDo(int open, int lines) {
    return '$open von $lines offen';
  }

  @override
  String get accBankDone => 'Fertig';

  @override
  String get accBankGap => 'Ein Auszug vor diesem fehlt.';

  @override
  String accBankDuplicate(String date) {
    return 'Steht auch auf dem Auszug vom $date. Nichts zu tun.';
  }

  @override
  String accBankMaybeDuplicate(String date) {
    return 'Steht vielleicht auch auf dem Auszug vom $date. Ist es dieselbe Zahlung?';
  }

  @override
  String get accBankSamePayment => 'Dieselbe Zahlung';

  @override
  String accBankDuplicates(int count) {
    return '$count auch auf einem anderen Auszug';
  }

  @override
  String accBankBalance(String opening, String closing) {
    return 'Saldo $opening → $closing';
  }

  @override
  String get accBankAll => 'Alle Auszüge';

  @override
  String accBankConfirmCertain(int count) {
    return '$count sichere bestätigen';
  }

  @override
  String get accBankDelete => 'Auszug löschen';

  @override
  String get accBankDeleteAsk =>
      'Diesen Auszug löschen? Sie können ihn erneut importieren.';

  @override
  String get accBankCertain => 'Sicher';

  @override
  String get accBankLikely => 'Bitte prüfen';

  @override
  String get accBankWhyReference => 'Zahlungsreferenz';

  @override
  String get accBankWhyBatch => 'Zahlungsreferenzen der Sammelbuchung';

  @override
  String accBankWhyRegistered(String number) {
    return 'bereits erfasst als $number';
  }

  @override
  String get accBankWhyNumber => 'Rechnungsnummer im Text';

  @override
  String get accBankWhyAccount => 'Konto schon verwendet';

  @override
  String get accBankConfirm => 'Bestätigen';

  @override
  String get accBankMatch => 'Zuordnen…';

  @override
  String accBankLinked(String number) {
    return 'Verknüpft mit $number';
  }

  @override
  String accBankBooked(String number) {
    return 'Gebucht als $number';
  }

  @override
  String get accBankUndoAsk =>
      'Rückgängig machen? Die Buchung wird storniert und die Posten sind wieder offen.';

  @override
  String accBankBatch(int count) {
    return 'Sammelbuchung mit $count';
  }

  @override
  String get accBankPartner => 'Kunde oder Lieferant suchen';

  @override
  String get accBankForPartner => 'Betrag für diese Posten';

  @override
  String accBankSettles(String currency) {
    return 'Gleicht aus in $currency';
  }

  @override
  String accBankRest(String amount) {
    return '$amount geht auf ein Konto:';
  }

  @override
  String get accBankRestLabel => 'Beschreibung';

  @override
  String accBankAdvance(String name) {
    return 'Keine Posten gewählt: Der Betrag bleibt für $name offen.';
  }

  @override
  String get accBankBook => 'Buchen';

  @override
  String get accOpenItems => 'Offene Posten';

  @override
  String get accOpenItemsHint =>
      'Rechnungen, Eingangsrechnungen und Zahlungen, die noch nicht ausgeglichen sind. Wählen Sie Posten eines Partners, um sie auszugleichen oder um zu erfassen, was dafür eingegangen oder bezahlt wurde.';

  @override
  String get accOpenCustomers => 'Kunden';

  @override
  String get accOpenSuppliers => 'Lieferanten';

  @override
  String get accOpenNone => 'Nichts ist offen.';

  @override
  String accOpenDue(String date) {
    return 'fällig $date';
  }

  @override
  String accOpenResidual(String residual, String amount) {
    return '$residual offen von $amount';
  }

  @override
  String accOpenSelected(int count, String total) {
    return '$count ausgewählt, $total';
  }

  @override
  String get accOnePartner => 'Wählen Sie Posten eines Partners.';

  @override
  String get accReconcile => 'Ausgleichen';

  @override
  String get accReconciled => 'Der Ausgleich ist gespeichert.';

  @override
  String get accUndo => 'Rückgängig';

  @override
  String get accRegisterPayment => 'Zahlung erfassen';

  @override
  String get accPaymentDiscount => 'Skonto';

  @override
  String get accPaymentReference => 'Referenz';

  @override
  String accPaymentRegistered(String number) {
    return '$number ist erfasst.';
  }

  @override
  String get accAccountMappings => 'Kontenzuordnungen';

  @override
  String get accTaxMappings => 'Steuerzuordnungen';

  @override
  String get accAddOverride => 'Abweichung hinzufügen';

  @override
  String get accCompanyWide => 'Ganzes Unternehmen';

  @override
  String get accNoAccount => 'Kein Konto';

  @override
  String get accRole => 'Buchungsrolle';

  @override
  String get accDirection => 'Richtung';

  @override
  String get accDirectionSales => 'Verkauf';

  @override
  String get accDirectionPurchase => 'Einkauf';

  @override
  String get accVatRate => 'MwSt.-Satz';

  @override
  String get accTaxCode => 'Steuerschlüssel';

  @override
  String get accBaseTags => 'Kennzeichen der Bemessungsgrundlage';

  @override
  String get accTaxTags => 'Kennzeichen der MwSt.';

  @override
  String get accTagsHint => 'Durch Kommas getrennt';

  @override
  String get accNewTaxMapping => 'Neue Steuerzuordnung';

  @override
  String get accRemoveMappingConfirm => 'Diese Zuordnung entfernen?';

  @override
  String signInWith(String name) {
    return 'Anmelden mit $name';
  }

  @override
  String get signInOrOther => 'oder';

  @override
  String get signInWaiting =>
      'Fahren Sie im Browser fort. Dieses Fenster wartet, bis Sie sich dort angemeldet haben.';

  @override
  String get signInNoBrowserHint =>
      'Kein Browser geöffnet? Kopieren Sie den Link und öffnen Sie ihn selbst.';

  @override
  String get signInCopyLink => 'Link kopieren';

  @override
  String get signInLinkCopied => 'Link kopiert';

  @override
  String get signInErrNoBrowserAnswer =>
      'Vom Browser kam keine Antwort. Der Identitätsanbieter akzeptiert die Anmeldeadresse dieser App möglicherweise nicht; wenden Sie sich an Ihre Administration.';

  @override
  String get signInErrRejected =>
      'Der Identitätsanbieter hat die Anmeldung abgelehnt.';

  @override
  String get signInErrUnreachable =>
      'Der Identitätsanbieter ist nicht erreichbar. Prüfen Sie die Verbindung und versuchen Sie es erneut.';

  @override
  String get signInErrInsecure =>
      'Anmeldetoken werden nicht über eine unverschlüsselte Verbindung an einen anderen Rechner gesendet. Verwenden Sie eine https://-Adresse (reines http ist nur für localhost erlaubt).';

  @override
  String get signInExpired =>
      'Ihre Anmeldung ist abgelaufen. Melden Sie sich erneut an, um fortzufahren.';

  @override
  String get signInMemoryOnly =>
      'Die Anmeldung konnte auf diesem Gerät nicht sicher gespeichert werden; sie gilt daher nur, bis die App geschlossen wird.';

  @override
  String get finMatchOverCredited => 'schreibt mehr gut als berechnet';

  @override
  String get finCreditNote => 'Gutschrift';

  @override
  String get finLandedSpread => 'Auf Wareneingänge verteilen';

  @override
  String get finLandedCosts => 'Bezugsnebenkosten';

  @override
  String get finLandedHelp =>
      'Die Kosten werden Teil des Werts der gewählten Waren. Für Waren, die das Lager schon verlassen haben, werden sie als Preisdifferenz gebucht.';

  @override
  String get finLandedBasis => 'Verteilen nach';

  @override
  String get finLandedByValue => 'Wert';

  @override
  String get finLandedByQuantity => 'Menge';

  @override
  String get finLandedByWeight => 'Gewicht';

  @override
  String get finLandedSearch =>
      'Wareneingang, Bestellung, Lieferant oder Produkt suchen';

  @override
  String get finLandedNone => 'Keine Wareneingänge gefunden.';

  @override
  String get finLandedPreview => 'Verteilung anzeigen';

  @override
  String finLandedChosen(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Zeilen gewählt',
      one: '1 Zeile gewählt',
      zero: 'Nichts gewählt',
    );
    return '$_temp0';
  }

  @override
  String get finLandedShare => 'Anteil';

  @override
  String get finLandedInStock => 'Im Bestandswert';

  @override
  String get finLandedIssued => 'Preisdifferenz';

  @override
  String finLandedEarlier(String amount) {
    return 'schon $amount Bezugsnebenkosten';
  }

  @override
  String get finLandedNoWeight => 'kein Gewicht';

  @override
  String get finLandedTakeBack => 'Zurücknehmen';

  @override
  String get finLandedTakeBackConfirm =>
      'Was von den Kosten noch im Bestand steckt, verlässt den Bestandswert, und der ganze Betrag ist wieder Aufwand. Danach können Sie ihn anders verteilen.';

  @override
  String finLandedTakenBack(String date) {
    return 'Zurückgenommen am $date';
  }

  @override
  String get finCreateCreditNote => 'Gutschrift erfassen';

  @override
  String finCreditsInvoice(String number) {
    return 'Schreibt Rechnung $number gut';
  }

  @override
  String get finCreditNoteHelp =>
      'Erfassen Sie, was der Lieferant je Rechnungsposition gutschreibt. Leere Positionen werden nicht gutgeschrieben.';

  @override
  String get finCreditNoteNoLines =>
      'Geben Sie bei mindestens einer Position eine Menge ein.';

  @override
  String get finCreditNoteNumber => 'Gutschriftsnummer';

  @override
  String get finCreditNotes => 'Gutschriften';

  @override
  String get payRuns => 'Zahlläufe';

  @override
  String get payHint =>
      'Ein Zahllauf bezahlt die freigegebenen Lieferantenrechnungen, die bis zu einem Datum fällig sind, abzüglich ihrer Gutschriften, in einer SEPA-Überweisungsdatei. Eine zweite Person gibt den Lauf frei, bevor die Datei erstellt wird, außer die Finanzeinstellungen lassen eine Person allein zahlen; die Zahlung des Sammelauftrags im Kontoauszug bucht ihn dann.';

  @override
  String get payNew => 'Neuer Zahllauf';

  @override
  String get payNone => 'Noch keine Zahlläufe.';

  @override
  String get payNoBankAccount =>
      'Erfassen Sie zuerst ein Bankkonto in Euro mit einem aktiven Bankjournal unter Buchhaltung › Kontoauszüge.';

  @override
  String paySkipped(String reasons) {
    return 'Nicht in diesem Lauf: $reasons';
  }

  @override
  String get payStatusDraft => 'Entwurf';

  @override
  String get payStatusApproved => 'Freigegeben';

  @override
  String get payStatusExported => 'Datei erstellt';

  @override
  String get payStatusExecuted => 'Ausgeführt';

  @override
  String get payStatusCancelled => 'Storniert';

  @override
  String payExecutionOn(String date) {
    return 'Bezahlt am $date';
  }

  @override
  String payPlannedOn(String date) {
    return 'Zu zahlen am $date';
  }

  @override
  String payDueByOn(String date) {
    return 'Fällig bis $date';
  }

  @override
  String payTransfers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Überweisungen',
      one: '1 Überweisung',
      zero: 'keine Überweisungen',
    );
    return '$_temp0';
  }

  @override
  String get payBankAccount => 'Zahlen von';

  @override
  String get payDueBy => 'Rechnungen fällig bis';

  @override
  String get payExecutionDate => 'Tag, an dem die Bank zahlt';

  @override
  String get payPrepare => 'Vorbereiten';

  @override
  String get payApprove => 'Freigeben';

  @override
  String get payExport => 'Datei erstellen';

  @override
  String get payDownload => 'Datei herunterladen';

  @override
  String get payExecute => 'Als bezahlt buchen';

  @override
  String get payCancelRun => 'Lauf stornieren';

  @override
  String payCancelTitle(String number) {
    return '$number stornieren?';
  }

  @override
  String get payCancelBody =>
      'Seine Rechnungen sind wieder offen und können in einem anderen Lauf bezahlt werden.';

  @override
  String get payNotUploaded => 'Die Datei wurde nicht bei der Bank hochgeladen';

  @override
  String get payRemove => 'Aus dem Lauf nehmen';

  @override
  String get payRemoved => 'herausgenommen';

  @override
  String payRejectTitle(String supplier) {
    return '$supplier aus dem Lauf nehmen?';
  }

  @override
  String get payRejectBody =>
      'Nur für eine Überweisung, die die Bank abgelehnt hat. Ihre Rechnungen sind wieder offen, und die Datei dieses Laufs kann nicht mehr heruntergeladen werden. Wurde die Datei noch nicht hochgeladen, stornieren Sie stattdessen den Lauf.';

  @override
  String get payBankRejected => 'Die Bank hat diese Überweisung abgelehnt';

  @override
  String get payUndo => 'Buchung rückgängig machen';

  @override
  String payUndoTitle(String number) {
    return 'Buchung von $number rückgängig machen?';
  }

  @override
  String get payUndoBody =>
      'Die Buchung wird storniert, und die Rechnungen sind wieder in Zahlung.';

  @override
  String get payCreditNote => 'Gutschrift';

  @override
  String payDue(String date) {
    return 'Fällig $date';
  }

  @override
  String payEntry(String number) {
    return 'Buchung $number';
  }

  @override
  String get sbaTitle => 'Bankkonten der Lieferanten';

  @override
  String get sbaHint =>
      'Zahlläufe bezahlen Lieferanten auf diese Konten. Ein neues oder geändertes Konto wird erst bezahlt, wenn eine zweite Person es bestätigt hat, am besten durch einen Anruf beim Lieferanten unter einer Nummer, die Sie schon hatten. Lassen die Finanzeinstellungen eine Person allein zahlen, bestätigt diese es selbst.';

  @override
  String get sbaAdd => 'Bankkonto hinzufügen';

  @override
  String get sbaNone => 'Keine Bankkonten von Lieferanten.';

  @override
  String get sbaUnconfirmedOnly => 'Wartet auf Bestätigung';

  @override
  String get sbaUnconfirmed => 'Wartet auf Bestätigung';

  @override
  String get sbaConfirmed => 'Bestätigt';

  @override
  String sbaChangedOn(String date) {
    return 'geändert am $date';
  }

  @override
  String sbaConfirmedOn(String date) {
    return 'bestätigt am $date';
  }

  @override
  String get sbaConfirm => 'Bestätigen';

  @override
  String sbaConfirmTitle(String supplier) {
    return 'Das Konto von $supplier bestätigen?';
  }

  @override
  String sbaConfirmBody(String iban) {
    return 'Bestätigen Sie erst, wenn Sie $iban selbst beim Lieferanten geprüft haben.';
  }

  @override
  String sbaDeleteConfirm(String supplier) {
    return 'Das Bankkonto von $supplier entfernen?';
  }

  @override
  String get sbaIban => 'IBAN';

  @override
  String get sbaBic => 'BIC (optional)';

  @override
  String get sbaHolder => 'Kontoinhaber (optional)';

  @override
  String get sbaHolderHelp => 'Wenn er vom Namen des Lieferanten abweicht';

  @override
  String get sbaNeedsConfirmation =>
      'Eine zweite Person bestätigt das Konto, bevor es bezahlt wird, außer eine Person darf allein zahlen.';

  @override
  String get finPaymentInPayment => 'In Zahlung';

  @override
  String get finPaymentsOnePerson => 'Eine Person darf allein zahlen';

  @override
  String get finPaymentsOnePersonHelp =>
      'Erlaubt, dass wer einen Zahllauf vorbereitet hat, ihn freigibt, und wer ein Lieferantenbankkonto erfasst hat, es bestätigt. Nur für Unternehmen mit einer einzigen Person in der Buchhaltung.';

  @override
  String get finRemittanceReference => 'Zahlungsreferenz';

  @override
  String get finRemittanceReferenceHelp =>
      'Die Referenz, mit der der Lieferant bezahlt werden will: +++090/9337/55493+++, RF… oder ein Text; ein Zahllauf sendet sie, wenn die Überweisung nur diese Rechnung bezahlt';

  @override
  String accBankWhyRun(String number, int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Überweisungen',
      one: '1 Überweisung',
    );
    return 'Zahllauf $number, $_temp0';
  }

  @override
  String get tplDocCustomerStatement => 'Übersicht offener Posten für Kunden';

  @override
  String get accAged => 'Altersstruktur';

  @override
  String get accAgedHint =>
      'Was am Ende eines Tages offen ist, nach Dauer der Überfälligkeit, in der Unternehmenswährung. Zahlungen und Gutschriften, die noch keine Rechnung ausgleichen, werden abgezogen. Wählen Sie eine Zeile für ihre Posten.';

  @override
  String accAgedOn(String date) {
    return 'Am $date';
  }

  @override
  String get accAgedPartner => 'Name';

  @override
  String get accAgedNotDue => 'Nicht fällig';

  @override
  String accAgedDays(String range) {
    return '$range Tage';
  }

  @override
  String get accAgedNoPartner => 'Ohne Kunde oder Lieferant';

  @override
  String accAgedAgrees(String accounts) {
    return 'Die Summe ist der Saldo von $accounts an diesem Tag.';
  }

  @override
  String accAgedDiffers(String account, String open, String balance) {
    return '$account: Die Posten ergeben $open, der Saldo ist aber $balance.';
  }

  @override
  String get accStatementPdf => 'Übersicht als PDF';

  @override
  String get accStatementMail => 'Übersicht mailen';

  @override
  String get accStatementTo => 'Senden an';

  @override
  String accStatementSent(String to) {
    return 'Die Übersicht ist unterwegs an $to.';
  }

  @override
  String get accRevalue => 'Fremdwährung neu bewerten';

  @override
  String get accRevalueHint =>
      'Bucht, was offene Rechnungen in Fremdwährung zu den Kursen eines Tages mehr oder weniger wert sind, und nimmt es am Tag danach zurück.';

  @override
  String accRevalueLine(String booked, String value, String rate, String date) {
    return 'gebucht mit $booked, wert $value zu $rate (Kurs vom $date)';
  }

  @override
  String accRevalueTotals(String gain, String loss) {
    return 'Gewinn $gain, Verlust $loss';
  }

  @override
  String get accRevalueNothing =>
      'An diesem Tag gibt es nichts neu zu bewerten.';

  @override
  String get accRevalueBooked =>
      'Dieser Tag ist schon neu bewertet. Machen Sie das zuerst rückgängig, um es erneut zu tun.';

  @override
  String get accRevalueBook => 'Buchen';

  @override
  String get accRevalueEarlier => 'Frühere Neubewertungen';

  @override
  String get accRevalueUndone => 'Rückgängig gemacht';

  @override
  String accRevalueUndoAsk(String date) {
    return 'Die Neubewertung vom $date rückgängig machen? Die Gegenbuchungen erfolgen an denselben Tagen.';
  }

  @override
  String get accReports => 'Finanzberichte';

  @override
  String get accReportProfitLoss => 'Gewinn und Verlust';

  @override
  String get accReportBalanceSheet => 'Bilanz';

  @override
  String get accReportTrialBalance => 'Summen- und Saldenliste';

  @override
  String get accReportVat => 'Umsatzsteuer nach Kennziffer';

  @override
  String get accReportGeneralLedger => 'Hauptbuch';

  @override
  String get accReportYear => 'Geschäftsjahr';

  @override
  String get accReportFrom => 'Ab Periode';

  @override
  String get accReportTo => 'Bis Periode';

  @override
  String get accReportFirst => 'Die erste';

  @override
  String get accReportLast => 'Die letzte';

  @override
  String get accReportCompare => 'Vergleichen mit';

  @override
  String get accReportNoCompare => 'Nichts';

  @override
  String get accReportPreviousYear => 'Dieselben Perioden im Vorjahr';

  @override
  String get accReportPreviousPeriod => 'Die Perioden davor';

  @override
  String get accReportPerPeriod => 'Eine Spalte je Periode';

  @override
  String get accReportAnalytic => 'Kostenrechnung';

  @override
  String get accReportAll => 'Das ganze Unternehmen';

  @override
  String accReportPerValue(String dimension) {
    return 'Eine Spalte je Wert von $dimension';
  }

  @override
  String get accReportWithoutValue => 'Ohne Wert';

  @override
  String get accReportLayout => 'Schema';

  @override
  String get accReportDefaultLayout => 'Der Standard';

  @override
  String get accReportAccounts => 'Konten anzeigen';

  @override
  String get accReportFileOnly =>
      'Dieser Bericht kann lang sein und wird deshalb als Datei erstellt. Ein einzelnes Konto lässt sich über den Kontenplan am Bildschirm lesen.';

  @override
  String get accReportUnassigned => 'Nicht im Schema';

  @override
  String get accReportUnassignedHint =>
      'Das Schema hat für einige Konten keine Zeile. Die Summen enthalten sie nicht; sie sind als Soll minus Haben aufgeführt.';

  @override
  String get accReportOpening => 'Anfangssaldo';

  @override
  String get accReportClosing => 'Endsaldo';

  @override
  String get accReportBalance => 'Saldo';

  @override
  String get accReportGrid => 'Kennziffer';

  @override
  String get accReportVatHint =>
      'Was mit jeder Kennziffer der Steuerzuordnungen gebucht wurde, zum Abgleich mit der Voranmeldung. Wählen Sie eine Zeile für die Buchungen.';

  @override
  String get accReportNoGrids =>
      'Es wurde nichts mit einer Kennziffer gebucht. Tragen Sie die Kennziffern der Steuerzuordnungen in den Buchungseinstellungen ein; sie gelten für spätere Buchungen.';

  @override
  String get accReportBelgianVat => 'MwSt.-Erklärung (Belgien)';

  @override
  String get accReportBelgianVatHint =>
      'Die Beträge für die Felder der periodischen Erklärung, aus gebuchten Rechnungen und Gutschriften. Manuelle Buchungen zählen, wenn ihre Zeilen ein Feld haben. Wählen Sie einen Monat oder ein Quartal. Wählen Sie ein Feld für seine Buchungen.';

  @override
  String get accReportBelgianVatEmpty => 'Keine Beträge für diese Perioden.';

  @override
  String get accReportClientListing => 'Kundenliste (Belgien)';

  @override
  String get accReportClientListingHint =>
      'Kunden mit belgischer MwSt.-Nummer und mehr als 250 Euro Umsatz im Jahr nach Abzug von Gutschriften, oder unter -250. Bis 31. März bei Intervat einreichen.';

  @override
  String get accReportIntraEuListing =>
      'Innergemeinschaftliche Meldung (Belgien)';

  @override
  String get accReportIntraEuListingHint =>
      'Verkäufe an Kunden mit MwSt.-Nummer eines anderen EU-Landes. L sind Waren, S Dienstleistungen. Wählen Sie den Monat oder das Quartal Ihrer MwSt.-Erklärung.';

  @override
  String get accReportListingEmpty => 'Keine Kunden zu melden.';

  @override
  String get accReportCalendarYear => 'Kalenderjahr';

  @override
  String get accReportTurnover => 'Umsatz ohne MwSt.';

  @override
  String get accReportVatAmount => 'MwSt.';

  @override
  String get accReportListingCode => 'Code';

  @override
  String get accReportCorrects => 'Berichtigt';

  @override
  String get accReportIntervat => 'Datei für Intervat';

  @override
  String get accIntervatHint =>
      'Erstellt die XML-Datei, die Sie bei Intervat hochladen. TradoCraft sendet sie nicht. Prüfen Sie zuerst die Zahlen und die Meldungen über dem Bericht.';

  @override
  String get accIntervatRefund => 'Erstattung der MwSt. beantragen';

  @override
  String get accIntervatNoListing =>
      'Es gibt keine Kunden für die jährliche Kundenliste';

  @override
  String get accIntervatReplaces =>
      'Ersetzt die Einreichung mit dieser Referenz';

  @override
  String get accIntervatReplacesHint =>
      'Nur wenn Sie eine frühere Einreichung berichtigen. Die Referenz steht auf der Empfangsbestätigung von Intervat.';

  @override
  String get accIntervatMake => 'Datei erstellen';

  @override
  String get finNature => 'Art des Einkaufs';

  @override
  String get finNatureAutomatic => 'Nach dem Produkt';

  @override
  String get finNatureGoods => 'Waren und Rohstoffe';

  @override
  String get finNatureOtherGoods => 'Sonstige Güter';

  @override
  String get finNatureServices => 'Dienstleistungen';

  @override
  String get finNatureInvestment => 'Investitionsgüter';

  @override
  String get accReportWithoutGrid => 'Auf Steuerkonten ohne Kennziffer';

  @override
  String get accReportWithoutGridHint =>
      'Manuelle Buchungen, etwa die Zahlung der Umsatzsteuer, oder Steuerzuordnungen ohne Kennziffern.';

  @override
  String accReportTruncated(int count) {
    return 'Nur die ersten $count Zeilen werden angezeigt.';
  }

  @override
  String get tplDocFinancialReport => 'Finanzbericht';

  @override
  String get accReportLedgerResult => 'Ergebnis in der Buchhaltung';

  @override
  String get accReportLedgerScope =>
      'Hinter einem Konto stehen alle Buchungen dieser Tage, nicht nur die mit dem Wert der Kostenrechnung.';

  @override
  String get accReportCashFlow => 'Kapitalfluss';

  @override
  String get rsSourceFinancial => 'Finanzbericht';

  @override
  String get rsPeriodLastFiscal => 'Die letzte abgelaufene Periode';

  @override
  String get rsPeriodYearToDate =>
      'Das Geschäftsjahr bis einschließlich dieser Periode';

  @override
  String get rsPeriodLastYear => 'Das letzte abgelaufene Geschäftsjahr';

  @override
  String get accAssets => 'Anlagevermögen';

  @override
  String get accNewAsset => 'Neue Anlage';

  @override
  String get accAssetCategories => 'Anlagenkategorien';

  @override
  String get accNewAssetCategory => 'Neue Kategorie';

  @override
  String get accAssetNoCategory =>
      'Es gibt noch keine Anlagenkategorie. Fügen Sie eine unter Buchhaltung > Anlagevermögen > Anlagenkategorien hinzu.';

  @override
  String get accAssetAccount => 'Anlagenkonto';

  @override
  String get accDepreciationAccount => 'Konto der kumulierten Abschreibungen';

  @override
  String get accDepreciationExpense => 'Aufwandskonto';

  @override
  String get accAssetStart => 'In Gebrauch ab';

  @override
  String get accSalvageValue => 'Restwert';

  @override
  String get accAssetMethod => 'Methode';

  @override
  String get accMethodStraight => 'Linear';

  @override
  String get accMethodDeclining => 'Degressiv';

  @override
  String get accLifeMonths => 'Nutzungsdauer in Monaten';

  @override
  String get accDecliningRate => 'Satz pro Jahr (%)';

  @override
  String get accDecliningRateHint => 'Leer: das Doppelte des linearen Satzes';

  @override
  String get accProration => 'Erster Monat';

  @override
  String get accProrationMonth => 'Zählt ganz';

  @override
  String get accProrationDay => 'Zählt nach Tagen';

  @override
  String get accAssetFromAccount => 'Gekauft auf Konto';

  @override
  String get accAssetFromAccountHint =>
      'Beim Aktivieren wird der Wert von diesem Konto auf das Anlagenkonto umgebucht. Leer lassen, wenn er schon dort steht.';

  @override
  String get accPriorDepreciation =>
      'Früher abgeschrieben, außerhalb von TradoCraft';

  @override
  String get accPriorUntil => 'Früher abgeschrieben bis';

  @override
  String get accDepreciated => 'Abgeschrieben';

  @override
  String get accBookValue => 'Buchwert';

  @override
  String get accAssetEntry => 'Buchung';

  @override
  String get accAssetActivate => 'Aktivieren';

  @override
  String accAssetActivateAsk(String number) {
    return '$number aktivieren? Danach stehen Wert und Anfangsdatum fest und die Abschreibung kann gebucht werden.';
  }

  @override
  String get accAssetToDraft => 'Zurück zum Entwurf';

  @override
  String accAssetToDraftAsk(String number) {
    return '$number auf Entwurf zurücksetzen? Die Buchung, die den Wert umgebucht hat, wird storniert, falls es sie gibt.';
  }

  @override
  String get accAssetUndo => 'Letzten Monat rückgängig machen';

  @override
  String accAssetUndoAsk(String date) {
    return 'Die Abschreibung vom $date rückgängig machen? Die Buchung wird storniert.';
  }

  @override
  String accAssetDeleteAsk(String number) {
    return '$number löschen?';
  }

  @override
  String get accAssetOtherDate => 'Anderes Datum für die Buchung';

  @override
  String get accDepreciation => 'Abschreibung';

  @override
  String get accDepreciationHint =>
      'Bucht eine Buchung je Anlage und Monat, für jeden noch nicht gebuchten Monat.';

  @override
  String accDepreciationThrough(String date) {
    return 'Bis einschließlich $date';
  }

  @override
  String get accDepreciationMonth => 'Monat bis';

  @override
  String accDepreciationMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Monate',
      one: '1 Monat',
    );
    return '$_temp0';
  }

  @override
  String accDepreciationTotal(String amount) {
    return 'Summe: $amount';
  }

  @override
  String get accDepreciationNothing => 'Es ist nichts zu buchen.';

  @override
  String accDepreciationDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count Buchungen gebucht',
      one: '1 Buchung gebucht',
    );
    return '$_temp0';
  }

  @override
  String get accDepreciationPlanned => 'Geplant';

  @override
  String get accDepreciationAutomatic => 'Jeden Monat automatisch buchen';

  @override
  String get accDepreciationAutomaticHint =>
      'Ist ein Monat vorbei, wird seine Abschreibung im Namen der Person gebucht, die dies einschaltet.';

  @override
  String get accDepreciationProblem =>
      'Der letzte automatische Lauf konnte nicht alles erledigen:';

  @override
  String get accAssetFromLine => 'Anlage erstellen';

  @override
  String get accAssetPerUnit => 'Eine Anlage je Stück';

  @override
  String accAssetsMade(String numbers) {
    return 'Als Entwürfe hinzugefügt: $numbers';
  }

  @override
  String get accAssetDispose => 'Verkaufen oder ausbuchen';

  @override
  String get accAssetDisposed => 'Verkauft oder ausgebucht';

  @override
  String get accAssetDisposedOn => 'Tag des Abgangs';

  @override
  String get accAssetProceeds => 'Verkauft für, ohne USt.';

  @override
  String get accAssetProceedsHint =>
      'Leer lassen, wenn die Anlage entsorgt wurde.';

  @override
  String get accAssetProceedsAccount => 'Der Verkauf ist gebucht auf';

  @override
  String get accAssetProceedsAccountHint =>
      'Meist das Erlöskonto der Verkaufsrechnung. Der Preis geht von dort in den Gewinn oder Verlust der Anlage.';

  @override
  String accAssetDisposalDepreciation(String amount) {
    return 'Zuerst gebuchte Abschreibung: $amount';
  }

  @override
  String accAssetDisposalBookValue(String amount) {
    return 'Buchwert dann: $amount';
  }

  @override
  String accAssetDisposalGain(String amount) {
    return 'Gewinn: $amount';
  }

  @override
  String accAssetDisposalLoss(String amount) {
    return 'Verlust: $amount';
  }

  @override
  String get accAssetResult => 'Gewinn oder Verlust';

  @override
  String get accAssetDisposalEntry => 'Buchung des Abgangs';

  @override
  String get accAssetDisposalUndo => 'Abgang rückgängig machen';

  @override
  String accAssetDisposalUndoAsk(String number) {
    return 'Den Abgang von $number rückgängig machen? Die Buchung und die damit gebuchte Abschreibung werden storniert, und die Anlage ist wieder aktiv.';
  }

  @override
  String get accAssetGainAccount => 'Konto für Gewinne beim Verkauf';

  @override
  String get accAssetLossAccount => 'Konto für Verluste beim Abgang';

  @override
  String get accReportFixedAssets => 'Anlagenspiegel';

  @override
  String get whPickLists => 'Picklisten';

  @override
  String get whPickList => 'Pickliste';

  @override
  String get whWavePlan => 'Kommissionierung planen';

  @override
  String get whWaveCreate => 'Picklisten erstellen';

  @override
  String get whWaveHelp =>
      'Wählen Sie die Lieferscheine, die in einem Rundgang kommissioniert werden. Gezeigt werden nur geplante Lieferscheine mit Positionen, die noch auf keiner Pickliste stehen.';

  @override
  String get whWaveSplit => 'Eine Liste pro Zone';

  @override
  String get whWaveSplitHelp =>
      'Damit mehrere Personen gleichzeitig kommissionieren können';

  @override
  String whWaveMade(String numbers) {
    return 'Erstellt: $numbers';
  }

  @override
  String get whWaveNothing => 'Nichts zu kommissionieren.';

  @override
  String get whWave => 'Welle';

  @override
  String get whZone => 'Zone';

  @override
  String get whAllZones => 'Alle Zonen';

  @override
  String get whAllWarehouses => 'Alle Lager';

  @override
  String whPlannedFrom(String date) {
    return 'Ab $date';
  }

  @override
  String whPlannedTo(String date) {
    return 'Bis $date';
  }

  @override
  String get whLinesToPick => 'Zu picken';

  @override
  String get whAssignedTo => 'Kommissioniert von';

  @override
  String get whAnybody => 'Alle';

  @override
  String get whMine => 'Mir zugewiesen';

  @override
  String get whTake => 'Ich übernehme diese Liste';

  @override
  String get whStatusOpen => 'offen';

  @override
  String get whStatusCompleted => 'abgeschlossen';

  @override
  String get whProgress => 'Fortschritt';

  @override
  String get whLinePicked => 'gepickt';

  @override
  String whLineShort(String picked, String asked) {
    return 'Fehlmenge: $picked von $asked entnommen';
  }

  @override
  String get whLineReleased => 'freigegeben';

  @override
  String whScanLocation(String location) {
    return 'Lagerplatz $location scannen';
  }

  @override
  String whScanProduct(String product) {
    return '$product scannen';
  }

  @override
  String whScanLot(String lot) {
    return 'Charge $lot scannen';
  }

  @override
  String get whScanAnyLot => 'Charge scannen';

  @override
  String get whScanSerial => 'Seriennummer scannen';

  @override
  String whWrongLocation(String location) {
    return 'Falscher Platz: Dieser Pick liegt auf $location.';
  }

  @override
  String whLocationFirst(String location) {
    return 'Scannen Sie zuerst den Lagerplatz $location.';
  }

  @override
  String whWrongLot(String lot) {
    return 'Falsche Charge: Nehmen Sie Charge $lot.';
  }

  @override
  String whWrongSerial(String serial) {
    return 'Falsches Exemplar: Nehmen Sie Seriennummer $serial.';
  }

  @override
  String whTooMany(String quantity) {
    return 'Mehr als verlangt: nur $quantity zu picken.';
  }

  @override
  String whCounted(String counted, String asked) {
    return '$counted von $asked gescannt';
  }

  @override
  String whPickedAll(String quantity) {
    return '$quantity gepickt';
  }

  @override
  String get whPickLess => 'Weniger gefunden';

  @override
  String get whSkip => 'Später';

  @override
  String get whFoundQuantity => 'Wie viel haben Sie gepickt?';

  @override
  String get whShortReason => 'Warum ist es weniger?';

  @override
  String get whReasonNotFound => 'Nicht vorhanden';

  @override
  String get whReasonTooFew => 'Zu wenig vorhanden';

  @override
  String get whReasonDamaged => 'Beschädigt';

  @override
  String get whReasonOther => 'Sonstiges';

  @override
  String get whShortRest => 'Und der Rest?';

  @override
  String get whBackOrder => 'Später liefern';

  @override
  String get whBackOrderHelp =>
      'Er bleibt im Auftrag für eine nächste Lieferung offen.';

  @override
  String get whReallocate => 'Woanders suchen';

  @override
  String get whReallocateHelp =>
      'Was an anderen Plätzen vorrätig ist, kommt auf diese Liste.';

  @override
  String whReallocated(String quantity) {
    return '$quantity woanders gefunden und zur Liste hinzugefügt';
  }

  @override
  String get whNothingElsewhere =>
      'Woanders nichts gefunden: Es bleibt im Auftrag offen.';

  @override
  String get whListDone => 'Alles auf dieser Liste ist erledigt.';

  @override
  String get whListClose => 'Liste schließen';

  @override
  String get whListCloseConfirm =>
      'Noch nicht gepickte Positionen werden für eine andere Liste freigegeben.';

  @override
  String get whPack => 'Verpacken';

  @override
  String get whPackages => 'Packstücke';

  @override
  String whPackage(int position) {
    return 'Packstück $position';
  }

  @override
  String get whNewPackage => 'Neues Packstück';

  @override
  String get whPackageType => 'Art';

  @override
  String get whTypeBox => 'Karton';

  @override
  String get whTypePallet => 'Palette';

  @override
  String get whTypeCrate => 'Kiste';

  @override
  String get whTypeEnvelope => 'Umschlag';

  @override
  String get whTypeOther => 'Sonstiges';

  @override
  String get whWeight => 'Gewicht (kg)';

  @override
  String get whLength => 'Länge (cm)';

  @override
  String get whWidth => 'Breite (cm)';

  @override
  String get whHeight => 'Höhe (cm)';

  @override
  String get whSscc => 'SSCC';

  @override
  String get whSsccHelp =>
      '18 Ziffern; Etikett scannen oder eintippen. Optional.';

  @override
  String get whSsccGenerate => 'SSCC erzeugen';

  @override
  String get whPackageRemove => 'Packstück entfernen';

  @override
  String get whPackageRemoveConfirm => 'Der Inhalt muss neu verpackt werden.';

  @override
  String get whPackageEmpty => 'Leer';

  @override
  String get whToPack => 'Zu verpacken';

  @override
  String whPackedOf(String packed, String quantity) {
    return '$packed von $quantity verpackt';
  }

  @override
  String whPackRest(int position) {
    return 'Rest in Packstück $position';
  }

  @override
  String whPackedInto(String product, int position) {
    return '$product in Packstück $position';
  }

  @override
  String whPackingInto(int position) {
    return 'In Packstück $position scannen';
  }

  @override
  String whPackedAlready(String product) {
    return '$product ist vollständig verpackt.';
  }

  @override
  String get whStillToPick => 'noch zu picken';

  @override
  String get whPackComplete => 'Alles ist verpackt.';

  @override
  String get whPackingSlips => 'Packzettel';

  @override
  String get whPackageLabels => 'Packstücketiketten';

  @override
  String get whScanTracking =>
      'Sendungsnummer des Spediteurs scannen oder eintippen.';

  @override
  String whBeingPicked(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count Positionen sind noch von einer Pickliste zu picken. Bis dahin sind die Positionen gesperrt.',
      one: '1 Position ist noch von einer Pickliste zu picken. Bis dahin sind die Positionen gesperrt.',
    );
    return '$_temp0';
  }

  @override
  String get whPickSequence => 'Pickreihenfolge';

  @override
  String get whPickSequenceHelp =>
      'Picklisten folgen diesen Nummern aufsteigend; 0 kommt zuletzt.';

  @override
  String get whPickSequenceInvalid => 'Geben Sie eine ganze Zahl ab 0 ein.';

  @override
  String get putAwayTitle => 'Einlagern';

  @override
  String get putAwayRules => 'Einlagerungsregeln';

  @override
  String get putAwayRulesHelp =>
      'Zuerst gilt die Regel für das Produkt, dann die für seine Familie, dann die für alles. Ohne Regel kommt das Produkt dorthin, wo es schon liegt.';

  @override
  String get putAwayNewRule => 'Neue Regel';

  @override
  String get putAwayNoRules => 'Es gibt noch keine Regeln.';

  @override
  String get putAwayGoods => 'Für';

  @override
  String get putAwayFamily => 'Produktfamilie';

  @override
  String get putAwayEverything => 'Alles';

  @override
  String get putAwayOrder => 'Reihenfolge';

  @override
  String get putAwayOrderHelp =>
      'Regeln für dieselbe Ware werden von niedrig nach hoch versucht.';

  @override
  String get putAwayRuleIncomplete =>
      'Wählen Sie, wofür die Regel gilt und wohin es geht.';

  @override
  String get putAwayNoPlace => 'Wählen Sie, wohin es geht.';

  @override
  String get putAwayNoProposal =>
      'Keine Regel nennt einen Platz mit Raum. Wählen Sie selbst einen.';

  @override
  String get putAwayNothing => 'Nichts wartet auf die Einlagerung.';

  @override
  String get putAwayNoReceiving =>
      'Dieses Lager hat keinen Wareneingangsplatz. Setzen Sie den Typ eines Platzes unter „Lager und Fahrzeuge“ auf Wareneingang.';

  @override
  String get putAwayScanGoods => 'Scannen Sie die Ware';

  @override
  String get putAwayScanPlace => 'Scannen Sie den Platz';

  @override
  String get putAwayGoodsFirst => 'Scannen oder wählen Sie zuerst die Ware.';

  @override
  String get putAwayWrongPlace =>
      'Dort wird nicht eingelagert: Es ist kein Lager-, Kommissionier- oder Quarantäneplatz dieses Lagers.';

  @override
  String get locationPurposeLabel => 'Typ';

  @override
  String get locationPurposeReceiving => 'Wareneingang';

  @override
  String get locationPurposeStorage => 'Lagerung';

  @override
  String get locationPurposePicking => 'Kommissionierung';

  @override
  String get locationPurposePacking => 'Verpackung';

  @override
  String get locationPurposeShipping => 'Versand';

  @override
  String get locationPurposeQuarantine => 'Quarantäne';

  @override
  String get locationReceivingHelp =>
      'Hier kommt Ware an und wartet auf die Einlagerung.';

  @override
  String get locationQuarantineHelp =>
      'Bestand hier kann nicht reserviert, versandt oder verwendet werden.';

  @override
  String get locationMaxQuantity => 'Höchstens Lagereinheiten';

  @override
  String get locationMaxWeight => 'Höchstgewicht (kg)';

  @override
  String get locationMaxVolume => 'Höchstvolumen (m³)';

  @override
  String get locationLimitHelp =>
      'Leer: keine Grenze. Nur die Einlagerung hält sich an die Grenzen. Ein Produkt ohne Gewicht oder Maße zählt für diese Grenze nicht mit, für die Einheiten aber immer.';

  @override
  String get locationMixedProducts => 'Nimmt verschiedene Produkte';

  @override
  String get locationMixedLots => 'Nimmt verschiedene Chargen eines Produkts';

  @override
  String putAwayNotHere(String code) {
    return '$code wartet hier nicht auf die Einlagerung.';
  }

  @override
  String putAwayOtherPlace(String place) {
    return '$place ist nicht der vorgeschlagene Platz. Scannen Sie ihn erneut oder drücken Sie die Taste, um ihn zu verwenden.';
  }

  @override
  String putAwayReserved(String amount) {
    return '$amount für Aufträge reserviert bleibt hier';
  }

  @override
  String putAwayAnyOf(String zone) {
    return 'Jeder Platz in Zone $zone';
  }

  @override
  String putAwayDone(String goods, String place) {
    return '$goods eingelagert auf $place';
  }

  @override
  String get whGs1Prefix => 'GS1-Basisnummer';

  @override
  String get whGs1PrefixHelp =>
      '4 bis 12 Ziffern aus Ihrer GS1-Mitgliedschaft. Nur nötig, um SSCCs für Packstücketiketten zu erzeugen.';

  @override
  String get tplDocPackingSlip => 'Packzettel';

  @override
  String get tplDocPackageLabels => 'Packstücketiketten';

  @override
  String whWrongProduct(String product) {
    return 'Falscher Artikel: Nehmen Sie $product.';
  }

  @override
  String get accBudget => 'Budget';

  @override
  String get accBudgets => 'Budgets';

  @override
  String get accNewBudget => 'Neues Budget';

  @override
  String get accBudgetApproved => 'Genehmigt';

  @override
  String get accBudgetApprove => 'Genehmigen';

  @override
  String accBudgetApproveAsk(String name) {
    return 'Budget $name genehmigen? Es kann nicht mehr geändert werden, und die Berichte des Jahres verwenden es, wenn kein anderes gewählt ist.';
  }

  @override
  String get accBudgetToDraft => 'Zurück zum Entwurf';

  @override
  String accBudgetToDraftAsk(String name) {
    return 'Budget $name zurück zum Entwurf? Die Berichte verwenden es dann nicht mehr von selbst.';
  }

  @override
  String accBudgetDeleteAsk(String name) {
    return 'Budget $name mit allen Zeilen löschen?';
  }

  @override
  String get accBudgetCopy => 'Kopieren';

  @override
  String get accBudgetCopyFrom => 'Zeilen kopieren von';

  @override
  String get accBudgetRaise => 'Beträge erhöhen um';

  @override
  String get accBudgetRaiseHint => 'Negativ zum Senken; leer lässt sie gleich.';

  @override
  String get accBudgetIncome => 'Erträge';

  @override
  String get accBudgetExpense => 'Aufwendungen';

  @override
  String get accBudgetResult => 'Ergebnis';

  @override
  String get accBudgetActual => 'Ist';

  @override
  String get accBudgetDifference => 'Abweichung';

  @override
  String get accBudgetPercentage => '% des Budgets';

  @override
  String get accBudgetAddLine => 'Zeile hinzufügen';

  @override
  String get accBudgetLine => 'Budgetzeile';

  @override
  String get accBudgetNoLines => 'Dieses Budget hat noch keine Zeilen.';

  @override
  String get accBudgetAnalytics => 'Analytische Konten';

  @override
  String get accBudgetPerYear => 'Pro Jahr';

  @override
  String get accBudgetPerPeriod => 'Pro Periode';

  @override
  String get accBudgetYearAmount => 'Betrag des Jahres';

  @override
  String get accBudgetYearHint => 'Gleichmäßig auf die Perioden verteilt.';

  @override
  String get accBudgetImport => 'Budgetzeilen importieren';

  @override
  String get accReportBudget => 'Budget und Ist';

  @override
  String get accReportLatestBudget => 'Zuletzt genehmigt';

  @override
  String get accLedgerAnalyticOnly => 'Nur der gewählte analytische Wert';

  @override
  String get accLedgerWithoutOnly => 'Nur ohne analytischen Wert';

  @override
  String get impEntityBudgetLines => 'Budgetzeilen';

  @override
  String get accLedgerNoClosing => 'Ohne Abschlussbuchungen';

  @override
  String get analyticChoose => 'Wählen';

  @override
  String purchBudgetOver(String name, String amount) {
    return '$name überschreitet das Budget um $amount';
  }

  @override
  String purchBudgetDetail(String budget, String used, String order) {
    return 'Budget $budget, bereits gebucht und bestellt $used, diese Bestellung $order';
  }

  @override
  String purchBudgetCheckFailed(String error) {
    return 'Das Budget konnte nicht geprüft werden: $error';
  }

  @override
  String get purchBudgetConfirm => 'Diese Bestellung trotzdem genehmigen?';

  @override
  String get accReportOrderBudget => 'Budget mit Bestellungen';

  @override
  String get accOrderBudgetReceived => 'Erhalten';

  @override
  String get accOrderBudgetOpen => 'Noch ausstehend';

  @override
  String get accOrderBudgetAvailable => 'Verfügbar';

  @override
  String get accOrderBudgetHint =>
      'Aufwand des ganzen Jahres, mit den Bestellungen dieses Jahres zu ihren Preisen ohne MwSt. Erhaltene Waren sind im Bestand, nicht im tatsächlichen Aufwand. Werden sie später als Aufwand desselben Projekts gebucht, zählen sie doppelt.';

  @override
  String get accOrderBudgetEmpty =>
      'In diesem Jahr ist nichts geplant, gebucht oder bestellt.';

  @override
  String get accCostCentres => 'Kostenstellen';

  @override
  String get accAnalyticAccounts => 'Kostenstellen und Projekte';

  @override
  String get accNewAnalyticAccount => 'Neue Kostenstelle oder neues Projekt';

  @override
  String get accAnalyticDimension => 'Art';

  @override
  String get accAnalyticActiveHint =>
      'Ausgeschaltet ist der Eintrag nicht mehr wählbar. Was darauf gebucht ist, bleibt.';

  @override
  String get accYears => 'Geschäftsjahre';

  @override
  String get accYearNew => 'Neues Geschäftsjahr';

  @override
  String get accYearStart => 'Erster Tag des Geschäftsjahres';

  @override
  String get accYearNone => 'Es gibt noch kein Geschäftsjahr.';

  @override
  String get accYearOpen => 'Offen';

  @override
  String get accYearClosed => 'Abgeschlossen';

  @override
  String get accYearLocked => 'Gesperrt';

  @override
  String accYearResult(String amount) {
    return 'Ergebnis $amount';
  }

  @override
  String get accYearClose => 'Jahr abschließen';

  @override
  String accYearEntry(String number) {
    return 'Abschlussbuchung $number';
  }

  @override
  String get accYearReopen => 'Jahr wieder öffnen';

  @override
  String accYearReopenAsk(String name) {
    return '$name wieder öffnen? Die Abschlussbuchung wird storniert. Die Monate bleiben abgeschlossen: Öffnen Sie die, die Sie brauchen.';
  }

  @override
  String get accYearLock => 'Endgültig sperren';

  @override
  String accYearLockAsk(String name) {
    return '$name endgültig sperren? Danach kann es niemand mehr öffnen.';
  }

  @override
  String get accPeriodClose => 'Abschließen';

  @override
  String get accPeriodReopen => 'Wieder öffnen';

  @override
  String get accBookOfRecord => 'TradoCraft ist unsere offizielle Buchhaltung';

  @override
  String get accBookOfRecordHint =>
      'Aus: Ihre Buchungen gehen an ein anderes Buchhaltungsprogramm, und das Jahr wird dort abgeschlossen.';

  @override
  String get accBookOfRecordOnAsk =>
      'TradoCraft zu Ihrer offiziellen Buchhaltung machen? Fragen Sie zuerst Ihre Buchhaltung.';

  @override
  String get accBookOfRecordOffAsk =>
      'Die offizielle Buchhaltung in einem anderen Programm führen? Sie können hier dann kein Jahr mehr abschließen.';

  @override
  String get accYearCloseHint =>
      'Das Ergebnis des Jahres geht ins Eigenkapital, und alle Monate werden abgeschlossen. Die übrigen Salden laufen von selbst ins nächste Jahr weiter.';

  @override
  String get accYearIncome => 'Erträge';

  @override
  String get accYearExpenses => 'Aufwendungen';

  @override
  String accYearProfit(String amount, String account) {
    return 'Gewinn von $amount an $account';
  }

  @override
  String accYearLoss(String amount, String account) {
    return 'Verlust von $amount an $account';
  }

  @override
  String get accYearProblems => 'Zuerst zu beheben:';

  @override
  String get accYearWarnings => 'Vor dem Abschluss prüfen:';

  @override
  String get accYearIssueExportMode =>
      'TradoCraft ist nicht Ihre offizielle Buchhaltung. Schalten Sie das unter Geschäftsjahre ein, oder schließen Sie das Jahr in Ihrem Buchhaltungsprogramm ab.';

  @override
  String get accYearIssueNotEnded => 'Das Jahr ist noch nicht zu Ende.';

  @override
  String get accYearIssueEarlier =>
      'Ein früheres Geschäftsjahr ist noch offen. Schließen Sie dieses zuerst ab.';

  @override
  String get accYearIssueDrafts =>
      'In diesem Jahr gibt es Buchungsentwürfe. Buchen oder löschen Sie sie.';

  @override
  String get accYearIssueLedger =>
      'Die Salden passen nicht zu den Buchungen. Bitten Sie die Administration, sie neu aufzubauen.';

  @override
  String get accYearIssueAccount =>
      'Für das Ergebnis ist kein Eigenkapitalkonto eingestellt. Wählen Sie eines in den Buchungseinstellungen bei retained_earnings.';

  @override
  String get accYearIssueJournal =>
      'Es gibt kein aktives Journal der Art Abschluss. Legen Sie eines unter Journale an.';

  @override
  String get accYearIssueDepreciation =>
      'Für Anlagen sind in diesem Jahr noch Abschreibungen zu buchen.';

  @override
  String get accYearIssuePostingOff =>
      'Automatisches Buchen ist aus: Rechnungen und Lagerbewegungen können fehlen.';

  @override
  String get accYearIssueNextYear =>
      'Das nächste Geschäftsjahr fehlt noch. Legen Sie es an, sonst kann danach nichts gebucht werden.';

  @override
  String get purchRegimeDomestic => 'MwSt. auf der Rechnung, oder keine fällig';

  @override
  String get purchRegimeReverseCharge => 'Reverse Charge im eigenen Land';

  @override
  String get purchRegimeIntraEu => 'Anderes EU-Land, keine MwSt. berechnet';

  @override
  String get purchRegimeOutsideEu => 'Außerhalb der EU, keine MwSt. berechnet';

  @override
  String get finVatRegimeAuto => 'Automatisch, nach dem Land des Lieferanten';

  @override
  String get finVatChargedHint =>
      'Geben Sie 0 als MwSt. % ein, wenn der Lieferant keine berechnet hat.';

  @override
  String get finReverseChargeHint =>
      'Diese MwSt. schulden Sie selbst. Sie wird als fällig und als abziehbar gebucht und kommt nicht zu dem hinzu, was Sie dem Lieferanten zahlen.';

  @override
  String get finReverseChargeRate => 'Selbst geschuldet %';

  @override
  String get finReverseChargeVat => 'Selbst geschuldete MwSt.';

  @override
  String get accVatDueAccount => 'Konto der fälligen MwSt.';

  @override
  String get accVatDeductible => 'Konto der abziehbaren MwSt.';

  @override
  String get accDueTags => 'Tags der fälligen MwSt.';

  @override
  String get transferTitle => 'Umlagerungen zwischen Lagern';

  @override
  String get transferNew => 'Neue Umlagerung';

  @override
  String get transferTwoWarehouses => 'Wählen Sie zwei verschiedene Lager.';

  @override
  String get transferExpected => 'Erwartet am';

  @override
  String get transferLate => 'Diese Ware hätte schon ankommen sollen.';

  @override
  String get transferStatusInTransit => 'unterwegs';

  @override
  String get transferInTransit => 'Unterwegs';

  @override
  String get transferSend => 'Versenden';

  @override
  String transferSendAsk(String from, String to) {
    return 'Die Ware verlässt $from jetzt. Sie ist unterwegs, bis sie in $to empfangen wird.';
  }

  @override
  String get transferCancel => 'Umlagerung stornieren';

  @override
  String get transferCancelAsk =>
      'Es wurde noch nichts versendet. Die Umlagerung kann danach nicht mehr verwendet werden.';

  @override
  String get transferAdd => 'Ware hinzufügen';

  @override
  String get transferNoGoods => 'Auf dieser Umlagerung steht noch keine Ware.';

  @override
  String get transferTakenFrom => 'Entnommen aus';

  @override
  String get transferChooseFrom => 'Wählen Sie, woher die Ware kommt.';

  @override
  String get transferScanFrom =>
      'Scannen oder wählen Sie zuerst den Lagerplatz, von dem die Ware kommt.';

  @override
  String transferNoStock(String product) {
    return '$product ist in diesem Lager nicht auf Lager.';
  }

  @override
  String transferAlreadyOnIt(String code) {
    return '$code steht schon auf dieser Umlagerung.';
  }

  @override
  String transferNotOnIt(String code) {
    return '$code steht nicht auf dieser Umlagerung.';
  }

  @override
  String get transferSent => 'Versendet';

  @override
  String get transferReceived => 'empfangen';

  @override
  String get transferReturned => 'zurückgekommen';

  @override
  String get transferLost => 'verloren';

  @override
  String get transferReceiveInto => 'Empfangen in';

  @override
  String get transferChooseInto =>
      'Wählen Sie den Lagerplatz, an dem die Ware empfangen wird.';

  @override
  String get transferEverything => 'Alles ist angekommen';

  @override
  String get transferEnterQuantities =>
      'Geben Sie die Menge von mindestens einer Zeile ein.';

  @override
  String transferTooMany(String quantity, String product) {
    return 'Von $product sind nur noch $quantity unterwegs.';
  }

  @override
  String transferCounted(String goods, String quantity, String open) {
    return '$goods: $quantity von $open';
  }

  @override
  String get transferReturn => 'Zurückschicken';

  @override
  String get transferReturnAsk =>
      'Die eingegebenen Mengen gehen zurück in den Bestand an dem Lagerplatz, von dem sie kamen.';

  @override
  String get transferWriteOff => 'Als verloren ausbuchen';

  @override
  String get transferWriteOffHelp =>
      'Die eingegebenen Mengen verlassen den Bestand endgültig. Wenn die automatische Buchung eingeschaltet ist, wird ihr Wert als Aufwand gebucht.';

  @override
  String get transferLossNote => 'Was ist passiert?';

  @override
  String get stockReasonTransferSent => 'An ein anderes Lager versendet';

  @override
  String get stockReasonTransferReceived => 'Aus einem anderen Lager empfangen';

  @override
  String get stockReasonTransferReturned => 'Umlagerung zurückgeschickt';

  @override
  String get stockReasonTransitLoss => 'Unterwegs verloren';

  @override
  String get transferScanAgain =>
      'Dieser Scan wurde nicht verwendet. Schließen Sie zuerst diesen Schritt ab und scannen Sie dann erneut.';

  @override
  String get transferUnanswered =>
      'Der Server hat nicht geantwortet. Der letzte Schritt ist vielleicht schon gebucht. Versuchen Sie ihn zuerst erneut; nichts wird doppelt gebucht.';

  @override
  String get stockValueTitle => 'Lagerwert';

  @override
  String stockValueOn(String date) {
    return 'Am $date';
  }

  @override
  String get stockValueTotal => 'Gesamtwert';

  @override
  String get stockAverageCost => 'Durchschnittskosten';

  @override
  String get stockValueHint =>
      'Was die Waren im Lager gekostet haben, einschließlich der Waren unterwegs zwischen Lagern.';

  @override
  String stockValueNoCost(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count Produkte im Lager haben keinen Einstandspreis, daher kann die Summe zu niedrig sein.',
      one: '1 Produkt im Lager hat keinen Einstandspreis, daher kann die Summe zu niedrig sein.',
    );
    return '$_temp0';
  }

  @override
  String get stockValueNone => 'Kein Lagerbestand an diesem Tag';

  @override
  String get stockNoCost => 'Kein Einstandspreis';

  @override
  String get stockCostTitle => 'Einstandspreis';

  @override
  String get stockCostNoChanges =>
      'Noch nichts hat den Einstandspreis geändert';

  @override
  String stockCostChanged(String before, String after) {
    return 'Durchschnittskosten $before → $after';
  }

  @override
  String stockCostSame(String cost) {
    return 'Durchschnittskosten bleiben $cost';
  }

  @override
  String stockCostFirst(String cost) {
    return 'Durchschnittskosten $cost';
  }

  @override
  String get stockCostNothingLeft => 'Nichts mehr auf Lager';

  @override
  String stockCostDifference(String amount) {
    return '$amount für Waren, die schon weg waren';
  }

  @override
  String get stockCostReasonInvoice => 'Preis auf der Lieferantenrechnung';

  @override
  String get stockCostReasonLanded => 'Zusätzliche Kosten';

  @override
  String get stockCostReasonOpening => 'Anfangswert';

  @override
  String get stockCostKeepsChanging =>
      'Es werden gerade Waren gebucht, daher konnte die Liste nicht neu gelesen werden. Versuchen Sie es erneut.';

  @override
  String get replenishTitle => 'Kommissionierplätze auffüllen';

  @override
  String get replenishConfirm => 'Umlagern';

  @override
  String replenishDone(String goods, String place) {
    return '$goods nach $place umgelagert';
  }

  @override
  String replenishTake(String product, String from, String to) {
    return '$product: von $from nach $to';
  }

  @override
  String replenishNotHere(String code) {
    return '$code steht nicht auf dieser Liste.';
  }

  @override
  String replenishHolds(String quantity, String min) {
    return 'enthält $quantity, Minimum $min';
  }

  @override
  String get replenishNoRoom =>
      'im Lagerbereich ist mehr vorhanden, aber es passt hier nicht hinein';

  @override
  String get replenishNoStock => 'im Lagerbereich ist nicht genug frei';

  @override
  String get replenishNothing =>
      'Kein Platz mit einem Minimum muss aufgefüllt werden.';

  @override
  String get replenishLevels => 'Minimum und Maximum';

  @override
  String get replenishLevelsHelp =>
      'Enthält ein Kommissionierplatz weniger als das Minimum eines Produkts, werden Umlagerungen aus dem Lagerbereich vorgeschlagen, um ihn bis zum Maximum aufzufüllen.';

  @override
  String get replenishNoLevels =>
      'Es ist noch kein Minimum oder Maximum festgelegt.';

  @override
  String get replenishNoPicking =>
      'Dieses Lager hat keinen Kommissionierplatz. Stellen Sie den Typ eines Lagerplatzes unter Lager auf Kommissionierung.';

  @override
  String get replenishNewLevel => 'Produkt hinzufügen';

  @override
  String get replenishPickingLocation => 'Kommissionierplatz';

  @override
  String get replenishMin => 'Minimum';

  @override
  String get replenishMax => 'Maximum';

  @override
  String get replenishLevelIncomplete =>
      'Wählen Sie ein Produkt und einen Kommissionierplatz.';

  @override
  String get replenishMinMax =>
      'Geben Sie ein Minimum über 0 und ein Maximum ein, das nicht niedriger ist.';

  @override
  String get countPlanTitle => 'Geplante Zählungen';

  @override
  String get countPlanHelp =>
      'Produkte erhalten eine Klasse nach dem Wert dessen, was davon verbraucht wurde. Jede Klasse wird einmal in ihrer Anzahl Tage gezählt, und an jedem Arbeitstag wird eine Zählung mit einem Teil des Fälligen angelegt. Produkte mit Seriennummern werden nicht eingeplant; zählen Sie diese getrennt.';

  @override
  String get countPlanNone =>
      'Für dieses Lager werden noch keine Zählungen geplant.';

  @override
  String get countPlanPaused =>
      'Es werden keine Zählungen automatisch angelegt.';

  @override
  String get countPlanSettings => 'Einstellungen';

  @override
  String get countPlanActive => 'An jedem Arbeitstag eine Zählung anlegen';

  @override
  String get countPlanMonths => 'Verbrauch der letzten Monate';

  @override
  String get countPlanAShare => 'Klasse A bis % des Werts';

  @override
  String get countPlanBShare => 'Klasse B bis % des Werts';

  @override
  String countPlanDays(String name) {
    return 'Klasse $name zählen alle (Tage)';
  }

  @override
  String get countPlanInvalid =>
      'Geben Sie ganze Monate (1 bis 36) und Tage (1 bis 1095) ein, und Prozentsätze über 0 bis 100, wobei Klasse A niedriger ist als Klasse B.';

  @override
  String get countPlanNow => 'Jetzt eine Zählung anlegen';

  @override
  String countPlanOpen(String number) {
    return 'Zählung $number öffnen';
  }

  @override
  String countPlanClass(String name) {
    return 'Klasse $name';
  }

  @override
  String countPlanProgress(int due, int places, int perDay, int days) {
    return '$due von $places Plätzen fällig · $perDay pro Arbeitstag · alle $days Tage';
  }

  @override
  String countPlanProducts(int count) {
    return '$count Produkte';
  }

  @override
  String countPlanClassified(String date) {
    return 'Klassen vom $date';
  }

  @override
  String countPlanOlder(String share) {
    return '$share % des Werts stammen aus der Zeit vor den Durchschnittskosten und verwenden die damaligen Standardkosten.';
  }

  @override
  String countPlanUnknown(int count) {
    return '$count Produkt(e) wurden ohne bekannte Kosten verbraucht. Prüfen Sie ihre Klasse.';
  }

  @override
  String countPlanUnknownUse(String quantity) {
    return 'ohne bekannte Kosten verbraucht: $quantity';
  }

  @override
  String countPlanUsed(String value) {
    return 'verbraucht: $value';
  }

  @override
  String countPlanAuto(String name) {
    return 'Automatisch ($name)';
  }

  @override
  String get countPlanAllClasses => 'Alle Klassen';

  @override
  String get countPlanNoCost => 'Ohne bekannte Kosten';

  @override
  String get countPlanned => 'Geplant';

  @override
  String get countBlind => 'Sie zählen, ohne zu sehen, was erwartet wird.';

  @override
  String get countCheck => 'Prüfen';

  @override
  String get countChecked => 'Es muss nichts erneut gezählt werden.';

  @override
  String countRecount(int count) {
    return '$count Zeile(n) müssen erneut gezählt werden.';
  }

  @override
  String get countAgain => 'Erneut zählen';

  @override
  String get countTwice => 'Zweimal gezählt';

  @override
  String countFirst(String quantity) {
    return 'Erste Zählung: $quantity';
  }

  @override
  String get countPlanTolerance =>
      'Erneut zählen, wenn die Differenz größer ist als';

  @override
  String get countPlanTolerancePercent =>
      '% des Bestands (leer: nicht geprüft)';

  @override
  String countPlanToleranceValue(String currency) {
    return 'Wert in $currency (leer: nicht geprüft)';
  }

  @override
  String get countPlanToleranceInvalid =>
      'Geben Sie einen Prozentsatz bis 100 und einen Wert ab 0 ein, oder lassen Sie sie leer.';

  @override
  String get accuracyTitle => 'Bestandsgenauigkeit';

  @override
  String get accuracyHelp =>
      'Wie oft der Bestand im System genau dem Gezählten entsprach, laut den gebuchten Zählungen.';

  @override
  String get accuracyNone => 'In diesem Zeitraum wurde nichts gezählt.';

  @override
  String accuracyMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Letzte $count Monate',
      one: 'Letzter Monat',
    );
    return '$_temp0';
  }

  @override
  String get accuracyAllWarehouses => 'Alle Lager';

  @override
  String accuracyShare(String share) {
    return '$share % richtig';
  }

  @override
  String accuracyLines(int correct, int counted) {
    return '$correct von $counted Zeilen';
  }

  @override
  String accuracyRecounted(int count) {
    return '$count zweimal gezählt';
  }

  @override
  String accuracySurplus(String value) {
    return 'Überschuss $value';
  }

  @override
  String accuracyShortage(String value) {
    return 'Fehlbestand $value';
  }

  @override
  String get accuracyByClass => 'Nach Klasse';

  @override
  String get accuracyByMonth => 'Nach Monat';

  @override
  String get accuracyProducts => 'Produkte mit den größten Differenzen';

  @override
  String get serialCountTitle => 'Zählungen von Seriennummern';

  @override
  String get serialCountNew => 'Neue Zählung von Seriennummern';

  @override
  String get serialCountHelp =>
      'Scannen Sie jede Einheit mit Seriennummer an einem Lagerplatz. Die Zählung zeigt dann, was fehlt und was woanders hingehört.';

  @override
  String get serialCountLocationRequired => 'Wählen Sie einen Lagerplatz.';

  @override
  String get serialCountScanned => 'Gescannt';

  @override
  String get serialCountBlind =>
      'Scannen Sie jede Einheit, die Sie sehen. Ein Bestandsadministrator sieht, was fehlt.';

  @override
  String serialCountOtherLocation(String scanned, String location) {
    return 'Das ist $scanned. Die Zählung gilt für $location.';
  }

  @override
  String serialCountAgain(String serial) {
    return '$serial wurde bereits gescannt.';
  }

  @override
  String serialCountChooseLocation(String serial) {
    return 'Wählen Sie, wo sich $serial befindet.';
  }

  @override
  String serialCountPostConfirm(int found, int scrapped, int moved, int kept) {
    return 'Gefunden und an diesem Lagerplatz gebucht: $found. Fehlend: $scrapped ausgebucht, $moved umgelagert, $kept unverändert.';
  }

  @override
  String get serialGroupMissing => 'Fehlend';

  @override
  String get serialGroupToBook => 'Gefunden, wird an diesem Lagerplatz gebucht';

  @override
  String get serialGroupFound => 'Gefunden, laut System nicht hier';

  @override
  String get serialGroupNotBooked => 'Gescannt, es wird nichts gebucht';

  @override
  String get serialGroupHere => 'An ihrem Platz';

  @override
  String get serialGroupLeft => 'Während der Zählung abgegangen';

  @override
  String get serialAllMissing => 'Alle fehlenden Einheiten';

  @override
  String get serialKeep => 'Unverändert lassen';

  @override
  String get serialWriteOff => 'Ausbuchen';

  @override
  String get serialMoveElsewhere => 'Sie ist an einem anderen Lagerplatz';

  @override
  String get serialWrittenOff => 'Ausgebucht';

  @override
  String serialMovedTo(String location) {
    return 'Umgelagert nach $location';
  }

  @override
  String get serialMissing => 'Nicht gescannt';

  @override
  String serialElsewhere(String location) {
    return 'Laut System an $location';
  }

  @override
  String get serialUnlocated => 'Auf Lager, aber ohne Lagerplatz';

  @override
  String get serialScrappedBefore => 'War bereits ausgebucht';

  @override
  String serialUnavailable(String status) {
    return '$status laut System: prüfen Sie, was passiert ist';
  }

  @override
  String get serialOnItsWay => 'unterwegs zu einem anderen Lager';

  @override
  String get serialMoved =>
      'Nach dem Scannen bewegt. Scannen Sie sie erneut, wenn sie noch hier ist.';

  @override
  String get serialLeft =>
      'Hat diesen Lagerplatz während der Zählung verlassen';

  @override
  String get serialHere => 'An ihrem Platz';

  @override
  String get serialUnscan => 'Diesen Scan zurücknehmen';

  @override
  String get lotsTitle => 'Chargen';

  @override
  String get lotStatusAvailable => 'Verfügbar';

  @override
  String get lotStatusQuarantine => 'In Quarantäne';

  @override
  String get lotStatusBlocked => 'Gesperrt';

  @override
  String get lotToQuarantine => 'In Quarantäne setzen';

  @override
  String get lotBlock => 'Sperren';

  @override
  String get lotRelease => 'Freigeben';

  @override
  String get lotReason => 'Grund';

  @override
  String get lotReasonRequired => 'Geben Sie einen Grund an.';

  @override
  String get lotRestrictedHelp =>
      'Diese Charge zählt zum Bestand, kann aber nicht reserviert, versandt oder verbraucht werden. Umlagern, zählen und ausbuchen ist möglich.';

  @override
  String lotReservedHelp(String quantity) {
    return '$quantity ist in dieser Charge reserviert und deckt nichts. Reservieren Sie bei den Aufträgen neu, um anderen Bestand zu nehmen.';
  }

  @override
  String get lotReleaseHelp => 'Ein Bestandsadministrator kann sie freigeben.';

  @override
  String get lotHistory => 'Was entschieden wurde';

  @override
  String get lotArrivedInQuarantine => 'In Quarantäne eingegangen';

  @override
  String get lotRulesTitle => 'Quarantäne beim Eingang';

  @override
  String get lotRulesHelp =>
      'Neue Chargen dieser Produkte und dieser Lieferanten beginnen in Quarantäne. Vorhandene Chargen behalten ihren Status.';

  @override
  String get lotRulesNone => 'Keine Charge beginnt in Quarantäne.';

  @override
  String get lotRuleProduct => 'Produkt hinzufügen';

  @override
  String get lotRuleSupplier => 'Lieferanten hinzufügen';

  @override
  String get traceTitle => 'Rückverfolgung';

  @override
  String get traceCustomers => 'Kunden, die es erhalten haben';

  @override
  String get traceNoCustomers => 'Kein Kunde hat es erhalten.';

  @override
  String get traceInAndOut => 'Zu- und Abgänge';

  @override
  String get traceNoMoves => 'Es gab weder Zu- noch Abgänge.';

  @override
  String get traceMadeOf => 'Woraus es besteht';

  @override
  String get traceNoSources =>
      'Es sind keine Teile mit Chargen- oder Seriennummer bekannt.';

  @override
  String get traceUsedIn => 'Worin es verwendet wurde';

  @override
  String get traceNoUses => 'Es wurde nirgends verwendet.';

  @override
  String get traceIn => 'Zugang';

  @override
  String get traceOut => 'Abgang';

  @override
  String traceMadeWith(String what) {
    return 'Hergestellt mit $what';
  }

  @override
  String traceUsedFor(String what) {
    return 'Verwendet für $what';
  }

  @override
  String traceRemoved(String date) {
    return 'ausgebaut am $date';
  }

  @override
  String get traceUntracked =>
      'Hat keine Chargen oder Seriennummern und kann daher nicht weiter verfolgt werden.';

  @override
  String get traceOpenEnds =>
      'Ein Teil ging in Produkte ohne Chargen oder Seriennummern. Wer diese erhalten hat, ist nicht bekannt.';

  @override
  String traceWithoutCustomer(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          'Es ging $count-mal hinaus, ohne dass ein Kunde genannt ist, zum Beispiel für eine Reparatur.',
      one: 'Es ging einmal hinaus, ohne dass ein Kunde genannt ist, zum Beispiel für eine Reparatur.',
    );
    return '$_temp0';
  }

  @override
  String get traceHidden =>
      'Einige Nummern oder Namen fehlen, weil Sie sie nicht sehen dürfen.';

  @override
  String get traceTruncated =>
      'Das ist nicht alles: Es gibt zu viele Chargen und Einheiten, um sie zu verfolgen.';

  @override
  String get stockReasonOpeningBalance => 'Anfangsbestand';

  @override
  String get recallsTitle => 'Rückrufe';

  @override
  String get recallTitle => 'Rückruf';

  @override
  String get recallStart => 'Zurückrufen';

  @override
  String get recallOpen => 'Offen';

  @override
  String get recallClosed => 'Abgeschlossen';

  @override
  String get recallStarted => 'Begonnen';

  @override
  String get recallCustomers => 'Kunden';

  @override
  String recallProgress(int handled, int total) {
    return '$handled von $total erledigt';
  }

  @override
  String get recallNoCustomers => 'Keine Kunden auf der Liste.';

  @override
  String recallNewCustomers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count Kunden, die davon erhalten haben, stehen noch nicht auf der Liste.',
      one: 'Ein Kunde, der davon erhalten hat, steht noch nicht auf der Liste.',
    );
    return '$_temp0';
  }

  @override
  String get recallLotUsable =>
      'Diese Charge kann noch versandt und verbraucht werden. Sperren Sie sie, um das zu verhindern.';

  @override
  String get recallRefresh => 'Kunden erneut suchen';

  @override
  String get recallAddCustomer => 'Kunde hinzufügen';

  @override
  String get recallByHand => 'Von Hand hinzugefügt';

  @override
  String get recallHandled => 'Erledigt';

  @override
  String get recallHandledHelp => 'Erhält keine E-Mail mehr zu diesem Rückruf.';

  @override
  String get recallNotHandled => 'Noch nicht erledigt';

  @override
  String recallHandledBy(String name, String date) {
    return 'Erledigt von $name am $date';
  }

  @override
  String recallMailed(String date) {
    return 'E-Mail vom $date';
  }

  @override
  String get recallMail => 'Den Kunden schreiben';

  @override
  String get recallMailHelp =>
      'Dies geht an jeden Kunden des Rückrufs, der noch nicht erledigt ist, auch an die, die sich von Mailings abgemeldet haben. Schreiben Sie nur über den Rückruf. Der Platzhalter goods führt auf, was jeder Kunde erhalten hat.';

  @override
  String get recallNoDocument => 'Kein PDF';

  @override
  String get recallClose => 'Rückruf abschließen';

  @override
  String get recallReopen => 'Wieder öffnen';

  @override
  String get lineDeliveryDate => 'Liefertermin';

  @override
  String get lineDeliveryAsOrder => 'Wie der Auftrag';

  @override
  String lineDeliveryOn(String date) {
    return 'Lieferung $date';
  }

  @override
  String get lineDeliveryClear => 'Termin des Auftrags verwenden';

  @override
  String get purchOrderDays => 'Bestelltage';

  @override
  String get purchOrderDaysHelp =>
      'Die Planung schlägt nur an diesen Tagen Bestelltermine vor und zählt die Lieferzeit in diesen Tagen.';

  @override
  String get purchOrderDaysRequired =>
      'Wählen Sie mindestens einen Bestelltag.';

  @override
  String get purchClosuresHelp =>
      'An diesen Tagen nimmt der Lieferant keine Bestellungen an und liefert nichts. Die Planung berücksichtigt das.';
}
