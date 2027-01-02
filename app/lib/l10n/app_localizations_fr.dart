// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for French (`fr`).
class AppLocalizationsFr extends AppLocalizations {
  AppLocalizationsFr([String locale = 'fr']) : super(locale);

  @override
  String get accepted => 'Acceptée';

  @override
  String get accessToken => 'Jeton d\'accès';

  @override
  String get account => 'Compte';

  @override
  String get action => 'Action';

  @override
  String get actionAddTag => 'Ajouter une étiquette';

  @override
  String get actionSetCategory => 'Définir la catégorie';

  @override
  String get actionSetInternal => 'Marquer comme interne';

  @override
  String get actionSetOwner => 'Définir le responsable';

  @override
  String get actionSetPriority => 'Définir la priorité';

  @override
  String get actionSetTeam => 'Définir l\'équipe';

  @override
  String get actions => 'Actions';

  @override
  String get activate => 'Activer';

  @override
  String get active => 'Actif';

  @override
  String activeSince(String date) {
    return 'Active depuis le $date. Les modifications passent par une nouvelle révision.';
  }

  @override
  String get add => 'Ajouter';

  @override
  String get addAction => 'Ajouter une action';

  @override
  String get addClosure => 'Ajouter une fermeture';

  @override
  String get addComponent => 'Ajouter un composant';

  @override
  String get addComponentBySerial =>
      'Ajouter un composant par numéro de série (en stock)';

  @override
  String get addEquipment => 'Ajouter une installation';

  @override
  String get addMember => 'Ajouter un membre';

  @override
  String get addNote => 'Ajouter la note';

  @override
  String get addNoteHint => 'Ajouter une note interne';

  @override
  String get addPart => 'Ajouter une pièce';

  @override
  String get addPhone => 'Ajouter un numéro';

  @override
  String get addPhoto => 'Ajouter une photo';

  @override
  String get addProduct => 'Ajouter un produit';

  @override
  String get addRebate => 'Ajouter une remise';

  @override
  String get addTag => 'Ajouter une étiquette';

  @override
  String get addTask => 'Ajouter une tâche';

  @override
  String addedBy(String date, String name) {
    return 'ajouté le $date par $name';
  }

  @override
  String get addressForm => 'Forme d\'adresse';

  @override
  String get addressFormal => 'Formel (vous)';

  @override
  String get addressInformal => 'Informel (tu)';

  @override
  String get addVisit => 'Ajouter une visite';

  @override
  String get agreed => 'Convenu';

  @override
  String get all => 'Tous';

  @override
  String get allCategories => 'Toutes les catégories';

  @override
  String get allOwners => 'Tous les responsables';

  @override
  String get allProducts => 'Tous les produits';

  @override
  String get allStatuses => 'Tous les statuts';

  @override
  String get allTags => 'Toutes les étiquettes';

  @override
  String get allTeams => 'Toutes les équipes';

  @override
  String get always => 'toujours';

  @override
  String andMore(int count) {
    return '… et $count de plus';
  }

  @override
  String get announceRepair => 'Annoncer une réparation';

  @override
  String get announcedNotReceived => 'Annoncée, pas encore reçue';

  @override
  String answerFallback(String ticketLanguage, String usedLanguage) {
    return 'Pas encore de texte en $ticketLanguage : le texte en $usedLanguage a été utilisé. Traduisez-le avant l\'envoi.';
  }

  @override
  String get anyValue => 'Tous';

  @override
  String get appLanguage => 'Langue';

  @override
  String get appTitle => 'TradoCraft';

  @override
  String get apply => 'Appliquer';

  @override
  String get assignTo => 'Assigner à';

  @override
  String get attachFile => 'Joindre un fichier';

  @override
  String get attachments => 'Pièces jointes';

  @override
  String get attachmentsHelp =>
      'Images (JPEG, PNG, WebP) et PDF, jusqu\'à 12 Mo';

  @override
  String get automatic => 'Automatique';

  @override
  String get automationHelp =>
      'Les règles s\'exécutent dans cet ordre quand un ticket est créé, modifié ou qu\'un client répond. Une règle s\'applique si toutes ses conditions sont remplies. Les règles peuvent modifier les tickets et envoyer des e-mails.';

  @override
  String get automationRules => 'Règles d\'automatisation';

  @override
  String get autoRenew => 'Renouveler automatiquement';

  @override
  String get backIntoWork => 'Remettre en cours';

  @override
  String get backToCurrentRevision => 'Retour à la révision actuelle';

  @override
  String get backlogByOwner => 'Tickets ouverts par responsable';

  @override
  String get backlogByPriority => 'Tickets ouverts par priorité';

  @override
  String get backlogByStatus => 'Tickets ouverts par statut';

  @override
  String get backlogByTeam => 'Tickets ouverts par équipe';

  @override
  String get basisBusiness => 'heures ouvrables';

  @override
  String get basisElapsed => 'temps écoulé';

  @override
  String get billOfMaterials => 'Nomenclature';

  @override
  String get billable => 'Facturable';

  @override
  String get bomActive => 'active';

  @override
  String get bomObsolete => 'obsolète';

  @override
  String get bomRev => 'Rév. nomencl.';

  @override
  String get bomRevision => 'Révision de nomenclature';

  @override
  String get breached => 'Dépassés';

  @override
  String get breachesByTeam => 'Dépassements du SLA par équipe';

  @override
  String get builtInto => 'Intégré dans';

  @override
  String get bulkKeepsQuotes =>
      'Les offres antérieures à cette date gardent les prix actuels';

  @override
  String get bulkPriceChange => 'Modification de prix groupée';

  @override
  String get businessHours => 'Heures ouvrables';

  @override
  String get businessHoursEnabled => 'Compter uniquement les heures ouvrables';

  @override
  String get businessHoursHelp =>
      'Les délais de service ne comptent que les heures ci-dessous, les jours non fériés. Désactivé, ils courent 24 h sur 24.';

  @override
  String get businessHoursInvalidTime =>
      'Saisissez les heures au format HH:MM.';

  @override
  String get businessHoursRecompute =>
      'L\'enregistrement recalcule les échéances de tous les tickets ouverts.';

  @override
  String get businessHoursSaved =>
      'Enregistré. Les tickets ouverts ont été recalculés.';

  @override
  String get byStage => 'selon l\'étape';

  @override
  String get callIncoming => 'Appel entrant';

  @override
  String get callLogged => 'Appel enregistré';

  @override
  String get callMinutes => 'Durée (minutes)';

  @override
  String get callOutgoing => 'Appel sortant';

  @override
  String get callSummary => 'Sujet de l\'appel';

  @override
  String callWith(String name) {
    return 'Appel avec $name';
  }

  @override
  String get canStillKeep => 'Vous pouvez toujours garder les prix convenus.';

  @override
  String get cancel => 'Annuler';

  @override
  String get cancelJob => 'Annuler';

  @override
  String get cancelOrder => 'Annuler la commande';

  @override
  String get cancelReasonLabel => 'Motif de l\'annulation';

  @override
  String get cancelRepair => 'Annuler la réparation';

  @override
  String get cancelled => 'annulée';

  @override
  String cancelledReason(String reason) {
    return 'Annulée : $reason';
  }

  @override
  String get cannotConfirmNewer =>
      'Une révision plus récente de cette commande est en préparation. Vous pourrez la confirmer dès qu\'elle vous aura été envoyée.';

  @override
  String get cannotConfirmOther => 'Cette commande ne peut pas être confirmée.';

  @override
  String get captureSignature => 'Recueillir la signature';

  @override
  String get category => 'Catégorie';

  @override
  String get categoryComplaint => 'réclamation';

  @override
  String get categoryLead => 'prospect (nouvelle demande)';

  @override
  String get categoryOrderConfirmation => 'confirmation de commande';

  @override
  String get categoryOther => 'autre';

  @override
  String get categoryProductionQuestion => 'question de la production';

  @override
  String get categoryQuestion => 'question';

  @override
  String get categoryQuoteChange => 'modification d\'offre';

  @override
  String get categoryService => 'service / réparation';

  @override
  String get cc => 'Cc';

  @override
  String get change => 'Modification';

  @override
  String get changePriority => 'Modifier la priorité';

  @override
  String get channel => 'Canal';

  @override
  String get channelEmail => 'E-mail';

  @override
  String get channelInternal => 'Question interne';

  @override
  String get channelManual => 'Saisi à la main';

  @override
  String get channelPhone => 'Téléphone';

  @override
  String get channelPortal => 'Portail';

  @override
  String get checklistOnePerLine => 'Liste de contrôle (une tâche par ligne)';

  @override
  String get chooseCustomerAndLine =>
      'Choisissez un client et ajoutez au moins une ligne valide.';

  @override
  String get choosePhoto => 'Choisir dans la galerie';

  @override
  String get chooseRebateTarget =>
      'Choisissez un produit ou une famille et saisissez un pourcentage.';

  @override
  String get chooseZonePrice => 'Choisissez une zone et saisissez un prix.';

  @override
  String get city => 'Localité';

  @override
  String get clear => 'Effacer';

  @override
  String get close => 'Fermer';

  @override
  String get closedLabel => 'clôturés';

  @override
  String get closes => 'Ferme';

  @override
  String get closureKindCollectiveLeave => 'Congé collectif';

  @override
  String get closureKindHoliday => 'Jour férié';

  @override
  String get closureKindInventory => 'Inventaire';

  @override
  String get closureKindLabel => 'Motif';

  @override
  String get closureKindOther => 'Autre';

  @override
  String get closureKindWorks => 'Travaux';

  @override
  String get closurePolicyBlock => 'Non autorisé';

  @override
  String get closurePolicyBlockHelp =>
      'Une livraison ne peut pas être planifiée un jour de fermeture ; choisissez une autre date.';

  @override
  String get closurePolicyOverride => 'Demande un motif et le droit de déroger';

  @override
  String get closurePolicyOverrideHelp =>
      'Seuls les utilisateurs autorisés à déroger peuvent planifier un jour de fermeture, avec un motif.';

  @override
  String get closurePolicyTitle =>
      'Lorsqu\'une livraison est planifiée un jour où le client est fermé';

  @override
  String get closurePolicyWarn => 'Avertir seulement';

  @override
  String get closurePolicyWarnHelp =>
      'La date est enregistrée et la fermeture est affichée comme avertissement.';

  @override
  String get closures => 'Jours de fermeture';

  @override
  String get closuresShowPast => 'Afficher les fermetures passées';

  @override
  String get code => 'Code';

  @override
  String get codeNameRequired => 'Le code et le nom sont obligatoires.';

  @override
  String get incomingCallNoOpenTickets =>
      'Aucun ticket ouvert pour cette personne.';

  @override
  String get incomingCallNoneOfThese => 'Aucun de ceux-ci';

  @override
  String get incomingCallOpenTickets => 'Tickets ouverts';

  @override
  String get incomingCallShared =>
      'Plusieurs personnes partagent ce numéro. Qui appelle ?';

  @override
  String incomingCallStatusLine(String status, String date) {
    return '$status · mis à jour le $date';
  }

  @override
  String get incomingCallSwitchAccount => 'Changer de compte';

  @override
  String get poLineVatInvalid =>
      'Le taux de TVA doit être compris entre 0 et 100.';

  @override
  String get codeNameVatRequired =>
      'Le code, le nom et le taux de TVA sont obligatoires.';

  @override
  String get completeJob => 'Terminer';

  @override
  String get completionNotes => 'Ce qui a été fait (et ce qui reste ouvert)';

  @override
  String get component => 'Composant';

  @override
  String get componentHistory => 'Historique des composants';

  @override
  String componentSince(String product, String date) {
    return '$product · depuis le $date';
  }

  @override
  String get componentsAsBuilt => 'Composants (tels que construits)';

  @override
  String get confirm => 'confirmer';

  @override
  String get confirmOnBehalf => 'Confirmer au nom du client';

  @override
  String get confirmOnBehalfHelp =>
      'Enregistrez que le client a confirmé cette révision, par exemple par téléphone ou par e-mail.';

  @override
  String get confirmOrder => 'Confirmer la commande';

  @override
  String get confirmOrderHelp =>
      'En confirmant, vous acceptez cette commande telle qu\'affichée.';

  @override
  String get confirmation => 'Confirmation';

  @override
  String get confirmationDate => 'Confirmée le';

  @override
  String get confirmed => 'confirmée';

  @override
  String get confirmedRevision => 'Révision confirmée';

  @override
  String get confirmedVia => 'Confirmée via';

  @override
  String get confirmedViaPortal => 'portail client';

  @override
  String get confirmedViaStaff => 'collaborateur, au nom du client';

  @override
  String conflictsOnDate(int count) {
    return '$count ont déjà un prix à cette date';
  }

  @override
  String get contactName => 'Nom du contact';

  @override
  String get contactPerson => 'Personne de contact';

  @override
  String get contacts => 'Contacts';

  @override
  String get contractEnded => 'Terminé';

  @override
  String get contractJobs => 'Interventions de ce contrat';

  @override
  String contractLabel(String number) {
    return 'Contrat $number';
  }

  @override
  String contractOpenJobs(String count) {
    return '$count interventions ouvertes';
  }

  @override
  String get contracts => 'Contrats';

  @override
  String get contractSuspended => 'Suspendu';

  @override
  String get convertHelp =>
      'Le client souhaite des modifications ? Créez d\'abord une nouvelle révision de l\'offre, liez-la ici, puis convertissez.';

  @override
  String get convertToOrder => 'Convertir en commande';

  @override
  String get countAddLine => 'Ajouter du stock non listé';

  @override
  String get countCancel => 'Annuler l\'inventaire';

  @override
  String get countCounted => 'Compté';

  @override
  String get countDifference => 'Écart';

  @override
  String get countExpected => 'Attendu';

  @override
  String get countInvalidQuantity =>
      'Une quantité comptée n\'est pas un nombre.';

  @override
  String countMovedDuring(int count) {
    return '$count ligne(s) ont eu des mouvements pendant le comptage.';
  }

  @override
  String get countNew => 'Nouvel inventaire';

  @override
  String countOf(int count, int total) {
    return '$count sur $total';
  }

  @override
  String get countOneProduct => 'Un seul produit (facultatif)';

  @override
  String get countOverwriteWarning =>
      'Enregistrez ce que vous comptez à un emplacement avant que des marchandises y soient déplacées. Les mouvements après l\'enregistrement sont conservés.';

  @override
  String get countPost => 'Comptabiliser l\'inventaire';

  @override
  String get countPostConfirm =>
      'Les écarts sont comptabilisés comme corrections de stock. Les lignes sans quantité comptée restent inchangées.';

  @override
  String get countProgress => 'Compté';

  @override
  String get countStart => 'Démarrer l\'inventaire';

  @override
  String get countStatusCounting => 'En cours';

  @override
  String get countStatusPosted => 'Comptabilisé';

  @override
  String countStockAtPost(String quantity) {
    return 'Stock à la comptabilisation : $quantity';
  }

  @override
  String get countWarehouseRequired => 'Choisissez un entrepôt.';

  @override
  String get countWholeWarehouse => 'Tout l\'entrepôt';

  @override
  String get countedBy => 'Démarré par';

  @override
  String get country => 'Pays';

  @override
  String get create => 'Créer';

  @override
  String get createLead => 'Créer une opportunité';

  @override
  String get createRepair => 'Créer une réparation';

  @override
  String get created => 'créés';

  @override
  String get csatAlready => 'Cette enquête a déjà reçu une réponse.';

  @override
  String get csatAverage => 'Satisfaction client';

  @override
  String get csatBad => 'Pas satisfait';

  @override
  String get csatComment => 'Commentaire (facultatif)';

  @override
  String get csatEnabled =>
      'Envoyer une enquête de satisfaction à la clôture d\'un ticket';

  @override
  String get csatExpired => 'Ce lien a expiré.';

  @override
  String get csatGood => 'Satisfait';

  @override
  String get csatNone => 'Pas encore d\'évaluation';

  @override
  String csatQuestion(String number) {
    return 'Êtes-vous satisfait du traitement du ticket $number ?';
  }

  @override
  String csatResponses(int count) {
    return '$count réponses';
  }

  @override
  String get csatThanks => 'Merci pour votre avis !';

  @override
  String get csatTitle => 'Satisfaction client';

  @override
  String get csvCopied => 'CSV copié dans le presse-papiers';

  @override
  String get current => 'Actuel';

  @override
  String get customer => 'Client';

  @override
  String get customerDeclinedToSign => 'Le client a refusé de signer';

  @override
  String get customerEquipment => 'Installations du client';

  @override
  String get customerLanguage => 'Langue du client';

  @override
  String customerMainNumber(String name) {
    return 'Numéro principal de $name';
  }

  @override
  String customerNamed(String name) {
    return 'Client : $name';
  }

  @override
  String get customerOptional => 'Client (facultatif)';

  @override
  String get customerReference => 'Référence client';

  @override
  String get customers => 'Clients';

  @override
  String get customerSignature => 'Signature du client';

  @override
  String get date => 'Date';

  @override
  String declinedToSignWithReason(String reason) {
    return 'A refusé de signer : $reason';
  }

  @override
  String get defaultTeam => 'Équipe par défaut pour les nouveaux tickets';

  @override
  String get deleteRuleConfirm =>
      'Supprimer cette règle ? Les tickets qu\'elle a modifiés gardent leurs modifications.';

  @override
  String get deliveries => 'Livraisons';

  @override
  String get deliveryBlocked =>
      'Livrer un jour de fermeture n\'est pas autorisé. Choisissez une autre date.';

  @override
  String get deliveryCancel => 'Annuler la livraison';

  @override
  String get deliveryCancelReason => 'Motif de l\'annulation';

  @override
  String get deliveryChooseSerial => 'Choisir le n° de série';

  @override
  String deliveryClosedWarning(String from, String to, String next) {
    return 'Le client est fermé du $from au $to. Prochain jour d\'ouverture : $next.';
  }

  @override
  String get deliveryFailed => 'non envoyé';

  @override
  String get deliveryLocation => 'Emplacement';

  @override
  String get deliveryLot => 'Lot';

  @override
  String get deliveryNew => 'Nouvelle livraison';

  @override
  String get deliveryNoDate => 'pas de date';

  @override
  String get deliveryNoLines =>
      'Rien à livrer pour l\'instant : réservez d\'abord du stock pour la commande.';

  @override
  String get deliveryOnClosure => 'pendant une fermeture';

  @override
  String get deliveryOverrideNeedsRight =>
      'Livrer un jour de fermeture demande un motif et le droit de déroger.';

  @override
  String get deliveryOverrideReason => 'Motif de livrer un jour de fermeture';

  @override
  String get deliveryPicking => 'Liste de préparation';

  @override
  String get deliveryPlannedDate => 'Date prévue';

  @override
  String get deliveryQueued => 'en attente d\'envoi';

  @override
  String get deliverySent => 'envoyé';

  @override
  String get deliverySerial => 'N° de série';

  @override
  String get deliverySettingsTitle => 'Paramètres de livraison';

  @override
  String get deliveryShip => 'Expédier';

  @override
  String get deliveryShipTo => 'Adresse de livraison';

  @override
  String get deliveryShippedSnack => 'Livraison expédiée';

  @override
  String get deliveryStatusPlanned => 'planifiée';

  @override
  String get deliveryStatusShipped => 'expédiée';

  @override
  String deliveryUseDay(String date) {
    return 'Choisir le $date';
  }

  @override
  String get department => 'Département';

  @override
  String get departmentCode => 'Code';

  @override
  String get departmentMembers => 'Collègues de ce département';

  @override
  String get departments => 'Départements';

  @override
  String get departmentsHelp =>
      'Les réparations sont transmises à ces départements. Seuls les collègues d\'un département peuvent traiter ses réparations.';

  @override
  String get description => 'Description';

  @override
  String get devModeHelp => 'Le serveur doit tourner avec AUTH_MODE=dev';

  @override
  String get developmentUser => 'Utilisateur de développement';

  @override
  String get deviceLanguage => 'Langue de l\'appareil';

  @override
  String get difference => 'Différence';

  @override
  String get dismiss => 'Rejeter';

  @override
  String get dismissRequest => 'Rejeter la demande';

  @override
  String get draftSaved => 'Brouillon enregistré';

  @override
  String get dryRun => 'Tester sur un ticket';

  @override
  String get dryRunHelp =>
      'Montre quelles règles s\'appliqueraient à un ticket et ce qu\'elles modifieraient. Rien n\'est modifié.';

  @override
  String get dryRunRun => 'Lancer le test';

  @override
  String get drawSignatureFirst => 'Dessinez d\'abord une signature';

  @override
  String dueOnDate(String date) {
    return 'À faire le $date';
  }

  @override
  String get edit => 'Modifier';

  @override
  String get editClosure => 'Modifier la fermeture';

  @override
  String get editContact => 'Modifier le contact';

  @override
  String get editDepartment => 'Modifier le département';

  @override
  String get editJob => 'Modifier l\'intervention';

  @override
  String get email => 'E-mail';

  @override
  String get emailAddresses => 'Adresses e-mail (la première est principale)';

  @override
  String get endContract => 'Terminer le contrat';

  @override
  String get endDate => 'Date de fin';

  @override
  String get enterChange =>
      'Saisissez la modification, p. ex. 4,5 pour +4,5 %.';

  @override
  String enterValidNumbersLine(int line) {
    return 'Ligne $line : saisissez des nombres valides.';
  }

  @override
  String get equipment => 'Installation';

  @override
  String get estimatedMinutes => 'Minutes estimées';

  @override
  String get expectedClose => 'Clôture prévue';

  @override
  String expectedCloseDate(String date) {
    return 'Clôture prévue le $date';
  }

  @override
  String get expectedValue => 'Valeur attendue';

  @override
  String get expectedValueEur => 'Valeur attendue (€)';

  @override
  String get expectedValueOptional => 'Valeur attendue (facultatif)';

  @override
  String get explode => 'Éclater';

  @override
  String get exportCsv => 'Copier en CSV';

  @override
  String get families => 'Familles';

  @override
  String get family => 'Famille';

  @override
  String familyNamed(String code) {
    return 'Famille $code';
  }

  @override
  String get faultDescription => 'Quel est le problème';

  @override
  String get firstDueDate => 'Première échéance';

  @override
  String get firstName => 'Prénom';

  @override
  String get firstResponseMinutes => 'Première réponse (min)';

  @override
  String get firstResponseTime => 'Première réponse';

  @override
  String get from => 'À partir du';

  @override
  String get fromYou => 'Vous';

  @override
  String generalRebateInfo(String percent) {
    return 'Remise générale sur tous les produits : $percent % (les produits à prix net ne sont jamais remisés).';
  }

  @override
  String get generalRebatePercent => 'Remise générale %';

  @override
  String greetingPreview(String greeting) {
    return 'Salutation : $greeting';
  }

  @override
  String get helpdesk => 'Service client';

  @override
  String get helpdeskReports => 'Rapports';

  @override
  String get helpdeskSettings => 'Paramètres du helpdesk';

  @override
  String get history => 'Historique';

  @override
  String get holidayDate => 'Date';

  @override
  String get holidayInvalid => 'Saisissez une date (AAAA-MM-JJ) et un nom.';

  @override
  String get holidays => 'Jours fériés';

  @override
  String get holidaysHelp => 'Jours où le helpdesk est fermé.';

  @override
  String get calendarFor => 'Calendrier de';

  @override
  String get calendarCompanyWide => 'Toute l\'entreprise';

  @override
  String get calendarInherited =>
      'Cette équipe n\'a pas de calendrier propre et utilise celui de l\'entreprise. Enregistrer en crée un pour l\'équipe.';

  @override
  String get calendarHolidaysInherited =>
      'Les jours fériés de l\'entreprise s\'appliquent aussi à cette équipe. Les jours fériés ajoutés ici sont propres à l\'équipe.';

  @override
  String get calendarUseCompany => 'Utiliser le calendrier de l\'entreprise';

  @override
  String get calendarRemoved =>
      'L\'équipe utilise de nouveau le calendrier de l\'entreprise.';

  @override
  String get basisMixed => 'heures ouvrables ou temps écoulé, selon l\'équipe';

  @override
  String get inactive => 'inactif';

  @override
  String get inactiveContact => 'N\'est plus actif (parti)';

  @override
  String priceOnRequestLine(String description) {
    return '$description (prix sur demande, à saisir)';
  }

  @override
  String priceOnRequestToEnter(int count) {
    return '$count ligne(s) à prix sur demande sans prix : saisissez le prix convenu dans le champ prix catalogue avant l\'envoi de l\'offre.';
  }

  @override
  String get insertPreparedAnswer => 'Insérer une réponse type';

  @override
  String get instructions => 'Instructions';

  @override
  String get internalNote => 'Note interne';

  @override
  String internalQuestionHelp(String language) {
    return 'Question interne. Posez la question au client en $language par une réponse, puis notez la réponse pour votre collègue en note interne.';
  }

  @override
  String get internalTicket => 'Ticket interne';

  @override
  String get internalTicketHelp =>
      'Une question entre collègues ; rien n\'est envoyé au client.';

  @override
  String get interval => 'Intervalle';

  @override
  String get jobCancelled => 'Annulée';

  @override
  String get jobCompleted => 'Terminée';

  @override
  String jobCount(String count) {
    return '$count interventions';
  }

  @override
  String jobCreatedOnDate(String date) {
    return 'intervention créée le $date';
  }

  @override
  String get jobInProgress => 'En cours';

  @override
  String get jobKindInspection => 'Inspection';

  @override
  String get jobKindInstallation => 'Installation';

  @override
  String get jobKindMaintenance => 'Maintenance';

  @override
  String get jobKindOther => 'Autre';

  @override
  String get jobKindRepair => 'Réparation';

  @override
  String get jobName => 'Titre';

  @override
  String get jobPlanned => 'Planifiée';

  @override
  String get jobTitle => 'Fonction';

  @override
  String get jobs => 'Interventions';

  @override
  String get keepAgreedPrices => 'Garder les prix convenus';

  @override
  String get language => 'Langue';

  @override
  String languageSameAsCustomer(String language) {
    return 'Comme l\'entreprise ($language)';
  }

  @override
  String lastDays(int days) {
    return '$days derniers jours';
  }

  @override
  String get lastName => 'Nom';

  @override
  String get leadCreated => 'Opportunité créée';

  @override
  String get leadDays => 'Créer l\'intervention (jours avant)';

  @override
  String get lineDiscount => 'Rem. suppl. ±';

  @override
  String get listPrice => 'Prix catalogue';

  @override
  String get loadMore => 'Charger plus';

  @override
  String get logCall => 'Enregistrer un appel';

  @override
  String get logTime => 'Enregistrer du temps';

  @override
  String get logWork => 'Enregistrer le travail';

  @override
  String get loginLinkInvalid =>
      'Ce lien a expiré ou a déjà été utilisé. Demandez-en un nouveau.';

  @override
  String get loginLinkSent =>
      'Si cette adresse peut utiliser le portail, un lien de connexion vous a été envoyé. Vérifiez votre boîte de réception.';

  @override
  String get lookUp => 'Rechercher';

  @override
  String get lost => 'Perdue';

  @override
  String get lostReason => 'Motif de perte';

  @override
  String get markAsLost => 'Marquer comme perdue';

  @override
  String get markAsSent => 'Marquer comme envoyée';

  @override
  String get markCompleted => 'Marquer comme terminée';

  @override
  String get markReceived => 'Marquer comme reçue';

  @override
  String get markShipped => 'Marquer comme renvoyée';

  @override
  String get markWaitingCustomer => 'En attente du client';

  @override
  String get markWaitingParts => 'En attente de pièces';

  @override
  String get materialRequirements => 'Besoins en matières (révision active)';

  @override
  String get mergeAction => 'Fusionner';

  @override
  String get mergeHelp =>
      'Tous les messages, fichiers, étiquettes et temps enregistrés passent au ticket choisi du même client. Ce ticket est fermé. Cette action est irréversible.';

  @override
  String get mergeNoCandidates => 'Aucun autre ticket ouvert de ce client.';

  @override
  String get mergeTicket => 'Fusionner avec un autre ticket…';

  @override
  String mergedInto(String number) {
    return 'Fusionné avec $number';
  }

  @override
  String get message => 'Message';

  @override
  String get messageSent => 'Message envoyé';

  @override
  String get minutes => 'Minutes';

  @override
  String minutesShort(String minutes) {
    return '$minutes min';
  }

  @override
  String get moduleDelivery => 'Livraison';

  @override
  String get moduleProduction => 'Production';

  @override
  String get moveDown => 'Descendre';

  @override
  String get moveUp => 'Monter';

  @override
  String get months => 'Mois';

  @override
  String get myJobs => 'Mes interventions';

  @override
  String get myOrders => 'Mes commandes';

  @override
  String get myProfile => 'Mes données';

  @override
  String get myRepairs => 'Mes réparations';

  @override
  String get myTickets => 'Mes tickets';

  @override
  String get name => 'Nom';

  @override
  String get navigate => 'Naviguer';

  @override
  String get netPrice => 'Prix net';

  @override
  String get newAnswer => 'Nouvelle réponse';

  @override
  String get newContact => 'Nouveau contact';

  @override
  String get newContract => 'Nouveau contrat';

  @override
  String get newCustomer => 'Nouveau client';

  @override
  String get newDepartment => 'Nouveau département';

  @override
  String get newFamily => 'Nouvelle famille';

  @override
  String get newItem => 'Nouveau';

  @override
  String get newJob => 'Nouvelle intervention';

  @override
  String get newLabel => 'Nouveau';

  @override
  String get newOpportunity => 'Nouvelle opportunité';

  @override
  String get correctPrice => 'Corriger le prix prévu';

  @override
  String get newPrice => 'Nouveau prix';

  @override
  String newPricesValidFrom(String date) {
    return 'Nouveaux prix valables à partir du $date';
  }

  @override
  String get newPriority => 'Nouvelle priorité';

  @override
  String get newProduct => 'Nouveau produit';

  @override
  String get newQuotation => 'Nouvelle offre';

  @override
  String get newRepair => 'Nouvelle réparation';

  @override
  String get newRevision => 'Nouvelle révision';

  @override
  String newRevisionOf(String number) {
    return 'Nouvelle révision de $number';
  }

  @override
  String get newRule => 'Nouvelle règle';

  @override
  String get newTeam => 'Nouvelle équipe';

  @override
  String get newTicket => 'Nouveau ticket';

  @override
  String get no => 'Non';

  @override
  String get noAccess =>
      'Votre compte n\'a pas encore accès à une section. Demandez à un administrateur.';

  @override
  String get noActiveBom => 'Aucune nomenclature active.';

  @override
  String get noBom => 'Pas encore de nomenclature.';

  @override
  String get noClosures => 'Aucune fermeture enregistrée.';

  @override
  String get noContactLinked => 'Aucune personne de contact liée';

  @override
  String get noContacts => 'Pas encore de contacts.';

  @override
  String get noContracts => 'Aucun contrat';

  @override
  String get noCustomerEquipment => 'Ce client n\'a aucun appareil installé';

  @override
  String get noCustomerLinked => 'Aucun client lié';

  @override
  String get noEquipment => 'Aucune installation liée';

  @override
  String get noExpectedClose => 'Pas de date de clôture prévue';

  @override
  String get noJobsAssigned => 'Aucune intervention ne vous est assignée.';

  @override
  String get noLines => 'Pas encore de lignes.';

  @override
  String get noOrdersYet => 'Vous n\'avez pas encore de commandes.';

  @override
  String get noParts => 'Aucune pièce enregistrée';

  @override
  String get noPermission =>
      'Vous n\'avez pas le droit de modifier ces paramètres.';

  @override
  String get noPhotos => 'Pas encore de photos.';

  @override
  String get noPrices => 'Pas encore de prix.';

  @override
  String get noPriorityChanges => 'Aucun changement de priorité.';

  @override
  String get noPriorityRequests => 'Aucune demande.';

  @override
  String get noQuotations => 'Pas encore d\'offres.';

  @override
  String get noRebates => 'Aucune remise produit ou famille.';

  @override
  String get noRepairs => 'Aucune réparation.';

  @override
  String get noRepairsYet => 'Vous n\'avez pas encore de réparations.';

  @override
  String get noRules => 'Aucune règle.';

  @override
  String get noSerialComponents => 'Aucun composant sérialisé.';

  @override
  String get noSignature => 'Pas encore signé';

  @override
  String get noTeam => 'Aucune équipe';

  @override
  String get noTechnicians => 'Personne d\'assigné';

  @override
  String get noTicketsYet => 'Vous n\'avez pas encore de tickets.';

  @override
  String get noTimeEntries => 'Aucun temps enregistré.';

  @override
  String get nobodyFound => 'Personne trouvé avec ce numéro.';

  @override
  String get nonBillable => 'Non facturable';

  @override
  String get none => 'Aucun';

  @override
  String get notClosed => 'Non clôturés';

  @override
  String get notRouted => 'Pas encore transmise';

  @override
  String get notScheduled => 'Non planifié';

  @override
  String get noteAdded => 'Note ajoutée';

  @override
  String get noteOptional => 'Remarque (facultatif)';

  @override
  String get notes => 'Remarques';

  @override
  String get noUpcomingVisits => 'Aucune visite prévue';

  @override
  String get number => 'Numéro';

  @override
  String get numberRequired => 'Nombre';

  @override
  String get obsoleteRevision => 'Révision obsolète (lecture seule).';

  @override
  String get oidcAccessToken => 'Jeton d\'accès OIDC';

  @override
  String get ok => 'OK';

  @override
  String get onSiteContact => 'Contact sur place';

  @override
  String get openEnded => 'ouvert';

  @override
  String get openJobsOnly => 'Actives seulement';

  @override
  String get openOnly => 'Ouvertes uniquement';

  @override
  String get openOpportunity => 'Ouvrir l\'opportunité';

  @override
  String openPriorityRequests(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count demandes de priorité en cours',
      one: '1 demande de priorité en cours',
    );
    return '$_temp0';
  }

  @override
  String openRepairsCount(String count) {
    return '$count ouvertes';
  }

  @override
  String get opens => 'Ouvre';

  @override
  String get opportunities => 'Opportunités';

  @override
  String get opportunity => 'Opportunité';

  @override
  String get opportunityOptional => 'Opportunité (facultatif)';

  @override
  String get order => 'Commande';

  @override
  String orderAlreadyConfirmed(String date) {
    return 'Cette commande a été confirmée le $date.';
  }

  @override
  String get orderAwaitingConfirmation => 'en attente de votre confirmation';

  @override
  String get orderConfirmationQueued =>
      'La confirmation de commande est en attente d\'envoi.';

  @override
  String get orderConfirmedSnack => 'Commande confirmée.';

  @override
  String get orderConfirmedThanks => 'Merci, votre commande est confirmée.';

  @override
  String get orderCreated => 'Commande créée';

  @override
  String get orderSaved => 'Commande enregistrée.';

  @override
  String get orderStatusInPlanning => 'en planification';

  @override
  String get orderStatusInProduction => 'en production';

  @override
  String get orderStatusPartiallyShipped => 'partiellement expédiée';

  @override
  String get orderStatusPlanned => 'planifiée';

  @override
  String get orderStatusReadyForShipping => 'prête à l\'expédition';

  @override
  String get orderStatusShipped => 'expédiée';

  @override
  String get orderStockRelease => 'Libérer';

  @override
  String get orderStockReserve => 'Réserver';

  @override
  String get orderStockReserveHint =>
      'Le stock peut être réservé une fois la commande confirmée par le client.';

  @override
  String orderStockThisLine(String quantity) {
    return '$quantity réservé pour cette ligne';
  }

  @override
  String get orderStockTitle => 'Disponibilité du stock';

  @override
  String get orders => 'Commandes';

  @override
  String get owner => 'Responsable';

  @override
  String get ownerEmpty => 'Personne';

  @override
  String get ownerSet => 'Quelqu\'un';

  @override
  String get p90 => '90 % en dessous de';

  @override
  String get partFreeTextHint =>
      'Choisissez un produit ou saisissez une description';

  @override
  String get partsUsed => 'Pièces utilisées';

  @override
  String get paymentDays => 'Délai de paiement (jours)';

  @override
  String get pdf => 'PDF';

  @override
  String get perDay => 'Par jour';

  @override
  String get perWeek => 'Par semaine';

  @override
  String get personTitle => 'Titre';

  @override
  String get phone => 'Téléphone';

  @override
  String get phoneCall => 'Appel téléphonique';

  @override
  String get phoneDirect => 'Direct';

  @override
  String get phoneHint => 'Avec indicatif, p. ex. +32 475 12 34 56';

  @override
  String get phoneMobile => 'Mobile';

  @override
  String get phoneNumber => 'Numéro de téléphone';

  @override
  String get phoneNumbers => 'Numéros de téléphone';

  @override
  String get phoneOther => 'Autre';

  @override
  String get phoneWork => 'Bureau';

  @override
  String photoBy(String name) {
    return 'par $name';
  }

  @override
  String get photos => 'Photos';

  @override
  String get photosAdded => 'Photos ajoutées';

  @override
  String get placeholdersHelp =>
      'Variables (cliquer pour insérer dans la langue affichée) :';

  @override
  String get portalAccess => 'Accès au portail client';

  @override
  String get portalScope => 'Voit dans le portail';

  @override
  String get portalScopeCustomer => 'Tous les tickets de l\'entreprise';

  @override
  String get portalScopeOwn => 'Uniquement ses tickets';

  @override
  String get portalSignInIntro =>
      'Saisissez votre adresse e-mail. Nous vous envoyons un lien de connexion, sans mot de passe.';

  @override
  String get portalTitle => 'Portail client';

  @override
  String get postalCode => 'Code postal';

  @override
  String get preparedAnswers => 'Réponses types';

  @override
  String get preparedAnswersHelp =>
      'Réponses réutilisables aux questions récurrentes, un texte par langue. Les variables comme «quotation.number» sont complétées pour le ticket ; le texte reste modifiable avant l\'envoi.';

  @override
  String get answerKind => 'Type';

  @override
  String answerKindName(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'reply': 'Réponse',
      'internal_note': 'Note interne',
      'handover': 'Passation',
      'notice': 'Avis',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get answerTeam => 'Équipe';

  @override
  String get answerAllTeams => 'Toutes les équipes';

  @override
  String get answerKeywords => 'Mots-clés (séparés par des virgules)';

  @override
  String get answerKeywordsHelp =>
      'Les tickets dont l\'objet contient un mot-clé verront cette réponse suggérée en premier.';

  @override
  String get answerShortcutHint => 'Tapez /code pour insérer une réponse';

  @override
  String ticketLanguageSource(String source) {
    String _temp0 = intl.Intl.selectLogic(source, {
      'record': 'Tirée du contact ou du client',
      'detected': 'Détectée à partir du message',
      'agent': 'Définie par un agent',
      'other': '$source',
    });
    return '$_temp0';
  }

  @override
  String get ticketLanguage => 'Langue du ticket';

  @override
  String get mailTemplate => 'Modèle (facultatif)';

  @override
  String get mailTemplateNone => 'Rédiger le texte ici';

  @override
  String get ticketLanguageCondition => 'Langue du ticket';

  @override
  String get preview => 'Aperçu';

  @override
  String priceListOf(String date) {
    return 'Tarif du $date';
  }

  @override
  String get priceListValidOn => 'Tarif valable le';

  @override
  String get priceZone => 'Zone de prix';

  @override
  String pricedOnPriceListOf(String date) {
    return 'Chiffrée selon le tarif du $date';
  }

  @override
  String get prices => 'Prix';

  @override
  String pricesCreated(int count, String date) {
    return '$count prix créés, valables à partir du $date';
  }

  @override
  String pricesWillChange(int count) {
    return '$count prix vont changer';
  }

  @override
  String get pricing => 'Tarification';

  @override
  String get pricingIndicative => 'indicatif';

  @override
  String get productIncludedInTurnover =>
      'Inclus dans le chiffre d’affaires ouvrant droit à une remise';

  @override
  String get productTurnoverUnclassified => 'Non classé';

  @override
  String get pricingIndicativeHelp =>
      'Prix indicatif (imprimé comme indicatif ; remises applicables)';

  @override
  String get pricingNet => 'net';

  @override
  String get pricingNetHelp =>
      'Non remisable (ni remise client, ni remise de ligne)';

  @override
  String get pricingOnRequestHelp =>
      'Prix sur demande (saisir le prix dans chaque offre)';

  @override
  String get pricingOnRequest => 'prix sur demande';

  @override
  String get priority => 'Priorité';

  @override
  String priorityChangeLine(String date, String from, String to, String name) {
    return '$date : $from → $to par $name';
  }

  @override
  String get priorityChangedSnack => 'Priorité modifiée.';

  @override
  String get priorityExpedite => 'urgente';

  @override
  String get priorityHigh => 'haute';

  @override
  String get priorityHistory => 'Historique de la priorité';

  @override
  String get priorityLow => 'basse';

  @override
  String get priorityNormal => 'normale';

  @override
  String get priorityRequestHelp =>
      'Notre équipe décide si et comment la priorité est modifiée.';

  @override
  String priorityRequestLine(String name, String priority) {
    return '$name demande la priorité : $priority';
  }

  @override
  String get priorityRequestSent => 'Votre demande a été envoyée.';

  @override
  String get priorityRequests => 'Demandes de priorité du client';

  @override
  String get priorityUrgent => 'urgente';

  @override
  String get probability => 'Probabilité';

  @override
  String get probabilityPercent => 'Probabilité %';

  @override
  String get probabilityShort => 'Prob.';

  @override
  String get product => 'Produit';

  @override
  String productCount(int count) {
    return '$count produits';
  }

  @override
  String get productDescription => 'Produit';

  @override
  String get productFamilies => 'Familles de produits';

  @override
  String get productFamily => 'Famille de produits';

  @override
  String get productRebates => 'Remises produits';

  @override
  String get productTypeConfigurable => 'configurable';

  @override
  String get productTypeManufactured => 'fabriqué';

  @override
  String get productTypePurchased => 'acheté';

  @override
  String get productTypeService => 'service';

  @override
  String get production => 'Production';

  @override
  String productionBomRevision(String revision) {
    return 'Révision de nomenclature $revision';
  }

  @override
  String get productionBuildComponent => 'Fabriquer';

  @override
  String get productionBuildForStock => 'Fabriquer pour le stock';

  @override
  String get productionCancel => 'Annuler l\'ordre de fabrication';

  @override
  String get productionCancelReason => 'Motif de l\'annulation';

  @override
  String get productionChooseSerials => 'Choisir les numéros de série';

  @override
  String get productionComplete => 'Terminer';

  @override
  String get productionCompleted => 'Ordre de fabrication terminé';

  @override
  String get productionComponents => 'Composants';

  @override
  String get productionConsumed => 'Consommé';

  @override
  String get productionDivision => 'Division';

  @override
  String get productionDivisionAdd => 'Ajouter une division';

  @override
  String get productionDivisionEdit => 'Modifier la division';

  @override
  String get productionDivisions => 'Divisions';

  @override
  String get productionExpiry => 'Date de péremption';

  @override
  String get productionExtraFrom => 'Stock supplémentaire pris dans';

  @override
  String get productionLocation => 'Ranger dans';

  @override
  String get productionLot => 'Numéro de lot';

  @override
  String get productionNoDivision => 'pas de division';

  @override
  String get productionNothingToRelease =>
      'Rien à lancer : chaque ligne à fabriquer est couverte par des ordres de fabrication.';

  @override
  String get productionOrderCancelled =>
      'La commande client a été annulée. Annulez cet ordre de fabrication pour libérer ses composants.';

  @override
  String get productionOrdersOfOrder => 'Ordres de fabrication';

  @override
  String get productionOutput => 'Production obtenue';

  @override
  String get productionPlannedReady => 'Prêt prévu';

  @override
  String get productionPromised => 'Promis';

  @override
  String get productionQuantityBuilt => 'Quantité fabriquée';

  @override
  String get productionRelease => 'Lancer en production';

  @override
  String get productionReleased => 'Lancé en production';

  @override
  String get productionRequired => 'Requis';

  @override
  String get productionReserveAgain => 'Réserver à nouveau';

  @override
  String get productionReserved => 'Réservé';

  @override
  String get productionScrap => 'Rebut';

  @override
  String get productionSerials => 'Numéros de série, un par ligne';

  @override
  String productionSerialsNeeded(String count) {
    return 'Choisissez $count numéros de série';
  }

  @override
  String get productionShort => 'stock insuffisant';

  @override
  String get productionStart => 'Démarrer';

  @override
  String get productionStatusCompleted => 'terminé';

  @override
  String get productionStatusInProgress => 'en cours';

  @override
  String get productionStatusReleased => 'lancé';

  @override
  String get productionToRelease => 'À lancer';

  @override
  String get products => 'Produits';

  @override
  String get profileHelp =>
      'Choisissez la langue et la façon dont nous nous adressons à vous dans nos e-mails et ce portail.';

  @override
  String get quantity => 'Quantité';

  @override
  String get question => 'Question';

  @override
  String get questionToSales => 'Question au commercial';

  @override
  String questionToSalesHelp(String salesperson) {
    return '$salesperson reçoit cette question et la pose au client dans sa langue.';
  }

  @override
  String get quotation => 'Offre';

  @override
  String get quotations => 'Offres';

  @override
  String raisedBy(String name) {
    return 'Créé par $name';
  }

  @override
  String get reason => 'Motif';

  @override
  String get reasonRequired => 'Un motif est obligatoire.';

  @override
  String get rebate => 'Remise std';

  @override
  String rebateFor(String target, String percent) {
    return '$target : $percent %';
  }

  @override
  String get rebatePercent => 'Remise %';

  @override
  String get rebateSourceFamily => 'famille';

  @override
  String get rebateSourceGeneral => 'générale';

  @override
  String get rebateSourceProduct => 'produit';

  @override
  String rebatesOf(String customer) {
    return 'Remises · $customer';
  }

  @override
  String get recurrenceMonthList => 'Les mois choisis';

  @override
  String get recurrenceMonths => 'Tous les N mois';

  @override
  String get recurrenceWeeks => 'Toutes les N semaines';

  @override
  String registerProduct(String product) {
    return 'Enregistrer $product';
  }

  @override
  String get registerUnit => 'Enregistrer une unité';

  @override
  String get registered => 'Enregistré';

  @override
  String get rejected => 'Refusée';

  @override
  String get remove => 'Supprimer';

  @override
  String get removeAndScrap => 'Retirer et mettre au rebut';

  @override
  String get removeBackToStock => 'Retirer, retour en stock';

  @override
  String get removeLine => 'Supprimer la ligne';

  @override
  String removedBy(String date, String name) {
    return 'retiré le $date par $name';
  }

  @override
  String get reopenJob => 'Rouvrir';

  @override
  String get repairAnnouncedByTicket =>
      'Le client l\'a annoncée (le produit n\'est pas encore arrivé)';

  @override
  String get repairAnnouncedOk =>
      'Réparation annoncée. Inscrivez le numéro sur le colis et envoyez-nous le produit.';

  @override
  String get repairPhotosHelp =>
      'Des photos du produit et du défaut nous aident beaucoup.';

  @override
  String get repairPortalAnnounced => 'Annoncée, pas encore reçue';

  @override
  String get repairPortalInRepair => 'En réparation';

  @override
  String get repairPortalReady => 'Réparée, prête à l\'expédition';

  @override
  String get repairPortalWaitingCustomer => 'En attente de votre réponse';

  @override
  String get repairStatusAnnounced => 'Annoncée';

  @override
  String get repairStatusCancelled => 'Annulée';

  @override
  String get repairStatusCompleted => 'Terminée';

  @override
  String get repairStatusInProgress => 'En cours';

  @override
  String get repairStatusReceived => 'Reçue';

  @override
  String get repairStatusRouted => 'En file du département';

  @override
  String get repairStatusShipped => 'Renvoyée';

  @override
  String get repairStatusWaitingCustomer => 'En attente du client';

  @override
  String get repairStatusWaitingParts => 'En attente de pièces';

  @override
  String get repairs => 'Réparations';

  @override
  String get replaceSignature => 'Remplacer la signature';

  @override
  String get replyQueued => 'Réponse en file d\'envoi';

  @override
  String get replyToCustomer => 'Répondre au client';

  @override
  String get reportQueued => 'Le rapport va être envoyé';

  @override
  String get reportSend => 'Envoyer le rapport par e-mail';

  @override
  String reportSentTo(String to, String date) {
    return 'Envoyé à $to le $date';
  }

  @override
  String get reportView => 'Voir le rapport (PDF)';

  @override
  String repricingFailed(String error) {
    return 'Les prix du jour n\'ont pas pu être calculés : $error';
  }

  @override
  String get requestDismissedSnack => 'Demande rejetée.';

  @override
  String get requestLessUrgent => 'Moins urgent';

  @override
  String get requestMoreUrgent => 'Plus urgent (urgente)';

  @override
  String get requestPriorityChange => 'Demander un changement de priorité';

  @override
  String get requestStatusApplied => 'appliquée';

  @override
  String get requestStatusDismissed => 'rejetée';

  @override
  String get requestStatusOpen => 'ouverte';

  @override
  String get required => 'Obligatoire';

  @override
  String get resolutionHours => 'Résolution sous (heures)';

  @override
  String get resolutionMinutes => 'Résolution (min)';

  @override
  String get resolutionTime => 'Résolution';

  @override
  String get responseTimes => 'Délais de réponse et de résolution';

  @override
  String get responseHours => 'Réponse sous (heures)';

  @override
  String get retry => 'Réessayer';

  @override
  String get revisionActivated => 'Révision activée';

  @override
  String revisionItem(int revision, String status, int lines) {
    return 'Révision $revision · $status · $lines lignes';
  }

  @override
  String get revisionNotes => 'Notes de révision';

  @override
  String revisionNumber(int revision) {
    return 'Révision $revision';
  }

  @override
  String revisionPriceLists(String agreed, String current) {
    return 'Prix convenus : tarif du $agreed. Prix actuels : tarif du $current.';
  }

  @override
  String revisionViewNotice(int revision, int current) {
    return 'Vous consultez la révision $revision (lecture seule). La révision actuelle est la $current.';
  }

  @override
  String get revisions => 'Révisions';

  @override
  String get roleInvoicing => 'Facturation';

  @override
  String get roleManagement => 'Direction';

  @override
  String get roleOther => 'Autre';

  @override
  String get rolePurchasing => 'Achats';

  @override
  String get roleQuality => 'Qualité';

  @override
  String get roleSalesContact => 'Contact commercial';

  @override
  String get roleTechnical => 'Technicien';

  @override
  String get roles => 'Rôles';

  @override
  String get roundTo => 'Arrondir à';

  @override
  String get routeNote => 'Remarque pour le département';

  @override
  String get routeRepair => 'Transmettre à un département';

  @override
  String get ruleActions => 'Actions';

  @override
  String get ruleConditions => 'Conditions (toutes doivent correspondre)';

  @override
  String get ruleConditionsHelp =>
      'Choisissez autant de valeurs que souhaité par ligne ; un ticket doit en avoir une. Les lignes vides sont ignorées.';

  @override
  String get ruleNameRequired => 'Une règle doit avoir un nom.';

  @override
  String get ruleResultAfterStop => 'ignorée (arrêt)';

  @override
  String get ruleResultInactive => 'désactivée';

  @override
  String get ruleResultMatched => 's\'applique';

  @override
  String get ruleResultNoMatch => 'ne correspond pas';

  @override
  String get ruleResultOtherTrigger => 'autre événement';

  @override
  String get ruleTrigger => 'Quand';

  @override
  String get ruleTriggerCreated => 'Un ticket est créé';

  @override
  String get ruleTriggerCustomerReplied => 'Le client répond';

  @override
  String get ruleTriggerUpdated => 'Un ticket est modifié par un agent';

  @override
  String get ruleTriggerLinked => 'Un ticket est lié';

  @override
  String get ruleLinkRelations => 'Relation de lien';

  @override
  String get ruleLinkChild => 'A un enfant dans le lot';

  @override
  String get ruleLinkParent => 'Fait partie d\'un lot';

  @override
  String get ruleLinkRelated => 'Ticket associé';

  @override
  String get ruleLinkDuplicateOf => 'Doublon de';

  @override
  String get ruleLinkDuplicatedBy => 'A un doublon';

  @override
  String get salesperson => 'Commercial';

  @override
  String get save => 'Enregistrer';

  @override
  String get saveChanges => 'Enregistrer les modifications';

  @override
  String get saveDraft => 'Enregistrer le brouillon';

  @override
  String get saved => 'Enregistré';

  @override
  String savedNumber(String number) {
    return '$number enregistré';
  }

  @override
  String get scheduledEnd => 'Fin';

  @override
  String get scheduledStart => 'Début';

  @override
  String get scrapPercent => 'Rebut %';

  @override
  String get search => 'Rechercher';

  @override
  String get send => 'Envoyer';

  @override
  String get sendBackToTriage => 'Renvoyer au tri';

  @override
  String get sendLoginLink => 'Envoyer le lien de connexion';

  @override
  String get sendOrderConfirmation => 'Envoyer la confirmation de commande';

  @override
  String get sendOrderConfirmationHelp =>
      'La confirmation de commande est envoyée au client par e-mail en PDF. La révision ne pourra plus être modifiée ensuite.';

  @override
  String get senderDomain => 'Domaine de l\'expéditeur';

  @override
  String get serial => 'n° de série';

  @override
  String get serialBuiltIn => 'intégré';

  @override
  String get serialDelivered => 'livré';

  @override
  String get serialInStock => 'en stock';

  @override
  String get serialInstalled => 'installé';

  @override
  String get serialNumber => 'Numéro de série';

  @override
  String get serialNumbers => 'Numéros de série';

  @override
  String get serialNumbersHelp =>
      'Chaque unité reçoit son propre numéro de série et historique';

  @override
  String get serialScrapped => 'mis au rebut';

  @override
  String get server => 'Serveur';

  @override
  String get serviceReport => 'Rapport d\'intervention';

  @override
  String get setWarranty => 'Définir la garantie';

  @override
  String get showInactive => 'Afficher les inactifs';

  @override
  String signedByOn(String name, String date) {
    return 'Signé par $name le $date';
  }

  @override
  String get signerName => 'Nom du signataire';

  @override
  String get signHere => 'Signez ici';

  @override
  String get signIn => 'Se connecter';

  @override
  String get signOut => 'Se déconnecter';

  @override
  String signedInAs(String name) {
    return 'Connecté en tant que $name';
  }

  @override
  String get signingIn => 'Connexion…';

  @override
  String get singleProduct => 'Produit unique';

  @override
  String get siteAddress => 'Où aller';

  @override
  String get siteName => 'Nom du site';

  @override
  String skippedWithoutPrice(int count) {
    return '$count combinaisons produit/zone n\'ont pas de prix et sont ignorées';
  }

  @override
  String get sla => 'SLA';

  @override
  String get slaAndSatisfaction => 'SLA et satisfaction';

  @override
  String get slaAtRisk => 'À risque';

  @override
  String get slaBreached => 'Dépassé';

  @override
  String get slaCompliance => 'Respect du SLA';

  @override
  String slaComplianceDetail(int breached, int total) {
    return '$breached sur $total dépassés';
  }

  @override
  String slaDue(String date) {
    return 'Échéance $date';
  }

  @override
  String get slaFilterAny => 'Tout état SLA';

  @override
  String get slaFirstResponse => 'Première réponse';

  @override
  String slaLeft(String time) {
    return 'encore $time';
  }

  @override
  String get slaMet => 'Respecté';

  @override
  String get slaNone => 'Pas de SLA';

  @override
  String get slaOnTime => 'Dans les temps';

  @override
  String slaOverdue(String time) {
    return '$time de retard';
  }

  @override
  String get slaPaused => 'Chrono arrêté : en attente du client';

  @override
  String get slaPolicies => 'Niveaux de service (SLA)';

  @override
  String get slaPoliciesHelp =>
      'Temps écoulé réel, les heures ouvrables ne sont pas prises en compte. Le chrono s\'arrête tant qu\'un ticket attend le client.';

  @override
  String get slaResolution => 'Résolution';

  @override
  String get splitAction => 'Scinder';

  @override
  String splitFiles(int count) {
    return '$count fichier(s)';
  }

  @override
  String get splitHelp =>
      'Choisissez les messages qui passent dans un nouveau ticket du même client. Leurs fichiers suivent. Irréversible (les tickets peuvent être refusionnés).';

  @override
  String get splitKeepOne => 'Au moins un message doit rester dans ce ticket.';

  @override
  String get splitSubjectOptional => 'Sujet du nouveau ticket (facultatif)';

  @override
  String get splitTicket => 'Scinder le ticket…';

  @override
  String get stage => 'Étape';

  @override
  String get stageLead => 'prospect';

  @override
  String get stageLost => 'perdue';

  @override
  String get stageNegotiation => 'négociation';

  @override
  String get stageProposal => 'proposition';

  @override
  String get stageQualified => 'qualifiée';

  @override
  String get stageWon => 'gagnée';

  @override
  String get startDate => 'Date de début';

  @override
  String get startJob => 'Démarrer';

  @override
  String get startWork => 'Commencer le travail';

  @override
  String get status => 'Statut';

  @override
  String get statusAccepted => 'acceptée';

  @override
  String get statusAfterwards => 'Statut ensuite';

  @override
  String get statusDraft => 'brouillon';

  @override
  String get statusRejected => 'refusée';

  @override
  String get statusSent => 'envoyée';

  @override
  String get statusSuperseded => 'remplacée';

  @override
  String get stopOnMatch => 'Arrêter après cette règle';

  @override
  String get stopOnMatchHelp =>
      'Si elle s\'applique, les règles suivantes sont ignorées.';

  @override
  String get stockAdjust => 'Corriger';

  @override
  String get stockAdjustReason => 'Pourquoi corriger le stock ?';

  @override
  String get stockAdjustRequired =>
      'Choisissez un emplacement, saisissez une quantité et un motif.';

  @override
  String get stockAllWarehouses => 'Tous les entrepôts';

  @override
  String get stockAssignedTo => 'Attribué à';

  @override
  String get stockAvailable => 'Disponible';

  @override
  String get stockBarcode => 'Code-barres';

  @override
  String get stockBelowReorder => 'Sous le seuil de réappro.';

  @override
  String get stockChangeBy => 'Modifier de (+/−)';

  @override
  String get stockCounts => 'Inventaires';

  @override
  String stockQuarantinedQty(String quantity) {
    return '$quantity en quarantaine ou bloqué';
  }

  @override
  String stockExpiredQty(String quantity) {
    return '$quantity périmé(s)';
  }

  @override
  String get stockExpiry => 'Date de péremption';

  @override
  String get stockFrom => 'De';

  @override
  String get stockInVans => 'Dans les camionnettes';

  @override
  String get stockInvalidNumbers =>
      'Le coût, les seuils et le délai doivent être des nombres.';

  @override
  String get stockIssue => 'Sortir';

  @override
  String get stockKindVan => 'Camionnette de service';

  @override
  String get stockKindWarehouse => 'Entrepôt';

  @override
  String get stockLeadTime => 'Délai (jours)';

  @override
  String get stockLocation => 'Emplacement';

  @override
  String get stockLocations => 'Stock par emplacement';

  @override
  String get stockLot => 'Lot';

  @override
  String get stockLotNumber => 'Numéro de lot';

  @override
  String get stockLotTrackingHelp => 'Lots / batchs';

  @override
  String get stockMoves => 'Mouvements';

  @override
  String get stockNewLocation => 'Nouvel emplacement';

  @override
  String get stockNewLot => 'Nouveau lot';

  @override
  String get stockNewQuantity => 'Nouvelle quantité';

  @override
  String get stockNewVan => 'Nouvelle camionnette de service';

  @override
  String get stockNewWarehouse => 'Nouvel entrepôt';

  @override
  String get stockNoMoves => 'Aucun mouvement';

  @override
  String get stockNoLocationsHint =>
      'Aucun emplacement pour l\'instant. Un administrateur crée un entrepôt et un emplacement sous Stock > Entrepôts.';

  @override
  String get stockNoWarehouses =>
      'Aucun entrepôt. Un administrateur les crée ici.';

  @override
  String get stockNote => 'Remarque';

  @override
  String get stockNothingInStock => 'Rien en stock';

  @override
  String get stockOnHand => 'En stock';

  @override
  String get stockOnlyInStock => 'Seulement en stock';

  @override
  String get stockProductQuantityRequired =>
      'Choisissez un produit et saisissez une quantité.';

  @override
  String get stockReasonConsumption => 'Consommation';

  @override
  String get stockReasonCorrection => 'Correction';

  @override
  String get stockReasonCount => 'Inventaire';

  @override
  String get stockReasonManualReceipt => 'Réception manuelle';

  @override
  String get stockReasonProductionOutput => 'Production terminée';

  @override
  String get stockReasonPurchaseReceipt => 'Réception d\'achat';

  @override
  String get stockReasonRepairUse => 'Utilisé en réparation';

  @override
  String get stockReasonReturn => 'Retour client';

  @override
  String get stockReasonReversal => 'Annulation';

  @override
  String get stockReasonScrap => 'Rebut';

  @override
  String get stockReasonShipment => 'Expédition';

  @override
  String get stockReasonVanReplenishment => 'Réapprovisionnement camionnette';

  @override
  String get stockReceive => 'Réceptionner';

  @override
  String get stockReorderMax => 'Stock maximum';

  @override
  String get stockReorderMin => 'Stock minimum';

  @override
  String get stockReservations => 'Réservé pour des commandes';

  @override
  String get stockReserved => 'Réservé';

  @override
  String get stockReverse => 'Annuler';

  @override
  String get stockReverseAnyway => 'Annuler quand même';

  @override
  String get stockReverseTitle => 'Annuler ce mouvement';

  @override
  String get stockReversed => 'annulé';

  @override
  String stockShortBy(String quantity) {
    return 'Manque $quantity';
  }

  @override
  String get stockStandardCost => 'Coût standard';

  @override
  String get stockStateAvailable => 'En stock';

  @override
  String get stockStateNotStocked => 'Non stocké';

  @override
  String get stockStatePartial => 'En stock partiellement';

  @override
  String get stockStateReserved => 'Réservé';

  @override
  String get stockStateShort => 'Pas en stock';

  @override
  String get stockTitle => 'Stock';

  @override
  String get stockTo => 'Vers';

  @override
  String get stockTrackingLot => 'lot';

  @override
  String get stockTransfer => 'Transférer';

  @override
  String get stockWarehouse => 'Entrepôt';

  @override
  String get stockWarehouses => 'Entrepôts';

  @override
  String get street => 'Rue';

  @override
  String get streetAddress => 'Rue et numéro';

  @override
  String structureRevision(int revision) {
    return 'Structure (révision $revision)';
  }

  @override
  String get subassembly => 'sous-ensemble';

  @override
  String get subject => 'Objet';

  @override
  String get subjectContains => 'Le sujet contient';

  @override
  String get subjectOptional => 'Objet (facultatif)';

  @override
  String suggested(String value) {
    return 'Suggestion : $value';
  }

  @override
  String get tag => 'Étiquette';

  @override
  String get suspendContract => 'Suspendre';

  @override
  String get tags => 'Étiquettes';

  @override
  String get takePhoto => 'Prendre une photo';

  @override
  String get tasks => 'Tâches';

  @override
  String tasksProgress(String done, String total) {
    return '$done sur $total terminées';
  }

  @override
  String get team => 'Équipe';

  @override
  String get teamLead => 'Responsable';

  @override
  String get teamMembers => 'Membres';

  @override
  String get teamName => 'Nom de l\'équipe';

  @override
  String get teams => 'Équipes';

  @override
  String get technicians => 'Techniciens';

  @override
  String get text => 'Texte';

  @override
  String get ticket => 'Ticket';

  @override
  String get ticketClosed => 'Clôturé';

  @override
  String get ticketDetails => 'Détails du ticket';

  @override
  String get ticketInProgress => 'En cours de traitement';

  @override
  String get ticketMerged => 'Tickets fusionnés';

  @override
  String get ticketOpened => 'Ticket créé';

  @override
  String ticketSplit(String number) {
    return 'Ticket $number créé';
  }

  @override
  String get ticketStatusClosed => 'clôturé';

  @override
  String get ticketStatusNew => 'nouveau';

  @override
  String get ticketStatusOpen => 'ouvert';

  @override
  String get ticketStatusPendingCustomer => 'en attente du client';

  @override
  String get ticketStatusPendingInternal => 'en attente d\'un collègue';

  @override
  String get ticketVolume => 'Tickets créés et clôturés';

  @override
  String get ticketWaitingForYou => 'En attente de votre réponse';

  @override
  String get tickets => 'Tickets';

  @override
  String get timeLogged => 'Temps enregistré';

  @override
  String get timeNote => 'Note';

  @override
  String timeTotal(String total, String billable) {
    return 'Total $total, facturable $billable';
  }

  @override
  String timeTotals(String work, String travel) {
    return 'Travail $work · Déplacement $travel';
  }

  @override
  String get timeTracking => 'Suivi du temps';

  @override
  String get timeZone => 'Fuseau horaire';

  @override
  String get title => 'Titre';

  @override
  String get titleCustomerValueRequired =>
      'Le titre, le client et une valeur valide sont obligatoires.';

  @override
  String get titleMr => 'M.';

  @override
  String get titleMs => 'Mme';

  @override
  String get titleNone => 'Non précisé';

  @override
  String get to => 'À';

  @override
  String get topCategories => 'Principales catégories';

  @override
  String get topTags => 'Principales étiquettes';

  @override
  String get total => 'Total';

  @override
  String productsTotalChange(String from, String to, String difference) {
    return 'Produits hors livraison et TVA : $from → $to ($difference)';
  }

  @override
  String get totalExclVat => 'Total HTVA';

  @override
  String get totalInclVat => 'Total TVAC';

  @override
  String get totalsToBuyOrMake => 'Totaux à acheter ou fabriquer';

  @override
  String get tracking => 'Traçabilité';

  @override
  String get twoLetters => '2 lettres';

  @override
  String get type => 'Type';

  @override
  String get unassigned => 'Non attribués';

  @override
  String get unchanged => 'Inchangé';

  @override
  String get unit => 'Unité';

  @override
  String get unitPrice => 'Prix unitaire';

  @override
  String get unitPriceExclVat => 'Prix unitaire (HTVA)';

  @override
  String get unknownCaller => 'Appelant inconnu';

  @override
  String get until => 'Jusqu\'au';

  @override
  String get upcomingVisits => 'Visites à venir';

  @override
  String get updateToCurrentPrices => 'Mettre à jour aux prix actuels';

  @override
  String get updated => 'Mis à jour';

  @override
  String get uploadingFile => 'Envoi…';

  @override
  String get uploadingPhotos => 'Envoi…';

  @override
  String get useAnotherPriceListDate => 'Utiliser une autre date de tarif';

  @override
  String get validFrom => 'Valable à partir du';

  @override
  String validFromDate(String date) {
    return 'Valable à partir du $date';
  }

  @override
  String validUntil(String date) {
    return 'valable jusqu\'au $date';
  }

  @override
  String get value => 'Valeur';

  @override
  String get vat => 'TVA';

  @override
  String get vatNumber => 'Numéro de TVA';

  @override
  String vatOn(String rate, String base) {
    return 'TVA $rate % sur $base';
  }

  @override
  String get vatPercent => 'TVA %';

  @override
  String get viaPortal => 'Via le portail client';

  @override
  String get visitTemplates => 'Visites';

  @override
  String get visitTitleRequired => 'Chaque visite doit avoir un titre';

  @override
  String get warranty => 'Garantie';

  @override
  String get warrantyExpired => 'Garantie expirée';

  @override
  String get warrantyIn => 'Sous garantie';

  @override
  String get warrantyOut => 'Hors garantie';

  @override
  String get warrantyUnknown => 'Inconnue';

  @override
  String get weekdayFriday => 'Vendredi';

  @override
  String get weekdayMonday => 'Lundi';

  @override
  String get weekdaySaturday => 'Samedi';

  @override
  String get weekdaySunday => 'Dimanche';

  @override
  String get weekdayThursday => 'Jeudi';

  @override
  String get weekdayTuesday => 'Mardi';

  @override
  String get weekdayWednesday => 'Mercredi';

  @override
  String warrantyUntilDate(String date) {
    return 'jusqu\'au $date';
  }

  @override
  String get warrantyUntilLabel => 'Garantie jusqu\'au';

  @override
  String weighted(String amount) {
    return 'pondéré $amount';
  }

  @override
  String get whatWasAsked => 'Quelle est la demande ?';

  @override
  String get whoIsCalling => 'Qui appelle ?';

  @override
  String get won => 'Gagnée';

  @override
  String get workFrom => 'De';

  @override
  String get workKindTravel => 'Déplacement';

  @override
  String get workKindWork => 'Travail';

  @override
  String get workLogs => 'Temps enregistré';

  @override
  String get workUntil => 'À';

  @override
  String writeIn(String language) {
    return 'Rédiger en $language';
  }

  @override
  String get yes => 'Oui';

  @override
  String get yourMessage => 'Votre message';

  @override
  String get yourReference => 'Votre référence (RMA ou commande)';

  @override
  String get zone => 'Zone';

  @override
  String zoneAndRebate(String zone, String percent) {
    return 'Zone $zone · remise générale $percent %';
  }

  @override
  String get zonesNoneAll => 'Zones (aucune sélection = toutes)';

  @override
  String get kbTitle => 'Base de connaissances';

  @override
  String get kbNewArticle => 'Nouvel article';

  @override
  String get kbSearchHint => 'Rechercher des articles';

  @override
  String get kbAllCategories => 'Toutes les catégories';

  @override
  String get kbAllStatuses => 'Tous les statuts';

  @override
  String get kbAllAudiences => 'Tous les publics';

  @override
  String get kbManageCategories => 'Catégories';

  @override
  String get kbStatusPublished => 'Publié';

  @override
  String get kbStatusArchived => 'Archivé';

  @override
  String get kbAudience => 'Public';

  @override
  String get kbAudienceInternal => 'Interne (personnel uniquement)';

  @override
  String get kbAudiencePortal => 'Portail client';

  @override
  String get kbAudiencePublic => 'Public';

  @override
  String get kbArticleTitle => 'Titre';

  @override
  String get kbSummary => 'Résumé';

  @override
  String get kbBody => 'Texte (Markdown)';

  @override
  String get kbPreview => 'Aperçu';

  @override
  String get kbWriteTab => 'Rédiger';

  @override
  String get kbMarkdownHelp =>
      'Utilisez # pour les titres, **gras**, *italique*, - pour les listes, [texte](https://…) pour les liens et ![description](image:ID) pour les images.';

  @override
  String get kbTagsLabel => 'Étiquettes (séparées par des virgules)';

  @override
  String get kbRelated => 'Articles liés';

  @override
  String get kbAddRelated => 'Ajouter un article lié';

  @override
  String get kbImages => 'Images';

  @override
  String get kbUploadImage => 'Téléverser une image';

  @override
  String get kbInsertImage => 'Insérer dans le texte';

  @override
  String get kbPublish => 'Publier';

  @override
  String get kbUnpublish => 'Dépublier';

  @override
  String get kbArchive => 'Archiver';

  @override
  String get kbHistory => 'Historique des versions';

  @override
  String kbVersionLine(int version, String name, String date) {
    return 'Version $version · $name · $date';
  }

  @override
  String get kbRestore => 'Restaurer cette version';

  @override
  String kbRestoredFrom(int version) {
    return 'restaurée depuis la version $version';
  }

  @override
  String kbFeedback(int yes, int no) {
    return '$yes l\'ont trouvé utile, $no non';
  }

  @override
  String kbViews(int count) {
    return '$count vues';
  }

  @override
  String get kbNoArticles => 'Aucun article trouvé.';

  @override
  String kbAppLanguage(String language) {
    return '$language (langue de l’application)';
  }

  @override
  String get kbNoCategory => 'Aucune catégorie';

  @override
  String get kbMainCategory => 'Catégorie principale';

  @override
  String get kbSortOrder => 'Ordre';

  @override
  String get kbNewCategory => 'Nouvelle catégorie';

  @override
  String get kbCategoryNames => 'Nom par langue';

  @override
  String get kbDelete => 'Supprimer';

  @override
  String get kbSuggestedArticles => 'Articles suggérés';

  @override
  String get kbNoSuggestions => 'Aucun article correspondant.';

  @override
  String get kbInsertText => 'Insérer le texte';

  @override
  String get kbInsertLink => 'Insérer le lien';

  @override
  String get kbInsertArticle => 'Insérer un article';

  @override
  String get kbNoPortalLink =>
      'Cet article est interne : seul son texte peut être inséré.';

  @override
  String get kbHelp => 'Aide';

  @override
  String get kbHelpHeading => 'Comment pouvons-nous vous aider ?';

  @override
  String get kbHelpSearch => 'Rechercher dans les articles d\'aide';

  @override
  String get kbHelpEmpty =>
      'Aucun article trouvé. Vous pouvez ouvrir un ticket.';

  @override
  String get kbWasHelpful => 'Cet article vous a-t-il aidé ?';

  @override
  String get kbYes => 'Oui';

  @override
  String get kbNo => 'Non';

  @override
  String get kbThanks => 'Merci pour votre retour.';

  @override
  String get kbStillNeedHelp => 'Besoin d\'aide ? Ouvrez un ticket.';

  @override
  String get kbRelatedReading => 'Articles liés';

  @override
  String get kbDeflectionTitle =>
      'Ces articles répondent peut-être déjà à votre question';

  @override
  String kbShownIn(String language) {
    return 'Non disponible dans votre langue ; affiché en $language.';
  }

  @override
  String kbUpdatedOn(String date) {
    return 'Mis à jour le $date';
  }

  @override
  String offlineWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count modifications en attente de synchronisation',
      one: '1 modification en attente de synchronisation',
    );
    return '$_temp0';
  }

  @override
  String offlineFailedCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count demandent votre attention',
      one: '1 demande votre attention',
    );
    return '$_temp0';
  }

  @override
  String get offlineQueueTitle => 'Modifications en attente de synchronisation';

  @override
  String get offlineSyncNow => 'Synchroniser maintenant';

  @override
  String get offlineRetry => 'Réessayer';

  @override
  String get offlineDiscard => 'Abandonner';

  @override
  String get offlineDiscardQuestion =>
      'Abandonner cette modification ? Elle ne sera pas envoyée au serveur.';

  @override
  String get offlineAllSynced => 'Tout est synchronisé.';

  @override
  String offlineAttempts(int count) {
    return 'Tentatives : $count';
  }

  @override
  String offlineLastError(String message) {
    return 'Dernière erreur : $message';
  }

  @override
  String get offlineRejected =>
      'Le serveur a refusé cette modification. L\'intervention a peut-être été réaffectée, annulée ou modifiée entre-temps.';

  @override
  String offlineDataFrom(String time) {
    return 'Hors ligne : données du $time';
  }

  @override
  String get offlinePendingSync => 'En attente de synchronisation';

  @override
  String get offlineQueuedMessage =>
      'Pas de connexion : enregistré sur cet appareil, il sera envoyé dès le retour en ligne.';

  @override
  String offlinePhotosWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count photos en attente d\'envoi',
      one: '1 photo en attente d\'envoi',
    );
    return '$_temp0';
  }

  @override
  String get offlineTooLarge =>
      'Trop volumineux pour être conservé hors ligne. Connectez-vous pour l\'envoyer.';

  @override
  String get offlineReload => 'Recharger';

  @override
  String get offlineOpStart => 'Démarrer l\'intervention';

  @override
  String get offlineOpTaskDone => 'Tâche cochée';

  @override
  String get offlineOpTaskUndone => 'Tâche décochée';

  @override
  String get offlineOpTaskAdd => 'Nouvelle tâche';

  @override
  String get offlineOpWorkLog => 'Saisie de temps';

  @override
  String get offlineOpPart => 'Pièce utilisée';

  @override
  String get offlineOpComplete => 'Terminer l\'intervention';

  @override
  String get offlineOpDecline => 'Le client refuse de signer';

  @override
  String get offlineOpSignature => 'Signature du client';

  @override
  String get offlineOpPhoto => 'Photo';

  @override
  String get collabEscalate => 'Escalader';

  @override
  String get collabEscalateTitle => 'Escalader le ticket';

  @override
  String get collabDelegate => 'Transmettre';

  @override
  String get collabDelegateTitle => 'Transmettre le ticket';

  @override
  String get collabEscalateTo => 'Escalader vers';

  @override
  String get collabNoTarget => 'Responsables de l\'équipe du ticket';

  @override
  String get collabPerson => 'Collègue';

  @override
  String get collabTeam => 'Équipe';

  @override
  String get collabHandOverTo => 'Nouveau responsable';

  @override
  String get collabReasonRequired => 'Motif (obligatoire)';

  @override
  String get collabRaisePriority => 'Augmenter la priorité d\'un niveau';

  @override
  String get collabCommentOptional =>
      'Commentaire pour le nouveau responsable (facultatif)';

  @override
  String get collabInternalHint => 'Interne : jamais envoyé au client.';

  @override
  String get collabEscalated => 'Ticket escaladé';

  @override
  String get collabHandedOver => 'Ticket transmis';

  @override
  String get collabEscalatedBadge => 'Escaladé';

  @override
  String collabEscalatedBy(String name) {
    return 'Escaladé par $name';
  }

  @override
  String get collabWatch => 'Suivre';

  @override
  String get collabUnwatch => 'Ne plus suivre';

  @override
  String get collabWatchers => 'Abonnés';

  @override
  String get collabNoWatchers => 'Personne ne suit ce ticket';

  @override
  String get collabAddWatcher => 'Ajouter un abonné';

  @override
  String get collabActivity => 'Activité';

  @override
  String get collabNoActivity => 'Aucune activité';

  @override
  String collabSeenBy(String readers) {
    return 'Vu par $readers';
  }

  @override
  String get collabFilterUnread => 'Non lus';

  @override
  String get collabFilterWatching => 'Suivis';

  @override
  String get collabFilterEscalated => 'Escaladés';

  @override
  String get collabUnreadTooltip => 'Non lu';

  @override
  String collabReplying(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names sont en train de répondre',
      one: '$names est en train de répondre',
    );
    return '$_temp0 — coordonnez-vous avant d\'envoyer';
  }

  @override
  String collabViewing(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names consultent ce ticket',
      one: '$names consulte ce ticket',
    );
    return '$_temp0';
  }

  @override
  String collabConfirmSend(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names sont en train de répondre à ce ticket.',
      one: '$names est en train de répondre à ce ticket.',
    );
    return '$_temp0 Envoyer quand même ?';
  }

  @override
  String get collabSendAnyway => 'Envoyer quand même';

  @override
  String get collabSystem => 'Système';

  @override
  String collabEventCreated(String actor) {
    return '$actor a créé le ticket';
  }

  @override
  String collabEventAssignedOwner(String actor, String owner) {
    return '$actor a attribué le ticket à $owner';
  }

  @override
  String collabEventOwnerCleared(String actor) {
    return '$actor a retiré le responsable';
  }

  @override
  String collabEventTeam(String actor, String team) {
    return '$actor a déplacé le ticket vers l\'équipe $team';
  }

  @override
  String collabEventTeamCleared(String actor) {
    return '$actor a retiré l\'équipe';
  }

  @override
  String collabEventDelegated(String actor, String owner) {
    return '$actor a transmis le ticket à $owner';
  }

  @override
  String collabEventEscalated(String actor) {
    return '$actor a escaladé le ticket';
  }

  @override
  String collabEventStatus(String actor, String before, String after) {
    return '$actor a changé le statut de $before à $after';
  }

  @override
  String collabEventPriority(String actor, String before, String after) {
    return '$actor a changé la priorité de $before à $after';
  }

  @override
  String collabEventMergedInto(String actor, String number) {
    return '$actor a fusionné ce ticket dans $number';
  }

  @override
  String collabEventMergedFrom(String actor, String number) {
    return '$actor a fusionné $number dans ce ticket';
  }

  @override
  String collabEventTagAdded(String actor, String tag) {
    return '$actor a ajouté l\'étiquette $tag';
  }

  @override
  String collabEventTagRemoved(String actor, String tag) {
    return '$actor a retiré l\'étiquette $tag';
  }

  @override
  String collabMsgCustomer(String actor) {
    return '$actor (client) a écrit';
  }

  @override
  String collabMsgReply(String actor) {
    return '$actor a répondu au client';
  }

  @override
  String collabMsgNote(String actor) {
    return '$actor a ajouté une note interne';
  }

  @override
  String collabMsgCall(String actor) {
    return '$actor a enregistré un appel';
  }

  @override
  String get planningTitle => 'Planification';

  @override
  String get planningDay => 'Jour';

  @override
  String get planningWeek => 'Semaine';

  @override
  String get planningToday => 'Aujourd\'hui';

  @override
  String get planningPrevious => 'Précédent';

  @override
  String get planningNext => 'Suivant';

  @override
  String get planningBacklog => 'À planifier';

  @override
  String get planningBacklogEmpty => 'Plus rien à planifier.';

  @override
  String get planningSkillFilter => 'Compétence';

  @override
  String get planningAllSkills => 'Toutes les compétences';

  @override
  String get planningNoTechnicians =>
      'Aucun technicien à afficher. Donnez le rôle de technicien aux utilisateurs.';

  @override
  String get planningPlan => 'Planifier';

  @override
  String planningScheduleJob(String number) {
    return 'Planifier $number';
  }

  @override
  String get planningSuggestions => 'Suggestions';

  @override
  String get planningShowSuggestions => 'Afficher les suggestions';

  @override
  String get planningNoSuggestions =>
      'Aucun créneau libre dans les deux prochaines semaines.';

  @override
  String planningMissingSkills(int count) {
    return '$count compétence(s) manquante(s)';
  }

  @override
  String get planningRequiredSkills => 'Compétences requises';

  @override
  String get planningChecking => 'Vérification…';

  @override
  String get planningNoConflicts => 'Aucun conflit.';

  @override
  String get planningConfirmTitle => 'Planifier malgré les conflits ?';

  @override
  String get planningConfirmBody =>
      'Cette planification comporte des erreurs :';

  @override
  String get planningScheduleAnyway => 'Planifier quand même';

  @override
  String get planningScheduled => 'Mission planifiée.';

  @override
  String planningConflictDoubleBooked(String name) {
    return '$name a une autre mission à ce moment (trajet compris).';
  }

  @override
  String planningConflictOutsideHours(String name) {
    return '$name est en dehors des heures de travail.';
  }

  @override
  String planningConflictOnAbsence(String name) {
    return '$name est absent(e).';
  }

  @override
  String planningConflictMissingSkill(String name, String skill) {
    return '$name n\'a pas la compétence $skill.';
  }

  @override
  String get planningConflictCrossesDays => 'La mission dépasse minuit.';

  @override
  String get planningAbsenceVacation => 'Congé';

  @override
  String get planningAbsenceSick => 'Maladie';

  @override
  String get planningAbsenceTraining => 'Formation';

  @override
  String get planningAbsenceOther => 'Autre absence';

  @override
  String get planningAgendaEmpty => 'Rien de prévu.';

  @override
  String get planningSettingsTitle => 'Paramètres de planification';

  @override
  String get planningAbsences => 'Absences';

  @override
  String get planningHours => 'Heures de travail';

  @override
  String get planningSkills => 'Compétences';

  @override
  String get planningGeneral => 'Général';

  @override
  String get planningAddAbsence => 'Ajouter une absence';

  @override
  String get planningNoAbsences => 'Aucune absence enregistrée.';

  @override
  String get planningTechnician => 'Technicien';

  @override
  String get planningKind => 'Type';

  @override
  String get planningDefaultHours => 'Par défaut de l\'entreprise';

  @override
  String get planningUsesDefault =>
      'Pas d\'heures propres : l\'horaire par défaut de l\'entreprise s\'applique.';

  @override
  String get planningAddBlock => 'Ajouter une plage';

  @override
  String get planningAddSkill => 'Ajouter une compétence';

  @override
  String get planningTechnicianSkills => 'Compétences par technicien';

  @override
  String planningSkillLevel(int n) {
    return 'Niveau $n';
  }

  @override
  String get planningTravelBuffer => 'Temps de trajet entre missions (minutes)';

  @override
  String get planningTravelBufferHelp =>
      'Réservé entre deux missions d\'un technicien le même jour.';

  @override
  String get planningDefaultJobMinutes =>
      'Durée par défaut d\'une mission (minutes)';

  @override
  String get planningTimezone => 'Fuseau horaire';

  @override
  String get adminTitle => 'Administration';

  @override
  String get adminUsers => 'Utilisateurs';

  @override
  String get adminModules => 'Modules';

  @override
  String get newUser => 'Nouvel utilisateur';

  @override
  String get editUser => 'Modifier l\'utilisateur';

  @override
  String get userDisabledModules => 'Modules désactivés';

  @override
  String get userNotSignedIn => 'Pas encore connecté';

  @override
  String get userResendInvitation => 'Renvoyer l\'invitation';

  @override
  String get userInvitationSent => 'Invitation envoyée';

  @override
  String get userCreated => 'Utilisateur ajouté';

  @override
  String get userFilterAll => 'Tous les membres';

  @override
  String get userFilterActive => 'Membres actifs';

  @override
  String get userFilterInactive => 'Membres désactivés';

  @override
  String get userActiveHelp =>
      'Un membre désactivé ne peut plus se connecter à cette société.';

  @override
  String get userCannotDeactivateSelf =>
      'Vous ne pouvez pas vous désactiver vous-même.';

  @override
  String get userCannotDropOwnAdmin =>
      'Vous ne pouvez pas retirer votre propre rôle d\'administrateur.';

  @override
  String userRolePermissions(int count) {
    return '$count droits';
  }

  @override
  String get userModulesHelp =>
      'Désactivez des modules pour cette personne. Les modules désactivés par la société ne peuvent pas être réactivés ici.';

  @override
  String get userModuleCompanyOff => 'Désactivé pour toute la société';

  @override
  String moduleRequires(String modules) {
    return 'Nécessite $modules';
  }

  @override
  String get modulesIntro =>
      'Désactivez les modules que cette société n\'utilise pas. Ils disparaissent pour les utilisateurs et le serveur refuse leurs requêtes.';

  @override
  String get modulesSaved => 'Modules enregistrés';

  @override
  String moduleAlsoRequires(String modules) {
    return 'Nécessite aussi $modules';
  }

  @override
  String moduleAlsoSwitchedOff(String modules) {
    return 'Désactive aussi : $modules';
  }

  @override
  String moduleAlsoSwitchedOn(String modules) {
    return 'Active aussi : $modules';
  }

  @override
  String moduleExpand(String module) {
    return 'Développer $module';
  }

  @override
  String moduleCollapse(String module) {
    return 'Réduire $module';
  }

  @override
  String get moduleOn => 'Activé';

  @override
  String get moduleOff => 'Désactivé';

  @override
  String moduleLevel(int level) {
    return 'Niveau $level';
  }

  @override
  String get userRoleAdmin => 'Administrateur';

  @override
  String get userRoleSalesManager => 'Responsable commercial';

  @override
  String get userRoleSales => 'Ventes';

  @override
  String get userRoleSupport => 'Support';

  @override
  String get userRoleProduction => 'Production';

  @override
  String get userRoleWarehouse => 'Entrepôt';

  @override
  String get userRoleProductManager => 'Gestionnaire de produits';

  @override
  String get userRoleWorkshop => 'Atelier';

  @override
  String get userRoleTechnician => 'Technicien';

  @override
  String get userRoleDispatcher => 'Planificateur';

  @override
  String get userRoleLogistics => 'Logistique';

  @override
  String get userRoleViewer => 'Lecteur';

  @override
  String get moduleCustomers => 'Clients';

  @override
  String get moduleProducts => 'Produits';

  @override
  String get moduleSales => 'Ventes';

  @override
  String get moduleEngineering => 'Ingénierie';

  @override
  String get moduleInventory => 'Stock';

  @override
  String get moduleHelpdesk => 'Helpdesk';

  @override
  String get moduleKb => 'Base de connaissances';

  @override
  String get moduleRepairs => 'Réparations';

  @override
  String get moduleField => 'Service sur site';

  @override
  String get purpose => 'Destination';

  @override
  String get purposeInstallation => 'Installation';

  @override
  String get purposeStock => 'Stock';

  @override
  String get deliveryCountry => 'Pays de livraison';

  @override
  String deliveryCountryDefault(String country) {
    return 'Par défaut : $country';
  }

  @override
  String get deliveryCountryInvalid =>
      'Saisissez un code pays de deux lettres, par exemple BE.';

  @override
  String get shippingNotRequired => 'non requis';

  @override
  String get shippingPending => 'en attente';

  @override
  String get shippingQuoted => 'chiffré';

  @override
  String get shippingRequested => 'demandé';

  @override
  String get shippingPendingBanner =>
      'En attente d\'un devis de transport de la logistique. Le devis ne peut être envoyé qu\'une fois le coût saisi.';

  @override
  String get shippingQuotedBanner =>
      'Le coût de transport est chiffré et figure sur le devis comme ligne de transport.';

  @override
  String get shippingLineNote => 'Ajouté par la logistique';

  @override
  String get sendAnyway => 'Envoyer quand même';

  @override
  String sendAnywayHelp(String message) {
    return '$message\n\nEn tant que logistique, vous pouvez envoyer le devis sans le coût de transport. L\'envoyer quand même ?';
  }

  @override
  String get shippingRequests => 'Demandes de transport';

  @override
  String get shippingQueue => 'Ouverts et demandés';

  @override
  String get markAsRequested => 'Marquer comme demandé';

  @override
  String get enterQuote => 'Saisir le prix';

  @override
  String get carrier => 'Transporteur';

  @override
  String get amount => 'Montant';

  @override
  String get currency => 'Devise';

  @override
  String get quotedAmount => 'Montant chiffré';

  @override
  String get requestedAt => 'Demandé le';

  @override
  String get amountRequired => 'Saisissez un montant valide.';

  @override
  String get carrierRequired => 'Saisissez le transporteur.';

  @override
  String get packagingCategory => 'Catégorie d\'emballage';

  @override
  String get packagingCategories => 'Catégories d\'emballage';

  @override
  String get newPackagingCategory => 'Nouvelle catégorie d\'emballage';

  @override
  String get requiresShippingQuote => 'Nécessite un devis de transport';

  @override
  String get lengthMm => 'Longueur (mm)';

  @override
  String get widthMm => 'Largeur (mm)';

  @override
  String get heightMm => 'Hauteur (mm)';

  @override
  String get weightG => 'Poids (g)';

  @override
  String get dimensions => 'Dimensions';

  @override
  String dimensionsValue(int length, int width, int height) {
    return '$length x $width x $height mm';
  }

  @override
  String get weight => 'Poids';

  @override
  String weightValue(int grams) {
    return '$grams g';
  }

  @override
  String get positiveWholeNumbers =>
      'Les dimensions et le poids doivent être des entiers positifs, ou vides.';

  @override
  String get powerTab => 'Alimentation';

  @override
  String get powerNotElectrical =>
      'Aucune alimentation n\'est indiquée : ce n\'est pas un produit électrique et il n\'est jamais comparé à un réseau.';

  @override
  String get powerAddSupply => 'Ajouter une alimentation';

  @override
  String get currentType => 'Type de courant';

  @override
  String get currentAc => 'CA';

  @override
  String get currentDc => 'CC';

  @override
  String get voltageV => 'Tension (V)';

  @override
  String get phases => 'Phases';

  @override
  String get frequencyHz => 'Fréquence (Hz)';

  @override
  String get frequencyBoth => '50 et 60 Hz';

  @override
  String get tolerancePct => 'Tolérance (%)';

  @override
  String get powerVoltageInvalid =>
      'Saisissez la tension sous forme d\'entier positif.';

  @override
  String get powerToleranceInvalid =>
      'La tolérance doit être un entier de 0 à 50.';

  @override
  String get powerSupplyDuplicate => 'La même alimentation figure deux fois.';

  @override
  String get powerCheckTitle => 'Contrôle de compatibilité réseau';

  @override
  String get powerCheckHelp =>
      'Compare les alimentations enregistrées aux réseaux électriques d\'un pays.';

  @override
  String get powerGrid => 'Réseau électrique';

  @override
  String get powerAnyGrid => 'N\'importe quel réseau du pays';

  @override
  String get powerCheck => 'Vérifier';

  @override
  String powerResultCompatible(String country) {
    return 'Compatible avec le réseau électrique de $country.';
  }

  @override
  String powerResultIncompatible(
    String country,
    String supported,
    String available,
  ) {
    return 'Ne convient pas au réseau de $country. Pris en charge : $supported. Disponible sur place : $available.';
  }

  @override
  String get powerResultExternal =>
      'Fonctionne uniquement en courant continu et nécessite une alimentation externe ; il n\'est pas comparé au réseau.';

  @override
  String get powerResultNotApplicable =>
      'Produit non électrique ; rien à vérifier.';

  @override
  String powerResultUnknown(String country) {
    return 'Aucune donnée de réseau pour $country : la compatibilité ne peut pas être vérifiée.';
  }

  @override
  String get powerStatusCompatible => 'Compatible';

  @override
  String get powerStatusIncompatible => 'Incompatible';

  @override
  String get powerStatusExternal => 'Alimentation externe nécessaire';

  @override
  String get powerStatusNotApplicable => 'Sans objet';

  @override
  String get powerStatusUnknown => 'Réseau inconnu';

  @override
  String get relatedTab => 'Associés';

  @override
  String get relationRules => 'Règles';

  @override
  String get relationSuggestions => 'Suggestions';

  @override
  String get relationNoRules => 'Aucune règle ne s\'applique à ce produit.';

  @override
  String get relationNoSuggestions => 'Pas encore de suggestions.';

  @override
  String get relationKindCompatible => 'Compatible';

  @override
  String get relationKindIncompatible => 'Incompatible';

  @override
  String get relationKindSuggested => 'Suggéré';

  @override
  String get relationAddRule => 'Ajouter une règle';

  @override
  String get relationEdit => 'Modifier la relation';

  @override
  String get relationsTitle => 'Relations entre produits';

  @override
  String get newRelation => 'Nouvelle relation';

  @override
  String get relationKindLabel => 'Type';

  @override
  String get relationSideA => 'Premier côté';

  @override
  String get relationSideB => 'Second côté';

  @override
  String get relationBidirectional => 'S\'applique dans les deux sens';

  @override
  String get relationStrength => 'Force (1-100)';

  @override
  String get relationStrengthHelp =>
      'Utilisée uniquement par les règles de suggestion.';

  @override
  String get relationNeedSides =>
      'Choisissez un produit ou une famille de chaque côté.';

  @override
  String get relationStrengthInvalid =>
      'La force doit être un entier de 1 à 100.';

  @override
  String get relationsEmpty => 'Aucune relation.';

  @override
  String relationFamilyValue(String code) {
    return 'Famille $code';
  }

  @override
  String get suggestionReasonRule => 'Règle';

  @override
  String get suggestionReasonOften => 'Souvent achetés ensemble';

  @override
  String suggestionStrength(int n) {
    return 'Force $n';
  }

  @override
  String suggestionConfidence(int pct) {
    return 'Confiance $pct %';
  }

  @override
  String suggestionBecause(String code) {
    return 'En raison de $code';
  }

  @override
  String get powerGridsTitle => 'Réseaux électriques';

  @override
  String get newPowerGrid => 'Nouveau réseau électrique';

  @override
  String get powerGridInvalid =>
      'Saisissez un code pays à deux lettres, une tension, 1 ou 3 phases et 50 ou 60 Hz.';

  @override
  String get warningKindPowerGrid => 'Réseau électrique';

  @override
  String get warningKindIncompatible => 'Produits incompatibles';

  @override
  String hintsPowerIncompatible(String code) {
    return '$code ne convient pas au réseau électrique du lieu de livraison.';
  }

  @override
  String hintsSupported(String value) {
    return 'Pris en charge : $value';
  }

  @override
  String hintsAvailable(String value) {
    return 'Disponible : $value';
  }

  @override
  String hintsPowerExternal(String code) {
    return '$code fonctionne en courant continu et nécessite une alimentation externe.';
  }

  @override
  String hintsPowerUnknown(String country, String code) {
    return 'Pas de données de réseau pour $country : $code n\'a pas pu être vérifié. Ajoutez le réseau du pays sous Réseaux électriques dans la page Produits.';
  }

  @override
  String hintsIncompatibleProducts(String a, String b) {
    return '$a et $b ne sont pas compatibles.';
  }

  @override
  String get suggestionsTitle => 'Ajouts suggérés';

  @override
  String get hintsTitle => 'Avertissements et suggestions';

  @override
  String revisionShippingExisting(String amount) {
    return 'Frais de livraison existants : $amount';
  }

  @override
  String get revisionShippingReset =>
      'Avec les prix actuels, ces frais de livraison seront réinitialisés. Un nouveau devis de livraison de la logistique est nécessaire avant de pouvoir envoyer le devis révisé.';

  @override
  String revisionShippingKept(String amount) {
    return 'Avec les prix convenus, la livraison chiffrée est reprise dans le devis révisé (frais actuels : $amount).';
  }

  @override
  String get packagesReceiving => 'Réception des marchandises';

  @override
  String get packagesIntake => 'Réception réparations';

  @override
  String get registerParcel => 'Enregistrer le colis';

  @override
  String get registeredParcels => 'Colis enregistrés';

  @override
  String get noParcels => 'Aucun colis.';

  @override
  String get sender => 'Expéditeur';

  @override
  String get trackingNumber => 'Numéro de suivi';

  @override
  String get parcelCount => 'Nombre de colis';

  @override
  String get packageCondition => 'État du carton';

  @override
  String get conditionIntact => 'Intact';

  @override
  String get conditionDamaged => 'Endommagé';

  @override
  String get conditionOpened => 'Ouvert';

  @override
  String get conditionWet => 'Mouillé';

  @override
  String get conditionNote => 'Remarque sur l\'état';

  @override
  String get removePhoto => 'Retirer la photo';

  @override
  String parcelRegistered(String number) {
    return 'Colis $number enregistré';
  }

  @override
  String get pkgStatusRegistered => 'Enregistré';

  @override
  String get pkgStatusOpened => 'Ouvert';

  @override
  String get pkgStatusLinked => 'Associé à une réparation';

  @override
  String get pkgStatusClosed => 'Clôturé';

  @override
  String get packageKindRepair => 'Réparation';

  @override
  String get packageKindOther => 'Autre (pas de réparation)';

  @override
  String get packageKindReturn => 'Retour à l\'expéditeur';

  @override
  String get toOpen => 'À ouvrir';

  @override
  String get toProcess => 'À traiter';

  @override
  String get toRoute => 'À orienter';

  @override
  String get nothingHere => 'Rien à faire ici.';

  @override
  String get openParcel => 'Ouvrir le colis';

  @override
  String get parcelContents => 'Que contient le colis ?';

  @override
  String get closeParcel => 'Clôturer le colis';

  @override
  String get noteRequired => 'Une remarque est obligatoire.';

  @override
  String get linkToRepair => 'Associer à une réparation';

  @override
  String get repairSuggestions => 'Réparations suggérées';

  @override
  String get noSuggestions => 'Aucune réparation annoncée ne correspond.';

  @override
  String suggestedCustomer(String name) {
    return 'Client suggéré : $name';
  }

  @override
  String suggestionScore(String score) {
    return 'Score $score';
  }

  @override
  String get reasonSerial => 'Même numéro de série';

  @override
  String get reasonCustomer => 'Même client';

  @override
  String get reasonReference => 'Même référence';

  @override
  String get reasonTicket => 'Même ticket';

  @override
  String get reasonProduct => 'Produit similaire';

  @override
  String get reasonRecent => 'Annoncé récemment';

  @override
  String get confirmLinkTitle => 'Confirmer l\'association';

  @override
  String confirmLinkBody(String parcel, String repair) {
    return 'Le colis $parcel contient la réparation $repair. Une réparation annoncée sera marquée comme reçue.';
  }

  @override
  String get customerMismatchWarning =>
      'Le client du colis n\'est pas celui de la réparation.';

  @override
  String get confirmCustomerMismatch =>
      'Oui, il a été envoyé par une autre personne (p. ex. un collègue)';

  @override
  String get confirmLink => 'Confirmer et associer';

  @override
  String get linkConflict =>
      'La réparation a changé entre-temps. La liste a été actualisée ; vérifiez et réessayez.';

  @override
  String get createNewRepair => 'Créer une nouvelle réparation';

  @override
  String get parcelsSection => 'Colis';

  @override
  String get noParcelsLinked => 'Aucun colis associé.';

  @override
  String get unlinkParcel => 'Dissocier le colis';

  @override
  String get parcelsToLink => 'Colis en attente de cette réparation';

  @override
  String get linkParcel => 'Associer le colis';

  @override
  String get parcelLinked => 'Colis associé';

  @override
  String get parcelUnlinked => 'Colis dissocié';

  @override
  String get customerUnknown => 'Client inconnu';

  @override
  String get findingsSection => 'Constatations';

  @override
  String get findingsLabel => 'Ce qui a été constaté';

  @override
  String get diagnosisLabel => 'Diagnostic';

  @override
  String get saveFindings => 'Enregistrer les constatations';

  @override
  String get warrantySection => 'Garantie';

  @override
  String get warrantyVoid => 'Annulée (mauvais usage)';

  @override
  String get warrantyAutomatic => 'Résultat automatique';

  @override
  String warrantyComparedWith(String date) {
    return 'Comparé à la date d\'arrivée $date';
  }

  @override
  String get warrantyProvisional =>
      'Pas encore reçu : comparé à aujourd\'hui, donc provisoire.';

  @override
  String serialUnitLabel(String unit) {
    return 'Unité sérialisée : $unit';
  }

  @override
  String get noSerialUnit => 'Aucune unité sérialisée liée';

  @override
  String get linkSerialUnit => 'Lier une unité sérialisée';

  @override
  String get unlinkSerialUnit => 'Délier l\'unité sérialisée';

  @override
  String get serialUnitSeveral =>
      'Plusieurs unités sérialisées correspondent. Choisissez la bonne.';

  @override
  String get serialUnitNoResults => 'Aucune unité sérialisée trouvée';

  @override
  String get recheckWarranty => 'Revérifier la garantie';

  @override
  String get markWarrantyVoid => 'Annuler la garantie (mauvais usage)';

  @override
  String get removeWarrantyOverride => 'Supprimer la dérogation';

  @override
  String get warrantyVoidTitle => 'Annuler la garantie';

  @override
  String get warrantyRemoveTitle => 'Supprimer la dérogation « annulée »';

  @override
  String get warrantyReasonLabel => 'Motif (obligatoire)';

  @override
  String warrantyOverriddenBy(String name, String date, String reason) {
    return 'Annulée par $name le $date : $reason';
  }

  @override
  String get eventFindings => 'Constatations mises à jour';

  @override
  String get eventSerialUnit => 'Unité sérialisée';

  @override
  String get eventWarrantyAuto => 'Garantie automatique';

  @override
  String get eventWarrantyManual => 'Garantie définie à la main';

  @override
  String get eventWarrantyVoid => 'Garantie annulée';

  @override
  String get eventWarrantyVoidRemoved => 'Dérogation de garantie supprimée';

  @override
  String get csvMenu => 'Import et export';

  @override
  String get csvImport => 'Importer depuis un fichier';

  @override
  String get csvImportWizard => 'Importer…';

  @override
  String get csvImportWizardHint =>
      'Tout fichier : vous associez ses colonnes aux champs';

  @override
  String get csvReimport => 'Réimporter un fichier exporté…';

  @override
  String get csvReimportHint =>
      'Uniquement un fichier exporté d\'ici, colonnes inchangées';

  @override
  String get csvHeaderMismatch =>
      'Les colonnes de ce fichier ne sont pas celles d\'un fichier exporté d\'ici.';

  @override
  String csvUnknownColumns(String columns) {
    return 'Colonnes inconnues : $columns.';
  }

  @override
  String get csvUseWizard =>
      'Pour associer vos propres colonnes aux champs, utilisez l\'import avec association des colonnes.';

  @override
  String get csvAskWizard =>
      'Pour associer vos propres colonnes, demandez à un administrateur d\'utiliser Administration → Import.';

  @override
  String get csvOpenWizard => 'Ouvrir l\'import avec association des colonnes';

  @override
  String csvExported(String name) {
    return '$name enregistré';
  }

  @override
  String csvExportFailed(String error) {
    return 'Échec de l\'export : $error';
  }

  @override
  String csvImportTitle(String entity) {
    return 'Import : $entity';
  }

  @override
  String get csvImportHelp =>
      'Choisissez un fichier CSV, Excel (XLSX) ou OpenDocument (ODS). Les lignes sont rapprochées par code : un code existant est mis à jour, un nouveau code est créé. Les colonnes absentes du fichier restent inchangées et rien n\'est jamais supprimé. Tout ou rien : si une ligne contient une erreur, rien n\'est importé. CSV : séparateur point-virgule ou virgule, UTF-8. Tableurs : la première feuille est lue ; pour une autre feuille ou des colonnes nommées autrement, utilisez Administration, Import.';

  @override
  String get csvChooseFile => 'Choisir un fichier';

  @override
  String get csvChooseOther => 'Choisir un autre fichier';

  @override
  String get csvChecking => 'Vérification du fichier...';

  @override
  String get csvImporting => 'Import en cours...';

  @override
  String get csvPreview => 'Aperçu : rien n\'a encore été importé';

  @override
  String get csvDone => 'Import terminé';

  @override
  String get csvToCreate => 'À créer';

  @override
  String get csvToUpdate => 'À mettre à jour';

  @override
  String get csvUnchanged => 'Inchangés';

  @override
  String get csvCreated => 'Créés';

  @override
  String get csvUpdated => 'Mis à jour';

  @override
  String get csvImportAction => 'Importer';

  @override
  String get csvEmptyFile => 'Le fichier est vide.';

  @override
  String get csvReadFailed => 'Le fichier n\'a pas pu être lu.';

  @override
  String csvErrorsFound(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problèmes trouvés',
      one: '1 problème trouvé',
    );
    return '$_temp0. Rien n\'a été importé.';
  }

  @override
  String csvErrorRow(int row) {
    return 'Ligne $row';
  }

  @override
  String csvErrorRowColumn(int row, String column) {
    return 'Ligne $row, colonne $column';
  }

  @override
  String csvAndMore(int count) {
    return 'et $count de plus';
  }

  @override
  String profileTooltip(String name) {
    return 'Profil : $name';
  }

  @override
  String get tabTicket => 'Ticket';

  @override
  String get tabQuotation => 'Devis';

  @override
  String get tabNewQuotation => 'Nouveau devis';

  @override
  String get tabOrder => 'Commande';

  @override
  String get tabRepair => 'Réparation';

  @override
  String get tabJob => 'Intervention';

  @override
  String get tabProduct => 'Produit';

  @override
  String get tabOpportunity => 'Opportunité';

  @override
  String get tabStock => 'Stock';

  @override
  String get tabArticle => 'Article';

  @override
  String get tabContract => 'Contrat';

  @override
  String get tabCount => 'Inventaire';

  @override
  String get workspaceOverview => 'Aperçu';

  @override
  String get openTabs => 'Onglets ouverts';

  @override
  String get closeTab => 'Fermer l’onglet';

  @override
  String get openInNewTab => 'Ouvrir dans un nouvel onglet';

  @override
  String get unsavedChangesTitle => 'Modifications non enregistrées';

  @override
  String get unsavedChangesBody =>
      'Cet onglet contient des modifications non enregistrées. Le fermer et les abandonner ?';

  @override
  String get discardChanges => 'Abandonner les modifications';

  @override
  String get remarkProduction => 'Remarque de production';

  @override
  String get remarkProductionHelp => 'Interne, jamais montrée au client';

  @override
  String get remarkCustomer => 'Remarque pour le client';

  @override
  String get remarkCustomerHelp =>
      'Imprimée sur l\'offre et la confirmation de commande';

  @override
  String get remarkHistory => 'Remarques précédentes';

  @override
  String get remarkHistoryThisCustomer => 'Ce client';

  @override
  String get remarkHistoryThisLanguage => 'Cette langue';

  @override
  String get remarkHistoryAll => 'Toutes';

  @override
  String get remarkHistoryEmpty =>
      'Aucune remarque précédente pour ce produit.';

  @override
  String remarkHistoryUsed(int count, String quotation) {
    return 'Utilisée $count fois, dernière sur $quotation';
  }

  @override
  String get defaultProductionRemark => 'Remarque de production par défaut';

  @override
  String get optionsTab => 'Options';

  @override
  String get optionsIntro =>
      'Produits proposés avec celui-ci sur une offre. Une option obligatoire est ajoutée automatiquement.';

  @override
  String get optionsNone => 'Ce produit n\'a pas d\'options.';

  @override
  String get optionAdd => 'Ajouter une option';

  @override
  String get optionRequired => 'Obligatoire';

  @override
  String get optionQuantity => 'Quantité par unité';

  @override
  String get optionRemove => 'Retirer l\'option';

  @override
  String get optionsSaved => 'Options enregistrées.';

  @override
  String get optionsInvalidQuantity =>
      'Saisissez une quantité supérieure à 0 pour chaque option.';

  @override
  String optionsChooseTitle(String product) {
    return 'Options pour $product';
  }

  @override
  String get optionsChooseHelp =>
      'Les options obligatoires sont ajoutées automatiquement. Cochez les options facultatives à ajouter.';

  @override
  String get optionsAddSelected => 'Ajouter';

  @override
  String get optionsSkip => 'Sans options facultatives';

  @override
  String get optionLine => 'Option de la ligne au-dessus';

  @override
  String get configurator => 'Configurateur';

  @override
  String get configurators => 'Configurateurs';

  @override
  String get configure => 'Configurer';

  @override
  String get newConfiguration => 'Nouvelle configuration';

  @override
  String get savedConfigurations => 'Configurations enregistrées';

  @override
  String cfgAddRow(String item) {
    return 'Ajouter : $item';
  }

  @override
  String cfgAddRowToGroup(String group) {
    return 'Ajouter une ligne à $group';
  }

  @override
  String get cfgCalculated => 'Calculé';

  @override
  String get cfgChangeCustomer => 'Autre client';

  @override
  String get cfgCreateQuotation => 'Créer l\'offre';

  @override
  String get cfgUpdateQuotation => 'Mettre l\'offre à jour';

  @override
  String get cfgDeleteConfirm =>
      'Supprimer cette configuration ? Les offres créées à partir d\'elle restent.';

  @override
  String get cfgDeleteRow => 'Supprimer la ligne';

  @override
  String get cfgDuplicateRow => 'Dupliquer la ligne';

  @override
  String get cfgDiscard => 'Abandonner';

  @override
  String get cfgDiscardChanges =>
      'Abandonner les modifications non enregistrées ?';

  @override
  String cfgEach(String value) {
    return 'Pour chaque : $value';
  }

  @override
  String get cfgErrors => 'Erreurs';

  @override
  String get cfgWarnings => 'Avertissements';

  @override
  String get cfgInfo => 'Information';

  @override
  String cfgEvalFailed(String message) {
    return 'Recalcul impossible : $message';
  }

  @override
  String get cfgInput => 'Saisie';

  @override
  String get cfgIssues => 'Remarques';

  @override
  String get cfgSolutions => 'Solutions';

  @override
  String get cfgRecommended => 'recommandée';

  @override
  String get cfgSolutionNotApplicable => 'Ne convient pas à ces données.';

  @override
  String cfgSolutionErrors(int count) {
    return '$count erreur(s) dans cette solution.';
  }

  @override
  String cfgSolutionLines(int count) {
    return '$count ligne(s)';
  }

  @override
  String get cfgLines => 'Lignes';

  @override
  String get cfgWhy => 'Pourquoi ?';

  @override
  String get cfgInvalidNumber => 'Nombre non valide';

  @override
  String get cfgNewerRevision =>
      'Une révision plus récente de ce configurateur est disponible.';

  @override
  String get cfgUpgrade => 'Mettre à niveau';

  @override
  String get cfgNoConfigurations => 'Aucune configuration enregistrée.';

  @override
  String get cfgNoModels => 'Aucun configurateur n\'est encore actif.';

  @override
  String get cfgNoCustomer => 'Pas de client';

  @override
  String get cfgNoIssues => 'Aucune remarque.';

  @override
  String get cfgNoLines => 'La configuration ne produit encore aucune ligne.';

  @override
  String get cfgNotInCatalogue => 'Absent du catalogue produits';

  @override
  String get cfgPinned => 'Votre valeur (fixée)';

  @override
  String get cfgPricesNeedCustomer =>
      'Choisissez un client pour voir les prix.';

  @override
  String get cfgQuoteBlocked =>
      'Corrigez les erreurs avant de créer une offre.';

  @override
  String get cfgQuoteNeedsCustomer =>
      'Choisissez un client avant de créer une offre.';

  @override
  String cfgQuoteCreated(String number) {
    return 'Offre $number créée.';
  }

  @override
  String cfgQuoteUpdated(String number) {
    return 'Offre $number mise à jour.';
  }

  @override
  String cfgQuoteRevised(String number) {
    return 'Offre $number : une nouvelle révision a été créée.';
  }

  @override
  String cfgResetToCalculated(String value) {
    return 'Revenir au calcul ($value)';
  }

  @override
  String cfgStale(String value) {
    return 'Le calcul donne maintenant $value';
  }

  @override
  String cfgRevision(int revision) {
    return 'révision $revision';
  }

  @override
  String cfgRule(String rule) {
    return 'Règle : $rule';
  }

  @override
  String get cfgSaved => 'Enregistré.';

  @override
  String get cfgSelectLine =>
      'Sélectionnez une ligne pour voir d\'où elle vient.';

  @override
  String get cfgSetForAll => 'Définir pour toutes les lignes…';

  @override
  String cfgSetForAllTitle(String column) {
    return '$column pour toutes les lignes';
  }

  @override
  String get cfgStart => 'Commencer';

  @override
  String get cfgUnsaved => 'Modifications non enregistrées';

  @override
  String cfgNewerRevisionAvailable(int revision) {
    return 'révision $revision disponible';
  }

  @override
  String get cfgbActivate => 'Activer';

  @override
  String get cfgbActivateConfirm =>
      'Activer ce brouillon ? La vente l\'utilisera pour les nouvelles configurations ; la révision active devient obsolète.';

  @override
  String get cfgbActivated => 'Activé.';

  @override
  String cfgbActivatedOn(String date) {
    return 'activé le $date';
  }

  @override
  String get cfgbActivateModel => 'Rendre disponible';

  @override
  String cfgbActivateRefused(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problèmes',
      one: '1 problème',
    );
    return 'Non activé : $_temp0 à résoudre.';
  }

  @override
  String cfgbActiveRevision(int revision) {
    return 'active : révision $revision';
  }

  @override
  String get cfgbAddChild => 'Ajouter une ligne d\'option';

  @override
  String get cfgbAddColumn => 'Ajouter une colonne';

  @override
  String get cfgbAddComputed => 'Ajouter une valeur calculée';

  @override
  String get cfgbAddField => 'Ajouter un champ';

  @override
  String get cfgbAddItemTable => 'Ajouter une table d\'éléments';

  @override
  String get cfgbAddOption => 'Ajouter une option';

  @override
  String get cfgbAddRow => 'Ajouter une ligne';

  @override
  String get cfgbAddRule => 'Ajouter une règle de sortie';

  @override
  String get cfgbSolutions => 'Solutions alternatives';

  @override
  String get cfgbSolutionsHelp =>
      'Chaque solution est une évaluation complète des mêmes données. Les formules les distinguent par le nom solution, par exemple solution == \'premium\' dans la condition d\'une règle de sortie. Parmi les solutions applicables, celles sans erreur passent en premier, puis le score le plus élevé, puis les solutions sans score ; en cas d\'égalité, la première de la liste l\'emporte. L\'utilisateur peut en choisir une autre.';

  @override
  String get cfgbSolutionId => 'Id';

  @override
  String get cfgbSolutionWhenHelp =>
      'Si la solution peut être proposée avec ces données. Vide : toujours.';

  @override
  String get cfgbSolutionScore => 'Score';

  @override
  String get cfgbSolutionScoreHelp =>
      'Un nombre ; plus il est élevé, mieux c\'est. Vide : classée après toutes les solutions ayant un score.';

  @override
  String get cfgbAddSolution => 'Ajouter une solution';

  @override
  String get cfgbAddSection => 'Ajouter une section';

  @override
  String get cfgbAddTable => 'Ajouter une table';

  @override
  String get cfgbAddValidation => 'Ajouter un contrôle';

  @override
  String get cfgbApply => 'Appliquer';

  @override
  String cfgbChildRuleTitle(String id) {
    return 'Ligne d\'option $id';
  }

  @override
  String get cfgbCode => 'Code produit (formule)';

  @override
  String get cfgbCodeExpr => 'Formule';

  @override
  String get cfgbCodeHelp => 'p. ex. \'BELT-M\' ou motor_code';

  @override
  String get cfgbCodeTemplate => 'Code produit (modèle)';

  @override
  String get cfgbCodeTemplateHelp =>
      'Texte avec des formules entre accolades, p. ex. DRV- puis motor_size entre accolades';

  @override
  String get cfgbColumn => 'Colonne';

  @override
  String get cfgbColumnName => 'Colonne';

  @override
  String get cfgbCommentTemplate => 'Commentaire (modèle)';

  @override
  String cfgbComputedOf(String scope) {
    return 'Valeurs calculées : $scope';
  }

  @override
  String cfgbComputedTitle(String name) {
    return 'Valeur calculée $name';
  }

  @override
  String get cfgbConditions => 'Conditions';

  @override
  String get cfgbCreate => 'Créer';

  @override
  String get cfgbCsvExport => 'Exporter en CSV';

  @override
  String get cfgbCsvImport => 'Importer un CSV';

  @override
  String cfgbCsvImported(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count lignes importées.',
      one: '1 ligne importée.',
    );
    return '$_temp0';
  }

  @override
  String get cfgbCsvProblems => 'Le fichier CSV n\'a pas été importé';

  @override
  String get cfgbDeactivateModel => 'Retirer';

  @override
  String get cfgbDefault => 'Valeur par défaut';

  @override
  String get cfgbDefaultExpr => 'Valeur par défaut (formule)';

  @override
  String get cfgbDefaultExprHelp => 'Au lieu d\'une valeur fixe';

  @override
  String get cfgbDescriptionTemplate => 'Description (modèle)';

  @override
  String get cfgbDesignTitle => 'Concevoir les configurateurs';

  @override
  String get cfgbDimCurrent => 'Courant';

  @override
  String get cfgbDimension => 'Grandeur';

  @override
  String get cfgbDimLength => 'Longueur';

  @override
  String get cfgbDimMass => 'Masse';

  @override
  String get cfgbDimPower => 'Puissance';

  @override
  String get cfgbDimSpeed => 'Vitesse';

  @override
  String get cfgbDimVoltage => 'Tension';

  @override
  String get cfgbDiscard => 'Abandonner';

  @override
  String get cfgbDisplayUnits => 'Unités d\'affichage :';

  @override
  String cfgbDraftRevision(int revision) {
    return 'brouillon : révision $revision';
  }

  @override
  String get cfgbEditDraft => 'Modifier le brouillon';

  @override
  String get cfgbEnabledIf => 'Actif si';

  @override
  String cfgbExported(String name) {
    return '$name enregistré.';
  }

  @override
  String get cfgbExportJson => 'Exporter en JSON';

  @override
  String get cfgbExpr => 'Formule';

  @override
  String get cfgbFamily => 'Famille de produits (code)';

  @override
  String cfgbFieldsOf(String scope) {
    return 'Champs : $scope';
  }

  @override
  String cfgbFieldTitle(String name) {
    return 'Champ $name';
  }

  @override
  String get cfgbForEach => 'Pour chaque';

  @override
  String get cfgbForEachHelp =>
      'Une liste : une ligne par élément, avec each et each_index';

  @override
  String cfgbFormulaType(String type) {
    return 'Résultat : $type';
  }

  @override
  String get cfgbGroupField => 'Grouper par champ';

  @override
  String get cfgbGroupHelp =>
      'Un groupe est une section de lignes (p. ex. un hall) : un par valeur du champ de regroupement d\'une table d\'éléments. Un champ de groupe portant le nom d\'un champ du projet le remplace dans le groupe.';

  @override
  String get cfgbGroupLabel => 'Nom d\'un groupe';

  @override
  String get cfgbHelp => 'Texte d\'aide';

  @override
  String get cfgbId => 'Id';

  @override
  String get cfgbImported =>
      'Importé dans l\'éditeur ; enregistrez pour le conserver.';

  @override
  String cfgbImportFailed(String message) {
    return 'Non importé : $message';
  }

  @override
  String get cfgbImportJson => 'Importer un JSON';

  @override
  String get cfgbImportNotExport =>
      'Ce fichier n\'est pas un export de configurateur.';

  @override
  String cfgbImportReplace(String name) {
    return 'Remplacer toute la définition de ce brouillon par $name ?';
  }

  @override
  String get cfgbInactive => 'non disponible pour la vente';

  @override
  String get cfgbItemLabel => 'Libellé d\'élément (modèle)';

  @override
  String get cfgbItemLabelHelp =>
      'Nomme une ligne dans les commentaires et messages ; formules entre accolades, p. ex. group_name et index';

  @override
  String get cfgbItemTable => 'Table d\'éléments';

  @override
  String get cfgbKeys => 'Colonnes clés :';

  @override
  String get cfgbKindExact => 'Exacte';

  @override
  String get cfgbKindRange => 'Plage';

  @override
  String get cfgbLabel => 'Libellé';

  @override
  String get cfgbLayout => 'Mise en page';

  @override
  String get cfgbLayoutSections => 'Sections du formulaire';

  @override
  String get cfgbLayoutSectionsHelp =>
      'Les champs désignent une section dans leur mise en page ; le formulaire les affiche sous son titre.';

  @override
  String get cfgbMax => 'Maximum';

  @override
  String get cfgbMaxLength => 'Longueur maximale';

  @override
  String get cfgbMaxRows => 'Lignes maximum';

  @override
  String get cfgbMergeIdentical => 'Fusionner les lignes identiques';

  @override
  String get cfgbMergeIdenticalHelp =>
      'Les lignes de même code n\'en font qu\'une ; le commentaire liste les éléments';

  @override
  String get cfgbMessage => 'Message (modèle)';

  @override
  String get cfgbMin => 'Minimum';

  @override
  String get cfgbMinRows => 'Lignes minimum';

  @override
  String get cfgbMoveDown => 'Descendre';

  @override
  String get cfgbMoveUp => 'Monter';

  @override
  String get cfgbNewDraft => 'Nouveau brouillon depuis la révision active';

  @override
  String get cfgbNewDraftFromThis => 'Nouveau brouillon depuis cette révision';

  @override
  String get cfgbNewModel => 'Nouveau configurateur';

  @override
  String get cfgbNoProblems => 'Aucun problème';

  @override
  String get cfgbOnMissing => 'Si aucune ligne ne convient';

  @override
  String get cfgbOnMissingClamp => 'Ligne supérieure suivante';

  @override
  String get cfgbOnMissingHelp =>
      'Ligne supérieure suivante : une valeur sous les plages ou entre elles prend la ligne de la plage supérieure suivante, une valeur au-dessus de toutes les plages la dernière ligne ; un décalage au-delà d\'une extrémité s\'arrête à la première ou à la dernière ligne.';

  @override
  String get cfgbOnMissingError => 'Erreur';

  @override
  String get cfgbOnMissingNull => 'Aucune valeur';

  @override
  String get cfgbOptionsFamily => 'Famille de produits';

  @override
  String get cfgbOptionsFrom => 'Alternatives autorisées (formule)';

  @override
  String get cfgbOptionsFromHelp =>
      'Une liste parmi laquelle l\'utilisateur peut choisir au lieu de la valeur calculée';

  @override
  String get cfgbOptionsStatic => 'Liste fixe';

  @override
  String get cfgbOptionsTable => 'Colonne de table';

  @override
  String get cfgbOrder => 'Ordre';

  @override
  String get cfgbOutputRules => 'Règles de sortie';

  @override
  String get cfgbOverridable => 'L\'utilisateur peut la remplacer';

  @override
  String get cfgbOverridableHelp =>
      'Affichée comme calculée, fixée ou fixée mais périmée';

  @override
  String get cfgbPattern => 'Motif (expression régulière)';

  @override
  String get cfgbPercentBase => 'Pourcentage de';

  @override
  String get cfgbPercentBaseList => 'le prix catalogue de la ligne parente';

  @override
  String get cfgbPercentBaseNet => 'le prix net de la ligne parente';

  @override
  String get cfgbPercentOfParent => 'Pourcentage du parent (formule)';

  @override
  String get cfgbPercentOfParentHelp =>
      'Valorise la ligne à ce pourcentage de la ligne parente, p. ex. 20';

  @override
  String cfgbProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problèmes',
      one: '1 problème',
    );
    return '$_temp0';
  }

  @override
  String get cfgbProductFilter => 'Filtre de produits (formule sur p)';

  @override
  String get cfgbProductFilterHelp => 'p. ex. p.attr(\'kw\') >= 1';

  @override
  String get cfgbQuantity => 'Quantité (formule)';

  @override
  String get cfgbQuantityHelp => '1 par défaut ; zéro ou moins omet la ligne';

  @override
  String get cfgbRangeKey => 'Clé de plage';

  @override
  String get cfgbRangeKeyHelp => 'La clé de recherche portant la valeur';

  @override
  String get cfgbRangeMax => 'Colonne maximum';

  @override
  String get cfgbRangeMin => 'Colonne minimum';

  @override
  String get cfgbPurchasePrices => 'Lire les prix d\'achat';

  @override
  String get cfgbPurchasePricesHelp =>
      'Les formules peuvent lire list_price, net_price et currency de l\'enregistrement d\'approvisionnement (supply) d\'un produit. Toute personne utilisant ce configurateur voit alors des valeurs calculées à partir des prix d\'achat ; l\'enregistrement et l\'activation exigent le droit de lecture des achats.';

  @override
  String get cfgbRawJson => 'Définition en JSON';

  @override
  String get cfgbRemoveColumn => 'Supprimer la colonne';

  @override
  String get cfgbRemoveItemTable => 'Supprimer la table d\'éléments';

  @override
  String get cfgbRemoveRow => 'Supprimer la ligne';

  @override
  String get cfgbReplace => 'Remplacer';

  @override
  String get cfgbRequired => 'Obligatoire';

  @override
  String get cfgbRevisions => 'Révisions';

  @override
  String cfgbRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count lignes',
      one: '1 ligne',
    );
    return '$_temp0';
  }

  @override
  String cfgbRuleTitle(String id) {
    return 'Règle de sortie $id';
  }

  @override
  String get cfgbSavedValid => 'Enregistré. Le brouillon peut être activé.';

  @override
  String cfgbSavedWithProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problèmes',
      one: '1 problème',
    );
    return 'Enregistré avec $_temp0.';
  }

  @override
  String get cfgbScope => 'Niveau';

  @override
  String get cfgbScopeGroup => 'Groupe';

  @override
  String get cfgbScopeItem => 'Élément (ligne)';

  @override
  String cfgbScopeItems(String table) {
    return 'Éléments : $table';
  }

  @override
  String get cfgbScopeProject => 'Projet';

  @override
  String get cfgbScopes => 'Niveaux';

  @override
  String get cfgbSection => 'Section';

  @override
  String get cfgbSectionTemplate => 'Section (modèle)';

  @override
  String get cfgbSectionTemplateHelp =>
      'Par défaut le nom du groupe pour les règles de groupe et d\'élément';

  @override
  String get cfgbSelectComputed =>
      'Choisissez une valeur calculée ou ajoutez-en une.';

  @override
  String get cfgbSelectField => 'Choisissez un champ ou ajoutez-en un.';

  @override
  String get cfgbSelectRule =>
      'Choisissez une règle de sortie ou ajoutez-en une.';

  @override
  String get cfgbSelectTable => 'Choisissez une table ou ajoutez-en une.';

  @override
  String get cfgbSelectValidation => 'Choisissez un contrôle ou ajoutez-en un.';

  @override
  String get cfgbSeverity => 'Gravité';

  @override
  String get cfgbSeverityError => 'Erreur';

  @override
  String get cfgbSeverityInfo => 'Information';

  @override
  String get cfgbSeverityWarning => 'Avertissement';

  @override
  String get cfgbShow => 'Affichée à l\'utilisateur';

  @override
  String get cfgbShownAt => 'Affiché au champ';

  @override
  String get cfgbStatusActive => 'active';

  @override
  String get cfgbStatusDraft => 'brouillon';

  @override
  String get cfgbStatusObsolete => 'obsolète';

  @override
  String get cfgbStep => 'Pas';

  @override
  String get cfgbTabComputed => 'Valeurs calculées';

  @override
  String get cfgbTabFields => 'Champs et mise en page';

  @override
  String get cfgbTabGeneral => 'Général';

  @override
  String get cfgbTable => 'Table';

  @override
  String get cfgbTableKind => 'Type';

  @override
  String get cfgbTables => 'Tables de correspondance';

  @override
  String cfgbTableTitle(String name) {
    return 'Table $name';
  }

  @override
  String get cfgbTabOutputs => 'Règles de sortie';

  @override
  String get cfgbTabTables => 'Tables';

  @override
  String get cfgbTabTest => 'Tester';

  @override
  String get cfgbTabTransfer => 'Import/export';

  @override
  String get cfgbTabValidations => 'Contrôles';

  @override
  String get cfgbTestHelp =>
      'Essayez le brouillon enregistré tel que la vente le verra. Rien n\'est enregistré ; choisissez une ligne pour voir pourquoi elle est là.';

  @override
  String get cfgbTestNeedsValid =>
      'Le brouillon enregistré a des problèmes ; le test peut échouer tant qu\'ils ne sont pas résolus.';

  @override
  String get cfgbTestReset => 'Recommencer';

  @override
  String get cfgbTestUnsaved =>
      'Le test utilise le brouillon enregistré ; enregistrez pour inclure vos dernières modifications.';

  @override
  String get cfgbTranslations => 'Traductions';

  @override
  String get cfgbTypeBoolean => 'Oui/non';

  @override
  String get cfgbTypeChoice => 'Choix';

  @override
  String get cfgbTypeInteger => 'Nombre entier';

  @override
  String get cfgbTypeNumber => 'Nombre';

  @override
  String get cfgbTypeProduct => 'Produit';

  @override
  String get cfgbTypeText => 'Texte';

  @override
  String get cfgbUnsavedText =>
      'Le brouillon a des modifications non enregistrées.';

  @override
  String get cfgbUnsavedTitle => 'Modifications non enregistrées';

  @override
  String get cfgbValidations => 'Contrôles';

  @override
  String cfgbValidationTitle(String id) {
    return 'Contrôle $id';
  }

  @override
  String get cfgbValidationWhenHelp => 'Si vrai, le message est affiché';

  @override
  String get cfgbValue => 'Valeur';

  @override
  String get cfgbVisibleIf => 'Visible si';

  @override
  String get cfgbWhen => 'Si';

  @override
  String get cfgbWhenHelp => 'Les lignes ne sont créées que si c\'est vrai';

  @override
  String get cfgbWidth => 'Largeur';

  @override
  String get tabProductionOrder => 'Ordre de fabrication';

  @override
  String get tabDeliveryNote => 'Bon de livraison';

  @override
  String get vatRegime => 'Régime TVA';

  @override
  String get vatRegimeDomestic => 'Client UE, TVA facturée';

  @override
  String get vatRegimeIntraEu => 'Entreprise UE, TVA en autoliquidation';

  @override
  String get vatRegimeOutsideEu => 'Hors UE, sans TVA';

  @override
  String get addSubItem => 'Ajouter un sous-article';

  @override
  String subItemsOptions(String product) {
    return 'Options de $product';
  }

  @override
  String get subItemsNoOptions => 'Ce produit n\'a pas d\'options.';

  @override
  String get subItemsOtherProducts => 'Autres produits';

  @override
  String get crTitle => 'Rapports';

  @override
  String get crNew => 'Nouveau rapport';

  @override
  String get crEmpty =>
      'Aucun rapport pour l\'instant. Créez-en un pour regrouper et totaliser vos données.';

  @override
  String get crShared => 'Partagé';

  @override
  String get crPrivate => 'Privé';

  @override
  String get crShare => 'Partager avec toute l\'entreprise';

  @override
  String crOwnedBy(String name) {
    return 'Par $name';
  }

  @override
  String get crObject => 'Rapport sur';

  @override
  String get crJoin => 'Ajouter des données liées';

  @override
  String get crGroupBy => 'Regrouper par';

  @override
  String get crAddGrouping => 'Ajouter un regroupement';

  @override
  String get crColumns => 'Colonnes';

  @override
  String get crAddColumn => 'Ajouter une colonne';

  @override
  String get crField => 'Champ';

  @override
  String get crSummary => 'Synthèse';

  @override
  String get crSummaryNone => 'Afficher la valeur';

  @override
  String get crSumCount => 'Nombre';

  @override
  String get crSumSum => 'Somme';

  @override
  String get crSumAvg => 'Moyenne';

  @override
  String get crSumMin => 'Minimum';

  @override
  String get crSumMax => 'Maximum';

  @override
  String get crFilters => 'Filtres';

  @override
  String get crAddFilter => 'Ajouter un filtre';

  @override
  String get crMatchAll => 'Tous les filtres doivent correspondre';

  @override
  String get crMatchAny => 'Au moins un filtre doit correspondre';

  @override
  String get crOpEq => 'est égal à';

  @override
  String get crOpNe => 'n\'est pas égal à';

  @override
  String get crOpGt => 'supérieur à';

  @override
  String get crOpGte => 'au moins';

  @override
  String get crOpLt => 'inférieur à';

  @override
  String get crOpLte => 'au plus';

  @override
  String get crOpContains => 'contient';

  @override
  String get crOpStartsWith => 'commence par';

  @override
  String get crOpIn => 'est parmi';

  @override
  String get crOpIsNull => 'est vide';

  @override
  String get crOpNotNull => 'n\'est pas vide';

  @override
  String get crValue => 'Valeur';

  @override
  String get crValueListHint => 'Séparez les valeurs par des virgules';

  @override
  String get crBucketNone => 'Valeur exacte';

  @override
  String get crBucketDay => 'Par jour';

  @override
  String get crBucketMonth => 'Par mois';

  @override
  String get crBucketYear => 'Par année';

  @override
  String get crSort => 'Trier';

  @override
  String get crAddSort => 'Ajouter un tri';

  @override
  String get crDescending => 'Décroissant';

  @override
  String get crChart => 'Graphique';

  @override
  String get crChartNone => 'Pas de graphique';

  @override
  String get crChartBar => 'Barres';

  @override
  String get crChartLine => 'Ligne';

  @override
  String get crChartPie => 'Secteurs';

  @override
  String get crChartX => 'Catégories';

  @override
  String get crChartY => 'Valeurs';

  @override
  String crRows(int count) {
    return '$count lignes';
  }

  @override
  String crRowsShown(int shown, int total) {
    return '$shown lignes affichées sur $total';
  }

  @override
  String crChartShareShown(int count) {
    return 'Les parts portent sur les $count groupes affichés.';
  }

  @override
  String get crSaved => 'Rapport enregistré';

  @override
  String get crDeleted => 'Rapport supprimé';

  @override
  String get crDelete => 'Supprimer';

  @override
  String get crDeleteConfirm => 'Supprimer ce rapport ?';

  @override
  String get crExportCsv => 'Exporter en CSV';

  @override
  String get crExportPdf => 'Exporter en PDF';

  @override
  String get crNeedName => 'Donnez un nom au rapport.';

  @override
  String get crNeedColumn => 'Ajoutez au moins une colonne.';

  @override
  String get crLoadMore => 'Afficher plus de lignes';

  @override
  String get crNoRows => 'Aucune ligne pour ce rapport.';

  @override
  String get crRun => 'Exécuter';

  @override
  String get crDateMode => 'Date';

  @override
  String get crDateFixed => 'Date fixe';

  @override
  String get crDateRelative => 'Relative à aujourd\'hui';

  @override
  String get crRelativePeriod => 'Période';

  @override
  String get crRelativeDays => 'Nombre de jours';

  @override
  String get crRelativeDaysInvalid =>
      'Saisissez un nombre entier de jours de 1 à 3660.';

  @override
  String get crRelToday => 'Aujourd\'hui';

  @override
  String get crRelYesterday => 'Hier';

  @override
  String get crRelThisWeek => 'Cette semaine';

  @override
  String get crRelLastWeek => 'La semaine dernière';

  @override
  String get crRelThisMonth => 'Ce mois-ci';

  @override
  String get crRelLastMonth => 'Le mois dernier';

  @override
  String get crRelThisQuarter => 'Ce trimestre';

  @override
  String get crRelLastQuarter => 'Le trimestre dernier';

  @override
  String get crRelThisYear => 'Cette année';

  @override
  String get crRelLastYear => 'L\'année dernière';

  @override
  String get crRelLastNDays => 'N derniers jours';

  @override
  String get crRelNextNDays => 'N prochains jours';

  @override
  String get envLive => 'Production';

  @override
  String get envTest => 'Test';

  @override
  String get envTutorial => 'Tutoriel';

  @override
  String envBannerSemantics(String name, String kind) {
    return 'Environnement $name, $kind';
  }

  @override
  String get envSwitcherTitle => 'Environnements';

  @override
  String envSwitchMenu(String name) {
    return 'Environnement : $name';
  }

  @override
  String get envSwitchTooltip => 'Changer d\'environnement';

  @override
  String get envActive => 'Actif';

  @override
  String get envAdd => 'Ajouter un environnement';

  @override
  String get envName => 'Nom';

  @override
  String get envServerUrl => 'Adresse du serveur';

  @override
  String get envCheck => 'Vérifier le serveur';

  @override
  String envDetected(String kind, String db) {
    return 'Le serveur indique : environnement $kind, base de données $db';
  }

  @override
  String get envInvalidUrl =>
      'Saisissez une adresse complète, par exemple https://erp.example.com';

  @override
  String get envAlreadyListed => 'Ce serveur figure déjà dans la liste.';

  @override
  String envUnreachable(String error) {
    return 'Impossible de lire l\'environnement de ce serveur : $error';
  }

  @override
  String get envRemove => 'Retirer';

  @override
  String get envRemoveTitle => 'Retirer l\'environnement ?';

  @override
  String envRemoveBody(String name) {
    return '$name est retiré de cet appareil, avec sa connexion enregistrée. Rien ne change sur le serveur.';
  }

  @override
  String get envCannotRemoveActive =>
      'Passez d\'abord à un autre environnement';

  @override
  String envUnsavedBody(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count onglets ouverts contiennent des modifications non enregistrées',
      one: '1 onglet ouvert contient des modifications non enregistrées',
    );
    return '$_temp0. Changer d\'environnement ferme tous les onglets et abandonne ces modifications.';
  }

  @override
  String get envDiscardAndSwitch => 'Abandonner et changer';

  @override
  String get adminPriceZones => 'Zones de prix';

  @override
  String get newPriceZone => 'Nouvelle zone de prix';

  @override
  String get editPriceZone => 'Modifier la zone de prix';

  @override
  String get sortOrder => 'Ordre de tri';

  @override
  String get noPriceZones => 'Aucune zone de prix.';

  @override
  String get priceZoneDeleted => 'Zone de prix supprimée';

  @override
  String get delete => 'Supprimer';

  @override
  String deletePriceZoneConfirm(String code) {
    return 'Supprimer la zone de prix $code ? Refusé si des prix ou des clients l\'utilisent.';
  }

  @override
  String get sortOrderInvalid => 'L\'ordre de tri doit être un nombre entier.';

  @override
  String get envNotSaved =>
      'Fait, mais la liste des environnements n\'a pas pu être enregistrée sur cet appareil.';

  @override
  String get tutTitle => 'Tutoriel';

  @override
  String get tutBack => 'Retour';

  @override
  String get tutNext => 'Suivant';

  @override
  String get tutAssist => 'Faire cette étape à ma place';

  @override
  String tutAssistFailed(String reason) {
    return 'Impossible de terminer cette étape : $reason. Réessayez.';
  }

  @override
  String get tutSkipStep => 'Passer l\'étape';

  @override
  String get tutPause => 'Pause';

  @override
  String get tutResume => 'Reprendre';

  @override
  String get tutPaused => 'Tutoriel en pause';

  @override
  String tutMenuPath(String path) {
    return 'Chemin dans le menu · $path';
  }

  @override
  String tutShortcut(String path) {
    return 'Raccourci du tutoriel · $path';
  }

  @override
  String get tutAssistManual => 'Comment réaliser cette étape';

  @override
  String get tutAssistConfirm =>
      'Le tutoriel applique ces modifications pour vous et vérifie le résultat.';

  @override
  String get tutAssistRun => 'Exécuter cette étape';

  @override
  String get tutAssistRunning => 'Exécution et vérification en cours…';

  @override
  String get tutShowControl => 'Afficher la commande';

  @override
  String get tutShowInstructions => 'Afficher les instructions';

  @override
  String get tutControlUnavailable =>
      'La commande est indisponible sur cet écran. Ouvrez la section concernée et réessayez.';

  @override
  String tutShortcutHelp(String keys) {
    return 'Appuyez sur $keys pour voir les raccourcis clavier de cet écran.';
  }

  @override
  String get tutTakeMe => 'M\'y emmener';

  @override
  String tutStepOf(int current, int total) {
    return 'Étape $current sur $total';
  }

  @override
  String get tutOfferTitle => 'Bienvenue dans TradoCraft';

  @override
  String get tutOfferBody =>
      'Ceci est un environnement de tutoriel. Souhaitez-vous une visite guidée qui vous apprend l\'application pas à pas, avec des données d\'exercice ?';

  @override
  String get tutOfferStart => 'Démarrer le tutoriel';

  @override
  String get tutOfferLater => 'Pas maintenant';

  @override
  String get tutLiveTitle =>
      'Le tutoriel ne s\'exécute pas sur des données réelles';

  @override
  String get tutLiveBody =>
      'Le tutoriel crée des enregistrements ; il ne s\'exécute donc que dans un environnement de test ou de tutoriel. Changez d\'environnement ou ajoutez-en un.';

  @override
  String get tutSwitchEnv => 'Changer d\'environnement';

  @override
  String get tutAddEnv => 'Ajouter un environnement';

  @override
  String get tutMapIntro =>
      'Parcourez les chapitres dans l\'ordre. Vous pouvez à tout moment mettre un chapitre en pause, le rejouer ou le passer.';

  @override
  String get tutStatusDone => 'Terminé';

  @override
  String get tutStatusCurrent => 'À suivre';

  @override
  String get tutStatusLocked => 'Verrouillé';

  @override
  String get tutStatusSkipped => 'Passé';

  @override
  String get tutStatusPaused => 'En cours';

  @override
  String get tutStart => 'Démarrer';

  @override
  String get tutReplay => 'Rejouer';

  @override
  String tutFinishedTitle(String name) {
    return 'Chapitre $name terminé';
  }

  @override
  String tutFinishedNext(String name) {
    return 'Bravo. Prochain chapitre : $name. Lancez-le maintenant, ou choisissez-le plus tard sur la carte des chapitres.';
  }

  @override
  String get tutFinishedLast =>
      'C\'était le dernier chapitre. Bravo. Vous pouvez rejouer n\'importe quel chapitre depuis la carte des chapitres.';

  @override
  String get tutStartNext => 'Démarrer le chapitre suivant';

  @override
  String get tutBackToMap => 'Retour à la carte des chapitres';

  @override
  String get tutSkipChapter => 'Passer le chapitre';

  @override
  String get tutWelcomeTitle => 'Bienvenue';

  @override
  String get tutWelcomeSummary =>
      'Premiers repères : la bannière d\'environnement, les onglets et les commandes du tutoriel.';

  @override
  String get tutWelcomeBannerTitle => 'La bande en haut';

  @override
  String get tutWelcomeBannerBody =>
      'Cette bande indique toujours dans quel environnement vous êtes : son nom et son type. Jaune = test, vert = tutoriel. Un environnement de production, avec des données réelles, n\'a pas de bande ; il est bleu dans la liste Environnements. Le tutoriel ne s\'exécute que dans un environnement de test ou de tutoriel : rien de ce que vous faites ici ne touche aux données réelles.';

  @override
  String get tutWelcomeTabsTitle => 'Onglets et sections';

  @override
  String get tutWelcomeTabsBody =>
      'Choisissez une catégorie avec Changer d\'application. Ses modules apparaissent à gauche, ou en bas sur un téléphone. Lorsque vous ouvrez un enregistrement, comme un produit ou un devis, il s’affiche dans un onglet de l’espace de travail.';

  @override
  String get tutWelcomeControlsTitle => 'Cette carte';

  @override
  String get tutWelcomeControlsBody =>
      'Je suis votre narrateur. « Suivant » avance quand une étape n\'est qu\'une explication. Les étapes où vous devez agir se terminent d\'elles-mêmes dès que c\'est fait. « Retour » et « Passer l\'étape » vous laissent circuler, et « Pause » me cache jusqu\'à « Reprendre ».';

  @override
  String get tutWelcomeMenuTitle => 'Où me trouver';

  @override
  String get tutWelcomeMenuBody =>
      'Ouvrez le menu du compte pour trouver l\'entrée Tutoriel. Elle ouvre la carte des chapitres, où vous pouvez à tout moment reprendre, rejouer ou passer un chapitre.';

  @override
  String get tutWelcomeProductsTitle => 'Commençons';

  @override
  String get tutWelcomeProductsBody =>
      'Ouvrez la section Produits. Le chapitre suivant commence là.';

  @override
  String get purchasing => 'Achats';

  @override
  String get tabSupplier => 'Fournisseur';

  @override
  String get purchSuppliers => 'Fournisseurs';

  @override
  String get purchNewSupplier => 'Nouveau fournisseur';

  @override
  String get purchPaymentTerms => 'Conditions de paiement';

  @override
  String purchDays(int count) {
    return '$count jours';
  }

  @override
  String get purchActiveOnly => 'Actifs uniquement';

  @override
  String get purchNameRequired => 'Le nom est obligatoire.';

  @override
  String get purchCountryInvalid => 'Le pays doit être un code à 2 lettres.';

  @override
  String get purchCurrencyInvalid => 'La devise doit être un code à 3 lettres.';

  @override
  String get purchTermsInvalid =>
      'Les conditions de paiement doivent être un nombre entier de jours.';

  @override
  String get purchInactive => 'Inactif';

  @override
  String get purchPriceList => 'Liste de prix';

  @override
  String get purchAddProduct => 'Ajouter un produit';

  @override
  String get purchEditPrice => 'Modifier le prix';

  @override
  String get purchNoPrices => 'Aucun produit dans cette liste de prix.';

  @override
  String get purchPickProduct => 'Choisissez un produit.';

  @override
  String get purchPriceInvalid => 'Saisissez un prix unitaire valide.';

  @override
  String get purchMoqInvalid =>
      'Saisissez une quantité minimale de commande valide.';

  @override
  String get purchLeadInvalid =>
      'Le délai doit être un nombre entier de jours.';

  @override
  String get purchSupplierArticleCode => 'Code article fournisseur';

  @override
  String get purchSupplierArticleName => 'Désignation fournisseur';

  @override
  String get purchMoq => 'Qté min. de commande';

  @override
  String get purchLeadTimeDays => 'Délai (jours)';

  @override
  String get purchPreferred => 'Fournisseur préféré';

  @override
  String get purchOrderMultiple => 'Multiple de commande';

  @override
  String get purchSupplierLink => 'Lien vers la page du fournisseur';

  @override
  String get purchLinkInvalid => 'Le lien doit commencer par https://';

  @override
  String get purchPriceOnRequest => 'Prix sur demande';

  @override
  String get purchPriceIndicative => 'Prix indicatif';

  @override
  String get purchNonDiscountable =>
      'La remise du fournisseur ne s\'applique pas';

  @override
  String get purchListPriceHint =>
      'Débute aujourd\'hui s\'il change ; vide conserve les prix';

  @override
  String get purchPriceSets => 'Prix par date';

  @override
  String purchPriceSetsTitle(String code) {
    return 'Prix de $code';
  }

  @override
  String get purchPriceSetsHelp =>
      'Les prix qui débutent à une date remplacent entièrement les précédents. Les prix en vigueur ne peuvent pas être modifiés ; ajoutez de nouveaux prix à partir d\'aujourd\'hui ou plus tard.';

  @override
  String get purchNoPriceSets => 'Pas encore de prix de liste.';

  @override
  String get zmOpen => 'Marges fournisseurs';

  @override
  String zmTitle(String zone) {
    return 'Prix issus des catalogues fournisseurs : $zone';
  }

  @override
  String get zmHelp =>
      'Le pourcentage ajouté au prix net du fournisseur préféré de chaque produit. La marge la plus précise s\'applique : famille de produits chez un fournisseur, famille de produits, fournisseur, puis la marge pour tous les fournisseurs. Les prix ne changent que lorsqu\'une proposition est enregistrée.';

  @override
  String get zmDefault => 'Marge pour tous les fournisseurs (%)';

  @override
  String get zmDefaultHelp =>
      'Vide : seuls les fournisseurs ci-dessous sont utilisés.';

  @override
  String get zmMarkup => 'Marge (%)';

  @override
  String get zmAddSupplier => 'Ajouter un fournisseur';

  @override
  String get zmSave => 'Enregistrer les marges';

  @override
  String get zmSaved =>
      'Marges enregistrées. Les prix ne changent pas tant qu\'une proposition n\'est pas enregistrée.';

  @override
  String get zmPickSupplier => 'Choisissez un fournisseur pour chaque marge.';

  @override
  String get zmPercentInvalid =>
      'Une marge est un pourcentage supérieur à -100 et d\'au plus 10000.';

  @override
  String get zmDuplicateSupplier =>
      'Un fournisseur ne peut avoir qu\'une marge.';

  @override
  String get zmShowProposal => 'Afficher la proposition';

  @override
  String zmProposalHeader(String date, String step) {
    return 'À partir du $date, arrondi à $step';
  }

  @override
  String get zmNoLines =>
      'Aucun produit ayant un fournisseur préféré n\'a de marge dans cette zone.';

  @override
  String get zmNetPrice => 'Prix net';

  @override
  String get zmCurrent => 'Actuel';

  @override
  String get zmProposed => 'Proposé';

  @override
  String get zmIndicative => 'indicatif';

  @override
  String get zmIncludeIndicative =>
      'Utiliser aussi les prix indicatifs des fournisseurs';

  @override
  String zmStore(int count) {
    return 'Enregistrer $count prix de zone';
  }

  @override
  String zmStored(int written, String date, int skipped) {
    return '$written prix de zone enregistrés à partir du $date ; $skipped laissés tels quels.';
  }

  @override
  String get zmStatusNew => 'Nouveau';

  @override
  String get zmStatusChange => 'Modification';

  @override
  String get zmStatusUnchanged => 'Inchangé';

  @override
  String get zmStatusFixed => 'Un prix commence déjà à cette date';

  @override
  String get zmStatusPriceOnRequest => 'Prix sur demande';

  @override
  String get zmStatusNoPrice => 'Pas de prix fournisseur';

  @override
  String get zmStatusCurrency => 'Autre devise';

  @override
  String get zmFamily => 'Famille de produits';

  @override
  String get zmEverySupplier => 'Tous les fournisseurs';

  @override
  String get zmAddFamily => 'Ajouter une famille de produits';

  @override
  String get zmPickFamily =>
      'Choisissez une famille de produits pour chaque marge de famille.';

  @override
  String get zmDuplicateFamily =>
      'Une famille de produits ne peut avoir qu\'une marge par fournisseur.';

  @override
  String purchPriceSetFrom(String date) {
    return 'À partir du $date';
  }

  @override
  String get purchPriceInEffect => 'En vigueur';

  @override
  String get purchPricePlanned => 'Prévu';

  @override
  String get purchPriceEarlier => 'Antérieur';

  @override
  String get purchNewPriceSet => 'Nouveaux prix à partir d\'une date';

  @override
  String get purchPricesStartOn => 'Les prix débutent le';

  @override
  String get purchFromQuantity => 'À partir de la quantité';

  @override
  String get purchAddBreak => 'Ajouter un palier de quantité';

  @override
  String get purchPickStartDate => 'Choisissez la date de début des prix.';

  @override
  String get purchBreakInvalid =>
      'Saisissez sur chaque ligne une quantité supérieure à zéro et un prix.';

  @override
  String get purchBreakDuplicate => 'Une quantité figure deux fois.';

  @override
  String purchDeletePriceSetConfirm(String date) {
    return 'Supprimer les prix prévus à partir du $date ?';
  }

  @override
  String purchRemoveProductConfirm(String code) {
    return 'Retirer $code de cette liste de prix ?';
  }

  @override
  String purchMoqValue(String qty) {
    return 'QMC $qty';
  }

  @override
  String purchLeadValue(int days) {
    return 'délai $days j';
  }

  @override
  String get purchNoSuppliers => 'Aucun fournisseur trouvé.';

  @override
  String get purchOrders => 'Commandes d\'achat';

  @override
  String get purchNewOrder => 'Nouvelle commande d\'achat';

  @override
  String get purchNoOrders => 'Aucune commande d\'achat trouvée.';

  @override
  String get purchOrderNumber => 'Numéro';

  @override
  String get purchSupplier => 'Fournisseur';

  @override
  String get purchAllSuppliers => 'Tous les fournisseurs';

  @override
  String get purchOrderDate => 'Date de commande';

  @override
  String get purchExpectedDate => 'Livraison prévue';

  @override
  String get purchStatusDraft => 'brouillon';

  @override
  String get purchStatusApproved => 'approuvée';

  @override
  String get purchStatusSent => 'envoyée';

  @override
  String get purchStatusPartial => 'partiellement reçue';

  @override
  String get purchStatusReceived => 'reçue';

  @override
  String get purchStatusCancelled => 'annulée';

  @override
  String get purchLines => 'Lignes';

  @override
  String get purchAddLine => 'Ajouter une ligne';

  @override
  String get purchGoodsPickSupplier =>
      'Choisissez un fournisseur pour voir ses articles.';

  @override
  String get purchGoodsEmpty =>
      'Ce fournisseur n\'a pas encore de produits dans son tarif. Utilisez \"Autres produits\" ci-dessous pour ajouter des produits à cette commande, ou ajoutez-les au tarif plus tard.';

  @override
  String get purchGoodsNoMatch => 'Aucun article ne correspond au filtre.';

  @override
  String get purchGoodsFilter => 'Filtrer les articles';

  @override
  String get purchGoodsHeader =>
      'Articles de ce fournisseur : cochez ce que vous voulez commander';

  @override
  String purchGoodsBelowMoq(String qty) {
    return 'Inférieur à la quantité minimale de commande ($qty)';
  }

  @override
  String get purchGoodsCleared =>
      'Les articles choisis ont été effacés car le fournisseur a changé.';

  @override
  String get purchGoodsOther => 'Autres produits (hors tarif)';

  @override
  String purchGoodsSummary(int count, String total) {
    return '$count lignes, total $total';
  }

  @override
  String get purchGoodsLoadFailed =>
      'Les articles du fournisseur n\'ont pas pu être chargés. Vous pouvez toujours ajouter des produits sous \"Autres produits\", ou réessayer.';

  @override
  String purchGoodsMixedCurrencies(int count, String currencies) {
    return '$count lignes en devises différentes ($currencies) : pas de total unique';
  }

  @override
  String get purchPickSupplier => 'Choisissez un fournisseur.';

  @override
  String get purchLineQtyInvalid =>
      'La quantité doit être supérieure à zéro, avec au plus 4 décimales.';

  @override
  String get purchLinePriceInvalid =>
      'Le prix unitaire doit être nul ou positif, avec au plus 4 décimales.';

  @override
  String get purchNeedLine => 'Ajoutez au moins une ligne.';

  @override
  String get purchApprove => 'Approuver';

  @override
  String get purchCancelOrder => 'Annuler la commande';

  @override
  String purchCancelOrderConfirm(String number) {
    return 'Annuler la commande d\'achat $number ? Cette action est irréversible.';
  }

  @override
  String get purchKeepOrder => 'Conserver la commande';

  @override
  String get purchQtyReceived => 'Reçu';

  @override
  String get purchLineTotal => 'Total de la ligne';

  @override
  String get purchSubtotal => 'Sous-total';

  @override
  String get purchTax => 'TVA';

  @override
  String get tabPurchaseOrder => 'Commande d\'achat';

  @override
  String get purchReceiveGoods => 'Réceptionner les marchandises';

  @override
  String purchReceiveTitle(String number) {
    return 'Réceptionner les marchandises de $number';
  }

  @override
  String get purchReceiveDestination => 'Emplacement de destination';

  @override
  String get purchReceiveQty => 'Quantité à réceptionner';

  @override
  String purchReceiveRemaining(String qty) {
    return 'Restant : $qty';
  }

  @override
  String get purchReceiveSerialsHelp => 'Un numéro de série par ligne';

  @override
  String get purchDeliveryNote => 'Bon de livraison du fournisseur';

  @override
  String purchReceiveQtyInvalid(String product, String max) {
    return '$product : saisissez une quantité entre 0 et $max.';
  }

  @override
  String purchReceiveLotNeeded(String product) {
    return '$product : saisissez un numéro de lot.';
  }

  @override
  String purchReceiveSerialWhole(String product) {
    return '$product : la quantité doit être un nombre entier.';
  }

  @override
  String purchReceiveSerialCount(String product, int count) {
    return '$product : saisissez exactement $count numéros de série différents.';
  }

  @override
  String get purchReceiveNothing =>
      'Saisissez une quantité pour au moins une ligne.';

  @override
  String get purchReceiveLocationNeeded =>
      'Choisissez un emplacement de destination.';

  @override
  String get purchReceiveUnsettled =>
      'La réception a peut-être déjà été enregistrée. Enregistrez à nouveau pour envoyer la même réception ; elle n’est pas enregistrée deux fois.';

  @override
  String purchReceiptBooked(String number) {
    return 'Réception $number enregistrée.';
  }

  @override
  String purchReceiptBookedAsFirstSent(String number) {
    return 'La réception $number a été enregistrée telle qu\'envoyée la première fois ; les modifications faites depuis ne l\'ont pas été.';
  }

  @override
  String get purchOpenReceipt => 'Ouvrir la réception';

  @override
  String get purchReceipts => 'Réceptions de marchandises';

  @override
  String get purchReceivedDate => 'Reçu le';

  @override
  String get purchOpenOrder => 'Commande d\'achat';

  @override
  String get tabGoodsReceipt => 'Réception';

  @override
  String get setupTitle => 'Configurer une nouvelle société';

  @override
  String get setupOffer => 'Configurer une nouvelle société';

  @override
  String get setupOfferHint => 'Ce serveur n\'a pas encore de société.';

  @override
  String setupServer(String url) {
    return 'Serveur : $url';
  }

  @override
  String setupStepOf(int n, int total) {
    return 'Étape $n sur $total';
  }

  @override
  String get setupStepCompany => 'Société';

  @override
  String get setupStepRegion => 'Pays, devise et langue';

  @override
  String get setupStepAdmin => 'Administrateur';

  @override
  String get setupStepToken => 'Jeton d\'installation';

  @override
  String get setupStepReview => 'Vérification';

  @override
  String get setupCompanyName => 'Nom de la société';

  @override
  String get setupLegalName => 'Raison sociale (facultatif)';

  @override
  String get setupVatNumber => 'Numéro de TVA (facultatif)';

  @override
  String get setupCountry => 'Code pays (2 lettres, p. ex. BE)';

  @override
  String get setupCurrency => 'Devise (3 lettres, p. ex. EUR)';

  @override
  String get setupLanguage => 'Langue par défaut';

  @override
  String get setupAdminEmail => 'E-mail de l\'administrateur';

  @override
  String get setupAdminName => 'Nom de l\'administrateur';

  @override
  String get setupToken => 'Jeton d\'installation';

  @override
  String get setupTokenHelp => 'La valeur de BOOTSTRAP_TOKEN sur le serveur.';

  @override
  String get setupErrName => 'Saisissez le nom de la société.';

  @override
  String get setupErrVat =>
      'Un numéro de TVA comporte de 4 à 20 lettres et chiffres.';

  @override
  String get setupErrCountry => 'Saisissez un code pays de deux lettres.';

  @override
  String get setupErrCurrency =>
      'Saisissez un code de devise de trois lettres.';

  @override
  String get setupErrEmail => 'Saisissez une adresse e-mail valide.';

  @override
  String get setupErrAdminName => 'Saisissez le nom de l\'administrateur.';

  @override
  String get setupErrToken => 'Saisissez le jeton d\'installation.';

  @override
  String get setupNext => 'Suivant';

  @override
  String get setupBack => 'Retour';

  @override
  String get setupCreate => 'Créer la société';

  @override
  String get setupReviewHint =>
      'Vérifiez les données. Une société ne peut être créée qu\'une seule fois sur ce serveur.';

  @override
  String get setupErr403 => 'Le jeton d\'installation est absent ou incorrect.';

  @override
  String get setupErr404 =>
      'La configuration est désactivée sur ce serveur. Définissez BOOTSTRAP_TOKEN sur le serveur et redémarrez-le.';

  @override
  String get setupErr409 => 'Ce serveur a déjà une société.';

  @override
  String setupDone(String name) {
    return 'Société $name créée.';
  }

  @override
  String setupDoneDev(String email) {
    return 'Connexion en tant que $email.';
  }

  @override
  String setupDoneOidc(String email) {
    return 'Connectez-vous via votre fournisseur d\'identité avec $email : ce compte est l\'administrateur.';
  }

  @override
  String get setupToLogin => 'Aller à la connexion';

  @override
  String get setupAddOfferTitle => 'Configurer ce serveur ?';

  @override
  String get setupAddOfferBody =>
      'Ce serveur n\'a pas encore de société. En configurer une maintenant ?';

  @override
  String get setupLater => 'Plus tard';

  @override
  String get finMatchColumn => 'Rapprochement';

  @override
  String get finance => 'Finance';

  @override
  String get finSupplierInvoices => 'Factures fournisseur';

  @override
  String get finSettings => 'Paramètres';

  @override
  String get tabSupplierInvoice => 'Facture fournisseur';

  @override
  String get finNewInvoice => 'Nouvelle facture fournisseur';

  @override
  String get finNoInvoices => 'Aucune facture fournisseur trouvée.';

  @override
  String get finInvoiceNumber => 'Numéro de facture';

  @override
  String get finInternalNumber => 'Numéro interne';

  @override
  String get finInvoiceDate => 'Date de facture';

  @override
  String get finDueDate => 'Échéance';

  @override
  String get finStatusDraft => 'brouillon';

  @override
  String get finStatusMatched => 'rapprochée';

  @override
  String get finStatusDisputed => 'contestée';

  @override
  String get finStatusApproved => 'approuvée';

  @override
  String get finPaymentPaid => 'payée';

  @override
  String get finMatchOk => 'conforme';

  @override
  String get finMatchNotReceived => 'non reçu';

  @override
  String get finMatchOverInvoiced => 'surfacturé';

  @override
  String get finMatchPriceVariance => 'écart de prix';

  @override
  String get finMatchNoPoLine => 'pas de ligne de commande';

  @override
  String get finOrderOptional => 'Commande d\'achat (facultatif)';

  @override
  String get finNoOrder => 'Pas de commande d\'achat';

  @override
  String get finOrderPrefillHint =>
      'Les lignes sont remplies avec les marchandises reçues et pas encore facturées.';

  @override
  String get finNumberRequired =>
      'Le numéro de facture est obligatoire (64 caractères au maximum).';

  @override
  String get finLineDescriptionRequired =>
      'Une ligne libre nécessite une description.';

  @override
  String get finVatInvalid =>
      'Le taux de TVA doit être compris entre 0 et 100, avec 2 décimales au maximum.';

  @override
  String get finOrdered => 'Commandé';

  @override
  String get finInvoiced => 'Facturé';

  @override
  String get finOrderPrice => 'Prix de commande';

  @override
  String get finInvoicePrice => 'Prix facturé';

  @override
  String get finVariance => 'Écart';

  @override
  String get finMatches =>
      'La facture correspond à la commande et aux réceptions.';

  @override
  String get finNotMatches =>
      'La facture ne correspond pas à la commande et aux réceptions.';

  @override
  String finTolerances(String qty, String price) {
    return 'Tolérances : quantité $qty %, prix $price %';
  }

  @override
  String get finSubmitMatch => 'Vérifier le rapprochement';

  @override
  String get finApprove => 'Approuver';

  @override
  String get finOverrideTitle => 'Approuver malgré l\'écart';

  @override
  String get finOverrideHelp =>
      'La facture ne correspond pas. Indiquez pourquoi vous l\'approuvez quand même ; le motif est enregistré avec l\'approbation.';

  @override
  String get finOverrideReason => 'Motif de dérogation';

  @override
  String get finReasonRequired => 'Un motif est obligatoire.';

  @override
  String get finDispute => 'Contester';

  @override
  String get finDisputeReason => 'Motif de la contestation';

  @override
  String get finReopen => 'Rouvrir';

  @override
  String get finPaymentNotPaid => 'non payée';

  @override
  String get finPaymentPartial => 'payée en partie';

  @override
  String get finDeleteDraft => 'Supprimer le brouillon';

  @override
  String finDeleteConfirm(String number) {
    return 'Supprimer la facture $number ? Cette action est irréversible.';
  }

  @override
  String get finNetTotal => 'Net';

  @override
  String get finGrossTotal => 'Total TTC';

  @override
  String get finDisputeReasonShown => 'Motif de la contestation';

  @override
  String get finOverrideShown => 'Motif de dérogation';

  @override
  String get finAmountDue => 'Montant dû';

  @override
  String get finPurchaseOrder => 'Commande d\'achat';

  @override
  String get finQuantityTolerance => 'Tolérance de quantité (%)';

  @override
  String get finPriceTolerance => 'Tolérance de prix (%)';

  @override
  String get finToleranceInvalid => 'Saisissez un pourcentage entre 0 et 100.';

  @override
  String get finSettingsSaved => 'Paramètres enregistrés.';

  @override
  String get finSettingsHelp =>
      'Écart maximal accepté entre la commande et la facture avant qu\'une ligne soit comptée comme écart.';

  @override
  String get custPeppolId => 'Adresse Peppol';

  @override
  String get custPeppolHelp =>
      'Par exemple 0208:0403170701. Laissez vide pour une entreprise belge : elle découle du numéro de TVA.';

  @override
  String get custPeppolInvalid =>
      'Quatre chiffres, deux-points et un numéro, comme 0208:0403170701.';

  @override
  String get custInvoiceReference => 'Référence sur les factures électroniques';

  @override
  String get eiTitle => 'Facture électronique';

  @override
  String get eiSettings => 'Facturation électronique';

  @override
  String eiReady(String recipient) {
    return 'Complète. Destinataire sur Peppol : $recipient.';
  }

  @override
  String get eiNotApplicable =>
      'Pas nécessaire : un client particulier, ou un client sans adresse Peppol.';

  @override
  String get eiFixFirst => 'À corriger avant la comptabilisation :';

  @override
  String get eiIncomplete =>
      'La facture électronique ne peut pas encore être établie :';

  @override
  String get eiRefresh =>
      'Reprendre les données actuelles du client et de la société';

  @override
  String get eiOpenCustomer => 'Ouvrir le client';

  @override
  String get eiOpenSettings =>
      'Ouvrir les réglages de facturation électronique';

  @override
  String get eiRequiredToPost =>
      'Refuser la comptabilisation d\'une facture qui ne peut pas devenir électronique';

  @override
  String get eiRequiredHelp =>
      'Pour les factures et notes de crédit entre deux entreprises belges.';

  @override
  String get eiIban => 'Compte sur lequel les clients paient (IBAN)';

  @override
  String get eiIbanHelp =>
      'Imprimé sur les factures et repris dans les factures électroniques. Les factures comptabilisées gardent leur compte.';

  @override
  String get cbPaymentReference => 'Communication de paiement';

  @override
  String get cbPayTo => 'À payer sur IBAN';

  @override
  String get cbPostedWithoutIban =>
      'Cette facture a été comptabilisée sans IBAN : elle n’indique pas où payer.';

  @override
  String get cbNoIban =>
      'Aucun IBAN valide n’est défini pour la société : la facture n’indique pas où payer.';

  @override
  String get eiOwnAddress => 'Adresse Peppol de la société';

  @override
  String eiAddressInUse(String address) {
    return 'Utilisée : $address';
  }

  @override
  String get eiAddressNone =>
      'Pas encore. Elle découle d\'un numéro de TVA belge, ou saisissez-la ici.';

  @override
  String get eiZeroVat => 'Lignes nationales à 0 % de TVA';

  @override
  String get eiZeroUndecided => 'Non défini';

  @override
  String get eiZeroRated => 'Taxées au taux zéro';

  @override
  String get eiZeroExempt => 'Exonérées de TVA';

  @override
  String get eiZeroReason =>
      'Motif de l\'exonération, tel que le client le lit';

  @override
  String get eiUnits => 'Codes d\'unité';

  @override
  String get eiUnitsHelp =>
      'Chaque unité d\'une facture électronique a besoin de son code UN/ECE, par exemple H87 (pièce), KGM (kilogramme), MTR (mètre), HUR (heure) ou XBX (boîte). Partagés par toutes les sociétés.';

  @override
  String eiProblemUnit(String value) {
    return 'L\'unité « $value » n\'a pas de code UN/ECE.';
  }

  @override
  String get eiProblemZeroVat =>
      'Les réglages n\'indiquent pas si les lignes nationales à 0 % sont au taux zéro ou exonérées.';

  @override
  String get eiProblemExemption => 'Le motif de l\'exonération de TVA manque.';

  @override
  String eiProblemRate(String value) {
    return 'Il n\'y a pas de taux de change pour $value à la date de la facture.';
  }

  @override
  String get eiProblemSellerVat =>
      'Le numéro de TVA de la société manque ou n\'est pas valide.';

  @override
  String get eiProblemSellerAddress =>
      'L\'adresse Peppol de la société manque ou n\'est pas valide.';

  @override
  String eiProblemIban(String value) {
    return 'Le compte bancaire « $value » de la société n\'est pas un IBAN valide.';
  }

  @override
  String get eiProblemBuyerVat =>
      'Le numéro de TVA du client manque sur ce document ou n\'est pas valide.';

  @override
  String get eiProblemBuyerAddress =>
      'L\'adresse Peppol du client manque ou n\'est pas valide.';

  @override
  String get eiProblemCountry =>
      'Le pays du client ou de la société n\'est pas valide.';

  @override
  String get eiProblemDelivery =>
      'La date ou l\'adresse de livraison manque ; une livraison vers un autre pays de l\'UE l\'exige.';

  @override
  String get eiAttention => 'Demande attention';

  @override
  String get eiStatusNotSent => 'Pas envoyée';

  @override
  String get eiStatusQueued => 'En attente d\'envoi';

  @override
  String get eiStatusSending => 'Envoi en cours';

  @override
  String get eiStatusAccepted => 'En route';

  @override
  String get eiStatusDelivered => 'Livrée';

  @override
  String get eiStatusRejected => 'Pas arrivée';

  @override
  String get eiStatusFailed => 'Échec de l\'envoi';

  @override
  String get eiStatusUnknown => 'On ne sait pas si elle est partie';

  @override
  String get eiStatusOther => 'Remise autrement';

  @override
  String get eiStatusWithdrawn => 'Pas envoyée, retirée';

  @override
  String get eiSend => 'Envoyer via Peppol';

  @override
  String get eiSendAgain => 'Envoyer à nouveau';

  @override
  String get eiRetry => 'Vérifier maintenant';

  @override
  String get eiWithdraw => 'Ne pas envoyer';

  @override
  String get eiArrived => 'Elle est arrivée';

  @override
  String get eiNotArrived => 'Elle n\'est pas partie';

  @override
  String get eiUnknownHelp =>
      'Le point d\'accès n\'a pas donné de réponse claire. TradoCraft cherche la facture lui-même pendant un jour. Ensuite, cherchez-la chez le fournisseur ou demandez au client. Choisissez « Elle est arrivée » seulement si le fournisseur l\'indique comme livrée ou si le client l\'a reçue. Si le fournisseur l\'a mais ne l\'a pas encore livrée, cliquez sur « Vérifier maintenant ». Si vous indiquez qu\'elle n\'est pas partie alors qu\'elle l\'est, le client peut la recevoir deux fois.';

  @override
  String get eiNotOnPeppol =>
      'Le client ne peut pas recevoir ceci via Peppol. Vérifiez l\'adresse Peppol, ou remettez la facture autrement et enregistrez-le.';

  @override
  String get eiNotConnected =>
      'Il n\'y a pas de connexion à un point d\'accès Peppol ; rien n\'est envoyé.';

  @override
  String eiNextTry(String time) {
    return 'Prochain essai : $time';
  }

  @override
  String get eiHistory => 'Historique';

  @override
  String get eiRecordOther => 'Enregistrer une autre remise';

  @override
  String get eiMethodEmail => 'Par e-mail';

  @override
  String get eiMethodPost => 'Par la poste';

  @override
  String get eiMethodPortal => 'Sur le portail du client';

  @override
  String get eiMethodOther => 'Autrement';

  @override
  String get eiMethod => 'Comment';

  @override
  String get eiDeliveredOn => 'Date';

  @override
  String get eiNote => 'Note';

  @override
  String get eiConnection => 'Connexion à Peppol';

  @override
  String get eiConnectionHelp =>
      'Les factures passent par Recommand. La clé ne se saisit pas ici : un administrateur du serveur la donne au worker.';

  @override
  String get eiProviderCompany => 'Id de la société chez Recommand';

  @override
  String get eiSecretRef => 'Nom de la clé dans le worker';

  @override
  String eiSecretHelp(String ref) {
    return 'Le worker a besoin de EINVOICE_SECRET_$ref et EINVOICE_BIND_$ref.';
  }

  @override
  String get eiConnectionActive => 'La connexion est active';

  @override
  String get eiTestAccount => 'C\'est un compte de test';

  @override
  String get eiTestOnly =>
      'Cet environnement n\'envoie que vers un compte de test du fournisseur.';

  @override
  String get eiAutoSend => 'Envoyer une facture dès qu\'elle est comptabilisée';

  @override
  String get eiAutoSendHelp =>
      'Arrêtez d\'abord d\'envoyer ces factures depuis votre logiciel comptable, sinon les clients les reçoivent deux fois.';

  @override
  String get eiChecking => 'Le worker n\'a pas encore vérifié ce compte.';

  @override
  String eiWorks(String time) {
    return 'Le compte fonctionne. Dernière vérification : $time';
  }

  @override
  String get eiConnectionSave => 'Enregistrer la connexion';

  @override
  String get finCreateInvoice => 'Créer une facture fournisseur';

  @override
  String get userRoleFinance => 'Finance';

  @override
  String get userRoleAccountant => 'Comptable';

  @override
  String get userRoleDeployer => 'Déploiement';

  @override
  String get moduleFinance => 'Finance';

  @override
  String get productionDivisionMembers => 'Membres';

  @override
  String get productionDivisionNoMembers => 'Aucun membre';

  @override
  String get productionScopeMine => 'Mes divisions';

  @override
  String get productionScopeAll => 'Toutes les divisions';

  @override
  String get productionScopeEmpty =>
      'Aucun ordre dans vos divisions. Les ordres sans division sont inclus.';

  @override
  String get productionShowAllDivisions => 'Afficher toutes les divisions';

  @override
  String get productionYourDivisions => 'Vos divisions';

  @override
  String get setupErrInsecure =>
      'Le jeton d\'installation n\'est pas envoyé par une connexion non chiffrée vers un autre ordinateur. Utilisez une adresse https:// (http simple n\'est autorisé que pour localhost).';

  @override
  String get setupUnavailable =>
      'La configuration n\'est pas disponible sur ce serveur : il a déjà une société, ou la configuration est désactivée.';

  @override
  String get setupErrRedirect =>
      'Le serveur a redirigé la requête, le jeton d\'installation n\'a donc pas été transmis. Vérifiez l\'adresse du serveur (utilisez l\'adresse https:// définitive).';

  @override
  String get tutSuppliersTitle => 'Fournisseurs';

  @override
  String get tutSuppliersSummary =>
      'Casquette : acheteur. Créez deux fournisseurs et donnez-leur un tarif pour vos composants.';

  @override
  String get tutSuppliersNeedsTitle =>
      'D\'abord le Chapitre 1 (Convoyeurs & moteurs)';

  @override
  String get tutSuppliersNeedsBody =>
      'Ce chapitre nécessite les quatre produits principaux du Chapitre 1 (Convoyeurs & moteurs : MOT-3P-055, VFD-3P-055, CONV-BELT-1M) et du Chapitre 2 (Automates PLC, licences parallèles & réseau : PLC-BASE), et ne les a pas trouvés. Revenez à la carte et terminez ces chapitres d’abord.';

  @override
  String get tutSuppliersOpenTitle => 'Mettez la casquette d\'acheteur';

  @override
  String get tutSuppliersOpenBody =>
      'Vos composants doivent venir de quelque part. Ouvrez Achats dans le menu : la liste des fournisseurs est le premier segment.';

  @override
  String get tutSuppliersSupplierATitle => 'Le premier fournisseur';

  @override
  String get tutSuppliersSupplierABody =>
      'Créez un fournisseur avec le code TUT-SUP-A et le nom Voltaic Drives Ltd. Le code et le nom sont les seuls champs obligatoires ; les conditions de paiement, le numéro de TVA et les contacts peuvent suivre.';

  @override
  String get tutSuppliersSupplierBTitle => 'Un second fournisseur';

  @override
  String get tutSuppliersSupplierBBody =>
      'Un acheteur aime comparer. Créez un second fournisseur avec le code TUT-SUP-B et le nom Ironbridge Frames.';

  @override
  String get tutSuppliersOpenATitle => 'Ouvrez le premier fournisseur';

  @override
  String get tutSuppliersOpenABody =>
      'Ouvrez Voltaic Drives Ltd dans la liste. Son tarif se trouve en bas de l\'écran du fournisseur.';

  @override
  String get tutSuppliersPriceMotorTitle => 'Un prix pour le moteur';

  @override
  String get tutSuppliersPriceMotorBody =>
      'Ajoutez MOT-3P-055 au tarif : prix unitaire 120, délai 14 jours, quantité minimale de commande 5. Les commandes d\'achat s\'en servent pour préremplir leurs lignes.';

  @override
  String get tutSuppliersPriceMotorHint =>
      'Choisissez le produit avec la zone de recherche du dialogue ; tapez MOT-3P-055.';

  @override
  String get tutSuppliersPriceFrameTitle => 'Un prix pour le VFD';

  @override
  String get tutSuppliersPriceFrameBody =>
      'Même chose pour VFD-3P-055 : prix unitaire 45, délai 10 jours, quantité minimale 5.';

  @override
  String get tutSuppliersPriceControllerTitle => 'Un prix pour le contrôleur';

  @override
  String get tutSuppliersPriceControllerBody =>
      'Et PLC-BASE : prix unitaire 30, délai 7 jours, quantité minimale 5. Ce fournisseur couvre désormais les trois composants.';

  @override
  String get tutSuppliersOpenBTitle => 'Ouvrez le second fournisseur';

  @override
  String get tutSuppliersOpenBBody =>
      'Retournez à la liste et ouvrez Ironbridge Frames.';

  @override
  String get tutSuppliersPriceMotorBTitle => 'Un prix concurrent';

  @override
  String get tutSuppliersPriceMotorBBody =>
      'Donnez aussi à ce fournisseur un prix pour MOT-3P-055 : prix unitaire 135, délai 5 jours, quantité minimale 1. Plus cher mais plus rapide : c\'est le genre de choix qu\'un tarif aide à faire.';

  @override
  String get tutSuppliersDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutSuppliersDoneBody =>
      'Un fournisseur est une fiche avec conditions de paiement et contacts ; son tarif le relie à des produits avec un prix, un délai et une quantité minimale. Ensuite : commander les marchandises.';

  @override
  String get tutBuyingTitle => 'Acheter et réceptionner';

  @override
  String get tutBuyingSummary =>
      'Casquettes : acheteur et réception. Commandez les composants, envoyez la commande et réceptionnez la marchandise en deux livraisons.';

  @override
  String get tutBuyingNeedsTitle => 'D\'abord les chapitres 1 et 5';

  @override
  String get tutBuyingNeedsBody =>
      'Ce chapitre a besoin des produits du Chapitre 1 (Convoyeurs & moteurs) et du fournisseur Voltaic Drives Ltd avec son tarif du chapitre 5, et n\'a pas trouvé les produits. Terminez d\'abord ces chapitres.';

  @override
  String get tutBuyingOpenTitle => 'La liste des commandes';

  @override
  String get tutBuyingOpenBody =>
      'Ouvrez Achats. À côté de Fournisseurs se trouve un segment pour les commandes d\'achat ; ouvrez-le.';

  @override
  String get tutBuyingOrderTitle => 'Commandez les composants';

  @override
  String get tutBuyingOrderBody =>
      'Créez une commande d\'achat pour Voltaic Drives Ltd. Après le choix du fournisseur, ses articles sont listés : cochez MOT-3P-055, VFD-3P-055 et PLC-BASE, mettez la quantité à 30 pour chacun, puis enregistrez. Les prix viennent du tarif.';

  @override
  String get tutBuyingOrderHint =>
      'Choisissez d\'abord le fournisseur. Cocher une case remplit la quantité minimale de commande (ou 1) ; saisissez plutôt 30 dans le champ quantité. Le champ de filtre aide à trouver un produit.';

  @override
  String get tutBuyingOpenOrderTitle => 'L\'écran de la commande';

  @override
  String get tutBuyingOpenOrderBody =>
      'Ouvrez la commande que vous venez de créer. Une commande d\'achat est d\'abord un brouillon ; les boutons en haut suivent sa vie : approuver, envoyer, réceptionner.';

  @override
  String get tutBuyingApproveTitle => 'Approuvez la commande';

  @override
  String get tutBuyingApproveBody =>
      'Approuver est un droit distinct : un acheteur prépare des commandes qu\'un responsable libère. En tant qu\'admin, vous portez les deux casquettes : appuyez sur Approuver.';

  @override
  String get tutBuyingSendTitle => 'Envoyez-la au fournisseur';

  @override
  String get tutBuyingSendBody =>
      'Appuyez sur Envoyer. La commande est marquée comme envoyée et le fournisseur la reçoit. Dans les environnements de test et de tutoriel, le courrier sortant n\'est écrit que dans des fichiers sur le serveur : rien ne sort.';

  @override
  String get tutBuyingOpenWarehousesTitle => 'Où vont les marchandises ?';

  @override
  String get tutBuyingOpenWarehousesBody =>
      'Les marchandises ont besoin d\'une place avant d\'être réceptionnées. Ouvrez Stock et appuyez sur Entrepôts : c\'est là que sont tenus les entrepôts et leurs emplacements.';

  @override
  String get tutBuyingWarehouseTitle => 'Créer l\'entrepôt';

  @override
  String get tutBuyingWarehouseBody =>
      'Appuyez sur Nouvel entrepôt, donnez-lui le code MAIN et le nom Entrepôt principal, puis enregistrez. Un nouvel entrepôt vient avec son emplacement MAIN, où vous réceptionnerez ensuite les marchandises. Si l\'enregistrement est refusé parce que le code MAIN est déjà pris, un entrepôt inactif le détient : réactivez-le (ainsi que son emplacement) dans Stock > Entrepôts, ou donnez-lui un autre code avec son bouton de modification, puis appuyez sur Suivant.';

  @override
  String get tutBuyingWarehouseHint =>
      'Le code et le nom sont obligatoires. Si un entrepôt avec un emplacement existe déjà, cette étape est ignorée.';

  @override
  String get tutBuyingReceivePartTitle => 'La première livraison arrive';

  @override
  String get tutBuyingReceivePartBody =>
      'Mettez la casquette de réception. Appuyez sur Réceptionner les marchandises, choisissez l\'emplacement MAIN de l\'entrepôt et enregistrez 10 pièces de chaque composant, moins que commandé. La commande devient partiellement reçue.';

  @override
  String get tutBuyingReceivePartHint =>
      'Modifiez la quantité de chaque ligne dans le dialogue ; la quantité restante est indiquée à côté. Le numéro de bon de livraison est facultatif.';

  @override
  String get tutBuyingReceiveRestTitle => 'Le reste arrive';

  @override
  String get tutBuyingReceiveRestBody =>
      'Réceptionnez de la même façon les 20 pièces restantes de chaque composant. Quand tout est arrivé, la commande est entièrement reçue ; chaque livraison garde son propre bon de réception.';

  @override
  String get tutBuyingStockTitle => 'Regardez le stock';

  @override
  String get tutBuyingStockBody =>
      'Ouvrez Stock. Les 30 moteurs, VFD et automates PLC sont disponibles dans l\'entrepôt MAIN. Chaque réception a créé un mouvement de stock : la quantité reste toujours traçable.';

  @override
  String get tutBuyingDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutBuyingDoneBody =>
      'Une commande d\'achat passe de brouillon à approuvée, envoyée, reçue. Les marchandises peuvent arriver en plusieurs livraisons et chacune alimente le stock. La facture du fournisseur suit.';

  @override
  String get tutInvoicesTitle => 'Contrôler les factures';

  @override
  String get tutInvoicesSummary =>
      'Casquette : comptable. Enregistrez des factures fournisseur, lisez le rapprochement à trois, approuvez et contestez.';

  @override
  String get tutInvoicesNeedsTitle => 'D\'abord le chapitre 6';

  @override
  String get tutInvoicesNeedsBody =>
      'Ce chapitre a besoin de la commande d\'achat du chapitre 6, entièrement reçue, et elle ne l\'est pas (encore). Terminez d\'abord le chapitre 6.';

  @override
  String get tutInvoicesOpenOrderTitle => 'Retour à la commande';

  @override
  String get tutInvoicesOpenOrderBody =>
      'La facture du fournisseur arrive. Rouvrez la commande d\'achat du chapitre 6 : dès que des marchandises sont reçues, elle propose un raccourci pour enregistrer la facture.';

  @override
  String get tutInvoicesCreateTitle => 'Enregistrez la facture';

  @override
  String get tutInvoicesCreateBody =>
      'Appuyez sur Créer une facture fournisseur. Saisissez le numéro de facture du fournisseur, par exemple TUT-INV-001, et enregistrez. Les lignes sont préremplies d\'après ce qui a été commandé et reçu.';

  @override
  String get tutInvoicesCreateHint =>
      'La date de facture et l\'échéance valent par défaut aujourd\'hui et les conditions de paiement du fournisseur.';

  @override
  String get tutInvoicesMatchTitle => 'Le rapprochement à trois';

  @override
  String get tutInvoicesMatchBody =>
      'Le bandeau compare trois documents : ce qui a été commandé, reçu et facturé, ligne par ligne. Vert signifie qu\'ils concordent dans les tolérances, indiquées dans le bandeau. Appuyez sur Suivant après avoir regardé.';

  @override
  String get tutInvoicesApproveTitle => 'Approuvez la facture';

  @override
  String get tutInvoicesApproveBody =>
      'Le rapprochement est vert : appuyez sur Approuver. Une facture approuvée est prête à être payée.';

  @override
  String get tutInvoicesSecondTitle => 'Une facture suspecte';

  @override
  String get tutInvoicesSecondBody =>
      'Une seconde facture arrive de Voltaic Drives Ltd, cette fois sans commande d\'achat : dans Finance, créez une facture fournisseur pour ce fournisseur, numéro TUT-INV-002, laissez la commande vide et ajoutez une ligne avec la description Moteurs, quantité 10, prix unitaire 150.';

  @override
  String get tutInvoicesSecondHint =>
      'Le vrai prix du moteur est 120 et cette ligne n\'a aucune ligne de commande à comparer. L\'app ne permet pas de changer les prix d\'une facture liée à une commande : une facture en texte libre sert donc ici à voir un écart.';

  @override
  String get tutInvoicesMismatchTitle => 'Le rapprochement échoue';

  @override
  String get tutInvoicesMismatchBody =>
      'Le bandeau est orange : une ligne en texte libre ne peut être rapprochée de rien, elle ne peut donc être vérifiée ni avec une commande ni avec une réception. La ligne indique pourquoi. Appuyez sur Suivant après avoir regardé.';

  @override
  String get tutInvoicesDisputeTitle => 'Contestez la facture';

  @override
  String get tutInvoicesDisputeBody =>
      'Appuyez sur Contester et donnez un motif, par exemple le prix ne correspond pas à l\'accord. Une facture contestée ne peut pas être payée avant d\'être rouverte. (Un approbateur peut aussi approuver un rapprochement échoué avec un motif de dérogation, conservé sur la facture.)';

  @override
  String get tutInvoicesTolerancesTitle => 'Les tolérances';

  @override
  String get tutInvoicesTolerancesBody =>
      'L\'écart permis d\'une facture est un réglage : ouvrez le segment Réglages de Finance pour voir les tolérances de quantité et de prix en pourcentage. Regardez puis appuyez sur Suivant ; les modifier est votre choix.';

  @override
  String get tutInvoicesDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutInvoicesDoneBody =>
      'Le rapprochement à trois compare commande, réception et facture avant tout paiement. Les factures conformes sont approuvées, puis payées une fois entièrement couvertes par des paiements lettrés en Comptabilité ; les douteuses sont contestées. Ensuite : fabriquer les convoyeurs.';

  @override
  String get tutManufacturingTitle => 'Fabrication';

  @override
  String get tutManufacturingSummary =>
      'Casquettes : responsable de production et opérateur. Créez une division puis fabriquez cinq convoyeurs avec les composants.';

  @override
  String get tutManufacturingNeedsTitle => 'D\'abord les chapitres 1 à 6';

  @override
  String get tutManufacturingNeedsBody =>
      'Ce chapitre a besoin du convoyeur avec sa nomenclature (Chapitre 1 (Convoyeurs & moteurs)) et de composants en stock (chapitre 6), et n\'a pas trouvé les produits. Terminez d\'abord ces chapitres.';

  @override
  String get tutManufacturingOpenDivisionsTitle => 'Divisions';

  @override
  String get tutManufacturingOpenDivisionsBody =>
      'Le travail de production est organisé en divisions, par exemple une ligne d\'assemblage. Seul un administrateur les définit. Ouvrez Production et utilisez le bouton roue dentée en haut à droite pour atteindre les divisions.';

  @override
  String get tutManufacturingDivisionTitle => 'Créez une division';

  @override
  String get tutManufacturingDivisionBody =>
      'Ajoutez une division avec le code TUT-ASM et le nom Tutorial assembly, et cochez-vous dans la liste des membres : les membres sont les opérateurs de la division.';

  @override
  String get tutManufacturingDivisionHint =>
      'Le dialogue liste les utilisateurs de la société ; cochez la pastille à votre nom.';

  @override
  String get tutManufacturingQueueTitle => 'La file de production';

  @override
  String get tutManufacturingQueueBody =>
      'Retournez à Production. Dans l\'en-tête de la file, choisissez Mes divisions : cela montre les ordres de vos divisions plus ceux sans division, rien de non attribué n\'est caché. Vous êtes membre d\'une division, c\'est donc le réglage par défaut ; choisissez Toutes les divisions pour tout voir.';

  @override
  String get tutManufacturingReleaseTitle => 'Lancez un ordre de production';

  @override
  String get tutManufacturingReleaseBody =>
      'Appuyez sur Fabriquer pour le stock, choisissez CONV-BELT-1M et la quantité 5, puis lancez. La nomenclature est figée et les composants sont réservés. Normalement la production part d\'une ligne de commande client ; vous le verrez au chapitre 12.';

  @override
  String get tutManufacturingReleaseHint =>
      'Seuls les produits fabriqués avec une nomenclature active peuvent être lancés.';

  @override
  String get tutManufacturingAssignTitle => 'Attribuez-le à la division';

  @override
  String get tutManufacturingAssignBody =>
      'Le nouvel ordre est ouvert. Choisissez la division Tutorial assembly dans le champ Division et appuyez sur Enregistrer, pour qu\'il apparaisse dans la file de cette division.';

  @override
  String get tutManufacturingStartTitle => 'Démarrez le travail';

  @override
  String get tutManufacturingStartBody =>
      'Mettez la casquette d\'opérateur et appuyez sur Démarrer. L\'ordre passe de lancé à en cours.';

  @override
  String get tutManufacturingWarehouseTitle =>
      'Un emplacement pour les convoyeurs';

  @override
  String get tutManufacturingWarehouseBody =>
      'Les convoyeurs finis ont besoin d\'un emplacement où aller, et il n\'y a pas encore d\'entrepôt (le chapitre 6 le crée). Ouvrez Stock, appuyez sur Entrepôts et créez l\'entrepôt MAIN avec le nom Entrepôt principal, puis retournez à l\'ordre de production. Si l\'enregistrement est refusé parce que le code MAIN est déjà pris, un entrepôt inactif le détient : réactivez-le (ainsi que son emplacement) dans Stock > Entrepôts, ou donnez-lui un autre code avec son bouton de modification, puis appuyez sur Suivant.';

  @override
  String get tutManufacturingWarehouseHint =>
      'L\'emplacement MAIN est créé avec l\'entrepôt. Si un entrepôt avec un emplacement existe déjà, cette étape est ignorée.';

  @override
  String get tutManufacturingCompleteTitle => 'Terminez l\'ordre';

  @override
  String get tutManufacturingCompleteBody =>
      'Appuyez sur Terminer. Le dialogue montre la quantité produite (5) et les composants consommés. Choisissez l\'emplacement MAIN de l\'entrepôt sous Ranger dans, pour que les convoyeurs finis aient une place, et confirmez : les composants sortent du stock et cinq convoyeurs finis y entrent.';

  @override
  String get tutManufacturingCompleteHint =>
      'Laissez les valeurs prévues ; le dialogue permet d\'enregistrer rebuts ou surconsommation si la réalité diffère.';

  @override
  String get tutManufacturingStockTitle => 'Vérifiez le stock';

  @override
  String get tutManufacturingStockBody =>
      'Ouvrez Stock : CONV-BELT-1M en compte désormais 5 en stock, ses composants de nomenclature (MOT-3P-055 et VFD-3P-055) ont diminué de 5 (il en reste 25 de chaque), et PLC-BASE reste à 30. La production relie les achats aux ventes.';

  @override
  String get tutManufacturingDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutManufacturingDoneBody =>
      'Les divisions regroupent les opérateurs ; un ordre de production fige la nomenclature, réserve les composants, est démarré puis terminé et transforme les composants en produits finis. Ensuite : les prix.';

  @override
  String get tutPricesTitle => 'Prix et zones';

  @override
  String get tutPricesSummary =>
      'Casquette : responsable des ventes. Créez une zone de prix et donnez au convoyeur un prix dans deux zones.';

  @override
  String get tutPricesNeedsTitle =>
      'D\'abord le Chapitre 1 (Convoyeurs & moteurs)';

  @override
  String get tutPricesNeedsBody =>
      'Ce chapitre a besoin du convoyeur du Chapitre 1 (Convoyeurs & moteurs) et ne l\'a pas trouvé. Terminez d\'abord le Chapitre 1 (Convoyeurs & moteurs).';

  @override
  String get tutPricesOpenAdminTitle => 'Ouvrez l\'administration';

  @override
  String get tutPricesOpenAdminBody =>
      'Un prix dépend de la zone du client : un pays ou marché avec son propre tarif. Les zones se gèrent sous Administration. Ouvrez Administration et choisissez le segment Zones de prix ; la société a déjà quelques zones, à commencer par Z1.';

  @override
  String get tutPricesZoneTitle => 'Créez une zone';

  @override
  String get tutPricesZoneBody =>
      'Ajoutez une zone de prix avec le code TUT-EXPORT et le nom Zone export. Les clients reçoivent une zone plus tard, à leur création.';

  @override
  String get tutPricesZoneHint =>
      'Choisissez d\'abord le segment Zones de prix en haut de la page Administration.';

  @override
  String get tutPricesOpenCartTitle => 'Ouvrir le convoyeur';

  @override
  String get tutPricesOpenCartBody =>
      'Ouvrez le produit CONV-BELT-1M depuis la liste Produits. Son premier onglet, Prix, contient les prix par zone.';

  @override
  String get tutPricesPriceExportTitle => 'Un prix dans la nouvelle zone';

  @override
  String get tutPricesPriceExportBody =>
      'Appuyez sur Nouveau prix, choisissez la zone TUT-EXPORT, saisissez le prix unitaire 1450 (hors TVA) et enregistrez.';

  @override
  String get tutPricesPriceExportHint =>
      'La date de début de validité est aujourd\'hui par défaut ; une date ultérieure programme un changement de prix.';

  @override
  String get tutPricesPriceHomeTitle => 'Un prix dans une autre zone';

  @override
  String get tutPricesPriceHomeBody =>
      'Ajoutez un second prix pour le convoyeur dans l\'une des zones existantes, par exemple Z1 à 1200. Le même produit peut maintenant coûter différemment selon la zone du client.';

  @override
  String get tutPricesDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutPricesDoneBody =>
      'Une zone de prix regroupe les clients qui ont le même tarif et un produit a un prix par zone et par date. Les devis prennent le prix de la zone du client. Ensuite : un nouveau client écrit.';

  @override
  String get tutCustomerTitle => 'Un nouveau client écrit';

  @override
  String get tutCustomerSummary =>
      'Casquettes : ventes et helpdesk. Un e-mail client devient un ticket ; l\'expéditeur est nouveau : vous demandez les coordonnées de la société et créez le client.';

  @override
  String get tutCustomerNeedsTitle => 'D\'abord le chapitre 9';

  @override
  String get tutCustomerNeedsBody =>
      'Ce chapitre a besoin de la zone de prix TUT-EXPORT du chapitre 9 (le nouveau client la reçoit) et ne l\'a pas trouvée. Terminez d\'abord les chapitres précédents.';

  @override
  String get tutCustomerMail1Title => 'Un e-mail arrive';

  @override
  String get tutCustomerMail1Body =>
      'Quelqu\'un que vous ne connaissez pas demande un devis pour votre convoyeur. Une vraie boîte aux lettres livrerait le message elle-même ; ici le bouton ci-dessous joue le client et remet un e-mail tout prêt (de Maya Okafor, example.test) au helpdesk, exactement comme l\'importateur de courrier.';

  @override
  String get tutCustomerMail1Action => 'Simuler l\'e-mail du client';

  @override
  String get tutCustomerOpenHelpdeskTitle => 'Le ticket';

  @override
  String get tutCustomerOpenHelpdeskBody =>
      'Chaque message entrant devient un ticket. Ouvrez Helpdesk : le ticket de Maya Okafor est dans la liste.';

  @override
  String get tutCustomerOpenTicketTitle => 'Ouvrez le ticket';

  @override
  String get tutCustomerOpenTicketBody =>
      'Ouvrez le ticket. La conversation est à gauche, ses propriétés à droite. Aucun client n\'est encore lié, car personne avec cette adresse n\'existe dans le système.';

  @override
  String get tutCustomerReplyTitle => 'Demandez les coordonnées';

  @override
  String get tutCustomerReplyBody =>
      'Répondez à Maya : remerciez-la et demandez la raison sociale, le numéro de TVA et l\'adresse, puis appuyez sur Envoyer. La réponse est mise en file pour le worker de courrier. Dans les environnements de test et de tutoriel, le courrier sortant n\'est écrit que dans des fichiers du serveur : Maya ne reçoit rien.';

  @override
  String get tutCustomerReplyHint =>
      'Vérifiez que l\'onglet Réponse (pas Note interne) est sélectionné au-dessus de la zone de message.';

  @override
  String get tutCustomerMail2Title => 'Le client répond';

  @override
  String get tutCustomerMail2Body =>
      'Utilisez le bouton pour jouer la réponse de Maya. C\'est une réponse à son premier message : elle arrive dans le même ticket comme nouveau message, avec raison sociale, numéro de TVA et adresse.';

  @override
  String get tutCustomerMail2Action => 'Simuler l\'e-mail du client';

  @override
  String get tutCustomerReadDetailsTitle => 'Lisez les coordonnées';

  @override
  String get tutCustomerReadDetailsBody =>
      'Retournez au ticket (rouvrez-le s\'il n\'affiche pas encore le nouveau message) et lisez la réponse de Maya : société Brightwheel Logistics BV, numéro de TVA BE0123456749, Voorbeeldlaan 12, 9000 Gand, Belgique. Appuyez sur Suivant quand vous les avez.';

  @override
  String get tutCustomerCreateCustomerTitle => 'Créez le client';

  @override
  String get tutCustomerCreateCustomerBody =>
      'Dans les propriétés du ticket, appuyez sur Nouveau client. Saisissez le nom Brightwheel Logistics BV, un code comme TUT-CUST, le numéro de TVA, l\'adresse, et choisissez la zone de prix TUT-EXPORT. Le ticket est lié au nouveau client à l\'enregistrement.';

  @override
  String get tutCustomerCreateCustomerHint =>
      'Rue Voorbeeldlaan 12, code postal 9000, ville Gand, pays BE. La langue et les conditions de paiement peuvent rester telles quelles.';

  @override
  String get tutCustomerLinkedTitle => 'Associez le client';

  @override
  String get tutCustomerLinkedBody =>
      'Le ticket devrait être associé automatiquement au nouveau client. Si ce n’est pas le cas, sélectionnez Brightwheel Logistics BV dans le champ Client et enregistrez les modifications. Le tutoriel reprend une fois le lien enregistré.';

  @override
  String get tutCustomerDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutCustomerDoneBody =>
      'Le courrier entrant devient des tickets, une réponse demande au client ce qui manque, et un client peut être créé depuis le ticket pour que tout reste lié. Ensuite : le devis.';

  @override
  String get tutQuotationTitle => 'Le devis';

  @override
  String get tutQuotationSummary =>
      'Casquette : commercial. Proposez 8 convoyeurs au nouveau client, obtenez l\'avis de la production sur le délai et envoyez.';

  @override
  String get tutQuotationNeedsTitle => 'D\'abord le chapitre 10';

  @override
  String get tutQuotationNeedsBody =>
      'Ce chapitre a besoin du client Brightwheel Logistics BV du chapitre 10 et ne l\'a pas trouvé. Terminez d\'abord le chapitre 10.';

  @override
  String get tutQuotationOpenQuotationsTitle => 'Devis';

  @override
  String get tutQuotationOpenQuotationsBody =>
      'Ouvrez Devis dans le menu. Cette liste contient chaque devis avec son numéro, son client et son statut.';

  @override
  String get tutQuotationCreateTitle => 'Rédigez le devis';

  @override
  String get tutQuotationCreateBody =>
      'Appuyez sur Nouvelle offre, choisissez Brightwheel Logistics BV, ajoutez CONV-BELT-1M en quantité 8 et enregistrez le brouillon. Le prix unitaire vient de la zone de prix du client, TUT-EXPORT : ce sont les 1450 saisis au chapitre 9.';

  @override
  String get tutQuotationCreateHint =>
      'Utilisez la recherche de produit dans les lignes ; tapez CONV-BELT-1M. Si le client n\'est pas présélectionné, cherchez Brightwheel.';

  @override
  String get tutQuotationLeadTitle => 'Combien de temps cela prendra-t-il ?';

  @override
  String get tutQuotationLeadBody =>
      'La client a demandé un délai de livraison. Franchement : l\'app ne calcule pas encore automatiquement les délais et un devis n\'a pas de champ date de livraison. Demandez donc à la production (mettez cette casquette, regardez la file de production et les composants en stock) et écrivez la réponse dans les notes du devis, par exemple : livraison environ 3 semaines après commande. Enregistrez le brouillon.';

  @override
  String get tutQuotationLeadHint =>
      'Sur une commande vous pouvez poser une question à la production sous forme de ticket (vu au chapitre 12) ; les devis n\'ont pas encore ce bouton.';

  @override
  String get tutQuotationSendTitle => 'Envoyez le devis';

  @override
  String get tutQuotationSendBody =>
      'Appuyez sur Marquer comme envoyé. Dès lors le devis est figé : il ne peut plus qu\'être accepté, refusé ou révisé. (Ce bouton n\'envoie pas de courrier ; vous envoyez le PDF vous-même ou répondez dans le ticket.)';

  @override
  String get tutQuotationPdfTitle => 'Le PDF';

  @override
  String get tutQuotationPdfBody =>
      'Le bouton PDF montre le devis tel que le client le verrait. Il est produit sur le serveur avec un outil de composition ; sans cet outil sur le serveur vous obtenez un message d\'erreur, sans autre conséquence. Regardez si vous voulez, puis appuyez sur Suivant.';

  @override
  String get tutQuotationPdfHint =>
      'Rien ne casse si le PDF échoue : le devis est déjà envoyé.';

  @override
  String get tutQuotationDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutQuotationDoneBody =>
      'Un devis prend le prix de la zone du client, porte des notes et se fige à l\'envoi. Les délais restent votre appréciation, avec la production. Ensuite : le client veut une modification.';

  @override
  String get tutChangeTitle => 'Modification, commande, production';

  @override
  String get tutChangeSummary =>
      'Casquettes : ventes et production. Révisez le devis, transformez-le en commande, fabriquez les convoyeurs et quelques-uns de plus pour le stock.';

  @override
  String get tutChangeNeedsTitle => 'D\'abord le chapitre 11';

  @override
  String get tutChangeNeedsBody =>
      'Ce chapitre a besoin du devis envoyé au chapitre 11 et ne l\'a pas trouvé. Terminez d\'abord le chapitre 11.';

  @override
  String get tutChangeMail3Title => 'Le client répond de nouveau';

  @override
  String get tutChangeMail3Body =>
      'Maya est satisfaite du devis mais veut 10 convoyeurs au lieu de 8. Utilisez le bouton pour jouer son e-mail ; il rejoint le même ticket.';

  @override
  String get tutChangeMail3Action => 'Simuler l\'e-mail du client';

  @override
  String get tutChangeOpenQuoteTitle => 'Ouvrez le devis envoyé';

  @override
  String get tutChangeOpenQuoteBody =>
      'Un devis envoyé est figé : une modification passe par une nouvelle révision. Ouvrez le devis du chapitre 11.';

  @override
  String get tutChangeReviseTitle => 'Créez une révision';

  @override
  String get tutChangeReviseBody =>
      'Appuyez sur Nouvelle révision et choisissez Garder les prix convenus. L\'ancienne révision est marquée remplacée et un nouveau brouillon avec le même numéro s\'ouvre.';

  @override
  String get tutChangeReviseHint =>
      'Mettre à jour les prix recalculerait avec le tarif du jour ; ici le client garde le prix convenu.';

  @override
  String get tutChangeEditTitle => 'Modifiez la quantité';

  @override
  String get tutChangeEditBody =>
      'Mettez la quantité de CONV-BELT-1M à 10 et enregistrez le brouillon.';

  @override
  String get tutChangeEditHint =>
      'Les notes de la première révision ont été copiées ; adaptez-les si le délai change.';

  @override
  String get tutChangeSendTitle => 'Envoyez la révision';

  @override
  String get tutChangeSendBody =>
      'Marquez la nouvelle révision comme envoyée, comme avant.';

  @override
  String get tutChangeAcceptTitle => 'Le client accepte';

  @override
  String get tutChangeAcceptBody =>
      'Maya est d\'accord avec la nouvelle révision : appuyez sur Acceptée pour l\'enregistrer.';

  @override
  String get tutChangeConvertTitle => 'Transformez-le en commande client';

  @override
  String get tutChangeConvertBody =>
      'Appuyez sur Convertir en commande. Une commande client brouillon est créée à partir de la révision acceptée et s\'ouvre.';

  @override
  String get tutChangeConvertHint =>
      'Le dialogue demande la référence propre du client ; saisissez par exemple TUT-PO-1 ou laissez vide.';

  @override
  String get tutChangeOpenOrderTitle => 'La commande client';

  @override
  String get tutChangeOpenOrderBody =>
      'Si la commande ne s\'est pas ouverte seule, ouvrez-la depuis Commandes. Elle contient les 10 convoyeurs, le prix et la référence client. Les commandes passent de brouillon à envoyée puis confirmée.';

  @override
  String get tutChangeSendOrderTitle => 'Envoyez la confirmation de commande';

  @override
  String get tutChangeSendOrderBody =>
      'Appuyez sur Envoyer la confirmation de commande. La commande passe à envoyée : le client peut maintenant la confirmer.';

  @override
  String get tutChangeSendOrderHint =>
      'Produire le document de confirmation demande l\'outil de composition du serveur ; s\'il manque, le serveur refuse cette étape et il faut un serveur qui l\'a pour continuer.';

  @override
  String get tutChangeConfirmTitle => 'Confirmez au nom du client';

  @override
  String get tutChangeConfirmBody =>
      'Maya a déjà dit oui par e-mail : appuyez sur Confirmer au nom du client et ajoutez une note comme confirmé par e-mail. La commande est confirmée et peut aller en production.';

  @override
  String get tutChangeReleaseTitle => 'À lancer';

  @override
  String get tutChangeReleaseBody =>
      'Mettez la casquette de production. Ouvrez Production > À lancer : la ligne de commande confirmée avec 10 convoyeurs attend. Appuyez sur Lancer en production pour créer l\'ordre de production de cette ligne.';

  @override
  String get tutChangeStartTitle => 'Démarrez la production';

  @override
  String get tutChangeStartBody =>
      'Appuyez sur Démarrer sur le nouvel ordre de production.';

  @override
  String get tutChangeWarehouseTitle => 'Un emplacement pour les convoyeurs';

  @override
  String get tutChangeWarehouseBody =>
      'Les convoyeurs finis ont besoin d\'un emplacement où aller, et il n\'y a pas encore d\'entrepôt (le chapitre 6 le crée). Ouvrez Stock, appuyez sur Entrepôts et créez l\'entrepôt MAIN avec le nom Entrepôt principal, puis retournez à l\'ordre de production. Si l\'enregistrement est refusé parce que le code MAIN est déjà pris, un entrepôt inactif le détient : réactivez-le (ainsi que son emplacement) dans Stock > Entrepôts, ou donnez-lui un autre code avec son bouton de modification, puis appuyez sur Suivant.';

  @override
  String get tutChangeWarehouseHint =>
      'L\'emplacement MAIN est créé avec l\'entrepôt. Si un entrepôt avec un emplacement existe déjà, cette étape est ignorée.';

  @override
  String get tutChangeCompleteTitle => 'Terminez la production';

  @override
  String get tutChangeCompleteBody =>
      'Appuyez sur Terminer, choisissez l\'emplacement MAIN de l\'entrepôt sous Ranger dans et confirmez les 10 convoyeurs. Les composants sont consommés et les convoyeurs vont à la commande.';

  @override
  String get tutChangeReadyTitle => 'Prêt à expédier';

  @override
  String get tutChangeReadyBody =>
      'Rouvrez la commande : toutes ses lignes produites, elle est prête à expédier. La livraison et la facture au client suivent au chapitre 15. Appuyez sur Suivant.';

  @override
  String get tutChangeStockTitle => 'Quelques-uns de plus pour le stock';

  @override
  String get tutChangeStockBody =>
      'La production devance souvent les commandes. Ouvrez Production, appuyez sur Fabriquer pour le stock et lancez encore 4 convoyeurs CONV-BELT-1M. Sans commande ils arrivent simplement en stock à la fin.';

  @override
  String get tutChangeStockHint =>
      'Vous pouvez démarrer et terminer cet ordre comme au chapitre 8, ou le laisser lancé.';

  @override
  String get tutChangeDoneTitle => 'Bravo : toute l\'histoire';

  @override
  String get tutChangeDoneBody =>
      'Vous êtes passé des fournisseurs aux achats, factures, production, prix, un ticket, un nouveau client, un devis révisé, une commande et la production pour la commande et pour le stock. Et ensuite : le chapitre 15 livre et facture cette commande ; réparations, service terrain et rapports ont chacun leur entrée de menu. Tout chapitre peut être rejoué depuis la carte des chapitres ; les étapes déjà faites sont sautées.';

  @override
  String get tutHelpdeskTitle => 'Traiter un ticket';

  @override
  String get tutHelpdeskSummary =>
      'Casquette : agent du helpdesk. Sur le ticket du chapitre 10 : une note interne, une étiquette, le temps passé et une escalade.';

  @override
  String get tutHelpdeskNeedsTitle => 'D\'abord le chapitre 10';

  @override
  String get tutHelpdeskNeedsBody =>
      'Ce chapitre travaille sur le ticket créé par l\'e-mail de Maya au chapitre 10 et ne l\'a pas trouvé. Terminez d\'abord le chapitre 10.';

  @override
  String get tutHelpdeskNoteTitle => 'Laisser une note interne';

  @override
  String get tutHelpdeskNoteBody =>
      'Ouvrez le ticket, passez à Note interne et écrivez ce qu\'un collègue doit savoir, par exemple que le client veut un devis pour 8 convoyeurs. Appuyez sur Ajouter une note. Le client ne voit jamais une note.';

  @override
  String get tutHelpdeskNoteHint =>
      'Choisissez Note interne au-dessus de la zone de message ; avec Réponse, le texte partirait chez le client.';

  @override
  String get tutHelpdeskTagTitle => 'Ajouter une étiquette';

  @override
  String get tutHelpdeskTagBody =>
      'Les étiquettes regroupent les tickets pour les listes et les rapports. Ajoutez l\'étiquette « devis » à ce ticket dans le panneau de détails.';

  @override
  String get tutHelpdeskTimeTitle => 'Enregistrer le temps passé';

  @override
  String get tutHelpdeskTimeBody =>
      'Ajoutez une entrée de temps de 15 minutes avec une courte remarque. Marquez-la facturable si elle serait facturée au client.';

  @override
  String get tutHelpdeskEscalateTitle => 'Escalader le ticket';

  @override
  String get tutHelpdeskEscalateBody =>
      'Certains tickets demandent plus d\'attention que vous ne pouvez en donner. Escaladez celui-ci : indiquez un motif, choisissez une personne ou une équipe et, si vous voulez, relevez la priorité d\'un cran. Ils sont prévenus aussitôt.';

  @override
  String get tutHelpdeskEscalateHint =>
      'Dans les détails du ticket, faites défiler jusqu’aux actions et choisissez Escalader. Sur un écran étroit, ouvrez d’abord les détails du ticket. Le motif est obligatoire.';

  @override
  String get tutHelpdeskTourTitle => 'Réponses préparées';

  @override
  String get tutHelpdeskTourBody =>
      'C\'est ici que l\'équipe garde ses réponses préparées : des réponses réutilisables par équipe et par langue que le ticket suggère pendant que vous écrivez. Les rapports, les règles d\'automatisation et les réglages (heures ouvrables, SLA, boîtes mail) sont à côté. Regardez autour de vous, puis appuyez sur Suivant.';

  @override
  String get tutHelpdeskDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutHelpdeskDoneBody =>
      'Les notes internes restent en interne, les étiquettes et les temps rendent le travail visible dans les listes et les rapports, et une escalade amène le ticket devant la bonne personne.';

  @override
  String get tutInvoicesOpenSecondTitle => 'Ouvrez la facture suspecte';

  @override
  String get tutInvoicesOpenSecondBody =>
      'Ouvrez la facture TUT-INV-002, celle que vous venez d\'enregistrer, depuis la liste de Finance.';

  @override
  String get adminIdentityProviders => 'Fournisseurs d\'identité';

  @override
  String get idpIntro =>
      'Les fournisseurs d\'identité décident qui peut se connecter à TradoCraft. Les personnes sont toujours créées dans l\'ERP ; le fournisseur prouve seulement qui elles sont.';

  @override
  String idpPrimaryCompany(String name) {
    return 'Société principale : $name';
  }

  @override
  String get idpPrimaryNote =>
      'Seuls les administrateurs de la société principale de l\'installation peuvent modifier ces paramètres.';

  @override
  String get idpReadOnlyNotice =>
      'Vous n\'êtes pas administrateur de la société principale de l\'installation : ces paramètres ne sont pas disponibles pour vous. Demandez à un administrateur de cette société.';

  @override
  String get idpAdd => 'Ajouter un fournisseur';

  @override
  String get idpNone => 'Aucun fournisseur d\'identité configuré.';

  @override
  String get idpEnabled => 'Activé';

  @override
  String get idpDisabled => 'Désactivé';

  @override
  String get idpSourceEnv => 'Environnement du serveur';

  @override
  String get idpSourceDatabase => 'Enregistré dans l\'application';

  @override
  String get idpEnvExplain =>
      'Défini par OIDC_ISSUER / OIDC_AUDIENCE du serveur. Non modifiable ici ; reste disponible comme solution de secours.';

  @override
  String idpRuleVerified(String claim) {
    return 'Associe par e-mail quand la déclaration $claim est vraie';
  }

  @override
  String get idpRuleTrust =>
      'Associe par e-mail et fait confiance à l\'adresse du fournisseur';

  @override
  String get idpRuleSubject =>
      'Seulement les sujets existants : pas d\'association par e-mail';

  @override
  String idpRuleDomains(String domains) {
    return 'seulement pour $domains';
  }

  @override
  String get idpAddTitle => 'Ajouter un fournisseur d\'identité';

  @override
  String get idpEditTitle => 'Modifier le fournisseur d\'identité';

  @override
  String get idpPreset => 'Partir de';

  @override
  String get idpPresetEntra => 'Microsoft Entra ID';

  @override
  String get idpPresetGoogle => 'Google';

  @override
  String get idpPresetGeneric => 'OpenID Connect générique';

  @override
  String get idpTenantId => 'Identifiant du tenant (annuaire)';

  @override
  String get idpAudienceEntraHint =>
      'L\'identifiant d\'application (client) de votre inscription Entra';

  @override
  String get idpFieldName => 'Nom';

  @override
  String get idpFieldIssuer => 'URL de l\'émetteur';

  @override
  String get idpFieldAudience => 'Audience';

  @override
  String get idpFieldClientId =>
      'Identifiant client (client public, sans secret)';

  @override
  String get idpFieldScopes => 'Scopes';

  @override
  String get idpFieldTokenUse =>
      'Jeton à envoyer (pas encore utilisé pour la connexion)';

  @override
  String get idpTokenUseIdTitle => 'Jeton d\'identité';

  @override
  String get idpTokenUseIdBody =>
      'Par défaut. Fonctionne avec Keycloak et la plupart des fournisseurs OpenID Connect : l\'audience est l\'identifiant client.';

  @override
  String get idpTokenUseAccessTitle => 'Jeton d\'accès';

  @override
  String get idpTokenUseAccessBody =>
      'Pour Microsoft Entra ID : le jeton d\'accès de votre propre API (scope api://<client-id>/access_as_user).';

  @override
  String get idpFieldEmailClaim => 'Déclaration de l\'e-mail';

  @override
  String get idpFieldVerifiedClaim => 'Déclaration de vérification';

  @override
  String get idpFieldDomains => 'Domaines e-mail autorisés';

  @override
  String get idpDomainsHint =>
      'Saisissez un domaine puis Entrée, par exemple example.com';

  @override
  String get idpAdvanced => 'Avancé';

  @override
  String get idpAlgorithms => 'Algorithmes de signature acceptés';

  @override
  String get idpEmailRuleTitle =>
      'Comment une adresse e-mail peut-elle servir à associer une personne ?';

  @override
  String get idpRuleVerifiedTitle =>
      'Exiger une déclaration vérifiée (recommandé)';

  @override
  String get idpRuleVerifiedBody =>
      'La première connexion n\'est associée à l\'utilisateur ERP ayant la même adresse e-mail que si le jeton contient une déclaration, comme email_verified, indiquant que le fournisseur a vérifié cette adresse. Risque : si le fournisseur ne vérifie pas vraiment les adresses, la déclaration ne vaut rien et un inconnu pourrait prendre la place d\'un utilisateur.';

  @override
  String get idpRuleTrustTitle =>
      'Faire confiance à l\'adresse e-mail du fournisseur';

  @override
  String get idpRuleTrustBody =>
      'L\'adresse du jeton est acceptée sans déclaration de vérification. À réserver à un annuaire dont votre société contrôle toutes les adresses, comme un tenant Entra unique, avec des domaines autorisés. Risque : si les personnes peuvent définir leur propre adresse chez le fournisseur, elles peuvent se connecter comme n\'importe quel utilisateur.';

  @override
  String get idpRuleSubjectTitle => 'Seulement les sujets existants';

  @override
  String get idpRuleSubjectBody =>
      'Personne n\'est associé par e-mail. Un administrateur associe chaque utilisateur à une identité chez le fournisseur (Utilisateurs, Lier l\'identité). Le plus sûr, mais plus de travail.';

  @override
  String get idpEntraAdvice =>
      'Entra ID : soit faire confiance à l\'adresse du fournisseur et lister vos domaines autorisés (un tenant ne contient que vos propres personnes), soit exiger la déclaration xms_edov, qu\'Entra n\'envoie que si vous l\'ajoutez comme déclaration facultative dans l\'inscription de l\'application.';

  @override
  String get idpErrName => 'Un nom est obligatoire.';

  @override
  String get idpErrIssuer => 'L\'émetteur doit être une URL https://.';

  @override
  String get idpErrAudience => 'L\'audience est obligatoire.';

  @override
  String idpErrDomain(String domain) {
    return '$domain ne ressemble pas à un domaine.';
  }

  @override
  String get idpErrAlgorithms => 'Sélectionnez au moins un algorithme.';

  @override
  String idpSaveRefused(String reason) {
    return 'Le serveur a refusé ces paramètres : $reason';
  }

  @override
  String get idpSaved => 'Fournisseur d\'identité enregistré';

  @override
  String get idpDeleted => 'Fournisseur d\'identité supprimé';

  @override
  String idpDeleteConfirm(String name) {
    return 'Supprimer le fournisseur d\'identité $name ? Les personnes qui s\'y connectent ne le pourront plus.';
  }

  @override
  String get idpLockoutTitle => 'Cela peut bloquer des personnes';

  @override
  String get idpLockoutLast =>
      'C\'est le dernier fournisseur d\'identité activé et le serveur n\'a pas de solution de secours OIDC_ISSUER. Si vous continuez, personne ne pourra se connecter tant que la configuration du serveur n\'est pas corrigée.';

  @override
  String get idpLockoutOwn =>
      'Vous êtes connecté via ce fournisseur. Si vous continuez, vous serez déconnecté et ne pourrez vous reconnecter que si un autre fournisseur vous accepte.';

  @override
  String get idpLockoutContinue => 'Continuer quand même';

  @override
  String get idpTest => 'Tester';

  @override
  String get idpTestSampleToken => 'Jeton d\'exemple (facultatif)';

  @override
  String get idpTestSampleHint =>
      'Collez un jeton d\'accès d\'une personne de ce fournisseur pour voir comment il serait traité.';

  @override
  String get idpTestNothing =>
      'Le test lit seulement le fournisseur et vérifie le jeton. Rien n\'est associé ni enregistré.';

  @override
  String idpTestFailed(String error) {
    return 'Impossible de lire le fournisseur : $error';
  }

  @override
  String get idpTestDiscovery => 'Document de découverte joignable';

  @override
  String get idpTestIssuerMatch =>
      'L\'émetteur correspond au document de découverte';

  @override
  String idpTestKeys(int count, String algorithms) {
    return '$count clés de signature, algorithmes : $algorithms';
  }

  @override
  String idpTestClaims(String claims) {
    return 'Déclarations que le fournisseur dit prendre en charge : $claims';
  }

  @override
  String get idpTestToken => 'Jeton d\'exemple';

  @override
  String get idpTestSignature => 'Signature';

  @override
  String get idpTestAudience => 'Audience';

  @override
  String get idpTestExpiry => 'Non expiré';

  @override
  String get idpTestOk => 'OK';

  @override
  String get idpTestNotOk => 'Échec';

  @override
  String idpTestEmail(String email) {
    return 'E-mail trouvé : $email';
  }

  @override
  String get idpTestNoEmail => 'Aucune adresse e-mail trouvée dans le jeton';

  @override
  String get idpTestVerified =>
      'Le fournisseur marque l\'adresse comme vérifiée';

  @override
  String get idpTestNotVerified =>
      'L\'adresse n\'est pas marquée comme vérifiée';

  @override
  String idpBindWould(String email) {
    return 'Se connecterait en tant que $email';
  }

  @override
  String idpBindExisting(String email) {
    return 'Déjà associé à $email';
  }

  @override
  String idpBindRefused(String reason) {
    return 'Serait refusé : $reason';
  }

  @override
  String get idpLinkIdentity => 'Lier l\'identité';

  @override
  String idpLinkTitle(String name) {
    return 'Lier l\'identité de $name';
  }

  @override
  String get idpLinkExplain =>
      'Nécessaire seulement pour les fournisseurs avec la règle « Seulement les sujets existants ». Choisissez le fournisseur et saisissez le sujet (la déclaration sub) de cette personne chez lui. Laissez vide pour supprimer l\'association.';

  @override
  String get idpLinkProvider => 'Fournisseur';

  @override
  String get idpLinkSubject => 'Sujet (sub)';

  @override
  String get idpLinkNoProviders =>
      'Aucun fournisseur d\'identité n\'est encore enregistré dans l\'application.';

  @override
  String get idpLinkSaved => 'Association d\'identité enregistrée';

  @override
  String get idpLinkCleared => 'Association d\'identité supprimée';

  @override
  String tutActionFailed(String reason) {
    return 'Impossible d\'envoyer l\'e-mail simulé : $reason. Réessayez.';
  }

  @override
  String get tutActionForbidden =>
      'Vous n\'avez pas le droit d\'importer des e-mails dans le helpdesk (il faut le droit d\'écriture du helpdesk). Demandez à un administrateur ou connectez-vous comme tel, puis réessayez.';

  @override
  String workerDownBanner(String since) {
    return 'Le traitement en arrière-plan ne fonctionne plus depuis le $since : les e-mails ne sont ni envoyés ni relevés et les dépassements de SLA ne sont pas escaladés.';
  }

  @override
  String get workerNeverSeenBanner =>
      'Aucun traitement en arrière-plan n\'a encore fonctionné : les e-mails ne sont ni envoyés ni relevés et les dépassements de SLA ne sont pas escaladés.';

  @override
  String get workerBannerSemantics => 'Traitement en arrière-plan';

  @override
  String get vatLookup => 'Rechercher dans VIES';

  @override
  String get vatValid =>
      'Le format et les chiffres de contrôle sont corrects. Cela ne prouve pas que le numéro est enregistré.';

  @override
  String get vatFormatOk =>
      'Le format est correct. Les chiffres de contrôle de ce pays ne sont pas vérifiés ici.';

  @override
  String get vatBadFormat =>
      'Ceci n\'a pas la forme d\'un numéro de TVA de ce pays.';

  @override
  String get vatBadChecksum =>
      'Les chiffres de contrôle ne correspondent pas : vérifiez s\'il y a une faute de frappe.';

  @override
  String get vatNotChecked =>
      'Ce n\'est pas un numéro de TVA de l\'UE : il n\'est pas vérifié.';

  @override
  String vatDuplicates(String records) {
    return 'Également utilisé par : $records';
  }

  @override
  String vatInactive(String record) {
    return '$record (inactif)';
  }

  @override
  String get viesValid => 'Enregistré et actif dans VIES.';

  @override
  String get viesInvalid => 'VIES ne connaît pas ce numéro.';

  @override
  String viesUnavailable(String reason) {
    return 'VIES n\'a pas pu répondre ($reason). Saisissez les données à la main.';
  }

  @override
  String get viesDisabled => 'La recherche VIES est désactivée sur ce serveur.';

  @override
  String get viesFilled => 'Champs vides remplis depuis VIES.';

  @override
  String get viesNoDetails => 'L\'État membre ne communique ni nom ni adresse.';

  @override
  String get adminAuditTrail => 'Journal d\'audit';

  @override
  String get auditRecordType => 'Type d\'enregistrement';

  @override
  String get auditAllRecords => 'Tous';

  @override
  String get auditAction => 'Action';

  @override
  String get auditFrom => 'Du';

  @override
  String get auditTo => 'Au';

  @override
  String get auditClearDates => 'Réinitialiser les dates';

  @override
  String get auditSystem => 'Système';

  @override
  String get auditNoEvents => 'Aucun événement trouvé.';

  @override
  String get auditLoadMore => 'Charger les événements plus anciens';

  @override
  String get auditHistory => 'Historique';

  @override
  String auditHistoryTitle(String name) {
    return 'Historique de $name';
  }

  @override
  String get auditNoDetails => 'Aucun détail n\'a été enregistré.';

  @override
  String get mailboxes => 'Boîtes aux lettres';

  @override
  String get newMailbox => 'Nouvelle boîte aux lettres';

  @override
  String get mailboxesEmpty =>
      'Aucune boîte aux lettres pour l\'instant. Les e-mails sont relevés et envoyés avec les réglages du traitement en arrière-plan.';

  @override
  String get mailboxRefresh => 'Actualiser l\'état';

  @override
  String get mailboxAddress => 'Adresse e-mail';

  @override
  String get mailboxKind => 'Connexion';

  @override
  String get mailboxKindGraph => 'Microsoft 365 (Exchange Online)';

  @override
  String get mailboxKindImap => 'IMAP et SMTP';

  @override
  String get mailboxTenantId => 'ID du locataire (tenant)';

  @override
  String get mailboxClientId => 'ID d\'application (client)';

  @override
  String get mailboxUsername => 'Nom d\'utilisateur';

  @override
  String get mailboxImapHost => 'Serveur IMAP';

  @override
  String get mailboxImapPort => 'Port IMAP';

  @override
  String get mailboxImapFolder => 'Dossier';

  @override
  String get mailboxImapTls => 'Connexion IMAP chiffrée (TLS)';

  @override
  String get mailboxSmtpHost => 'Serveur SMTP';

  @override
  String get mailboxSmtpPort => 'Port SMTP';

  @override
  String get mailboxSmtpSecurity => 'Chiffrement SMTP';

  @override
  String get mailboxSmtpNone => 'Aucun';

  @override
  String get mailboxSecretRef => 'Nom du secret';

  @override
  String mailboxSecretHelp(String variable) {
    return 'Le mot de passe ou le secret client n\'est pas enregistré ici. Définissez-le sur le serveur dans la variable $variable du traitement en arrière-plan.';
  }

  @override
  String get mailboxTeam => 'Équipe pour les nouveaux tickets';

  @override
  String get mailboxTeamDefault => 'L\'équipe par défaut';

  @override
  String get mailboxInbound => 'Relever les e-mails entrants';

  @override
  String get mailboxDefault =>
      'Boîte par défaut : pour les e-mails système et les tickets sans boîte aux lettres';

  @override
  String get mailboxDefaultBadge => 'par défaut';

  @override
  String get mailboxSendOnly => 'Envoi uniquement';

  @override
  String get mailboxNeverPolled => 'Aucun e-mail relevé pour l\'instant';

  @override
  String mailboxLastOk(String when) {
    return 'E-mails relevés pour la dernière fois le $when';
  }

  @override
  String mailboxError(String error) {
    return 'Problème lors de la relève des e-mails : $error';
  }

  @override
  String mailboxDeleteConfirm(String name) {
    return 'Supprimer la boîte aux lettres $name ? Ses tickets sont conservés. Les réponses partent alors par la boîte par défaut.';
  }

  @override
  String get productionWorkCentres => 'Postes de travail';

  @override
  String get productionWorkCentreAdd => 'Ajouter un poste de travail';

  @override
  String get productionWorkCentreEdit => 'Modifier le poste de travail';

  @override
  String get productionWorkCentreCapacity => 'Capacité (unités en parallèle)';

  @override
  String get productionWorkCentreCost => 'Coût par heure';

  @override
  String productionWorkCentreOpenOps(String count) {
    return '$count opérations ouvertes';
  }

  @override
  String get productionWorkCentreEmpty =>
      'Aucun poste de travail. Ajoutez les machines et établis sur lesquels vos opérations s\'exécutent.';

  @override
  String get productionWorkingHours => 'Horaires de travail';

  @override
  String get productionHoursDefault =>
      'Pas d\'horaires propres : du lundi au vendredi 08:00–12:00 et 13:00–17:00.';

  @override
  String get productionHoursAddBlock => 'Ajouter une plage';

  @override
  String get productionClosures => 'Fermetures';

  @override
  String get productionClosureAdd => 'Ajouter une fermeture';

  @override
  String get productionClosureWholePlant => 'Toute l\'usine';

  @override
  String get productionClosureKind => 'Type';

  @override
  String get productionClosureMaintenance => 'Maintenance';

  @override
  String get productionClosureHoliday => 'Jour férié';

  @override
  String get productionClosureOther => 'Autre';

  @override
  String get productionClosureEmpty => 'Aucune fermeture.';

  @override
  String get productionCapacity => 'Capacité';

  @override
  String get productionCapacityLegend =>
      'Charge des opérations ouvertes face à ce que chaque poste peut travailler. Rouge : surchargé.';

  @override
  String get productionCapacityOverloaded => 'Surchargé';

  @override
  String get productionCapacityEmpty => 'Aucun poste de travail à afficher.';

  @override
  String get mrpTitle => 'Propositions de planification';

  @override
  String get mrpRun => 'Lancer la planification';

  @override
  String mrpRunDone(String count) {
    return 'Planification terminée : $count propositions.';
  }

  @override
  String mrpHorizon(String days) {
    return '$days jours';
  }

  @override
  String get mrpEmpty => 'Rien à acheter ni à fabriquer.';

  @override
  String get mrpKindPurchase => 'Acheter';

  @override
  String get mrpKindProduction => 'Fabriquer';

  @override
  String get mrpReasonDemand => 'Nécessaire';

  @override
  String get mrpReasonSafety => 'Stock de sécurité';

  @override
  String mrpOrderBy(String date) {
    return 'Commander au plus tard le $date';
  }

  @override
  String mrpNeededOn(String date) {
    return 'Nécessaire le $date';
  }

  @override
  String get mrpLate => 'En retard';

  @override
  String get mrpConvert => 'Créer la commande';

  @override
  String get mrpReschedule => 'Replanifier';

  @override
  String get mrpDismiss => 'Écarter';

  @override
  String mrpConverted(String number) {
    return 'Commande $number créée.';
  }

  @override
  String mrpRescheduled(String number) {
    return 'Commande $number replanifiée.';
  }

  @override
  String get mrpDismissed => 'Proposition écartée.';

  @override
  String get mrpChooseSupplier => 'Choisissez un fournisseur';

  @override
  String get mrpNoSupplier => 'Ce produit n\'a pas de fournisseur préféré.';

  @override
  String get mrpStatusOpen => 'Ouvertes';

  @override
  String get mrpStatusConverted => 'Converties';

  @override
  String get mrpStatusDismissed => 'Écartées';

  @override
  String get mrpStatusAll => 'Toutes';

  @override
  String get mrpStatusSuperseded => 'Remplacée';

  @override
  String get mrpLoadMore => 'Afficher plus';

  @override
  String mrpPegSales(String number) {
    return 'Commande $number';
  }

  @override
  String mrpPegProduction(String number) {
    return 'Ordre de fabrication $number';
  }

  @override
  String mrpPegPlanned(String number) {
    return 'Pour fabriquer $number';
  }

  @override
  String mrpPegPurchase(String number) {
    return 'Commande d\'achat $number';
  }

  @override
  String get productSafetyStock => 'Stock de sécurité';

  @override
  String get productOrderMultiple => 'Multiple de commande';

  @override
  String mrpLastRun(String number) {
    return 'Dernier calcul : $number';
  }

  @override
  String get mrpForecasts => 'Prévisions de vente';

  @override
  String get mrpForecastsHelp =>
      'Combien vous pensez vendre d\'un produit sur une période. Les commandes confirmées pour cette période sont déduites ; la planification compte avec le reste, nécessaire le premier jour de la période. Les composants suivent d\'eux-mêmes.';

  @override
  String get mrpForecastNew => 'Nouvelle prévision';

  @override
  String get mrpForecastEmpty => 'Pas encore de prévisions.';

  @override
  String get mrpForecastPast => 'Aussi les périodes passées';

  @override
  String get mrpForecastMonths => 'Par mois';

  @override
  String get mrpForecastWeeks => 'Par semaine';

  @override
  String get mrpForecastFirst => 'Première période';

  @override
  String get mrpForecastCount => 'Nombre de périodes';

  @override
  String get mrpForecastQuantity => 'Prévu par période';

  @override
  String mrpForecastSold(String quantity) {
    return 'Commandé : $quantity';
  }

  @override
  String mrpForecastRemaining(String quantity) {
    return 'Encore attendu : $quantity';
  }

  @override
  String mrpForecastInvalid(int max) {
    return 'Choisissez un produit, une quantité supérieure à 0 et de 1 à $max périodes.';
  }

  @override
  String get mrpForecastInvalidQuantity =>
      'Saisissez une quantité supérieure à 0.';

  @override
  String mrpPegForecast(String period) {
    return 'Prévision $period';
  }

  @override
  String get mrpAutomatic => 'Planification automatique';

  @override
  String get mrpAutomaticHelp =>
      'La planification est alors lancée d\'elle-même à ces heures. Les propositions ouvertes des produits pour lesquels quelque chose a changé sont remplacées ; le premier calcul de la journée les remplace toutes. Rien n\'est commandé.';

  @override
  String get mrpAutomaticActive => 'Planifier automatiquement';

  @override
  String get mrpAutomaticDays => 'Jours';

  @override
  String mrpAutomaticTimes(String zone) {
    return 'Heures ($zone)';
  }

  @override
  String get mrpAutomaticAddTime => 'Ajouter une heure';

  @override
  String get mrpAutomaticAhead => 'Horizon de planification';

  @override
  String get mrpAutomaticInvalid => 'Choisissez au moins un jour et une heure.';

  @override
  String mrpAutomaticNext(String when) {
    return 'Prochain calcul automatique : $when';
  }

  @override
  String mrpAutomaticFailed(String when, String error) {
    return 'Le calcul automatique du $when a échoué : $error';
  }

  @override
  String mrpLastRunAutomatic(String number, String when) {
    return 'Dernier calcul : $number (automatique, $when)';
  }

  @override
  String get mrpNoRun => 'La planification n\'a pas encore été lancée.';

  @override
  String get productionBoardTitle => 'Planning des postes de travail';

  @override
  String get productionBoardLate => 'Opérations en retard';

  @override
  String get productionBoardNoLate => 'Rien n\'est en retard.';

  @override
  String productionBoardUtilisation(String percent) {
    return '$percent% chargé';
  }

  @override
  String get productionBoardMoved => 'Opération déplacée.';

  @override
  String get productionBoardConfirmTitle => 'Déplacer malgré les conflits ?';

  @override
  String get productionBoardConfirmBody =>
      'Ce déplacement comporte des erreurs :';

  @override
  String get productionBoardMoveAnyway => 'Déplacer quand même';

  @override
  String get productionBoardRefusedTitle =>
      'Cette opération ne peut pas être déplacée';

  @override
  String get productionSlotFind => 'Chercher un créneau libre';

  @override
  String productionSlotNotBefore(String day) {
    return 'Pas avant le $day';
  }

  @override
  String get productionSlotHelp =>
      'Les premiers jours libres sur les postes de travail de la même division, autour du travail qui y est planifié.';

  @override
  String get productionSlotMove => 'Déplacer ici';

  @override
  String get productionSlotCurrent => 'Planifiée ici';

  @override
  String get productionSlotNone =>
      'Aucun créneau n\'a été trouvé sur ces postes de travail dans les deux ans.';

  @override
  String get productionQueue => 'Ordre du travail';

  @override
  String get productionQueueHelp =>
      'Faites glisser le travail qui commence ce jour-là dans l\'ordre où il doit être fait.';

  @override
  String get productionQueueEmpty => 'Rien n\'est planifié ici cette semaine.';

  @override
  String productionQueueSince(String day) {
    return 'depuis le $day';
  }

  @override
  String get productionConflictInactiveWorkCentre =>
      'Le poste de travail n\'est pas actif.';

  @override
  String get productionConflictOperationStarted =>
      'L\'opération a commencé et ne peut pas être déplacée.';

  @override
  String productionConflictOnClosure(String day) {
    return 'Le poste de travail ne travaille pas le $day.';
  }

  @override
  String productionConflictOverload(String day) {
    return 'Le $day serait surchargé.';
  }

  @override
  String productionConflictBeforePredecessor(String day) {
    return 'Elle commencerait avant la fin de l\'opération précédente ($day).';
  }

  @override
  String productionConflictAfterSuccessor(String day) {
    return 'Elle finirait après le début de l\'opération suivante ($day).';
  }

  @override
  String productionConflictLaterThanReady(String day) {
    return 'Elle finirait après la date de fin prévue ($day).';
  }

  @override
  String get productionCapacityEarlier => 'Plus tôt';

  @override
  String get productionCapacityLater => 'Plus tard';

  @override
  String get productionCapacityToday => 'Aujourd\'hui';

  @override
  String productionWorkCentreUnits(String count) {
    return '$count unités';
  }

  @override
  String get productionOperations => 'Opérations';

  @override
  String get productionOperationPending => 'Pas commencée';

  @override
  String get productionOperationDone => 'Terminée';

  @override
  String get productionOperationSkipped => 'Ignorée';

  @override
  String get productionOperationStart => 'Démarrer l\'opération';

  @override
  String get productionOperationFinish => 'Terminer l\'opération';

  @override
  String get productionOperationReopen => 'Rouvrir l\'opération';

  @override
  String get productionOperationMove => 'Déplacer l\'opération';

  @override
  String get productionOperationMinutes => 'Minutes travaillées';

  @override
  String get productionOperationPlanned => 'Prévu';

  @override
  String get productionOperationWorked => 'Travaillé';

  @override
  String productionOperationBy(String name) {
    return 'par $name';
  }

  @override
  String get productionScheduleAgain => 'Replanifier';

  @override
  String get productionStartFrom => 'Commencer à partir de';

  @override
  String productionBehindSchedule(String date) {
    return 'En retard : la dernière opération est prévue le $date, après la date de fin prévue.';
  }

  @override
  String get productionBehindScheduleShort => 'En retard';

  @override
  String productionUseScheduledEnd(String date) {
    return 'Prendre le $date comme date de fin prévue';
  }

  @override
  String get productionRemark => 'Remarque pour la production (interne)';

  @override
  String get productionSubOrders => 'Ordres de sous-ensembles';

  @override
  String productionSubassemblyOf(String number) {
    return 'Sous-ensemble de $number';
  }

  @override
  String get productionCost => 'Coût';

  @override
  String get productionCostPlanned => 'Prévu';

  @override
  String get productionCostActual => 'Réel';

  @override
  String get productionCostMaterial => 'Matière';

  @override
  String get productionCostLabour => 'Main-d\'œuvre';

  @override
  String get productionCostIncomplete =>
      'Certains coûts manquent et sont omis.';

  @override
  String productionOperationsOpenWarning(String count) {
    return '$count opérations sont encore ouvertes. Indiquez les minutes travaillées pour les terminer ; laissez le champ vide pour en ignorer une.';
  }

  @override
  String get productionAutoRelease =>
      'Lancer aussi les sous-ensembles que le stock ne couvre pas';

  @override
  String get productionRouting => 'Gamme';

  @override
  String get productionRoutingNone =>
      'Pas de gamme : les ordres de fabrication de ce produit n\'ont pas d\'opérations.';

  @override
  String get productionRoutingAddOperation => 'Ajouter une opération';

  @override
  String get productionRoutingOperation => 'Opération';

  @override
  String get productionRoutingSetup => 'Réglage (min)';

  @override
  String get productionRoutingRun => 'Durée par unité (min)';

  @override
  String get productionRoutingNoWorkCentres =>
      'Ajoutez d\'abord des postes de travail (Production, postes de travail).';

  @override
  String get productionCostRollup => 'Calcul du coût';

  @override
  String get productionCostRollupHint =>
      'Matière au coût standard et main-d\'œuvre au coût horaire des postes de travail, sur tous les niveaux.';

  @override
  String get productionCostPerUnit => 'Coût par unité';

  @override
  String productionCostGapProduct(String code) {
    return 'Pas de coût standard : $code';
  }

  @override
  String productionCostGapWorkCentre(String code) {
    return 'Pas de coût horaire : $code';
  }

  @override
  String get productionCostCalculate => 'Calculer';

  @override
  String get productionOperationMinutesInvalid =>
      'Indiquez les minutes en nombre entier.';

  @override
  String get productionRoutingLoadFailed =>
      'La gamme n\'a pas pu être chargée et ne peut donc pas être modifiée maintenant.';

  @override
  String get productionRoutingChangedWhileSaving =>
      'La gamme a été modifiée pendant l\'enregistrement. Enregistrez à nouveau pour inclure les dernières modifications.';

  @override
  String get shortcutBack => 'Retour';

  @override
  String get shortcutCreate => 'Créer';

  @override
  String get shortcutHome => 'Accueil';

  @override
  String get shortcutDiscard => 'Annuler les modifications';

  @override
  String get shortcutSave => 'Enregistrer';

  @override
  String get shortcutNextPage => 'Charger plus';

  @override
  String get shortcutSearch => 'Rechercher';

  @override
  String get shortcutNewTodo => 'Nouvelle tâche';

  @override
  String get shortcutKbSearch => 'Rechercher des articles';

  @override
  String get shortcutKbShare => 'Partager l\'article';

  @override
  String get shortcutPalette => 'Palette de commandes';

  @override
  String get shortcutHelp => 'Raccourcis clavier';

  @override
  String shortcutMenuItem(int n) {
    return 'Entrée de menu $n';
  }

  @override
  String shortcutHint(String keys) {
    return 'Raccourci : $keys';
  }

  @override
  String get shortcutConfirm => 'Confirmer';

  @override
  String get shortcutCancel => 'Annuler ou quitter';

  @override
  String get shortcutFind => 'Rechercher';

  @override
  String get shortcutAddLine => 'Ajouter une ligne';

  @override
  String get shortcutHelpStandard => 'Touches standard';

  @override
  String get shortcutHelpNavigation => 'Navigation';

  @override
  String shortcutHelpAltKeys(String modifier) {
    return 'Maintenez $modifier pour voir une touche sur chaque bouton ; appuyez dessus pour utiliser le bouton.';
  }

  @override
  String get shortcutHelpEnter =>
      'Entrée passe au champ suivant. Haut et Bas changent de ligne, Ctrl avec une flèche saute à l’extrémité.';

  @override
  String get moduleTodo => 'Tâches';

  @override
  String get todoTitle => 'Tâches';

  @override
  String get todoAdd => 'Ajouter une tâche';

  @override
  String get todoAddSub => 'Ajouter une sous-tâche';

  @override
  String get todoWhat => 'Que faut-il faire ?';

  @override
  String get todoNotes => 'Notes';

  @override
  String get todoDueDate => 'Échéance';

  @override
  String get todoSetDue => 'Définir l\'échéance';

  @override
  String get todoClearDue => 'Supprimer l\'échéance';

  @override
  String todoDue(String date) {
    return 'Échéance $date';
  }

  @override
  String get todoOverdue => 'En retard';

  @override
  String get todoFilterOpen => 'Ouvertes';

  @override
  String get todoFilterDone => 'Terminées';

  @override
  String get todoFilterAll => 'Toutes';

  @override
  String get todoEmpty => 'Rien à faire. Ajoutez votre première tâche.';

  @override
  String get todoEmptyDone => 'Aucune tâche terminée.';

  @override
  String get todoComplete => 'Marquer comme terminée';

  @override
  String get todoReopen => 'Rouvrir';

  @override
  String todoDeleteConfirm(String title) {
    return 'Supprimer « $title » ? Ses sous-tâches sont supprimées aussi.';
  }

  @override
  String get todoCompleteAllTitle => 'Terminer aussi les sous-tâches ?';

  @override
  String todoCompleteAllBody(String title) {
    return '« $title » a encore des sous-tâches ouvertes. La terminer les termine aussi.';
  }

  @override
  String get todoCompleteAll => 'Tout terminer';

  @override
  String get todoLinkedItem => 'Élément lié';

  @override
  String todoFromOwner(String name) {
    return 'De $name';
  }

  @override
  String todoSubProgress(int done, int total) {
    return '$done sous-tâches sur $total terminées';
  }

  @override
  String get todoReorder => 'Glisser pour réordonner';

  @override
  String get changeProduct => 'Changer de produit';

  @override
  String changeProductOf(String product) {
    return 'Nouveau produit principal pour $product';
  }

  @override
  String get changeProductNew => 'Nouveau produit';

  @override
  String changeProductNetNote(String product) {
    return '$product a un prix net : la remise de ligne a été effacée.';
  }

  @override
  String changeProductOnRequestNote(String product) {
    return '$product est à prix sur demande : saisissez le prix avant l\'envoi.';
  }

  @override
  String optionsNotApplicable(int count, String product) {
    return '$count option(s) ne s\'appliquent pas à $product : supprimez-les.';
  }

  @override
  String removeNamedLine(String code) {
    return 'Supprimer $code';
  }

  @override
  String optionNotOffered(String product) {
    return 'Non proposé avec $product';
  }

  @override
  String sentWithNotApplicable(int count) {
    return 'Envoyé avec $count option(s) qui ne s\'appliquent pas à leur produit principal.';
  }

  @override
  String get tabCustomer => 'Client';

  @override
  String get todoAdded => 'Tâche ajoutée';

  @override
  String get todoLinkToScreen => 'Lier à l’écran actuel';

  @override
  String get todoLinkNotAvailable =>
      'Cet écran n’a pas d’enregistrement à lier.';

  @override
  String get todoOpenLink => 'Ouvrir l’enregistrement lié';

  @override
  String get todoRemoveLink => 'Retirer le lien de mes tâches';

  @override
  String get recordNotFound =>
      'Cet enregistrement est introuvable. Il a peut-être été supprimé, ou vous n’y avez pas accès.';

  @override
  String get todoForObject => 'Tâches de cet enregistrement';

  @override
  String todoForObjectCount(int count) {
    return 'Tâches de cet enregistrement ($count ouvertes)';
  }

  @override
  String get todoForObjectEmpty =>
      'Aucune tâche ouverte pour cet enregistrement.';

  @override
  String get todoEmailReminders => 'Rappels par e-mail';

  @override
  String get csvExportCsv => 'Exporter en CSV';

  @override
  String get csvExportXlsx => 'Exporter en Excel (XLSX)';

  @override
  String get csvExportOds => 'Exporter en OpenDocument (ODS)';

  @override
  String get adminImport => 'Import';

  @override
  String get impNew => 'Nouvel import';

  @override
  String get impHistory => 'Historique';

  @override
  String get impStepFile => 'Fichier';

  @override
  String get impStepWhat => 'Quoi et où';

  @override
  String get impStepColumns => 'Colonnes';

  @override
  String get impStepCheck => 'Vérification';

  @override
  String get impStepApply => 'Importer';

  @override
  String get impFileHelp =>
      'Fichier CSV, Excel (XLSX) ou OpenDocument (ODS), 50 Mio au maximum. Le fichier est conservé une semaine.';

  @override
  String get impChooseFile => 'Choisir un fichier';

  @override
  String get impChooseOther => 'Choisir un autre fichier';

  @override
  String get impUploading => 'Envoi en cours...';

  @override
  String get impFileTooLarge => 'Le fichier dépasse la limite de 50 Mio.';

  @override
  String impFileFormatSize(String format, String size) {
    return 'Format : $format, taille : $size';
  }

  @override
  String get impEntity => 'Que voulez-vous importer ?';

  @override
  String get impNoEntities =>
      'Il faut l\'autorisation d\'écrire une entité, par exemple les clients ou les produits, pour l\'importer ici.';

  @override
  String get impSheet => 'Feuille';

  @override
  String get impPreview => 'Aperçu';

  @override
  String impRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count lignes de données',
      one: '1 ligne de données',
    );
    return '$_temp0';
  }

  @override
  String impFirstRows(int count) {
    return 'Les $count premières lignes sont affichées.';
  }

  @override
  String get impNoHeader => 'Le fichier n\'a pas de ligne d\'en-tête.';

  @override
  String get impColFile => 'Colonne du fichier';

  @override
  String get impColSample => 'Exemple';

  @override
  String get impColField => 'Champ';

  @override
  String get impIgnore => 'Ignorer';

  @override
  String get impRequiredNew => 'Obligatoire pour les nouveaux enregistrements';

  @override
  String get impKeyBadge => 'Clé';

  @override
  String impKeyMissing(String field) {
    return 'Champ clé sans colonne ni valeur fixe : $field. Les lignes sont rapprochées par ce champ : choisissez une colonne du fichier ou ajoutez une valeur fixe ci-dessous.';
  }

  @override
  String impDuplicateField(String field) {
    return 'Le champ $field est choisi pour plus d\'une colonne.';
  }

  @override
  String impUnmapped(String fields) {
    return 'Champs sans colonne : $fields';
  }

  @override
  String impUnmappedRequired(String fields) {
    return 'Nécessaires pour créer de nouveaux enregistrements : $fields';
  }

  @override
  String get impAllMapped => 'Chaque champ a une colonne.';

  @override
  String get impFixedValues => 'Valeurs fixes';

  @override
  String get impFixedHelp =>
      'Une valeur fixe remplit un champ dans chaque ligne, lue comme une cellule du fichier (une date sous la forme 2027-01-01).';

  @override
  String get impAddFixed => 'Ajouter une valeur fixe';

  @override
  String get impFixedValue => 'Valeur';

  @override
  String impRemoveFixed(String field) {
    return 'Supprimer la valeur fixe de $field';
  }

  @override
  String impWaitStep(int step) {
    return 'Terminez d\'abord l\'étape $step.';
  }

  @override
  String impWaitKeys(String fields) {
    return 'Manquant pour la clé : $fields (choisissez une colonne ou ajoutez une valeur fixe).';
  }

  @override
  String get impWaitCheck => 'Lancez d\'abord la vérification de l\'étape 4.';

  @override
  String get impFixedDateHint => 'AAAA-MM-JJ, ou choisissez une date';

  @override
  String get impFixedDateInvalid => 'Saisissez une date au format AAAA-MM-JJ.';

  @override
  String get impPickDate => 'Choisir une date';

  @override
  String get impSkipRows => 'Ignorer des lignes';

  @override
  String get impSkipHelp =>
      'Les lignes pour lesquelles une des conditions est remplie sont exclues du contrôle et de l\'import.';

  @override
  String get impAddCondition => 'Ajouter une condition';

  @override
  String get impConditionColumn => 'Colonne du fichier';

  @override
  String get impConditionOp => 'Condition';

  @override
  String get impOpEquals => 'est';

  @override
  String get impOpNotEquals => 'n\'est pas';

  @override
  String get impOpEmpty => 'est vide';

  @override
  String get impOpNotEmpty => 'n\'est pas vide';

  @override
  String impRemoveCondition(String column) {
    return 'Supprimer la condition sur $column';
  }

  @override
  String impConditionColumnMissing(String column) {
    return 'Le fichier n\'a pas de colonne $column ici : supprimez cette condition avant la vérification.';
  }

  @override
  String get impDuplicateKeys => 'Clés en double';

  @override
  String get impDuplicateKeysHelp =>
      'Que faire quand plusieurs lignes ont la même clé.';

  @override
  String get impDupError => 'Signaler comme erreur';

  @override
  String get impDupFirst => 'Utiliser la première ligne';

  @override
  String get impDupLast => 'Utiliser la dernière ligne';

  @override
  String get impSkippedRows => 'Lignes ignorées';

  @override
  String impNeedOneOf(String fields) {
    return 'Nécessaire pour créer des enregistrements : l\'un de $fields (une colonne ou une valeur fixe)';
  }

  @override
  String get impZonesTruncated =>
      'Le fichier contient plus de 500 codes de zone différents : seuls les 500 premiers ont été comparés, et la vérification signale les autres qui n\'existent pas.';

  @override
  String get impEntityZonePrices => 'Prix par zone';

  @override
  String get impEntityPriceListItems =>
      'Lignes de liste de prix (positions et titres de groupe)';

  @override
  String get impEntityStockOpeningBalances => 'Stocks initiaux';

  @override
  String get impEntityLotOpeningBalances => 'Stocks initiaux par lot';

  @override
  String get impEntityOpenHelpdeskTickets => 'Tickets d’assistance ouverts';

  @override
  String get impEntityOpenQuotations => 'Devis ouverts';

  @override
  String get impEntityOpenSalesOrders => 'Commandes clients ouvertes';

  @override
  String get impEntitySerialOpeningBalances =>
      'Stocks initiaux par numéro de série';

  @override
  String get impEntityExchangeRates => 'Taux de change';

  @override
  String get impExtRefsHint =>
      'Ce type d\'enregistrement conserve les identifiants d\'un autre système : associez l\'ancien identifiant à external_id et donnez à external_source une valeur fixe qui nomme le système (par exemple legacy). Les imports suivants ne retrouvent les enregistrements par ces identifiants que si Faire correspondre les lignes sur vaut Identifiant externe.';

  @override
  String get impExtSourceMissing =>
      'external_id nécessite external_source : associez-lui une colonne ou donnez-lui une valeur fixe.';

  @override
  String get impMatchOn => 'Faire correspondre les lignes sur';

  @override
  String get impMatchOnKey => 'Clé';

  @override
  String get impMatchOnExternalId => 'Identifiant externe';

  @override
  String get impMatchOnHelp =>
      'Une ligne dont l\'identifiant externe est déjà connu met à jour cet enregistrement, même si son code dans le fichier diffère (l\'enregistrement garde son propre code). Les autres lignes sont rapprochées par la clé et reçoivent l\'identifiant.';

  @override
  String get extRefsTitle => 'Références externes';

  @override
  String extRefsDelete(String id) {
    return 'Supprimer la référence $id';
  }

  @override
  String extRefsDeleteConfirm(String id, String source) {
    return 'Supprimer la référence $id ($source) ? Les imports ne retrouveront plus cet enregistrement par elle.';
  }

  @override
  String get extRefsDeleted => 'Référence supprimée';

  @override
  String get impQueuedNote =>
      'En attente du traitement en arrière-plan : les fichiers de plus de 5 Mo ou 20 000 lignes y sont vérifiés et importés, les plus petits immédiatement.';

  @override
  String get impNoWorker =>
      'Aucun traitement en arrière-plan ne tourne : cette tâche ne démarrera pas tant qu\'il n\'y en a pas.';

  @override
  String impZonesMissing(String codes) {
    return 'Zones de prix du fichier qui n\'existent pas encore : $codes. Les lignes concernées échouent à la vérification.';
  }

  @override
  String get impZonesCreate => 'Créer les zones de prix…';

  @override
  String get impZonesNoPermission =>
      'Une personne autorisée à modifier les prix peut les créer sous Administration → Zones de prix.';

  @override
  String get impZonesDialogTitle => 'Créer les zones de prix';

  @override
  String get impZonesNameColumn => 'Noms depuis la colonne';

  @override
  String get impZonesNoNameColumn => 'Aucune : saisir les noms';

  @override
  String impZonesCreated(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count zones de prix créées',
      one: '1 zone de prix créée',
    );
    return '$_temp0';
  }

  @override
  String get impMappingsMenu => 'Correspondances enregistrées';

  @override
  String get impNoMappings =>
      'Aucune correspondance enregistrée pour cette entité.';

  @override
  String get impSaveMapping => 'Enregistrer la correspondance';

  @override
  String get impMappingName => 'Nom de la correspondance';

  @override
  String get impOverwriteTitle => 'Remplacer la correspondance ?';

  @override
  String impOverwriteBody(String name) {
    return 'Une correspondance nommée $name existe déjà. La remplacer par la correspondance actuelle ?';
  }

  @override
  String get impOverwriteAction => 'Remplacer';

  @override
  String impMappingSaved(String name) {
    return 'Correspondance $name enregistrée';
  }

  @override
  String impDeleteMapping(String name) {
    return 'Supprimer la correspondance $name';
  }

  @override
  String impDeleteMappingConfirm(String name) {
    return 'Supprimer la correspondance enregistrée $name ?';
  }

  @override
  String impMappingDeleted(String name) {
    return 'Correspondance $name supprimée';
  }

  @override
  String impProposalSaved(String name) {
    return 'Colonnes reprises de la correspondance enregistrée $name.';
  }

  @override
  String get impProposalByName =>
      'Colonnes associées aux champs du même nom. Vérifiez-les avant de continuer.';

  @override
  String get impRunCheck => 'Vérifier le fichier';

  @override
  String get impChecking => 'Vérification du fichier...';

  @override
  String get impBackgroundNote =>
      'Les gros fichiers sont traités en arrière-plan. Vous pouvez quitter cette page : la tâche apparaît dans l\'historique.';

  @override
  String get impOutdated =>
      'Le fichier, l\'entité, la feuille ou les colonnes ont changé après cette vérification. Relancez la vérification.';

  @override
  String get impCheckClean =>
      'Aucun problème trouvé. Rien n\'a encore été importé.';

  @override
  String get impStatusQueued => 'En attente';

  @override
  String get impStatusRunning => 'En cours';

  @override
  String get impStatusDone => 'Terminé';

  @override
  String impStatusDoneErrors(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Terminé avec $count erreurs',
      one: 'Terminé avec 1 erreur',
    );
    return '$_temp0';
  }

  @override
  String get impStatusFailed => 'Échoué';

  @override
  String get impStatusCancelled => 'Annulé';

  @override
  String get impPhaseReading => 'Lecture du fichier';

  @override
  String get impPhaseValidating => 'Validation des lignes';

  @override
  String get impPhaseWriting => 'Écriture des enregistrements';

  @override
  String impProgress(int done, int total) {
    return '$done lignes sur $total';
  }

  @override
  String get impCancelJob => 'Annuler la tâche';

  @override
  String get impDownloadErrors => 'Télécharger le rapport d\'erreurs';

  @override
  String impErrorsTotal(int shown, int total) {
    return 'Les $shown premiers problèmes sur $total sont affichés. Le rapport d\'erreurs liste les mêmes problèmes. Pour un fichier avec un très grand nombre de problèmes, seuls les premiers sont listés : corrigez-les et vérifiez à nouveau.';
  }

  @override
  String get impApplyHint =>
      'L\'import est possible après une vérification sans problème.';

  @override
  String get impApplyAction => 'Importer maintenant';

  @override
  String impApplyConfirmTitle(String entity) {
    return 'Importer $entity ?';
  }

  @override
  String impApplyConfirmBody(int created, int updated) {
    return '$created seront créés et $updated mis à jour. Cela modifie des données.';
  }

  @override
  String get impImportAnother => 'Importer un autre fichier';

  @override
  String get impHistoryEmpty => 'Aucun import pour le moment.';

  @override
  String get impDryRun => 'Vérification seule';

  @override
  String get impApplied => 'Importé';

  @override
  String impCountsPlanned(int created, int updated, int unchanged) {
    return '$created à créer, $updated à mettre à jour, $unchanged inchangés';
  }

  @override
  String impCountsDone(int created, int updated, int unchanged) {
    return '$created créés, $updated mis à jour, $unchanged inchangés';
  }

  @override
  String impJobBy(String name) {
    return 'Par $name';
  }

  @override
  String get impJobDetails => 'Détails de l\'import';

  @override
  String get impJobMessage => 'Message';

  @override
  String impJobSheet(String sheet) {
    return 'Feuille $sheet';
  }

  @override
  String get impRefresh => 'Actualiser';

  @override
  String get actionSendEmail => 'Envoyer un e-mail';

  @override
  String get mailRecipient => 'Destinataire';

  @override
  String get mailRecipientCustomer => 'Le client';

  @override
  String get mailRecipientAssignee => 'Le responsable';

  @override
  String get mailRecipientTeam => 'Une équipe';

  @override
  String get mailRecipientAddress => 'Une adresse fixe';

  @override
  String get mailAddress => 'Adresse e-mail';

  @override
  String get mailBody => 'Message';

  @override
  String get mailPeriodHours => 'Au plus un e-mail par ticket sur (heures)';

  @override
  String get mailPeriodInvalid =>
      'La période doit être un nombre entier d\'heures.';

  @override
  String mailPlaceholdersHint(String placeholders) {
    return 'Variables : $placeholders';
  }

  @override
  String actionSendEmailSummary(String recipient, String subject) {
    return '$recipient : $subject';
  }

  @override
  String get slaNotices => 'Messages au client';

  @override
  String get slaNoticesHelp =>
      'Envoyer au client un accusé de réception avec le numéro du ticket et le délai de réponse visé lorsqu\'une demande arrive par e-mail ou via le portail, et éventuellement un message lorsque le délai de première réponse est dépassé (uniquement pendant les heures d\'ouverture). La règle la plus précise l\'emporte : équipe et priorité, puis équipe, puis priorité, puis tout. Sans règle, rien n\'est envoyé. Les e-mails sont dans la langue du client.';

  @override
  String get slaNoticesNone => 'Aucun message n\'est envoyé aux clients.';

  @override
  String get slaNoticesAllTeams => 'Toutes les équipes';

  @override
  String get slaNoticesAllPriorities => 'Toutes les priorités';

  @override
  String get slaNoticeAck => 'Accusé de réception';

  @override
  String get slaNoticeBreach => 'Message de retard';

  @override
  String get slaNoticesAdd => 'Ajouter une règle';

  @override
  String get rsTitle => 'Rapports envoyés par e-mail';

  @override
  String get rsOpen => 'Envois planifiés';

  @override
  String get rsHelp =>
      'Envoyer un rapport enregistré, un rapport du helpdesk ou un rapport financier selon un calendrier, sous forme de fichier, à des collègues et à d\'autres adresses. Chaque envoi est généré avec les droits du propriétaire du calendrier au moment de l\'envoi.';

  @override
  String get rsNew => 'Nouveau calendrier';

  @override
  String get rsEdit => 'Calendrier';

  @override
  String get rsEmpty => 'Aucun rapport n\'est planifié.';

  @override
  String get rsSource => 'Type de rapport';

  @override
  String get rsSourceCustom => 'Rapport enregistré';

  @override
  String get rsSourceHelpdesk => 'Rapport du helpdesk';

  @override
  String get rsReport => 'Rapport';

  @override
  String get rsTable => 'Tableau';

  @override
  String get rsPeriod => 'Période';

  @override
  String get rsPeriodYesterday => 'Hier';

  @override
  String get rsPeriodLast7 => 'Les 7 derniers jours';

  @override
  String get rsPeriodLastWeek => 'La semaine dernière (lundi à dimanche)';

  @override
  String get rsPeriodLast30 => 'Les 30 derniers jours';

  @override
  String get rsPeriodLastMonth => 'Le mois calendrier dernier';

  @override
  String get rsFrequency => 'Fréquence';

  @override
  String get rsDaily => 'Chaque jour';

  @override
  String get rsWeekly => 'Chaque semaine';

  @override
  String get rsMonthly => 'Chaque mois';

  @override
  String get rsWeekday => 'Jour de la semaine';

  @override
  String get rsDayOfMonth => 'Jour du mois (1-28)';

  @override
  String get rsTime => 'Heure (HH:MM)';

  @override
  String get rsFormat => 'Format';

  @override
  String get rsColleagues => 'Collègues';

  @override
  String get rsAddresses =>
      'Autres adresses e-mail (séparées par des virgules)';

  @override
  String get rsMon => 'Lundi';

  @override
  String get rsTue => 'Mardi';

  @override
  String get rsWed => 'Mercredi';

  @override
  String get rsThu => 'Jeudi';

  @override
  String get rsFri => 'Vendredi';

  @override
  String get rsSat => 'Samedi';

  @override
  String get rsSun => 'Dimanche';

  @override
  String rsSummary(String when, String format, int recipients) {
    return '$when · $format · $recipients destinataires';
  }

  @override
  String rsNextRun(String when) {
    return 'Prochain envoi : $when';
  }

  @override
  String rsLastSent(String when) {
    return 'Dernière mise en file : $when';
  }

  @override
  String rsLastFailed(String when, String reason) {
    return 'Dernier envoi échoué ($when) : $reason';
  }

  @override
  String get rsSendNow => 'Envoyer maintenant';

  @override
  String rsQueued(int count) {
    return '$count e-mails mis en file d\'attente.';
  }

  @override
  String get rsPaused => 'En pause';

  @override
  String get rsNeedsRecipient => 'Choisissez au moins un destinataire.';

  @override
  String get powerVoltageMin => 'Tension min. (V)';

  @override
  String get powerVoltageMax => 'Tension max. (V)';

  @override
  String get powerBoundsHint =>
      'Plage de tension facultative. Laissez les deux vides pour utiliser la tension nominale ± tolérance.';

  @override
  String get powerBoundsIncomplete =>
      'Saisissez la tension minimale et la tension maximale, ou aucune des deux.';

  @override
  String get powerBoundsInvalid =>
      'Les bornes de tension doivent être des entiers de 1 à 100000.';

  @override
  String get powerBoundsOrder =>
      'La tension minimale ne doit pas dépasser la maximale.';

  @override
  String get powerBoundsNominal =>
      'La tension nominale doit se situer entre le minimum et le maximum.';

  @override
  String get suitabilityTab => 'Compatibilité';

  @override
  String get suitabilityHelp =>
      'Pour quoi ce produit convient. Les champs vides ne sont pas enregistrés.';

  @override
  String get suitabilityEmpty =>
      'Aucun attribut produit n’est encore défini. Un administrateur peut en ajouter sous Administration, Attributs.';

  @override
  String get attrMin => 'Min.';

  @override
  String get attrMax => 'Max.';

  @override
  String get attrEnterNumber => 'Saisissez un nombre.';

  @override
  String get attrRangeIncomplete =>
      'Saisissez le minimum et le maximum, ou aucun des deux.';

  @override
  String get attrRangeOrder => 'Le minimum ne doit pas dépasser le maximum.';

  @override
  String get attrNotInOptions => 'Choisissez l’une des options proposées.';

  @override
  String get adminAttributes => 'Attributs';

  @override
  String get attrDefsTitle => 'Définitions d’attributs';

  @override
  String get attrDefsEmpty => 'Aucune définition d’attribut pour l’instant.';

  @override
  String get newAttrDef => 'Nouvel attribut';

  @override
  String get editAttrDef => 'Modifier l’attribut';

  @override
  String get attrKey => 'Clé';

  @override
  String get attrLabel => 'Libellé';

  @override
  String get attrScope => 'Portée';

  @override
  String get attrKindNumber => 'Nombre';

  @override
  String get attrKindRange => 'Plage';

  @override
  String get attrKindSelect => 'Liste';

  @override
  String get attrKindText => 'Texte';

  @override
  String get attrKindBoolean => 'Oui/Non';

  @override
  String get attrOptions => 'Options';

  @override
  String get attrOptionValue => 'Valeur';

  @override
  String get attrOptionLabel => 'Libellé de l’option';

  @override
  String get attrAddOption => 'Ajouter une option';

  @override
  String get attrKeyInvalid =>
      'La clé doit contenir des minuscules, chiffres et underscores, commencer par une lettre et avoir au plus 64 caractères.';

  @override
  String get attrLabelRequired => 'Un libellé est obligatoire.';

  @override
  String get attrSelectNeedsOptions =>
      'Une liste a besoin d’au moins une option.';

  @override
  String get attrOptionBlank =>
      'Chaque option a besoin d’une valeur et d’un libellé.';

  @override
  String get attrOptionDuplicate =>
      'Les valeurs d’option doivent être uniques.';

  @override
  String attrDefDeleteConfirm(String key) {
    return 'Supprimer l’attribut $key ? S’il est utilisé, désactivez-le plutôt.';
  }

  @override
  String get attrDefDeleted => 'Attribut supprimé.';

  @override
  String get baselineTitle => 'Existant sur site';

  @override
  String get baselineEmpty =>
      'Rien n\'est encore enregistré. Ajoutez les cadrans et cloches du site pour trouver les produits adaptés.';

  @override
  String get baselineAdd => 'Ajouter un élément';

  @override
  String get baselineNewItem => 'Nouvel élément';

  @override
  String get baselineEditItem => 'Modifier l\'élément';

  @override
  String get baselineParent => 'Placé sous';

  @override
  String get baselineTopLevel => 'Niveau supérieur';

  @override
  String get baselineNoTypes =>
      'Aucun type d\'élément n\'est disponible. Un administrateur peut en ajouter sous Administration, Types d\'existant.';

  @override
  String get baselineNoFields => 'Aucun attribut n\'est défini pour ce type.';

  @override
  String get baselineTypeRequired => 'Choisissez un type d\'élément.';

  @override
  String get baselineParentRequired => 'Choisissez l\'élément parent.';

  @override
  String get baselineQuantityInvalid =>
      'La quantité doit être un entier d\'au moins 1.';

  @override
  String baselineQty(int count) {
    return 'Qté $count';
  }

  @override
  String baselineDeleteConfirm(String name) {
    return 'Supprimer $name ?';
  }

  @override
  String get baselineDeleted => 'Élément supprimé.';

  @override
  String get adminBaselineTypes => 'Types d\'existant';

  @override
  String get baselineTypesTitle => 'Types d\'élément de l\'existant';

  @override
  String get baselineTypesEmpty => 'Aucun type d\'élément pour l\'instant.';

  @override
  String get newBaselineType => 'Nouveau type d\'élément';

  @override
  String get editBaselineType => 'Modifier le type d\'élément';

  @override
  String get baselineTypeParents => 'Types parents autorisés';

  @override
  String get baselineTypeTopLevel => 'Peut être au niveau supérieur';

  @override
  String get baselineTypeCodeInvalid =>
      'Le code doit contenir des minuscules, chiffres et tirets bas, commencer par une lettre et compter au plus 64 caractères.';

  @override
  String get baselineTypeCodeReserved =>
      'Le code product est réservé aux attributs de produit ; choisissez un autre code.';

  @override
  String get baselineTypeNameRequired => 'Un nom est requis.';

  @override
  String get baselineTypePlacement =>
      'Choisissez au moins un type parent ou autorisez le niveau supérieur, sinon les éléments de ce type ne pourraient jamais être placés.';

  @override
  String baselineTypeDeleteConfirm(String code) {
    return 'Supprimer le type $code ? S\'il est utilisé, désactivez-le plutôt.';
  }

  @override
  String get baselineTypeDeleted => 'Type d\'élément supprimé.';

  @override
  String get attrScopeProduct => 'Produit';

  @override
  String get matchesTitle => 'Produits adaptés';

  @override
  String get matchesEmpty => 'Aucun produit à afficher.';

  @override
  String matchesShowing(int shown, int total) {
    return '$shown produits affichés sur $total';
  }

  @override
  String get matchesSuggest => 'Suggérer des produits';

  @override
  String matchesForItem(String name) {
    return 'Produits pour $name';
  }

  @override
  String get matchesSuitable => 'Adapté';

  @override
  String get matchesUnknown => 'Inconnu';

  @override
  String get matchesUnsuitable => 'Non adapté';

  @override
  String get matchesNoReason => 'N\'a pas pu être évalué.';

  @override
  String baselineUnknownSet(String label) {
    return '$label : inconnu — à renseigner';
  }

  @override
  String get baselineImportTower => 'Importer depuis le configurateur de tour';

  @override
  String get baselineImportTitle => 'Aperçu de l\'import';

  @override
  String baselineImportCreates(int groups, int bells, int dials) {
    return 'Crée $groups groupe(s) de cloches, $bells cloche(s) et $dials cadran(s).';
  }

  @override
  String baselineImportReplaces(int count) {
    return 'Cela remplace $count élément(s) d\'un import précédent de la même source ; les éléments saisis à la main sont conservés.';
  }

  @override
  String get baselineImportFresh =>
      'Il n\'y a pas d\'import précédent à remplacer.';

  @override
  String get baselineImportWarnings => 'Avertissements';

  @override
  String baselineImportWarning(String bell, String field, String message) {
    return '$bell, $field : $message';
  }

  @override
  String get baselineImportUnmapped =>
      'Champs non associés (conservés avec l\'élément importé)';

  @override
  String baselineImportUnmappedRow(String field, int count) {
    return '$field ($count)';
  }

  @override
  String get baselineImportConfirm => 'Importer';

  @override
  String get baselineImportDone => 'Existant importé.';

  @override
  String get baselineImportBadFile => 'Ce fichier n\'est pas un JSON valide.';

  @override
  String get baselineImportReadFailed => 'Le fichier n\'a pas pu être lu.';

  @override
  String get baselineImported => 'importé';

  @override
  String get plTitle => 'Listes de prix';

  @override
  String get plNew => 'Nouvelle liste de prix';

  @override
  String get plEdit => 'Modifier la liste de prix';

  @override
  String get plNone => 'Aucune liste de prix pour le moment.';

  @override
  String plDeleteConfirm(String code) {
    return 'Supprimer la liste de prix $code avec ses groupes et lignes ? Les produits et les prix ne sont pas modifiés.';
  }

  @override
  String get plDeleted => 'Liste de prix supprimée';

  @override
  String get plShowLogo => 'Imprimer le logo de l\'entreprise';

  @override
  String get plImportSettings => 'Import';

  @override
  String get plImportSettingsHelp =>
      'Comment un import des articles de la liste lit les positions et les titres des groupes.';

  @override
  String get plImportLevels => 'Niveaux de groupe dans une position';

  @override
  String get plImportTitles =>
      'Si des lignes donnent des titres différents à un groupe';

  @override
  String get plImportTitlesLowest =>
      'La ligne à la position la plus basse l\'emporte';

  @override
  String get plImportTitlesFirst => 'La première ligne du fichier l\'emporte';

  @override
  String get plImportTitlesError => 'Signaler une erreur';

  @override
  String get plImportShort => 'Une position avec moins de niveaux de groupe';

  @override
  String get plImportShortShallower =>
      'Placer l\'article dans le groupe indiqué';

  @override
  String get plImportShortError => 'Signaler une erreur';

  @override
  String plProductCount(int count) {
    return '$count produits';
  }

  @override
  String get plOpen => 'Modifier la mise en page';

  @override
  String get plBack => 'Listes de prix';

  @override
  String get plGroups => 'Groupes';

  @override
  String get plAddGroup => 'Ajouter un groupe';

  @override
  String get plAddSubgroup => 'Ajouter un sous-groupe';

  @override
  String get plGroupTitle => 'Titre du groupe';

  @override
  String get plGroupTitleRequired =>
      'Saisissez un titre dans au moins une langue.';

  @override
  String get plPageBreak => 'Saut de page avant';

  @override
  String get plShowTitle => 'Imprimer le titre';

  @override
  String get plGapMm => 'Espace (mm)';

  @override
  String get plGapInvalid => 'L\'espace doit être un nombre de 0 à 50.';

  @override
  String get plIndent => 'Placer dans le groupe au-dessus';

  @override
  String get plOutdent => 'Remonter d\'un niveau';

  @override
  String get plDepthMax =>
      'Les groupes peuvent être imbriqués sur quatre niveaux au maximum.';

  @override
  String plDeleteGroupConfirm(String title) {
    return 'Supprimer le groupe « $title » ? Seuls les groupes vides peuvent être supprimés.';
  }

  @override
  String get plNoGroups => 'Ajoutez d\'abord un groupe, puis des produits.';

  @override
  String get plTitleHidden => 'titre non imprimé';

  @override
  String get plItems => 'Produits';

  @override
  String get plAddProduct => 'Ajouter un produit';

  @override
  String get plSortKey => 'Clé de tri';

  @override
  String get plSortKeyInvalid =>
      'Utilisez des lettres et chiffres séparés par des points, par ex. 2.10.3.';

  @override
  String get plGroup => 'Groupe';

  @override
  String get plPriceOnRequest => 'Prix sur demande';

  @override
  String get plNet => 'Net';

  @override
  String get plIndicative => 'Indicatif';

  @override
  String get plHidden => 'Masqué';

  @override
  String get plDescriptionOverride =>
      'Description (remplace le nom du produit)';

  @override
  String get plNoItems => 'Aucun produit dans cette liste.';

  @override
  String get plNotPrintedNote =>
      'Les produits masqués et les produits sans prix de zone qui ne sont pas « sur demande » ne sont pas imprimés.';

  @override
  String get plNotPrinted => 'non imprimé';

  @override
  String get plGenerate => 'Générer';

  @override
  String get plGeneratePdf => 'PDF';

  @override
  String get plGenerateXlsx => 'Excel';

  @override
  String get adminCompany => 'Entreprise';

  @override
  String get logoTitle => 'Logo de l\'entreprise';

  @override
  String get logoHint =>
      'PNG, JPEG ou SVG, 512 Ko au maximum. Imprimé dans l\'en-tête des listes de prix.';

  @override
  String get logoNone => 'Aucun logo téléversé.';

  @override
  String get logoChoose => 'Choisir un fichier';

  @override
  String get logoRemove => 'Supprimer le logo';

  @override
  String get logoRemoveConfirm => 'Supprimer le logo de l\'entreprise ?';

  @override
  String get logoTooBig => 'Le fichier dépasse 512 Ko.';

  @override
  String get logoBadType =>
      'Seuls les fichiers PNG, JPEG ou SVG sont acceptés.';

  @override
  String get logoSaved => 'Logo enregistré';

  @override
  String get logoRemoved => 'Logo supprimé';

  @override
  String get open => 'Ouvrir';

  @override
  String fileSavedTo(String path) {
    return 'Enregistré dans $path';
  }

  @override
  String get plZones => 'Zones et langues';

  @override
  String get plZonesHint =>
      'La liste est publiée pour ces zones, dans cet ordre, chacune dans ses langues. La première langue d\'une zone est sa langue par défaut.';

  @override
  String get plNoZones =>
      'Aucune zone pour l\'instant. Ajoutez une zone pour pouvoir générer des fichiers.';

  @override
  String get plAddZone => 'Ajouter une zone';

  @override
  String get plExports => 'Profils d\'export';

  @override
  String get plExportsHint =>
      'Chaque profil donne un fichier par zone et par langue, avec les chapitres choisis. La liste complète est toujours générée aussi.';

  @override
  String get plNoExports => 'Aucun profil d\'export pour l\'instant.';

  @override
  String get plAddExport => 'Ajouter un profil';

  @override
  String get plEditExport => 'Modifier le profil d\'export';

  @override
  String get plPerChapter => 'Un profil par chapitre';

  @override
  String get plPerLevelTitle => 'Un profil par niveau';

  @override
  String get plPerLevelHint =>
      'Choisissez le niveau des groupes qui reçoivent chacun un profil (niveau 1 = premier niveau). Les groupes qui ont déjà leur propre profil sont ignorés.';

  @override
  String plLevelN(int n) {
    return 'Niveau $n';
  }

  @override
  String get plWholeList => 'Liste complète';

  @override
  String plExportDeleteConfirm(String name) {
    return 'Supprimer le profil d\'export « $name » ?';
  }

  @override
  String get plExportCodeLength =>
      'Le code peut comporter 32 caractères au maximum.';

  @override
  String get plChapters => 'Chapitres';

  @override
  String get plChaptersHint =>
      'Cochez les groupes de ce fichier, à n\'importe quel niveau. Tout ce qui se trouve sous un groupe coché est inclus automatiquement. Aucune case cochée signifie la liste complète.';

  @override
  String get plFileName => 'Modèle de nom de fichier (facultatif)';

  @override
  String plFileNameHint(String placeholders) {
    return 'Variables : $placeholders. Sans modèle, le nom du profil est utilisé.';
  }

  @override
  String get plGroupInUseTitle => 'Le groupe est utilisé';

  @override
  String plGenSummary(int written, int total) {
    return '$written fichiers sur $total enregistrés';
  }

  @override
  String plGenTargetFolder(String folder) {
    return 'Dossier : $folder';
  }

  @override
  String get plGenSentToBrowser =>
      'Les fichiers ont été transmis au navigateur ou au menu de partage.';

  @override
  String get plGenDownloads => 'Dossier : Téléchargements';

  @override
  String get plGenChooseFolder => 'Choisir un dossier';

  @override
  String get plGenNothing =>
      'Rien à générer : ajoutez d\'abord des zones et des chapitres.';

  @override
  String plGenProgress(int current, int total, String file) {
    return 'Fichier $current sur $total : $file';
  }

  @override
  String get plGenOpenFolder => 'Ouvrir le dossier';

  @override
  String get plGenBack => 'Retour au plan';

  @override
  String get vatRegimeDomesticReverseCharge =>
      'Cocontractant (travaux immobiliers)';

  @override
  String get vatRegimeOverride => 'Forcer le régime TVA';

  @override
  String get vatRegimeAuto => 'Automatique (par défaut)';

  @override
  String get domesticReverseChargeNotice =>
      'Autoliquidation — travaux immobiliers';

  @override
  String get buildingConstructionYear => 'Année de construction du bâtiment';

  @override
  String get buildingConstructionYearHint =>
      'Optionnel (800–2200) pour le taux TVA rénovation';

  @override
  String get buildingConstructionYearError =>
      'Entrez une année entre 800 et 2200';

  @override
  String get vatCategory => 'Catégorie TVA';

  @override
  String get vatCategoryStandard => 'Normal';

  @override
  String get vatCategoryIntermediate => 'Intermédiaire';

  @override
  String get vatCategoryReduced => 'Réduit';

  @override
  String get vatCategoryZero => 'Taux zéro';

  @override
  String get vatCategoryConstruction => 'Construction (rénovation)';

  @override
  String get vatRateOverride => 'Taux TVA personnalisé (%)';

  @override
  String get vatRateOverrideHint =>
      'Laisser vide pour utiliser le taux du pays de la société';

  @override
  String get adminVatRates => 'Taux de TVA';

  @override
  String get vatRatesTitle => 'Taux de TVA par pays';

  @override
  String get vatRateAdd => 'Ajouter un taux TVA';

  @override
  String get vatRateEdit => 'Modifier le taux TVA';

  @override
  String get vatRateCountry => 'Code pays';

  @override
  String get vatRateCategory => 'Catégorie';

  @override
  String get vatRatePercent => 'Taux (%)';

  @override
  String get vatRateMinBuildingAge => 'Âge min. bâtiment (ans)';

  @override
  String get vatRateStartDate => 'Date de début (AAAA-MM-JJ)';

  @override
  String get vatRateEndDate => 'Date de fin (optionnel)';

  @override
  String get vatRateNotes => 'Notes';

  @override
  String get vatRateClosePrevious =>
      'Clôturer automatiquement la règle ouverte précédente';

  @override
  String get vatRateOverlapError =>
      'Les dates chevauchent une règle existante pour ce pays et cette catégorie';

  @override
  String vatRateDeleteConfirm(String country, String category) {
    return 'Supprimer la règle TVA pour $country ($category) ?';
  }

  @override
  String get vatRateOngoing => 'En cours';

  @override
  String get reloadRecord => 'Recharger';

  @override
  String recordUpdatedBy(String name) {
    return 'Mis à jour par $name. Rechargez pour voir les dernières modifications.';
  }

  @override
  String get recordConflictMessage =>
      'Quelqu\'un d\'autre a enregistré des modifications sur cet enregistrement. Rechargez pour voir ses modifications avant d\'enregistrer à nouveau.';

  @override
  String ticketLiveChange(String kind, String name) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'note': '$name a ajouté un message.',
      'escalated': '$name a escaladé ce ticket.',
      'delegated': '$name a transmis ce ticket.',
      'tag': '$name a modifié les étiquettes.',
      'timeEntry': '$name a enregistré du temps.',
      'merge': '$name a fusionné des tickets.',
      'split': '$name a scindé ce ticket.',
      'attachment': '$name a ajouté une pièce jointe.',
      'checklist': '$name a modifié la liste de contrôle.',
      'links': '$name a modifié les tickets liés.',
      'other': '$name a modifié ce ticket.',
    });
    return '$_temp0';
  }

  @override
  String ticketLiveUnsaved(String name) {
    return '$name a modifié ce ticket alors que vous avez des modifications non enregistrées. Comparez avant d\'enregistrer.';
  }

  @override
  String ticketLiveMerged(String name) {
    return '$name a modifié ce ticket. Ses modifications ont été fusionnées dans votre formulaire.';
  }

  @override
  String get ticketMergeSomeone => 'Quelqu\'un';

  @override
  String get linksTitle => 'Tickets liés';

  @override
  String get linksNone => 'Aucun ticket lié.';

  @override
  String get linksAdd => 'Ajouter un lien…';

  @override
  String get linksAddAction => 'Lier';

  @override
  String get linksParent => 'Fait partie du lot de';

  @override
  String get linksChildren => 'Lot';

  @override
  String linksBundleProgress(int open, int total) {
    return '$open sur $total encore ouverts';
  }

  @override
  String get linksRelated => 'Liés';

  @override
  String get linksDuplicateOf => 'Doublon de';

  @override
  String get linksDuplicates => 'Doublons';

  @override
  String get linksMerged => 'Fusionné';

  @override
  String get linksRemove => 'Supprimer le lien';

  @override
  String get linksSearch => 'Rechercher des tickets';

  @override
  String get linksNoMatches => 'Aucun ticket trouvé.';

  @override
  String get linksRelationChild => 'Ajouter l\'autre ticket à ce lot';

  @override
  String get linksRelationParent => 'Rejoindre le lot de l\'autre ticket';

  @override
  String get linksRelationRelated => 'Lié à l\'autre ticket';

  @override
  String get linksRelationDuplicateOf => 'Ce ticket est un doublon de l\'autre';

  @override
  String get linksRelationDuplicatedBy =>
      'L\'autre ticket est un doublon de celui-ci';

  @override
  String get bundleFilter => 'Tickets groupés';

  @override
  String get bundleCloseTitle => 'Fermer le ticket parent';

  @override
  String get bundleCloseHelp =>
      'Fermez uniquement le ticket parent ou vérifiez quels tickets enfants peuvent également être fermés.';

  @override
  String get bundleCloseParentOnly => 'Fermer uniquement le parent';

  @override
  String get bundleCloseSelected =>
      'Fermer le parent et les tickets sélectionnés';

  @override
  String get bundleParentClosed => 'Le ticket parent a été fermé.';

  @override
  String get bundleUpdate => 'Mettre à jour le lot…';

  @override
  String get bundleUpdateTitle => 'Mettre à jour le lot';

  @override
  String get bundleUpdateHelp =>
      'Envoyez la même réponse, note ou le même statut à chaque ticket du lot. Vous voyez d\'abord ce qui se passerait ; rien ne change avant que vous appliquiez.';

  @override
  String get bundleActionReply => 'Répondre aux clients';

  @override
  String get bundleActionNote => 'Note interne';

  @override
  String get bundleActionStatus => 'Changer le statut';

  @override
  String get bundleStatusAfter => 'Statut ensuite';

  @override
  String get bundleStatusUnchanged => 'Inchangé';

  @override
  String get bundlePreview => 'Aperçu';

  @override
  String get bundleEdit => 'Modifier';

  @override
  String bundleApply(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Appliquer à $count tickets',
      one: 'Appliquer à 1 ticket',
    );
    return '$_temp0';
  }

  @override
  String bundleDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tickets mis à jour.',
      one: '1 ticket mis à jour.',
    );
    return '$_temp0';
  }

  @override
  String get bundleOutcomeWouldApply => 'Sera mis à jour';

  @override
  String get bundleOutcomeApplied => 'Mis à jour';

  @override
  String get bundleOutcomeSkipped => 'Ignoré';

  @override
  String get bundleOutcomeFailed => 'Refusé';

  @override
  String bundleRecipient(String email) {
    return 'à $email';
  }

  @override
  String get ticketMergeCompare => 'Comparer';

  @override
  String get ticketMergeTitle => 'Vos modifications et les siennes';

  @override
  String ticketMergeIntro(String name) {
    return '$name a enregistré des modifications dans des champs que vous avez aussi modifiés. Choisissez la valeur à conserver pour chacun.';
  }

  @override
  String get ticketMergeMine => 'La mienne';

  @override
  String ticketMergeTheirs(String name) {
    return 'Celle de $name';
  }

  @override
  String get ticketMergeApply => 'Appliquer';

  @override
  String get ticketMergeEmpty => '(vide)';

  @override
  String ticketMergeTakenOver(String fields) {
    return 'Également repris de sa modification : $fields';
  }

  @override
  String get checklistTitle => 'Liste de contrôle';

  @override
  String checklistProgress(int done, int total) {
    return '$done/$total';
  }

  @override
  String get checklistAddItem => 'Ajouter un élément';

  @override
  String get checklistApplyTemplate => 'Appliquer un modèle';

  @override
  String get checklistNoTemplates => 'Aucun modèle de liste disponible';

  @override
  String get checklistEmpty => 'Aucun élément pour le moment';

  @override
  String get checklistTemplatesTitle => 'Modèles de liste de contrôle';

  @override
  String get checklistTemplateNew => 'Nouveau modèle de liste';

  @override
  String get checklistTemplateName => 'Nom du modèle';

  @override
  String get checklistTemplateItemsHint => 'Éléments (un par ligne)';

  @override
  String get teamRequireChecklistDone =>
      'Exiger la liste terminée avant clôture';

  @override
  String get ticketCloseBlockedChecklist =>
      'Terminez tous les éléments de la liste avant de fermer ce ticket';

  @override
  String get automationActionApplyChecklist => 'Appliquer une liste';

  @override
  String get automationTemplateLabel => 'Modèle de liste';

  @override
  String get answerUnavailable => 'Indisponible';

  @override
  String get themeMenu => 'Thème';

  @override
  String get themeSystem => 'Système';

  @override
  String get themeLight => 'Clair';

  @override
  String get themeDark => 'Sombre';

  @override
  String get appSwitcherTitle => 'Applications';

  @override
  String get appSwitcherTooltip => 'Changer d\'application';

  @override
  String get breadcrumbLabel => 'Fil d\'Ariane';

  @override
  String get appGroupSales => 'Ventes';

  @override
  String get appGroupService => 'Service';

  @override
  String get appGroupOperations => 'Opérations';

  @override
  String get appGroupMasterData => 'Données de base';

  @override
  String get appGroupBackOffice => 'Back-office';

  @override
  String get appGroupInsight => 'Analyse';

  @override
  String globalSearchTooltip(String shortcut) {
    return 'Rechercher ($shortcut)';
  }

  @override
  String get globalSearchHint =>
      'Rechercher des enregistrements et des sections';

  @override
  String get globalSearchGoTo => 'Aller à';

  @override
  String get globalSearchStart =>
      'Saisissez pour chercher clients, commandes, tickets et plus.';

  @override
  String globalSearchEmpty(String query) {
    return 'Aucun résultat pour \"$query\"';
  }

  @override
  String globalSearchFailed(String entity) {
    return 'La recherche dans $entity a échoué';
  }

  @override
  String get globalSearchSuppliers => 'Fournisseurs';

  @override
  String get globalSearchSupplierInvoices => 'Factures fournisseurs';

  @override
  String get notificationsTooltip => 'Notifications';

  @override
  String get notificationsEmpty => 'Rien ne requiert votre attention';

  @override
  String notificationsOverdueTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tâches en retard',
      one: '1 tâche en retard',
    );
    return '$_temp0';
  }

  @override
  String notificationsOpenTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tâches ouvertes',
      one: '1 tâche ouverte',
    );
    return '$_temp0';
  }

  @override
  String notificationsTodosDueToday(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count échéances aujourd\'hui',
      one: '1 échéance aujourd\'hui',
    );
    return '$_temp0';
  }

  @override
  String get notificationsWorkerDown => 'Le service en arrière-plan est arrêté';

  @override
  String get notificationsWorkerNeverSeen =>
      'Le service en arrière-plan ne s\'est jamais manifesté';

  @override
  String get notificationsWorkerSubtitle =>
      'Les e-mails ne sont ni envoyés ni récupérés';

  @override
  String get listColumns => 'Colonnes';

  @override
  String get listResetLayout => 'Réinitialiser la disposition';

  @override
  String listSortBy(String column) {
    return 'Trier par $column';
  }

  @override
  String get listSortedAscending => 'tri croissant';

  @override
  String get listSortedDescending => 'tri décroissant';

  @override
  String get listNotSorted => 'non trié';

  @override
  String listResizeColumn(String column) {
    return 'Redimensionner la colonne $column';
  }

  @override
  String get listSelectAll => 'Sélectionner toutes les lignes chargées';

  @override
  String listSelectRow(String name) {
    return 'Sélectionner $name';
  }

  @override
  String listSelectedCount(int count) {
    return '$count sélectionnés';
  }

  @override
  String get listClearSelection => 'Effacer la sélection';

  @override
  String get listConfirm => 'Confirmer';

  @override
  String get listFilters => 'Filtres';

  @override
  String get listClearFilters => 'Effacer les filtres';

  @override
  String get listOr => 'ou';

  @override
  String listRemoveFilter(String filter) {
    return 'Retirer le filtre $filter';
  }

  @override
  String listFiltersActive(int count) {
    return '$count actifs';
  }

  @override
  String get listFavourites => 'Favoris';

  @override
  String get listSaveFavourite => 'Enregistrer la vue actuelle comme favori';

  @override
  String get listFavouriteName => 'Nom du favori';

  @override
  String get listNoFavourites => 'Aucun favori pour l\'instant';

  @override
  String listDeleteFavourite(String name) {
    return 'Supprimer le favori $name';
  }

  @override
  String listApplyFavourite(String name) {
    return 'Appliquer le favori $name';
  }

  @override
  String get formChooseFromList => 'Choisissez une entrée dans la liste';

  @override
  String get formClearValue => 'Effacer';

  @override
  String formOpenRecord(String name) {
    return 'Ouvrir $name';
  }

  @override
  String formStatusCurrent(String status) {
    return 'Statut : $status';
  }

  @override
  String get formUnsavedChanges => 'Modifications non enregistrées';

  @override
  String get chatterTitle => 'Chatter';

  @override
  String get chatterNoteHint => 'Écrire une note…';

  @override
  String get chatterPost => 'Publier';

  @override
  String get chatterEmpty => 'Aucun message pour l\'instant.';

  @override
  String get chatterEdited => 'modifié';

  @override
  String get chatterEditNote => 'Modifier';

  @override
  String get chatterDeleteNote => 'Supprimer';

  @override
  String get chatterSaveNote => 'Enregistrer';

  @override
  String get chatterLoadOlder => 'Afficher les plus anciens';

  @override
  String get chatterFollow => 'Suivre';

  @override
  String get chatterFollowing => 'Suivi';

  @override
  String chatterFollowers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count abonnés',
      one: '1 abonné',
      zero: 'Aucun abonné',
    );
    return '$_temp0';
  }

  @override
  String get chatterActivities => 'Activités';

  @override
  String get chatterSchedule => 'Planifier une activité';

  @override
  String get chatterKindTodo => 'Tâche';

  @override
  String get chatterKindCall => 'Appel';

  @override
  String get chatterKindEmail => 'E-mail';

  @override
  String get chatterKindMeeting => 'Réunion';

  @override
  String get chatterSummary => 'Résumé';

  @override
  String get chatterAssignee => 'Assigné à';

  @override
  String get chatterDueDate => 'Échéance';

  @override
  String get chatterNote => 'Note';

  @override
  String get chatterMarkDone => 'Terminer';

  @override
  String get chatterDoneNote => 'Qu\'en est-il ressorti ? (facultatif)';

  @override
  String get chatterOverdue => 'En retard';

  @override
  String chatterDueOn(String date) {
    return 'Échéance le $date';
  }

  @override
  String get chatterSystemActor => 'Système';

  @override
  String chatterChanged(String who, String field, String from, String to) {
    return '$who a modifié $field : $from → $to';
  }

  @override
  String chatterActivityDone(String who, String kind, String summary) {
    return '$who a terminé $kind : $summary';
  }

  @override
  String get chatterFieldName => 'Nom';

  @override
  String get chatterFieldVatNumber => 'Numéro de TVA';

  @override
  String get chatterFieldVatRegime => 'Régime de TVA';

  @override
  String get chatterFieldEmail => 'E-mail';

  @override
  String get chatterFieldPhone => 'Téléphone';

  @override
  String get chatterFieldLanguage => 'Langue';

  @override
  String get chatterFieldActive => 'Actif';

  @override
  String get chatterFieldDiscount => 'Remise %';

  @override
  String get chatterFieldStatus => 'Statut';

  @override
  String get chatterFieldStage => 'Étape';

  @override
  String get chatterFieldRevision => 'Révision';

  @override
  String get chatterFieldOrderSent => 'Commande envoyée';

  @override
  String get chatterFieldOrderConfirmed => 'Commande confirmée';

  @override
  String get chatterLoadFailed => 'Les messages n\'ont pas pu être chargés.';

  @override
  String get chatterRetry => 'Réessayer';

  @override
  String notificationsChatterUnread(int count, String label) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count nouveaux messages sur $label',
      one: '1 nouveau message sur $label',
    );
    return '$_temp0';
  }

  @override
  String notificationsActivityDue(String kind, String summary) {
    return '$kind : $summary';
  }

  @override
  String get kanbanMoveTo => 'Déplacer vers…';

  @override
  String kanbanMoveToColumn(String column) {
    return 'Déplacer vers $column';
  }

  @override
  String get kanbanEmpty => 'Rien ici';

  @override
  String kanbanMore(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Afficher $count de plus',
      one: 'Afficher 1 de plus',
    );
    return '$_temp0';
  }

  @override
  String get kanbanColumnFailed => 'Cette colonne n\'a pas pu être chargée.';

  @override
  String kanbanAdd(String column) {
    return 'Ajouter à $column';
  }

  @override
  String get kanbanViewList => 'Liste';

  @override
  String get kanbanViewBoard => 'Tableau';

  @override
  String get kanbanLostCancelled =>
      'Remis en place : un motif est requis pour marquer une opportunité comme perdue.';

  @override
  String get ticketsBoardCloseTitle => 'Clôturer ce ticket ?';

  @override
  String ticketsBoardCloseBody(String number) {
    return 'La clôture de $number peut envoyer une enquête de satisfaction au client, ce qui est irréversible.';
  }

  @override
  String get ticketsBoardClose => 'Clôturer le ticket';

  @override
  String get documentLibrary => 'Documents';

  @override
  String get documentNew => 'Nouveau document';

  @override
  String get documentTitle => 'Titre du document';

  @override
  String get documentMemo => 'Note technique';

  @override
  String get documentPresentation => 'Présentation de produit';

  @override
  String get documentKeywords => 'Mots-clés (séparés par des virgules)';

  @override
  String get documentProductCodes => 'Codes produit (séparés par des virgules)';

  @override
  String get documentUpload => 'Importer un PDF';

  @override
  String get documentPublish => 'Publier la révision';

  @override
  String get documentShareInHelpdesk =>
      'Autoriser dans les réponses aux clients';

  @override
  String documentRevision(int revision) {
    return 'Révision $revision';
  }

  @override
  String get documentDraft => 'Brouillon';

  @override
  String get documentDownload => 'Télécharger le PDF';

  @override
  String get documentPreview => 'Prévisualiser le PDF';

  @override
  String get attachFromDocuments => 'Joindre depuis Documents';

  @override
  String get noLibraryPdfs => 'Aucun PDF publié trouvé.';

  @override
  String get libraryLanguageUnavailable =>
      'Aucun PDF dans la langue du ticket. Choisissez une langue disponible.';

  @override
  String get mailMerge => 'Publipostage';

  @override
  String get mergeRevision => 'Révision publiée';

  @override
  String get mergeSavePreview => 'Enregistrer et prévisualiser';

  @override
  String get mergePreviewStale => 'Enregistrez pour actualiser l’aperçu.';

  @override
  String get mergeAudience => 'Aperçu des destinataires';

  @override
  String get mergeSelectContact => 'Sélectionner un contact';

  @override
  String get mergeMissingAddress => 'Adresse e-mail manquante';

  @override
  String get mergeMissingTranslation =>
      'Traduction de l’objet ou du message manquante';

  @override
  String get mergeMissingPdf => 'PDF dans cette langue manquant';

  @override
  String get mergeDuplicateAddress => 'Adresse e-mail en double';

  @override
  String get mergeConfirm => 'Confirmer le publipostage';

  @override
  String mergeConfirmBody(int count) {
    return 'Mettre en file un e-mail pour chacun des $count destinataires éligibles de cet aperçu ?';
  }

  @override
  String get mergeQueue => 'Mettre en file';

  @override
  String get mergeHistory => 'Historique des envois';

  @override
  String get mergeRefresh => 'Actualiser le statut';

  @override
  String get mergeQueued => 'En file';

  @override
  String get mergeSent => 'Envoyé';

  @override
  String get mergeFailed => 'Échec';

  @override
  String get mergeOptedOut => 'Désabonné des envois';

  @override
  String get mergeOptOuts => 'Adresses désabonnées';

  @override
  String get mergeOptOutsHelp =>
      'Ces adresses ne reçoivent aucun envoi de cette société. Ajoutez une adresse lorsque quelqu\'un demande à ne plus recevoir d\'envois ; ne la retirez que si cette personne demande à les recevoir de nouveau.';

  @override
  String get mergeOptOutsEmpty => 'Aucune adresse désabonnée.';

  @override
  String get mergeOptOutViaLink => 'Via le lien de désabonnement';

  @override
  String mergeOptOutViaStaff(String name) {
    return 'Ajoutée par $name';
  }

  @override
  String get mergeUnsubscribeFooter =>
      'Chaque e-mail se termine par un lien de désabonnement dans la langue du destinataire.';

  @override
  String get unsubscribeTitle => 'Se désabonner des envois';

  @override
  String unsubscribeQuestion(String company, String email) {
    return 'Ne plus recevoir les envois de $company à l\'adresse $email ?';
  }

  @override
  String get unsubscribeAction => 'Se désabonner';

  @override
  String get unsubscribeDone =>
      'Vous êtes désabonné. Vous ne recevrez plus ces envois.';

  @override
  String get unsubscribeAlready => 'Cette adresse est déjà désabonnée.';

  @override
  String get unsubscribeInvalid =>
      'Ce lien de désabonnement n\'est pas valide.';

  @override
  String get productMedia => 'Photos et vidéos';

  @override
  String get addPictureOrVideo => 'Ajouter des photos ou vidéos';

  @override
  String get noMedia => 'Aucune photo ou vidéo pour le moment.';

  @override
  String get makeDefault => 'Définir par défaut';

  @override
  String get defaultMedia => 'Par défaut';

  @override
  String get tutAttributesTitle => 'Propriétés produit personnalisées';

  @override
  String get tutAttributesSummary =>
      'Définissez des attributs produit propres à votre entreprise dans Administration et renseignez-les sur un produit.';

  @override
  String get tutAttributesNeedsTitle => 'Contrôleur du tutoriel requis';

  @override
  String get tutAttributesNeedsBody =>
      'Ce chapitre enregistre des propriétés techniques sur PLC-BASE (PLC standard). Créez PLC-BASE au Chapitre 2 (Automates PLC, licences parallèles & réseau) ou utilisez Assistance pour le créer maintenant.';

  @override
  String get tutAttributesIntroTitle => 'Pourquoi des propriétés génériques';

  @override
  String get tutAttributesIntroBody =>
      'Chaque entreprise possède des caractéristiques propres à ses gammes—comme le nombre de relais, de FET, d\'entrées numériques ou la sortie 24V polarisée sur 2 fils—qui sont sans intérêt pour d\'autres entreprises. L\'administrateur les définit une fois dans Administration → Attributs, et elles apparaissent aussitôt sur chaque produit.';

  @override
  String get tutAttributesOpenAdminTitle => 'Ouvrir Administration → Attributs';

  @override
  String get tutAttributesOpenAdminBody =>
      'Ouvrez Administration depuis la barre de navigation et sélectionnez l\'onglet Attributs.';

  @override
  String get tutAttributesRelaysTitle => 'Définir le nombre de relais';

  @override
  String get tutAttributesRelaysBody =>
      'Cliquez sur Nouvel attribut et créez un attribut Nombre avec la clé relay_count, le libellé Relays, le type Nombre et la portée Produit.';

  @override
  String get tutAttributesRelaysHint =>
      'Les clés utilisent le format snake_case (lettres minuscules, chiffres et underscores) pour être référencées dans les configurateurs et règles.';

  @override
  String get tutAttributesFetsTitle => 'Définir le nombre de FET';

  @override
  String get tutAttributesFetsBody =>
      'Cliquez sur Nouvel attribut et créez un attribut Nombre avec la clé fet_count, le libellé FETs, le type Nombre et la portée Produit.';

  @override
  String get tutAttributesDigitalInputsTitle =>
      'Définir les entrées numériques';

  @override
  String get tutAttributesDigitalInputsBody =>
      'Cliquez sur Nouvel attribut et créez un attribut Nombre avec la clé digital_inputs, le libellé Digital inputs, le type Nombre et la portée Produit.';

  @override
  String get tutAttributesOpenControllerTitle => 'Ouvrir le produit Controller';

  @override
  String get tutAttributesOpenControllerBody =>
      'Ouvrez Produits et sélectionnez PLC-BASE (Controller).';

  @override
  String get tutAttributesSuitabilityTabTitle =>
      'Ouvrir l\'onglet Compatibilité';

  @override
  String get tutAttributesSuitabilityTabBody =>
      'Passez à l\'onglet Compatibilité. Tous les attributs actifs de portée Produit apparaissent ici comme champs typés.';

  @override
  String get tutAttributesFillPropertiesTitle =>
      'Saisir les propriétés du contrôleur';

  @override
  String get tutAttributesFillPropertiesBody =>
      'Renseignez les champs pour les clés relay_count = 4, fet_count = 6, digital_inputs = 8 et analog_4_20ma_inputs = 2, rs485_ports = 2, i2c_bus = Oui, licensed_outputs_tier = 10 (si un libellé affiché diffère, utilisez le champ existant portant cette clé), puis cliquez sur Enregistrer.';

  @override
  String get tutAttributesFillPropertiesHint =>
      'Laissez un champ vide s\'il ne s\'applique pas à un produit ; seules les valeurs saisies sont enregistrées.';

  @override
  String get tutAttributesDoneTitle => 'Propriétés spécifiques enregistrées';

  @override
  String get tutAttributesDoneBody =>
      'PLC-BASE stocke désormais des propriétés typées et validées propres à votre gamme. Les formules du configurateur et les règles CRM peuvent les exploiter sans modifier le schéma.';

  @override
  String get tutDeliveringTitle => 'Livrer et facturer';

  @override
  String get tutDeliveringSummary =>
      'Casquettes : magasin et comptabilité. Réservez les convoyeurs, expédiez-les à Brightwheel et facturez ce qui a été expédié.';

  @override
  String get tutDeliveringNeedsTitle => 'D\'abord le chapitre 12';

  @override
  String get tutDeliveringNeedsBody =>
      'Ce chapitre a besoin de la commande de Brightwheel du chapitre 12, avec la référence client TUT-PO-1 et entièrement produite, et ne l\'a pas trouvée. Terminez d\'abord le chapitre 12.';

  @override
  String get tutDeliveringOpenOrderTitle =>
      'Retour à la commande de Brightwheel';

  @override
  String get tutDeliveringOpenOrderBody =>
      'Dix convoyeurs sont fabriqués et attendent au magasin. Ouvrez la commande : son statut indique qu\'elle est prête à expédier.';

  @override
  String get tutDeliveringReserveTitle => 'Réservez le stock';

  @override
  String get tutDeliveringReserveBody =>
      'Sous Disponibilité du stock, vous voyez ce qui est en stock et ce qui est encore libre. Appuyez sur Réserver : ces dix convoyeurs sont désormais gardés pour Brightwheel, et personne ne peut les promettre à un autre client.';

  @override
  String get tutDeliveringReserveHint =>
      'Une livraison propose ce qui est réservé pour la commande. Sans réservation, sa liste de préparation est vide.';

  @override
  String get tutDeliveringPlanTitle => 'Planifiez la livraison';

  @override
  String get tutDeliveringPlanBody =>
      'Sous Livraisons, appuyez sur Nouvelle livraison. Un bon de livraison s\'ouvre avec l\'adresse du client et une liste de préparation : quoi prendre, combien et à quel emplacement.';

  @override
  String get tutDeliveringShipTitle => 'Expédiez-la';

  @override
  String get tutDeliveringShipBody =>
      'Vérifiez la liste de préparation et appuyez sur Expédier. Les convoyeurs quittent le stock, la réservation est consommée et la commande passe à expédiée.';

  @override
  String get tutDeliveringShipHint =>
      'Le transporteur et le numéro de suivi sont facultatifs. Une erreur de quantité se corrige ici, avant l\'expédition.';

  @override
  String get tutDeliveringTurnoverTitle =>
      'Une question avant la première facture';

  @override
  String get tutDeliveringTurnoverBody =>
      'Les clients peuvent recevoir une remise sur leurs achats de l\'année. Chaque produit doit donc dire s\'il compte. Ouvrez CONV-BELT-1M, appuyez sur Modifier, mettez Inclus dans le chiffre d’affaires ouvrant droit à une remise sur Oui et enregistrez.';

  @override
  String get tutDeliveringTurnoverHint =>
      'Ce réglage se fait une fois par produit. Une facture avec un produit sans ce réglage ne peut pas être comptabilisée.';

  @override
  String get tutDeliveringDraftTitle => 'Préparez la facture';

  @override
  String get tutDeliveringDraftBody =>
      'Dans Finance, choisissez Factures clients et appuyez sur Nouvelle facture client. Choisissez la livraison expédiée de Brightwheel et appuyez sur Enregistrer le brouillon. Les lignes et les prix viennent de la livraison et de la commande.';

  @override
  String get tutDeliveringDraftHint =>
      'Tapez Brightwheel dans le champ Livraison expédiée pour la trouver. Vous facturez ce qui est expédié, pas ce qui est commandé.';

  @override
  String get tutDeliveringPostTitle => 'Comptabilisez la facture';

  @override
  String get tutDeliveringPostBody =>
      'Ouvrez le brouillon dans la liste, vérifiez-le et appuyez sur Comptabiliser le document. La facture reçoit son numéro et une communication de paiement : le client l\'indique sur son paiement, et vous en aurez besoin au chapitre 17.';

  @override
  String get tutDeliveringPostHint =>
      'Une facture comptabilisée ne peut plus être modifiée. Une erreur se corrige avec une note de crédit.';

  @override
  String get tutDeliveringDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutDeliveringDoneBody =>
      'La réservation garde la marchandise pour un client, la livraison la sort du stock, et la facture suit ce qui a été expédié. Ensuite : démarrer la comptabilité.';

  @override
  String get tutBooksTitle => 'Démarrer la comptabilité';

  @override
  String get tutBooksSummary =>
      'Casquette : comptabilité. Mettez en place un plan comptable, laissez les documents se comptabiliser et lisez l\'écriture de votre facture.';

  @override
  String get tutBooksNeedsTitle => 'D\'abord le chapitre 15';

  @override
  String get tutBooksNeedsBody =>
      'Ce chapitre a besoin de la facture comptabilisée à Brightwheel du chapitre 15 et ne l\'a pas trouvée. Terminez d\'abord le chapitre 15.';

  @override
  String get tutBooksOpenTitle => 'Ouvrez Comptabilité';

  @override
  String get tutBooksOpenBody =>
      'Vous avez acheté, produit, expédié et facturé. Le grand livre traduit tout cela en euros. Il est encore vide : ouvrez Comptabilité, sous Back-office.';

  @override
  String get tutBooksSetupTitle => 'Mettez les comptes en place';

  @override
  String get tutBooksSetupBody =>
      'Choisissez Comptabilisation et appuyez sur Configurer la comptabilité. Vous obtenez un plan comptable, les journaux et, pour chaque type d\'opération, le compte où elle va.';

  @override
  String get tutBooksSetupHint =>
      'C\'est un point de départ générique. Dans votre entreprise, faites vérifier les comptes par votre comptable avant de les utiliser.';

  @override
  String get tutBooksAutomaticTitle => 'Laissez les documents se comptabiliser';

  @override
  String get tutBooksAutomaticBody =>
      'Activez Comptabilisation automatique. Désormais, une facture, une réception ou une livraison crée sa propre écriture, et personne ne doit la ressaisir.';

  @override
  String get tutBooksEarlierTitle => 'Comptabilisez ce qui précède';

  @override
  String get tutBooksEarlierBody =>
      'Les documents des chapitres précédents ne sont pas encore dans les livres. À Comptabiliser les documents antérieurs, appuyez sur Comptabiliser. Vous voyez d\'abord ce qui serait comptabilisé ; appuyez encore une fois pour le faire.';

  @override
  String get tutBooksEarlierHint =>
      'Chaque document est comptabilisé à sa propre date. Un brouillon ou une facture contestée est laissé de côté.';

  @override
  String get tutBooksEntryTitle => 'Ouvrez l\'écriture de votre facture';

  @override
  String get tutBooksEntryBody =>
      'Choisissez Écritures. Les voilà : les réceptions, la facture fournisseur, la livraison et votre facture client. Ouvrez celle du journal des ventes, dont le numéro commence par SAL.';

  @override
  String get tutBooksEntryHint =>
      'Les premières lettres sont le journal : PUR pour les achats, SAL pour les ventes, STK pour le stock.';

  @override
  String get tutBooksReadTitle => 'Lisez l\'écriture';

  @override
  String get tutBooksReadBody =>
      'Chaque écriture a deux côtés égaux. Ici, le débit dit que Brightwheel vous doit l\'argent, et le crédit que vous l\'avez gagné par une vente. Avec une différence, l\'écriture ne pourrait pas être passée. Appuyez sur Suivant.';

  @override
  String get tutBooksDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutBooksDoneBody =>
      'La configuration vous donne les comptes, la comptabilisation automatique tient les livres à jour pendant que les autres travaillent, et chaque écriture ramène à son document. Ensuite : être payé.';

  @override
  String get tutBankTitle => 'Être payé';

  @override
  String get tutBankSummary =>
      'Casquette : comptabilité. Ajoutez votre compte bancaire, recevez un extrait et associez le paiement à la facture.';

  @override
  String get tutBankNeedsTitle => 'D\'abord le chapitre 16';

  @override
  String get tutBankNeedsBody =>
      'Ce chapitre a besoin de la facture à Brightwheel dans les livres, et elle n\'y est pas (encore). Terminez d\'abord le chapitre 16.';

  @override
  String get tutBankAccountTitle => 'Ajoutez votre compte bancaire';

  @override
  String get tutBankAccountBody =>
      'Dans Comptabilité, choisissez Banque et appuyez sur Comptes bancaires, puis sur Nouveau compte bancaire. Tapez l\'IBAN BE68 5390 0754 7034 et enregistrez. Le journal de banque est déjà rempli.';

  @override
  String get tutBankAccountHint =>
      'C\'est un numéro d\'exemple. Un extrait d\'un compte que vous n\'avez pas ajouté est refusé.';

  @override
  String get tutBankStatementTitle => 'La banque envoie un extrait';

  @override
  String get tutBankStatementBody =>
      'Fermez la fenêtre des comptes. Normalement, vous téléchargez un extrait auprès de votre banque (CODA ou CAMT.053) et appuyez sur Importer un extrait. Ici, le bouton ci-dessous le fait pour vous : Brightwheel a payé.';

  @override
  String get tutBankStatementAction => 'Simuler un extrait bancaire';

  @override
  String get tutBankConfirmTitle => 'Confirmez l\'association';

  @override
  String get tutBankConfirmBody =>
      'Ouvrez l\'extrait sous Banque. Le paiement porte la communication de votre facture et son montant exact : TradoCraft est donc certain de ce qu\'il règle. Appuyez sur Confirmer 1 certains.';

  @override
  String get tutBankConfirmHint =>
      'Rien n\'est comptabilisé avant qu\'une personne ne confirme. Si la communication manque, vous attribuez le paiement vous-même.';

  @override
  String get tutBankPaidTitle => 'La facture est payée';

  @override
  String get tutBankPaidBody =>
      'Dans Finance, regardez à nouveau Factures clients. La facture de Brightwheel indique maintenant payée. Personne ne l\'a marquée à la main : cela découle du paiement. Appuyez sur Suivant.';

  @override
  String get tutBankDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutBankDoneBody =>
      'La communication de la facture revient sur l\'extrait, et c\'est ainsi que les deux se retrouvent. Du premier e-mail de Maya à l\'argent en banque, vous avez suivi une commande de bout en bout. Ensuite : payer les fournisseurs.';

  @override
  String get tutPayingTitle => 'Payer les fournisseurs';

  @override
  String get tutPayingSummary =>
      'Casquette : comptabilité. Enregistrez le compte bancaire de votre fournisseur, faites-le vérifier et préparez un lot de paiement pour les factures à échéance.';

  @override
  String get tutPayingNeedsTitle => 'D\'abord les chapitres 7 et 16';

  @override
  String get tutPayingNeedsBody =>
      'Ce chapitre a besoin de la facture approuvée TUT-INV-001 de Voltaic Drives dans les livres, et elle n\'y est pas (encore). Terminez d\'abord les chapitres 7 et 16.';

  @override
  String get tutPayingAccountTitle => 'Où va l\'argent ?';

  @override
  String get tutPayingAccountBody =>
      'Vous devez encore payer les pièces à Voltaic Drives. Dans Finance, choisissez Comptes bancaires des fournisseurs et appuyez sur Ajouter un compte bancaire. Cherchez Voltaic, saisissez l\'IBAN DE89 3704 0044 0532 0130 00 et enregistrez.';

  @override
  String get tutPayingAccountHint =>
      'C\'est un numéro d\'exemple. Ne recopiez jamais un nouveau numéro de compte d\'un e-mail sans le vérifier : c\'est exactement ainsi que fonctionnent les fausses factures.';

  @override
  String get tutPayingAloneTitle => 'À deux, ou seul';

  @override
  String get tutPayingAloneBody =>
      'Le compte attend maintenant une confirmation. Normalement, un collègue s\'en charge : la personne qui saisit un compte ne peut pas le confirmer. Ici, vous êtes seul. Choisissez donc Paramètres dans Finance, activez Une seule personne peut payer et enregistrez.';

  @override
  String get tutPayingAloneHint =>
      'C\'est réservé à une entreprise avec une seule personne aux finances. À deux, laissez cette option désactivée : elle protège l\'entreprise, et vous deux.';

  @override
  String get tutPayingCheckTitle => 'Confirmez le compte';

  @override
  String get tutPayingCheckBody =>
      'Revenez à Comptes bancaires des fournisseurs et appuyez sur Confirmer à côté de Voltaic Drives. Dans votre entreprise, comparez d\'abord le numéro avec une autre source, par exemple en appelant un numéro de téléphone que vous aviez déjà.';

  @override
  String get tutPayingPrepareTitle => 'Préparez le lot de paiement';

  @override
  String get tutPayingPrepareBody =>
      'Choisissez Lots de paiement et appuyez sur Nouveau lot de paiement. La facture de Voltaic arrive à échéance 30 jours après sa date : mettez donc Factures échues au à un jour situé dans plus d\'un mois. Appuyez ensuite sur Préparer.';

  @override
  String get tutPayingPrepareHint =>
      'Chaque facture approuvée qui échoit d\'ici là est reprise, moins les avoirs, avec un seul virement par fournisseur. La facture contestée TUT-INV-002 n\'en fait pas partie. Pas de compte pour payer ? Ajoutez-le d\'abord au chapitre 17.';

  @override
  String get tutPayingApproveTitle => 'Approuvez le lot';

  @override
  String get tutPayingApproveBody =>
      'Regardez le fournisseur, le compte et le montant, et appuyez sur Approuver. Cela aussi est normalement le travail d\'une deuxième personne.';

  @override
  String get tutPayingFileTitle => 'Le fichier pour la banque';

  @override
  String get tutPayingFileBody =>
      'Dans votre entreprise, vous appuyez maintenant sur Créer le fichier, puis vous envoyez ce fichier à votre banque. Un seul fichier paie tous les fournisseurs à la fois. Ceci est un environnement d\'exercice, où TradoCraft refuse de le créer, pour qu\'aucun exercice n\'arrive jamais à une banque. Appuyez sur Suivant.';

  @override
  String get tutPayingFileHint =>
      'Quand la banque a payé, le lot figure sur votre extrait comme un seul montant. Confirmez-le, et toutes ses factures sont payées.';

  @override
  String get tutPayingStateTitle => 'La facture est en paiement';

  @override
  String get tutPayingStateBody =>
      'Choisissez Factures fournisseur. TUT-INV-001 indique maintenant En paiement : un deuxième lot ne peut donc pas la payer une nouvelle fois. Elle sera payée dès que vous confirmerez le paiement sur l\'extrait bancaire. Appuyez sur Suivant.';

  @override
  String get tutPayingDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutPayingDoneBody =>
      'Une personne saisit un compte, une autre le confirme. Une personne prépare un lot, une autre l\'approuve. C\'est ainsi que vous payez beaucoup de factures à la fois, et seulement les bonnes. Ensuite : lire les chiffres.';

  @override
  String get tutFiguresTitle => 'Lire les chiffres';

  @override
  String get tutFiguresSummary =>
      'Casquette : gérant. Voyez ce que vous avez gagné, ce qu\'il y a derrière un montant, ce que vous possédez et devez, et où est allé l\'argent.';

  @override
  String get tutFiguresNeedsTitle => 'D\'abord le chapitre 16';

  @override
  String get tutFiguresNeedsBody =>
      'Ce chapitre lit les livres, et aucune facture client n\'y figure (encore). Terminez d\'abord le chapitre 16.';

  @override
  String get tutFiguresProfitTitle => 'Avons-nous gagné quelque chose ?';

  @override
  String get tutFiguresProfitBody =>
      'Dans Comptabilité, choisissez Rapports financiers. Le Compte de résultats est le premier que vous voyez.';

  @override
  String get tutFiguresMarginTitle => 'Lisez de haut en bas';

  @override
  String get tutFiguresMarginBody =>
      'Le chiffre d\'affaires est ce que vous avez facturé à Brightwheel. En dessous figurent les coûts des convoyeurs qui ont quitté l\'entrepôt. Ce qui reste est votre marge brute. Appuyez sur Suivant.';

  @override
  String get tutFiguresMarginHint =>
      'Les salaires, le loyer et l\'électricité ne sont pas encore dans ces livres. C\'est pourquoi le résultat est si beau.';

  @override
  String get tutFiguresBehindTitle => 'Qu\'y a-t-il derrière un montant ?';

  @override
  String get tutFiguresBehindBody =>
      'Cliquez sur le montant du compte 5000, Cost of goods sold (le coût de ce qui a été vendu). Vous voyez les écritures qui le composent.';

  @override
  String get tutFiguresBehindHint =>
      'Cela fonctionne pour chaque montant d\'un compte. Chaque écriture mène à son document : une question sur un chiffre a donc toujours une réponse.';

  @override
  String get tutFiguresBalanceTitle => 'Que possédons-nous, que devons-nous ?';

  @override
  String get tutFiguresBalanceBody =>
      'Revenez à Rapports financiers et choisissez Bilan.';

  @override
  String get tutFiguresSidesTitle => 'Deux côtés, un seul total';

  @override
  String get tutFiguresSidesBody =>
      'En haut, ce que l\'entreprise possède, comme le stock et l\'argent en banque. En dessous, d\'où cela vient : le bénéfice réalisé, et ce que vous devez encore à Voltaic. Les deux côtés ont le même total. Appuyez sur Suivant.';

  @override
  String get tutFiguresSidesHint =>
      'Voltaic y figure encore, bien que la facture soit en paiement. Elle disparaît quand la banque a vraiment payé.';

  @override
  String get tutFiguresCashTitle => 'Où est allé l\'argent ?';

  @override
  String get tutFiguresCashBody =>
      'Un bénéfice n\'est pas la même chose que de l\'argent en banque. Choisissez Flux de trésorerie pour voir la différence.';

  @override
  String get tutFiguresMovedTitle => 'Du bénéfice à l\'argent';

  @override
  String get tutFiguresMovedBody =>
      'Il commence par votre résultat et finit par votre compte bancaire. Le stock acheté coûte de l\'argent. Une facture que vous n\'avez pas encore payée vous en laisse davantage. Une entreprise peut donc faire un bénéfice et se retrouver sans argent. Appuyez sur Suivant.';

  @override
  String get tutFiguresAgedTitle => 'Que devons-nous payer, et quand ?';

  @override
  String get tutFiguresAgedBody =>
      'Choisissez Balance âgée, puis Fournisseurs. Voltaic Drives est sous Non échu. Si vous attendez trop, le montant passe dans les colonnes de droite.';

  @override
  String get tutFiguresAgedHint =>
      'La même liste pour Clients montre qui doit encore vous payer. Sélectionnez-y un client pour lui envoyer un relevé.';

  @override
  String get tutFiguresDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutFiguresDoneBody =>
      'Le compte de résultats montre ce que vous avez gagné, le bilan où vous en êtes, et le flux de trésorerie où est allé l\'argent. PDF ou Excel donne le même rapport sous forme de fichier, par exemple pour votre comptable. Du premier e-mail de Maya aux chiffres de l\'entreprise : voilà toute l\'histoire. Ensuite : le travail de tous les jours, en commençant par le scanner au magasin.';

  @override
  String get tutScanningTitle => 'Codes-barres et inventaire';

  @override
  String get tutScanningSummary =>
      'Casquette : magasin. Donnez un code-barres au convoyeur et comptez-le avec un scanner.';

  @override
  String get tutScanningNeedsTitle => 'D\'abord les chapitres 1 à 15';

  @override
  String get tutScanningNeedsBody =>
      'Ce chapitre compte CONV-BELT-1M et n\'a pas trouvé ce produit. Terminez d\'abord les chapitres 1 à 15.';

  @override
  String get tutScanningBarcodeTitle => 'Donnez un code-barres au convoyeur';

  @override
  String get tutScanningBarcodeBody =>
      'Ouvrez CONV-BELT-1M et appuyez sur Modifier. Sous Codes-barres, tapez 2000000000015 dans Ajouter un code-barres et appuyez sur Entrée. Enregistrez ensuite.';

  @override
  String get tutScanningBarcodeHint =>
      'Pas de scanner sous la main ? Vous n\'en avez pas besoin : un scanner tape le code et appuie sur Entrée, et vous pouvez faire de même. Ce numéro est prévu pour un usage interne à une entreprise. Pour vos propres produits, scannez le code qui figure sur la boîte.';

  @override
  String get tutScanningCountTitle => 'Démarrez un inventaire';

  @override
  String get tutScanningCountBody =>
      'Le stock affiché est-il aussi dans le rayon ? Ouvrez Stock, choisissez Inventaires et appuyez sur Nouvel inventaire. Choisissez l\'entrepôt MAIN et, sous Un seul produit, CONV-BELT-1M. Appuyez ensuite sur Démarrer l\'inventaire.';

  @override
  String get tutScanningCountHint =>
      'Sans produit, vous comptez tout l\'entrepôt, ou un seul emplacement.';

  @override
  String get tutScanningScanTitle => 'Comptez avec le scanner';

  @override
  String get tutScanningScanBody =>
      'Allez au rayon : il y a un convoyeur de moins que ce que dit l\'écran. Scannez chaque convoyeur que vous voyez : tapez 2000000000015 dans le champ Scanner et appuyez sur Entrée, une fois par convoyeur. Quand Compté indique un de moins que Attendu, appuyez sur Comptabiliser l\'inventaire et confirmez.';

  @override
  String get tutScanningScanHint =>
      'Vous préférez ne pas scanner ? Tapez le nombre sous Compté. Rien dans le rayon ? Tapez alors 0. Ne déplacez pas de marchandises pendant le comptage : une fois l\'inventaire comptabilisé, ce que vous avez compté devient le stock.';

  @override
  String get tutScanningDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutScanningDoneBody =>
      'Un code-barres trouve le produit et un inventaire corrige le stock. Scanner va plus vite que taper, sans fautes de frappe. Ensuite : avec le scanner dans les rayons, pour deux commandes à la fois.';

  @override
  String get tutPickingTitle => 'Prélever, emballer et expédier';

  @override
  String get tutPickingSummary =>
      'Casquette : entrepôt. Prélevez les articles de deux commandes en une seule tournée, emballez-les et expédiez-les.';

  @override
  String get tutPickingOrdersTitle => 'Deux commandes à la fois';

  @override
  String get tutPickingOrdersBody =>
      'Au chapitre 15, vous avez expédié une commande directement. Dans un entrepôt chargé, vous prélevez les articles de plusieurs commandes en une seule tournée. Le bouton ci-dessous prépare deux commandes de pièces : des rouleaux pour Alpha Installaties, des roulements et des courroies pour Bêta Industrie.';

  @override
  String get tutPickingOrdersHint =>
      'Le bouton crée l\'entrepôt TUT avec trois emplacements, y met les pièces et les réserve pour deux commandes confirmées. Chaque commande reçoit une livraison avec le transporteur Demo Express.';

  @override
  String get tutPickingOrdersAction => 'Préparer deux commandes';

  @override
  String get tutPickingPlanTitle => 'Planifiez la tournée';

  @override
  String get tutPickingPlanBody =>
      'Ouvrez Livraisons, appuyez sur Listes de prélèvement, puis sur Planifier le prélèvement. Sélectionnez les deux livraisons de Demo Express, appuyez sur Créer les listes, puis encore une fois dans la fenêtre. Laissez Une liste par zone désactivé.';

  @override
  String get tutPickingPlanHint =>
      'Il vous faut une seule liste avec les deux livraisons. Vous en avez créé une autre ? Ouvrez-la, appuyez sur Clôturer la liste et planifiez à nouveau.';

  @override
  String get tutPickingOpenTitle => 'Ouvrez la liste de prélèvement';

  @override
  String get tutPickingOpenBody =>
      'Ouvrez la nouvelle liste. Elle montre un prélèvement à la fois, dans l\'ordre du parcours : d\'abord A-01, puis A-02, puis B-01. Sur un téléphone ou un terminal portable, l\'écran est le même.';

  @override
  String get tutPickingPlaceTitle => 'Scannez l\'emplacement';

  @override
  String get tutPickingPlaceBody =>
      'Vous êtes devant A-01. Scannez son étiquette, pour que TradoCraft sache que vous êtes au bon endroit. Pas de scanner ? Tapez TUT-A-01 dans le champ de scan et appuyez sur Entrée.';

  @override
  String get tutPickingPlaceHint =>
      'Un scanner fait exactement la même chose : il tape le code et appuie sur Entrée. Si vous scannez un autre emplacement, l\'écran le dit.';

  @override
  String get tutPickingGoodsTitle => 'Scannez les articles';

  @override
  String get tutPickingGoodsBody =>
      'Prenez deux rouleaux et scannez-les tous les deux : tapez TUT-ROLLER et appuyez sur Entrée, deux fois. Après le second, le prélèvement est confirmé et le suivant apparaît.';

  @override
  String get tutPickingGoodsHint =>
      'Chaque scan compte une pièce. Un mauvais produit est refusé : il ne finit donc jamais dans le carton.';

  @override
  String get tutPickingButtonTitle => 'Ou utilisez le bouton';

  @override
  String get tutPickingButtonBody =>
      'L\'étiquette des roulements en A-02 est abîmée. Cela arrive. Comptez quatre roulements et appuyez sur le grand bouton qui les indique comme prélevés.';

  @override
  String get tutPickingButtonHint =>
      'Tout peut se faire sans scanner. Un scan est plus sûr, car il vérifie l\'emplacement et le produit.';

  @override
  String get tutPickingShortTitle => 'Il manque une courroie';

  @override
  String get tutPickingShortBody =>
      'En B-01, vous devez prendre trois courroies, mais il n\'y en a que deux. Appuyez sur Moins trouvé, indiquez 2, laissez Pas assez sur place et Livrer plus tard, et appuyez sur Confirmer.';

  @override
  String get tutPickingShortHint =>
      'Avec Chercher ailleurs, TradoCraft cherche la courroie manquante à un autre emplacement et l\'ajoute à votre tournée. Ces courroies ne se trouvent qu\'à un seul emplacement.';

  @override
  String get tutPickingPackTitle => 'Emballez la première livraison';

  @override
  String get tutPickingPackBody =>
      'Tous les articles sont sur votre chariot. Appuyez sur Emballer pour la livraison d\'Alpha Installaties, celle des rouleaux. Scannez TUT-ROLLER, ou appuyez sur Le reste dans le colis 1, jusqu\'à ce que les deux rouleaux soient emballés.';

  @override
  String get tutPickingPackHint =>
      'Le premier scan crée le colis 1. Pour un deuxième carton, appuyez sur Nouveau colis. M\'y emmener ouvre la bonne livraison.';

  @override
  String get tutPickingWeightTitle => 'Pesez le colis';

  @override
  String get tutPickingWeightBody =>
      'Appuyez sur Modifier au colis 1, indiquez le poids, par exemple 3,5 kg, et enregistrez.';

  @override
  String get tutPickingWeightHint =>
      'Le transporteur demande souvent le poids et les dimensions. Le SSCC est un numéro qui identifie un colis dans le monde entier. Vous pouvez le laisser vide.';

  @override
  String get tutPickingPapersTitle => 'Les papiers';

  @override
  String get tutPickingPapersBody =>
      'En haut à droite, vous créez les listes de colisage et les étiquettes de colis en PDF. La liste va dans le carton et l\'étiquette dessus. Jetez-y un œil si vous voulez, puis appuyez sur Suivant.';

  @override
  String get tutPickingShipTitle => 'Expédiez';

  @override
  String get tutPickingShipBody =>
      'Tout est emballé. Appuyez sur Expédier, indiquez le numéro de suivi du transporteur, par exemple DEMO-0001, et appuyez encore sur Expédier. Les rouleaux quittent maintenant le stock.';

  @override
  String get tutPickingShipHint =>
      'Expédier reste désactivé tant qu\'un article n\'est pas emballé ou qu\'un colis est vide.';

  @override
  String get tutPickingSecondTitle => 'À vous, tout seul';

  @override
  String get tutPickingSecondBody =>
      'Faites de même pour Bêta Industrie : emballez les quatre roulements et les deux courroies, et expédiez la livraison. M\'y emmener l\'ouvre.';

  @override
  String get tutPickingSecondHint =>
      'Scannez TUT-BEARING et TUT-BELT, ou utilisez le bouton qui met le reste dans le colis 1. Les deux produits peuvent aller dans un même colis.';

  @override
  String get tutPickingRestTitle => 'La troisième courroie';

  @override
  String get tutPickingRestBody =>
      'Ouvrez la commande de Bêta Industrie. Elle est partiellement expédiée : il manque encore une courroie. Quand vous l\'aurez, Nouvelle livraison planifie le reste. Rien n\'est à ressaisir. Appuyez sur Suivant.';

  @override
  String get tutPickingRestHint =>
      'Le stock compte encore la courroie manquante en B-01, car un prélèvement incomplet ne corrige pas le stock. Comptez l\'emplacement pour le rectifier.';

  @override
  String get tutPickingDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutPickingDoneBody =>
      'Une tournée pour plusieurs commandes, un contrôle à chaque scan, un motif quand il manque quelque chose, et une livraison qui contient ce qui était vraiment dans le carton. Le reste demeure sur la commande jusqu\'à sa livraison. Ensuite : une réunion avec Maya.';

  @override
  String get tutCalendarTitle => 'L\'agenda';

  @override
  String get tutCalendarSummary =>
      'Casquette : service client. Planifiez une réunion à partir du ticket de Maya, à un moment qui convient à tous, et réservez une salle.';

  @override
  String get tutCalendarNeedsTitle => 'D\'abord le chapitre 10';

  @override
  String get tutCalendarNeedsBody =>
      'Ce chapitre planifie une réunion à partir du ticket de l\'e-mail de Maya et n\'a pas trouvé ce ticket. Terminez d\'abord le chapitre 10.';

  @override
  String get tutCalendarOpenTitle => 'Qui fait quoi, et quand ?';

  @override
  String get tutCalendarOpenBody =>
      'Maya veut parler de l\'installation de ses convoyeurs. Ouvrez l\'Agenda dans le menu.';

  @override
  String get tutCalendarRoomTitle => 'Une salle pour se réunir';

  @override
  String get tutCalendarRoomBody =>
      'Appuyez sur l\'engrenage, Réglages de l\'agenda. Sous Salles et ressources, tapez le nom Salle de réunion et 8 places, puis appuyez sur Ajouter. Enregistrez ensuite les réglages.';

  @override
  String get tutCalendarRoomHint =>
      'Vous ne faites cela qu\'une fois. Une camionnette ou un projecteur fonctionne de la même façon : ce qui est dans la liste ne peut être réservé que par une réunion à la fois.';

  @override
  String get tutCalendarPlanTitle => 'Planifiez la réunion depuis le ticket';

  @override
  String get tutCalendarPlanBody =>
      'Ouvrez le ticket de Maya et appuyez sur le bouton agenda en haut. Tapez un titre, par exemple Installation chez Brightwheel. Appuyez sur Ajouter un collègue et choisissez quelqu\'un. Cochez la Salle de réunion ou une autre salle. Appuyez ensuite sur Trouver un moment, choisissez une des heures et enregistrez.';

  @override
  String get tutCalendarPlanHint =>
      'Trouver un moment cherche des heures où vous, vos collègues et la salle êtes tous libres, pendant les heures de travail. Pas de collègues dans cet environnement ? Ajoutez plutôt une adresse e-mail.';

  @override
  String get tutCalendarLookTitle => 'La voilà';

  @override
  String get tutCalendarLookBody =>
      'Retournez à l\'Agenda. La réunion figure à sa date. Cliquez dessus pour voir qui est invité et de quel ticket il s\'agit. Appuyez sur Suivant.';

  @override
  String get tutCalendarLookHint =>
      'Elle n\'est pas à l\'écran ? Appuyez sur la flèche pour la semaine suivante, ou choisissez Mois. En situation réelle, chaque personne invitée reçoit un message, sauf si elle l\'a désactivé, et peut répondre.';

  @override
  String get tutCalendarMoveTitle =>
      'Maya appelle : plus tard, c\'est possible ?';

  @override
  String get tutCalendarMoveBody =>
      'Ouvrez la réunion, appuyez sur Modifier, choisissez une autre heure avec Trouver un moment et enregistrez. En situation réelle, les personnes invitées sont prévenues automatiquement, sauf si elles l\'ont désactivé.';

  @override
  String get tutCalendarMoveHint =>
      'Vous pouvez aussi faire glisser une réunion vers une autre heure : maintenez-la appuyée, puis déplacez-la.';

  @override
  String get tutCalendarPeopleTitle => 'Votre collègue est-il libre ?';

  @override
  String get tutCalendarPeopleBody =>
      'Appuyez sur Moi seulement et cochez la personne que vous avez invitée. Appuyez sur Afficher : vous voyez maintenant les deux agendas en un. Appuyez sur Suivant.';

  @override
  String get tutCalendarPeopleHint =>
      'Vous avez seulement invité une adresse e-mail ? Appuyez alors simplement sur Suivant. Vous voyez que quelqu\'un est occupé par une réunion privée, mais pas par quoi. Dans Réglages de l\'agenda, vous pouvez aussi vous abonner à cet agenda sur votre téléphone.';

  @override
  String get tutCalendarDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutCalendarDoneBody =>
      'Vous avez planifié une réunion à partir d\'un ticket : tous ceux qui lisent le ticket sont donc au courant. TradoCraft a trouvé le moment et gardé la salle libre. Ensuite : acheter au bon prix.';

  @override
  String get tutOffersTitle => 'Acheter au bon prix';

  @override
  String get tutOffersSummary =>
      'Casquette : achats. Notez ce qu\'un fournisseur demande par quantité et à partir de quelle date, et commandez au prix en vigueur.';

  @override
  String get tutOffersNeedsTitle => 'D\'abord le chapitre 5';

  @override
  String get tutOffersNeedsBody =>
      'Ce chapitre achète chez le fournisseur Ironbridge Frames, TUT-SUP-B, et ne l\'a pas trouvé. Terminez d\'abord le chapitre 5.';

  @override
  String get tutOffersProductTitle => 'Une deuxième offre pour les variateurs';

  @override
  String get tutOffersProductBody =>
      'Vous achetez vos variateurs chez Voltaic à 45 euros. Ironbridge en propose maintenant aussi. Ouvrez Ironbridge Frames et appuyez sur Ajouter un produit. Choisissez VFD-3P-055, laissez le prix unitaire vide, et tapez un délai de 5 jours et une quantité minimale de commande de 1. Enregistrez ensuite.';

  @override
  String get tutOffersProductHint =>
      'Le prix reste vide parce qu\'Ironbridge en a deux, selon la quantité achetée. Vous les saisissez à l\'étape suivante.';

  @override
  String get tutOffersBreaksTitle => 'Plus vous achetez, moins c\'est cher';

  @override
  String get tutOffersBreaksBody =>
      'À VFD-3P-055, appuyez sur le bouton calendrier, Prix par date, puis sur Nouveaux prix à partir d\'une date. Choisissez aujourd\'hui. Saisissez 46 à partir de la quantité 1, appuyez sur Ajouter un palier de quantité et saisissez 41 à partir de la quantité 25. Enregistrez ensuite.';

  @override
  String get tutOffersBreaksHint =>
      'Les prix indiquent Prévu ? Ils ne commencent donc que plus tard. Ajoutez les mêmes prix avec la date d\'aujourd\'hui.';

  @override
  String get tutOffersLaterTitle => 'Les prix du mois prochain';

  @override
  String get tutOffersLaterBody =>
      'Ironbridge a annoncé de nouveaux prix. Appuyez encore sur Nouveaux prix à partir d\'une date et choisissez un jour du mois prochain. Saisissez 48 à partir de la quantité 1 et 43 à partir de la quantité 25, puis enregistrez.';

  @override
  String get tutOffersLaterHint =>
      'Ces prix sont Prévus : ils entrent en vigueur d\'eux-mêmes à leur date. Jusque-là, vous pouvez encore les modifier. Les anciens prix restent dans la liste : vous voyez toujours ce que vous avez payé.';

  @override
  String get tutOffersOrderTitle => 'Commandez au bon prix';

  @override
  String get tutOffersOrderBody =>
      'Fermez la fenêtre, ouvrez Commandes d\'achat et appuyez sur Nouvelle commande d\'achat. Choisissez Ironbridge, cochez VFD-3P-055 et tapez la quantité 25. Le prix passe de 46 à 41. Enregistrez ensuite.';

  @override
  String get tutOffersOrderHint =>
      'Avec 24 variateurs vous payez 1 104 euros, avec 25 seulement 1 025. Ce variateur de plus vous fait donc gagner de l\'argent. Les prix du mois prochain sont déjà en vigueur ? Vous voyez alors 48 et 43.';

  @override
  String get tutOffersReadTitle => 'Regardez la commande';

  @override
  String get tutOffersReadBody =>
      'La commande porte sur 25 variateurs, au prix à partir de 25 pièces. TradoCraft a pris le prix du jour pour cette quantité, sans que vous ayez à chercher. Appuyez sur Suivant.';

  @override
  String get tutOffersReadHint =>
      'La suite se passe comme au chapitre 6 : approuver, envoyer, recevoir.';

  @override
  String get tutOffersDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutOffersDoneBody =>
      'Les prix changent à leur propre date, et une commande prend celui qui est en vigueur. Ensuite : une machine à vous.';

  @override
  String get tutAssetsTitle => 'Une machine à vous';

  @override
  String get tutAssetsSummary =>
      'Casquette : comptable. Achetez une machine, faites-en une immobilisation et répartissez son prix sur les années où vous l\'utilisez.';

  @override
  String get tutAssetsNeedsTitle => 'D\'abord le chapitre 16';

  @override
  String get tutAssetsNeedsBody =>
      'Ce chapitre a besoin de la comptabilité du chapitre 16, avec la comptabilisation automatique activée. Terminez d\'abord le chapitre 16.';

  @override
  String get tutAssetsCategoryTitle => 'De quel genre de bien s\'agit-il ?';

  @override
  String get tutAssetsCategoryBody =>
      'Vous utiliserez une machine pendant des années, ce n\'est donc pas la charge d\'un seul mois. Dans Comptabilité, choisissez Immobilisations, appuyez sur Catégories d\'immobilisations, puis sur Nouvelle catégorie. Nommez-la Machines. Choisissez 1500 comme Compte d\'immobilisation, 1510 comme Compte d\'amortissements cumulés et 6100 comme Compte de charges. Laissez 60 mois et enregistrez.';

  @override
  String get tutAssetsCategoryHint =>
      '60 mois, c\'est cinq ans. Dans votre entreprise, votre comptable sait quelle durée compter pour une machine, une voiture ou un ordinateur. Les deux comptes de gain et de perte servent le jour où vous vendez quelque chose.';

  @override
  String get tutAssetsInvoiceTitle => 'La facture de la machine';

  @override
  String get tutAssetsInvoiceBody =>
      'Ironbridge Frames a livré une machine d\'assemblage. Dans Finance, créez une facture fournisseur pour Ironbridge, numéro TUT-INV-003, laissez la commande vide et ajoutez une ligne : description Machine d\'assemblage, quantité 1, prix unitaire 12000, et Biens d’investissement comme Type d’achat. Puis enregistrez.';

  @override
  String get tutAssetsInvoiceHint =>
      'Pourquoi pas de commande d\'achat ? Ce que vous commandez entre en stock, et cette machine n\'est pas à vendre. Le type d\'achat met la machine au bon endroit dans la déclaration TVA.';

  @override
  String get tutAssetsApproveTitle => 'Approuvez-la avec un motif';

  @override
  String get tutAssetsApproveBody =>
      'Comme au chapitre 7, le rapprochement échoue, car il n\'y a pas de commande à comparer. Cette fois, vous savez que la facture est juste : appuyez sur Approuver et donnez un motif, par exemple machine convenue avec Ironbridge.';

  @override
  String get tutAssetsApproveHint =>
      'Le motif reste avec la facture : chacun peut voir plus tard qui l\'a approuvée et pourquoi.';

  @override
  String get tutAssetsCreateTitle => 'Faites-en une immobilisation';

  @override
  String get tutAssetsCreateBody =>
      'Les 12 000 entiers sont maintenant une charge de ce mois. Ce n\'est pas juste : la machine travaille cinq ans. Appuyez sur Créer une immobilisation sur la ligne, choisissez Machines comme catégorie et appuyez sur Créer une immobilisation.';

  @override
  String get tutAssetsCreateHint =>
      'Le bouton apparaît une fois la facture approuvée et comptabilisée.';

  @override
  String get tutAssetsActivateTitle => 'Activez-la';

  @override
  String get tutAssetsActivateBody =>
      'L\'immobilisation est un brouillon, vous pouvez donc encore la vérifier. Tout est juste ? Appuyez sur Activer et confirmez. Les 12 000 passent de vos charges à ce que l\'entreprise possède.';

  @override
  String get tutAssetsPlanTitle => 'Chaque mois une part';

  @override
  String get tutAssetsPlanBody =>
      'En dessous, vous voyez le plan : 200 par mois pendant 60 mois. La valeur comptable est ce que la machine vaut encore dans vos comptes. Appuyez sur Suivant.';

  @override
  String get tutAssetsPlanHint =>
      '12 000 divisé par 60 donne 200. Le mois où elle commence compte en entier.';

  @override
  String get tutAssetsMonthTitle => 'Comptabilisez le premier mois';

  @override
  String get tutAssetsMonthBody =>
      'Revenez à Immobilisations et appuyez sur Amortissement. Le dernier mois terminé est proposé, mais la machine est neuve. Appuyez sur la date, choisissez un jour de ce mois, puis appuyez sur Comptabiliser.';

  @override
  String get tutAssetsMonthHint =>
      'Avec Comptabiliser automatiquement chaque mois, TradoCraft le fait tout seul quand un mois est terminé.';

  @override
  String get tutAssetsProfitTitle => 'Quel effet sur le bénéfice ?';

  @override
  String get tutAssetsProfitBody =>
      'Fermez la fenêtre. Choisissez Rapports financiers et regardez le Compte de résultats.';

  @override
  String get tutAssetsReadTitle => '200 au lieu de 12 000';

  @override
  String get tutAssetsReadBody =>
      'Cherchez le compte 6100, Depreciation : 200. Les 11 800 restants sont au bilan, car la machine est toujours à vous. Appuyez sur Suivant.';

  @override
  String get tutAssetsReadHint =>
      'Le mois prochain, 200 de plus suivront, et ainsi de suite, jusqu\'à ce que la machine ne vaille plus rien dans les comptes.';

  @override
  String get tutAssetsDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutAssetsDoneBody =>
      'Ce que vous utilisez pendant des années, vous le payez une fois et le comptez par parts. Si vous vendez la machine un jour, ou si elle tombe en panne, appuyez sur Vendre ou sortir sur l\'immobilisation. Ensuite : un plan pour l\'argent.';

  @override
  String get tutBudgetsTitle => 'Un plan pour l\'argent';

  @override
  String get tutBudgetsSummary =>
      'Casquette : comptable. Faites un budget pour l\'année, voyez une commande le dépasser et changez le plan.';

  @override
  String get tutBudgetsNeedsTitle => 'D\'abord le chapitre 16';

  @override
  String get tutBudgetsNeedsBody =>
      'Ce chapitre a besoin de la comptabilité du chapitre 16, avec la comptabilisation automatique activée. Terminez d\'abord le chapitre 16.';

  @override
  String get tutBudgetsCentreTitle => 'Qui dépense l\'argent ?';

  @override
  String get tutBudgetsCentreBody =>
      'L\'atelier reçoit son propre budget, TradoCraft doit donc connaître l\'atelier. Dans Comptabilité, choisissez Centres de coûts et appuyez sur Nouveau centre de coûts ou projet. Choisissez Cost centre comme type, WORK comme code et Atelier comme nom. Enregistrez ensuite.';

  @override
  String get tutBudgetsCentreHint =>
      'Un centre de coûts est une partie de l\'entreprise qui dépense de l\'argent. Un projet fonctionne de la même façon, mais il se termine un jour.';

  @override
  String get tutBudgetsBudgetTitle => 'Faire un budget';

  @override
  String get tutBudgetsBudgetBody =>
      'Choisissez Budgets et appuyez sur Nouveau budget. Nommez-le Plan, laissez cette année et enregistrez.';

  @override
  String get tutBudgetsBudgetHint =>
      'Un budget est ce que vous pensez gagner et dépenser en un an.';

  @override
  String get tutBudgetsYearTitle => 'Ce que vous savez déjà';

  @override
  String get tutBudgetsYearBody =>
      'La machine coûte 200 par mois : 2 400 pour une année entière. Appuyez sur Ajouter une ligne, choisissez le compte 6100 et tapez 2400 comme montant de l’exercice. Enregistrez ensuite.';

  @override
  String get tutBudgetsYearHint =>
      'TradoCraft répartit le montant sur les douze mois. Avec Par période, vous remplissez chaque mois vous-même. Pas fait le chapitre 24 ? La ligne fonctionne aussi sans la machine.';

  @override
  String get tutBudgetsWorkshopTitle => 'De l\'argent pour l\'atelier';

  @override
  String get tutBudgetsWorkshopBody =>
      'Appuyez encore sur Ajouter une ligne. Choisissez le compte 6000, choisissez le centre de coûts Atelier et tapez 500 comme montant de l’exercice. Enregistrez ensuite.';

  @override
  String get tutBudgetsApproveTitle => 'Approuver le budget';

  @override
  String get tutBudgetsApproveBody =>
      'Le plan est-il bon ? Appuyez sur Approuver et confirmez. À partir de maintenant, les rapports comparent avec ce budget.';

  @override
  String get tutBudgetsApproveHint =>
      'Un budget approuvé ne peut plus changer, tout le monde regarde donc le même plan.';

  @override
  String get tutBudgetsCompareTitle => 'Le plan et la réalité';

  @override
  String get tutBudgetsCompareBody =>
      'Revenez à Comptabilité, choisissez Rapports financiers, puis Budget et réel.';

  @override
  String get tutBudgetsReadTitle => '200 sur 2 400';

  @override
  String get tutBudgetsReadBody =>
      'Cherchez le compte 6100 : prévu 2 400, comptabilisé 200. L\'écart est ce qui vient encore cette année. Appuyez sur Suivant.';

  @override
  String get tutBudgetsReadHint =>
      'Les comptes sans plan sont aussi dans la liste, avec un budget vide.';

  @override
  String get tutBudgetsOrderTitle =>
      'L\'atelier veut des variateurs de réserve';

  @override
  String get tutBudgetsOrderBody =>
      'Dans Achats, ouvrez Commandes d\'achat et appuyez sur Nouvelle commande d\'achat. Choisissez Ironbridge, choisissez le centre de coûts Atelier, cochez VFD-3P-055 et tapez la quantité 15. Enregistrez ensuite.';

  @override
  String get tutBudgetsOrderHint =>
      'Le centre de coûts dit pour qui est la commande. Sans lui, TradoCraft ne peut pas comparer la commande avec le budget de l\'atelier.';

  @override
  String get tutBudgetsWarningTitle => 'Trop pour le plan';

  @override
  String get tutBudgetsWarningBody =>
      'La commande dit en rouge que l\'atelier dépasse son budget : 500 sont prévus, et la commande est plus élevée. Vous le voyez avant d\'acheter, pas quand la facture arrive. Appuyez sur Suivant.';

  @override
  String get tutBudgetsWarningHint =>
      '15 variateurs à 46 font 690, donc 190 de trop. Le prochain prix du chapitre 23 a déjà commencé ? Alors c\'est 220.';

  @override
  String get tutBudgetsCopyTitle => 'Un deuxième plan';

  @override
  String get tutBudgetsCopyBody =>
      'Les variateurs sont vraiment nécessaires, le plan doit donc changer. Ouvrez le budget Plan et appuyez sur Copier. Nommez la copie Plan 2, laissez le pourcentage vide et enregistrez.';

  @override
  String get tutBudgetsCopyHint =>
      'Avec un pourcentage, tous les montants augmentent d\'un coup. C\'est pratique pour le budget de l\'année prochaine.';

  @override
  String get tutBudgetsRaiseTitle => 'Plus pour l\'atelier';

  @override
  String get tutBudgetsRaiseBody =>
      'Cliquez sur la ligne de l\'atelier. Choisissez Par exercice, tapez 1000 et enregistrez.';

  @override
  String get tutBudgetsRaiseHint =>
      'La ligne s\'ouvre avec un montant par mois. Par exercice vous redonne un seul montant.';

  @override
  String get tutBudgetsAgainTitle => 'Approuver le deuxième plan';

  @override
  String get tutBudgetsAgainBody =>
      'Appuyez sur Approuver et confirmez. C\'est le budget approuvé en dernier qui compte.';

  @override
  String get tutBudgetsAgainHint =>
      'Le premier plan reste, vous pouvez donc toujours voir ce que vous attendiez avant.';

  @override
  String get tutBudgetsBuyTitle => 'Maintenant, ça passe';

  @override
  String get tutBudgetsBuyBody =>
      'Revenez à la commande et appuyez sur Approuver. TradoCraft regarde encore le budget et ne demande rien cette fois.';

  @override
  String get tutBudgetsDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutBudgetsDoneBody =>
      'Vous faites un plan, vous voyez à temps quand quelque chose ne passe pas, puis vous décidez. L\'avertissement est un conseil : avec une bonne raison, vous pouvez approuver une commande trop chère. Ensuite : de quoi avons-nous besoin pour une très grosse commande ?';

  @override
  String get tutPlanningTitle => 'De quoi avons-nous besoin ?';

  @override
  String get tutPlanningSummary =>
      'Casquette : planification. Une grosse commande arrive. Laissez TradoCraft calculer ce qu\'il faut fabriquer, acheter et recevoir plus tôt.';

  @override
  String get tutPlanningOrderTitle => 'Une très grosse commande';

  @override
  String get tutPlanningOrderBody =>
      'Brightwheel ouvre un deuxième entrepôt et commande 32 convoyeurs d\'un coup. Y en a-t-il assez ? Et assez de moteurs ? Le bouton ci-dessous met la commande dans TradoCraft.';

  @override
  String get tutPlanningOrderHint =>
      'Le bouton fait un devis, le transforme en commande et la confirme. Vous l\'avez fait vous-même aux chapitres 11 et 12.';

  @override
  String get tutPlanningOrderAction => 'Prendre la grosse commande';

  @override
  String get tutPlanningRunTitle => 'Laissez TradoCraft compter';

  @override
  String get tutPlanningRunBody =>
      'Ouvrez Production et appuyez en haut sur le bouton Propositions de planification, celui avec la liste. Appuyez ensuite sur Lancer la planification.';

  @override
  String get tutPlanningRunHint =>
      'Le bouton se trouve aussi sur la liste des commandes d\'achat. 90 jours veut dire : regarder tout ce qu\'il faut dans les 90 prochains jours.';

  @override
  String get tutPlanningReadTitle => 'Trois propositions';

  @override
  String get tutPlanningReadBody =>
      'Fabriquer 24 convoyeurs : 32 sont commandés, et 8 sont en stock ou en fabrication. Acheter 13 moteurs : TradoCraft regarde dans la nomenclature et compte aussi les pièces. Et 15 variateurs sont en route, mais ils arrivent trop tard. Appuyez sur Suivant.';

  @override
  String get tutPlanningReadHint =>
      'Vous voyez d\'autres nombres ? Alors vous avez fabriqué, acheté ou utilisé plus que dans l\'histoire. Ce n\'est pas grave. Une proposition n\'est qu\'un conseil : la croix la met de côté.';

  @override
  String get tutPlanningBuildTitle => 'Fabriquer les convoyeurs';

  @override
  String get tutPlanningBuildBody =>
      'Cherchez la ligne CONV-BELT-1M et appuyez sur Créer la commande. L\'atelier reçoit un ordre de production pour 24 convoyeurs.';

  @override
  String get tutPlanningBuildHint =>
      'L\'ordre de production est lancé tout de suite et garde les pièces pour lui. Vous le trouvez dans Production.';

  @override
  String get tutPlanningBuyTitle => 'Acheter les moteurs';

  @override
  String get tutPlanningBuyBody =>
      'Cherchez la ligne MOT-3P-055 et appuyez sur Créer la commande. TradoCraft demande chez qui vous achetez. Choisissez Voltaic Drives Ltd et appuyez encore sur Créer la commande.';

  @override
  String get tutPlanningBuyHint =>
      'Donnez à un produit un fournisseur préféré, et TradoCraft ne demande plus rien. Le prix vient de la liste de prix de ce fournisseur.';

  @override
  String get tutPlanningApproveTitle => 'Regarder avant d\'acheter';

  @override
  String get tutPlanningApproveBody =>
      'La planification a fait un brouillon de commande d\'achat : 13 moteurs chez Voltaic. Vérifiez-le et appuyez sur Approuver.';

  @override
  String get tutPlanningApproveHint =>
      'Un brouillon ne compte pas encore. Si vous relancez la planification avant d\'approuver, elle demande encore les mêmes moteurs.';

  @override
  String get tutPlanningSoonerTitle =>
      'Les variateurs doivent arriver plus tôt';

  @override
  String get tutPlanningSoonerBody =>
      'Revenez aux propositions de planification. La ligne VFD-3P-055 montre une commande qui arrive trop tard. Appuyez sur Replanifier.';

  @override
  String get tutPlanningSoonerHint =>
      'Cela change la date prévue de la commande dans TradoCraft. Dans la réalité, vous appelez aussi le fournisseur. Ce sont les variateurs du chapitre 25.';

  @override
  String get tutPlanningAgainTitle => 'Tout est-il réglé ?';

  @override
  String get tutPlanningAgainBody =>
      'Appuyez encore une fois sur Lancer la planification. Rien à acheter ni à fabriquer : chaque convoyeur de la grosse commande est prévu.';

  @override
  String get tutPlanningAgainHint =>
      'Il reste une ligne ? Alors il manque encore quelque chose. Créez la commande, ou mettez la ligne de côté avec la croix.';

  @override
  String get tutPlanningDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutPlanningDoneBody =>
      'TradoCraft compte, et vous décidez. Lancez la planification chaque jour ou chaque semaine, et vous ne découvrirez jamais trop tard qu\'il manque une pièce. Ensuite : un convoyeur revient.';

  @override
  String get tutRepairsTitle => 'Un convoyeur revient';

  @override
  String get tutRepairsSummary =>
      'Casquette : réparations. Un convoyeur ne marche plus. Recevez le colis, envoyez-le à l\'atelier et renvoyez-le réparé.';

  @override
  String get tutRepairsAnnounceTitle => 'Maya appelle';

  @override
  String get tutRepairsAnnounceBody =>
      'Un convoyeur de Brightwheel s\'arrête après dix minutes. Maya vous le renvoie. Le bouton ci-dessous annonce la réparation dans TradoCraft.';

  @override
  String get tutRepairsAnnounceHint =>
      'Une réparation annoncée attend son produit. Vous la voyez dans Réparations, dans l\'application Service.';

  @override
  String get tutRepairsAnnounceAction => 'Annoncer la réparation';

  @override
  String get tutRepairsRegisterTitle => 'Le colis arrive';

  @override
  String get tutRepairsRegisterBody =>
      'Quelques jours plus tard, le colis est à la porte. Passez à Service et ouvrez Réception des marchandises. Choisissez Brightwheel comme client, choisissez un transporteur et appuyez sur Enregistrer le colis.';

  @override
  String get tutRepairsRegisterHint =>
      'À la porte, vous notez seulement ce que vous voyez sur la boîte. Avec un lecteur, vous scannez le numéro de suivi. La boîte est abîmée ? Dites-le ici, avec une photo.';

  @override
  String get tutRepairsOpenTitle => 'Qu\'y a-t-il dans la boîte ?';

  @override
  String get tutRepairsOpenBody =>
      'Maintenant, vous êtes à l\'accueil des réparations. Ouvrez Réception réparations et appuyez sur Ouvrir le colis. C\'est une réparation, alors appuyez encore sur Ouvrir le colis.';

  @override
  String get tutRepairsOpenHint =>
      'C\'est autre chose ? Choisissez-le et écrivez une remarque : le colis est alors terminé tout de suite.';

  @override
  String get tutRepairsMatchTitle => 'Trouver la réparation';

  @override
  String get tutRepairsMatchBody =>
      'Choisissez l\'onglet À traiter et appuyez sur Associer à une réparation. TradoCraft propose la réparation annoncée par Maya. Appuyez là sur Associer à une réparation, puis sur Confirmer et associer.';

  @override
  String get tutRepairsMatchHint =>
      'Le score dit si cela correspond bien : le client, le numéro de série, le produit. Rien n\'est annoncé ? Créez alors une nouvelle réparation à partir du colis.';

  @override
  String get tutRepairsRouteTitle => 'Aux bonnes personnes';

  @override
  String get tutRepairsRouteBody =>
      'Choisissez l\'onglet À orienter et appuyez sur Transmettre à un département. Choisissez Mechanical workshop et appuyez encore sur Transmettre à un département.';

  @override
  String get tutRepairsRouteHint =>
      'Vous pouvez aussi choisir un collègue et écrire une remarque. Seules les personnes d\'un département peuvent travailler sur ses réparations. Un administrateur crée les départements.';

  @override
  String get tutRepairsStartTitle => 'Au travail';

  @override
  String get tutRepairsStartBody =>
      'Maintenant, vous êtes le technicien. Ouvrez la réparation et appuyez sur Commencer le travail.';

  @override
  String get tutRepairsStartHint =>
      'Vous la trouvez aussi dans Réparations. L\'historique en bas dit qui a fait quoi, et quand.';

  @override
  String get tutRepairsFindingsTitle => 'Qu\'est-ce qui n\'allait pas ?';

  @override
  String get tutRepairsFindingsBody =>
      'Sous Constatations, tapez ce que vous avez trouvé, par exemple : la bande est usée. Tapez sous Diagnostic ce que vous avez fait. Appuyez ensuite sur Enregistrer les constatations.';

  @override
  String get tutRepairsFindingsHint =>
      'Si ce convoyeur revient un jour, tout le monde peut lire ce qui s\'est passé.';

  @override
  String get tutRepairsReadyTitle => 'Il tourne de nouveau';

  @override
  String get tutRepairsReadyBody =>
      'Appuyez sur Marquer comme terminée. Vous pouvez taper une remarque. Appuyez ensuite sur OK.';

  @override
  String get tutRepairsReadyHint =>
      'Il vous faut une pièce, ou une réponse du client ? Mettez alors la réparation en attente et continuez plus tard.';

  @override
  String get tutRepairsShipTitle => 'Retour chez Brightwheel';

  @override
  String get tutRepairsShipBody =>
      'Mettez le convoyeur dans une boîte et appuyez sur Marquer comme renvoyée.';

  @override
  String get tutRepairsDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutRepairsDoneBody =>
      'Chaque réparation a une seule place, du premier appel au retour. Sous Garantie, vous voyez si le client doit payer, quand le produit a un numéro de série. Ensuite : Tom remet le convoyeur en place.';

  @override
  String get tutServiceTitle => 'Tom va chez Brightwheel';

  @override
  String get tutServiceSummary =>
      'Casquette : technicien. Planifiez une intervention chez le client, faites le travail et faites signer le client.';

  @override
  String get tutServicePlanTitle => 'Planifier l\'intervention';

  @override
  String get tutServicePlanBody =>
      'Le convoyeur réparé est de retour chez Brightwheel. Quelqu\'un doit le mettre en place. Passez à Service, ouvrez Interventions et appuyez sur Nouvelle intervention. Tapez un titre, choisissez Brightwheel comme client et appuyez sur Tom Technician. Sous Tâches, tapez deux lignes : Mettre le convoyeur en place, et Le tester. Appuyez ensuite sur Enregistrer.';

  @override
  String get tutServicePlanHint =>
      'Chaque ligne sous Tâches est une tâche à cocher plus tard. Vous pouvez aussi choisir un début et une fin. Sinon, l\'intervention indique Non planifié, et vous pouvez la planifier plus tard sur le tableau de planification.';

  @override
  String get tutServiceStartTitle => 'Tom est sur place';

  @override
  String get tutServiceStartBody =>
      'Maintenant, vous êtes Tom. Tom est arrivé chez Brightwheel. Appuyez sur Démarrer.';

  @override
  String get tutServiceStartHint =>
      'Tom ne voit que ses propres interventions. Cela marche aussi sur un téléphone, même sans connexion : TradoCraft envoie tout plus tard.';

  @override
  String get tutServiceTasksTitle => 'Faire le travail';

  @override
  String get tutServiceTasksBody =>
      'Mettez le convoyeur en place et testez-le. Cochez les deux tâches sous Tâches.';

  @override
  String get tutServiceTimeTitle => 'Combien de temps ?';

  @override
  String get tutServiceTimeBody =>
      'Appuyez sur Enregistrer le travail. TradoCraft remplit la dernière heure. Appuyez sur Enregistrer.';

  @override
  String get tutServiceTimeHint =>
      'Choisissez Déplacement pour le temps passé sur la route. La page additionne le travail et le déplacement pour vous.';

  @override
  String get tutServicePartTitle => 'Qu\'avez-vous utilisé ?';

  @override
  String get tutServicePartBody =>
      'Sous Pièces utilisées, appuyez sur Ajouter une pièce. Tapez boulons de sol comme description et 4 comme quantité, puis appuyez sur Enregistrer.';

  @override
  String get tutServicePartHint =>
      'Vous pouvez aussi choisir un de vos produits. Cette liste sert seulement au rapport : rien ne sort de votre stock.';

  @override
  String get tutServiceSignTitle => 'Le client signe';

  @override
  String get tutServiceSignBody =>
      'Sous Signature du client, appuyez sur Recueillir la signature. Tapez le nom Maya Okafor, dessinez une signature avec la souris ou un doigt et appuyez sur Enregistrer.';

  @override
  String get tutServiceSignHint =>
      'Le client ne veut pas signer ? Choisissez-le et notez pourquoi. Cela compte aussi.';

  @override
  String get tutServiceCompleteTitle => 'L\'intervention est finie';

  @override
  String get tutServiceCompleteBody =>
      'En haut, appuyez sur Terminer. Écrivez ce que vous avez fait, par exemple : convoyeur en place, marche bien. Appuyez ensuite encore sur Terminer.';

  @override
  String get tutServiceCompleteHint =>
      'Une tâche est encore ouverte ? Vous pouvez terminer, mais TradoCraft le montre, alors notez pourquoi.';

  @override
  String get tutServiceReportTitle => 'Le rapport';

  @override
  String get tutServiceReportBody =>
      'Sous Rapport d\'intervention, appuyez sur Voir le rapport. Vous obtenez un PDF avec les tâches, le temps, les pièces et la signature.';

  @override
  String get tutServiceReportHint =>
      'Envoyer le rapport par e-mail l\'envoie au client. Ensuite, personne ne peut plus changer la signature.';

  @override
  String get tutServiceDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutServiceDoneBody =>
      'Une intervention contient tout : qui y est allé, ce qui a été fait, combien de temps cela a pris et qui a signé. Ensuite : 200 euros rendus pour un jour perdu.';

  @override
  String get tutCreditTitle => 'S\'excuser avec une note de crédit';

  @override
  String get tutCreditSummary =>
      'Casquette : finance. Brightwheel a perdu un jour à cause du convoyeur en panne. Rendez 200 euros, avec les bons papiers.';

  @override
  String get tutCreditOpenTitle => 'Trouver la facture';

  @override
  String get tutCreditOpenBody =>
      'Brightwheel n\'a pas pu travailler pendant un jour, et vous voulez rendre 200 euros. Passez à Back-office, ouvrez Finance et choisissez Factures clients. Ouvrez la facture payée de Brightwheel.';

  @override
  String get tutCreditOpenHint =>
      'Une facture comptabilisée ne peut être ni modifiée ni supprimée, même par vous. C\'est pourquoi la note de crédit existe : un deuxième document qui en reprend une partie.';

  @override
  String get tutCreditDraftTitle => 'Créer la note de crédit';

  @override
  String get tutCreditDraftBody =>
      'Appuyez sur Nouvelle note de crédit. Tapez un motif : un jour sans convoyeur. Changez la quantité de 10 en 1 et tapez 200 sous Hors TVA. Appuyez ensuite sur Enregistrer le brouillon.';

  @override
  String get tutCreditDraftHint =>
      'Vous laissez Hors TVA vide ? Vous créditez alors le prix complet de cette quantité. Vous ne pouvez jamais créditer plus que le montant de la facture.';

  @override
  String get tutCreditPostTitle => 'La comptabiliser';

  @override
  String get tutCreditPostBody =>
      'Fermez la facture. Le brouillon est en haut de la liste. Ouvrez-le, vérifiez-le et appuyez sur Comptabiliser le document.';

  @override
  String get tutCreditPostHint =>
      'Ce n\'est que maintenant qu\'elle reçoit un numéro et une écriture dans le grand livre. Une erreur ? Appuyez sur Supprimer le brouillon et faites-en un nouveau.';

  @override
  String get tutCreditOwedTitle => 'Qui doit payer qui ?';

  @override
  String get tutCreditOwedBody =>
      'Ouvrez Comptabilité et choisissez Balance âgée, puis Clients. Brightwheel est à moins 200 euros : cette fois, c\'est vous qui devez de l\'argent au client.';

  @override
  String get tutCreditOwedHint =>
      'Un moins dans la liste des clients est de l\'argent que le client doit encore recevoir. Cliquez sur le client pour voir les documents correspondants.';

  @override
  String get tutCreditSettleTitle => 'Régler le montant';

  @override
  String get tutCreditSettleBody =>
      'Il y a deux façons. Brightwheel paie 200 euros de moins sur la prochaine facture, ou vous remboursez l\'argent par la banque. Regardez la liste et appuyez sur Suivant.';

  @override
  String get tutCreditSettleHint =>
      'Avec la prochaine facture, choisissez Pièces ouvertes et associez la facture à la note de crédit. D\'ici là, le montant reste dans cette liste et personne ne l\'oublie.';

  @override
  String get tutCreditDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutCreditDoneBody =>
      'La facture est toujours la même, la note de crédit dit pourquoi, et les comptes sont justes. Ensuite : la déclaration TVA.';

  @override
  String get tutVatTitle => 'Que devons-nous au fisc ?';

  @override
  String get tutVatSummary =>
      'Casquette : finance. Tout ce que vous avez acheté et vendu, sur une page pour l\'administration de la TVA.';

  @override
  String get tutVatNeedsTitle => 'Pour la Belgique seulement';

  @override
  String get tutVatNeedsBody =>
      'Ce rapport existe pour les entreprises en Belgique qui ont des factures comptabilisées. Terminez d\'abord le chapitre 16. Votre entreprise est dans un autre pays ? Passez alors ce chapitre.';

  @override
  String get tutVatOpenTitle => 'Ouvrir la déclaration TVA';

  @override
  String get tutVatOpenBody =>
      'Dans Comptabilité, choisissez Rapports financiers, puis Déclaration TVA (Belgique).';

  @override
  String get tutVatOpenHint =>
      'Vous n\'avez rien tapé pour ce rapport. TradoCraft a gardé la TVA de chaque facture que vous avez comptabilisée.';

  @override
  String get tutVatMonthTitle => 'Choisir le mois';

  @override
  String get tutVatMonthBody =>
      'Il y a un avertissement en haut : une déclaration porte sur un mois ou un trimestre. Choisissez le mois de la facture à Brightwheel, d\'abord sous De la période, puis sous À la période.';

  @override
  String get tutVatMonthHint =>
      'Vos factures sont dans deux mois du même trimestre ? Choisissez alors son premier et son dernier mois. La facture date de l\'année passée ? Choisissez alors d\'abord cet Exercice.';

  @override
  String get tutVatSalesTitle => 'Ce que vous avez vendu';

  @override
  String get tutVatSalesBody =>
      'La grille 45 est la facture de Brightwheel : 14 500 euros. La grille 49 est votre note de crédit. Regardez-les et appuyez sur Suivant.';

  @override
  String get tutVatSalesHint =>
      'Il n\'y a pas de TVA dessus. Vous avez travaillé chez une entreprise en Belgique, et c\'est alors le client qui déclare la TVA. Cela s\'appelle l\'autoliquidation. Pas de grille 49 ? Alors vous avez fait la note de crédit dans un autre mois.';

  @override
  String get tutVatBehindTitle => 'Qu\'y a-t-il derrière ?';

  @override
  String get tutVatBehindBody =>
      'La grille 59 est la TVA que vous pouvez déduire. Cliquez sur cette ligne pour voir d\'où elle vient.';

  @override
  String get tutVatBehindHint =>
      'Vous voyez les factures de Voltaic Drives et d\'Ironbridge Frames. Pas de grille 59, ou une seule facture ? Alors les autres achats sont dans un autre mois.';

  @override
  String get tutVatResultTitle => 'Le résultat';

  @override
  String get tutVatResultBody =>
      'Fermez la fenêtre. La dernière ligne est la grille 72 : cette TVA vous est rendue. C\'est le fisc qui vous doit de l\'argent ! Appuyez sur Suivant.';

  @override
  String get tutVatResultHint =>
      'C\'est la grille 71 ? Alors vous devez payer. TradoCraft n\'envoie pas la déclaration : « Fichier pour Intervat » crée le fichier que vous y chargez. Faites vérifier la première par votre comptable.';

  @override
  String get tutVatClientsTitle => 'Le listing clients';

  @override
  String get tutVatClientsBody =>
      'Une fois par an, l\'administration de la TVA veut aussi connaître vos clients en Belgique. Choisissez Listing clients (Belgique), et sous Année civile l\'année de la facture à Brightwheel.';

  @override
  String get tutVatClientsHint =>
      'Il s\'ouvre sur l\'année passée, car c\'est normalement celle que vous déposez. Un client y figure à partir de plus de 250 euros par an.';

  @override
  String get tutVatListingTitle => 'Brightwheel y figure';

  @override
  String get tutVatListingBody =>
      'Il y a une ligne : Brightwheel, pour 14 300 euros. C\'est la facture de 14 500 moins la note de crédit de 200. Appuyez sur Suivant.';

  @override
  String get tutVatListingHint =>
      'Un avertissement en haut ? Alors l\'année n\'est pas encore finie. Vous déposez le listing au plus tard le 31 mars de l\'année suivante. Vous voyez 14 500 ? Alors vous avez fait la note de crédit l\'année suivante.';

  @override
  String get tutVatDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutVatDoneBody =>
      'Vous n\'avez tapé aucun montant de TVA pour cela : les factures l\'ont fait. Ensuite : la clôture de l\'exercice.';

  @override
  String get tutYearEndTitle => 'Comment s\'est passée l\'année ?';

  @override
  String get tutYearEndSummary =>
      'Casquette : finance. Préparez la clôture de l\'exercice, et voyez le bénéfice.';

  @override
  String get tutYearEndNeedsTitle => 'D\'abord le chapitre 16';

  @override
  String get tutYearEndNeedsBody =>
      'Ce chapitre lit les livres, et aucune facture client n\'y figure (encore). Terminez d\'abord le chapitre 16.';

  @override
  String get tutYearEndOpenTitle => 'Ouvrir les exercices';

  @override
  String get tutYearEndOpenBody =>
      'Dans Comptabilité, choisissez Exercices. Un exercice est l\'année de votre comptabilité.';

  @override
  String get tutYearEndOpenHint =>
      'Il va souvent de janvier à décembre, mais il peut commencer un autre mois.';

  @override
  String get tutYearEndNextTitle => 'Ajouter l\'exercice suivant';

  @override
  String get tutYearEndNextBody =>
      'Appuyez sur Nouvel exercice. TradoCraft propose le premier jour après le dernier exercice. Appuyez sur OK.';

  @override
  String get tutYearEndNextHint =>
      'Sans exercice suivant, vous ne pouvez plus comptabiliser de facture après le dernier jour de celui-ci.';

  @override
  String get tutYearEndOfficialTitle => 'Votre comptabilité officielle';

  @override
  String get tutYearEndOfficialBody =>
      'Activez TradoCraft est notre comptabilité officielle, et appuyez sur Enregistrer.';

  @override
  String get tutYearEndOfficialHint =>
      'Dans votre propre entreprise, demandez d\'abord à votre comptable. Si un autre logiciel tient votre comptabilité officielle, vous clôturez l\'exercice là-bas.';

  @override
  String get tutYearEndCloseTitle => 'Clôturer l\'exercice';

  @override
  String get tutYearEndCloseBody =>
      'Cliquez sur l\'exercice de vos factures pour l\'ouvrir, et appuyez sur Clôturer l’exercice. Rien ne se passe encore : vous voyez d\'abord ce que cela fera.';

  @override
  String get tutYearEndCloseHint =>
      'Vous ne savez pas lequel ? L\'autre n\'a pas de produits.';

  @override
  String get tutYearEndResultTitle => 'Le bénéfice';

  @override
  String get tutYearEndResultBody =>
      'Vous voyez ce qui est entré, ce que cela a coûté, et le bénéfice qui reste : plus de 12 000 euros. Il va vers Retained earnings, le bénéfice qui reste dans l\'entreprise. Appuyez sur Annuler, puis sur Suivant.';

  @override
  String get tutYearEndResultHint =>
      'L\'exercice n\'est pas encore terminé ? Alors vous ne pouvez pas le clôturer maintenant, et c\'est normal. Après le dernier jour, appuyez sur le même bouton : vos mois se ferment, et personne ne les modifie plus par erreur.';

  @override
  String get tutYearEndDoneTitle => 'Ce que vous avez appris';

  @override
  String get tutYearEndDoneBody =>
      'Un bouton, et l\'exercice est prêt pour votre comptable. Ensuite : ce que coûte vraiment votre marchandise.';

  @override
  String get tutLandedTitle => 'Combien cela a-t-il vraiment coûté ?';

  @override
  String get tutLandedSummary =>
      'Casquette : acheteur. Intégrez la facture du transport au coût de votre marchandise, et voyez ce que vaut votre stock.';

  @override
  String get tutLandedNeedsTitle => 'D\'abord le chapitre 6';

  @override
  String get tutLandedNeedsBody =>
      'Ce chapitre a besoin de la marchandise du chapitre 6 dans votre entrepôt, et elle n\'y est pas (encore). Terminez d\'abord le chapitre 6.';

  @override
  String get tutLandedInvoiceTitle => 'Une facture pour le transport';

  @override
  String get tutLandedInvoiceBody =>
      'Voltaic Drives envoie une facture pour le transport de votre commande. Dans Finance, créez une facture fournisseur pour Voltaic, numéro TUT-INV-004, laissez la commande vide et ajoutez une ligne : description Transport, quantité 1, prix unitaire 180. Puis enregistrez.';

  @override
  String get tutLandedInvoiceHint =>
      'Le transporteur ou la douane vous envoie une facture ? C\'est pareil : la facture peut venir de n\'importe quel fournisseur.';

  @override
  String get tutLandedApproveTitle => 'Approuvez-la avec un motif';

  @override
  String get tutLandedApproveBody =>
      'Ici non plus, il n\'y a pas de commande à comparer. Appuyez sur Approuver et donnez un motif, par exemple transport de notre commande.';

  @override
  String get tutLandedChooseTitle => 'Quelle marchandise a-t-il apportée ?';

  @override
  String get tutLandedChooseBody =>
      'Sur la ligne de la facture, appuyez sur Répartir sur les réceptions. Cochez les deux livraisons, choisissez Quantité et appuyez sur Afficher la répartition.';

  @override
  String get tutLandedChooseHint =>
      'Valeur donne le plus à la marchandise chère, et Poids à la marchandise lourde. Pour Poids, chaque produit doit avoir un poids. Déjà réparti autrement ? Appuyez d\'abord sur Reprendre dans la facture.';

  @override
  String get tutLandedBookTitle => 'Deux euros par pièce';

  @override
  String get tutLandedBookBody =>
      '180 euros pour 90 pièces : chaque pièce porte 2 euros. Regardez les colonnes, et appuyez sur Répartir sur les réceptions.';

  @override
  String get tutLandedBookHint =>
      'Pas 2 euros par pièce ? Appuyez sur Retour, cochez les deux livraisons et choisissez Quantité. Déjà comptabilisé ? Appuyez sur Reprendre dans la facture, et répartissez à nouveau.';

  @override
  String get tutLandedResultTitle => 'Encore en stock, ou déjà partie ?';

  @override
  String get tutLandedResultBody =>
      'La marchandise qui est encore dans votre entrepôt vaut maintenant plus. Pour la marchandise déjà partie, le montant est un écart de prix : une charge, car son stock n\'est plus là. Appuyez sur Suivant.';

  @override
  String get tutLandedResultHint =>
      'Mauvaises livraisons ? Appuyez sur Reprendre. Le montant redevient une charge, et vous pouvez le répartir autrement.';

  @override
  String get tutLandedValueTitle => 'Que vaut votre stock ?';

  @override
  String get tutLandedValueBody =>
      'Allez dans Stock et appuyez sur Valeur du stock. Cette page montre ce que la marchandise de votre entrepôt a coûté, par produit et au total.';

  @override
  String get tutLandedValueHint =>
      'Vous ne voyez pas ce bouton ? Alors vous n\'avez pas le droit de voir les prix de revient. Un administrateur peut changer cela.';

  @override
  String get tutLandedMotorTitle => 'Un moteur coûte 122 euros';

  @override
  String get tutLandedMotorBody =>
      'En haut se trouve la valeur totale de votre stock. Cherchez en dessous le 3-Phase AC Motor : son coût moyen est maintenant de 122 euros, et non les 120 de la commande. Appuyez dessus pour voir pourquoi.';

  @override
  String get tutLandedMotorHint =>
      'Votre comptable demande la valeur du stock à la fin de l\'année ? Appuyez sur la date en haut, et choisissez le dernier jour de l\'année dernière. Choisissez ensuite à nouveau aujourd\'hui : le moteur n\'était pas encore là.';

  @override
  String get tutLandedWhyTitle => 'Qu\'est-ce qui a changé le coût ?';

  @override
  String get tutLandedWhyBody =>
      'Sous Prix de revient, vous voyez tout ce qui l\'a changé, le plus récent d\'abord. Les frais supplémentaires, de votre facture TUT-INV-004, ont fait passer le coût moyen de 120 à 122 euros. Appuyez sur Suivant.';

  @override
  String get tutLandedDoneTitle => 'Le prix complet';

  @override
  String get tutLandedDoneBody =>
      'Le prix de la commande n\'est pas tout le prix, et maintenant vous savez où voir le reste. Place à l\'entrepôt : les moteurs commandés au chapitre 26 sont en route.';

  @override
  String get tutPutAwayTitle => 'Où va la marchandise ?';

  @override
  String get tutPutAwaySummary =>
      'Casquette : entrepôt. Réceptionnez les moteurs à la porte, et laissez une règle dire dans quel rayonnage ils vont.';

  @override
  String get tutPutAwayNeedsTitle => 'D\'abord le chapitre 26';

  @override
  String get tutPutAwayNeedsBody =>
      'Ce chapitre a besoin des moteurs commandés au chapitre 26, et il n\'y a pas (encore) de commande approuvée pour eux. Terminez d\'abord le chapitre 26.';

  @override
  String get tutPutAwayPlacesTitle => 'Une porte et un rayonnage';

  @override
  String get tutPutAwayPlacesBody =>
      'Jusqu\'ici, tout était au même grand endroit : MAIN. Allez dans Stock et appuyez sur Entrepôts. À l\'entrepôt MAIN, appuyez sur l\'icône Nouvel emplacement et créez l\'emplacement IN. Recommencez pour M-01, le rayonnage des moteurs.';

  @override
  String get tutPutAwayPlacesHint =>
      'Le code doit être exactement IN et M-01 : les étapes suivantes les utilisent. Chaque emplacement reçoit son propre code-barres, que vous pouvez imprimer sur une étiquette.';

  @override
  String get tutPutAwayReceivingTitle => 'La marchandise arrive ici';

  @override
  String get tutPutAwayReceivingBody =>
      'Appuyez sur l\'emplacement IN. Choisissez Réception comme Type et enregistrez. TradoCraft sait maintenant que la marchandise arrive là et doit encore être mise en stock.';

  @override
  String get tutPutAwayReceivingHint =>
      'M-01 reste Stockage : c\'est là que l\'on garde la marchandise. Vous avez aussi fait de M-01 un emplacement de réception ? Appuyez dessus, choisissez Stockage et enregistrez.';

  @override
  String get tutPutAwayRuleTitle => 'Les moteurs vont en M-01';

  @override
  String get tutPutAwayRuleBody =>
      'Retournez dans Stock, appuyez sur Mise en stock puis sur Règles de mise en stock. Appuyez sur Nouvelle règle. Choisissez Produit sous Pour, cherchez MOT-3P-055, choisissez M-01 sous Vers, et enregistrez.';

  @override
  String get tutPutAwayRuleHint =>
      'Une règle peut aussi valoir pour toute une famille de produits, ou pour tout. La règle du produit passe en premier. Vous voyez un autre entrepôt ? Choisissez MAIN en haut.';

  @override
  String get tutPutAwayReceiveTitle => 'Les moteurs sont là';

  @override
  String get tutPutAwayReceiveBody =>
      'Le camion est à la porte avec les 13 moteurs du chapitre 26. Ouvrez la commande d\'achat, appuyez sur Réceptionner les marchandises et regardez la destination : TradoCraft a déjà choisi IN. Appuyez encore sur Réceptionner les marchandises.';

  @override
  String get tutPutAwayReceiveHint =>
      'Si la destination est vide, choisissez MAIN/IN. TradoCraft ne la choisit que s\'il y a un seul emplacement de réception.';

  @override
  String get tutPutAwayListTitle => 'Que reste-t-il à mettre en stock ?';

  @override
  String get tutPutAwayListBody =>
      'Allez dans Stock et appuyez sur Mise en stock. Voilà les moteurs : ils sont en IN, et la règle dit qu\'ils vont en M-01.';

  @override
  String get tutPutAwayListHint =>
      'Rien ? Alors les moteurs ont été réceptionnés à un autre emplacement. Déplacez-les vers IN avec Transférer sur la page de stock du moteur, puis rouvrez Mise en stock.';

  @override
  String get tutPutAwayGoodsTitle => 'Scannez les moteurs';

  @override
  String get tutPutAwayGoodsBody =>
      'Prenez les moteurs et scannez-en un : tapez MOT-3P-055 dans le champ de scan et appuyez sur Entrée. TradoCraft vous dit où aller.';

  @override
  String get tutPutAwayGoodsHint =>
      'Vous pouvez aussi appuyer sur les moteurs dans la liste. Si vous en rangez moins, changez la quantité.';

  @override
  String get tutPutAwayRackTitle => 'Scannez le rayonnage';

  @override
  String get tutPutAwayRackBody =>
      'Vous êtes devant M-01. Scannez son étiquette : tapez MAIN-M-01 et appuyez sur Entrée. Le mouvement est enregistré, vous n\'avez rien d\'autre à faire.';

  @override
  String get tutPutAwayRackHint =>
      'Le rayonnage est plein ? Scannez-en un autre. TradoCraft le montre d\'abord, et enregistre quand vous le scannez une deuxième fois.';

  @override
  String get tutPutAwayStockTitle => 'Tout le monde les retrouve';

  @override
  String get tutPutAwayStockBody =>
      'Voici la page de stock du moteur. Sous Stock par emplacement, vous voyez quels moteurs sont en M-01, et lesquels sont encore en MAIN. Appuyez sur Suivant.';

  @override
  String get tutPutAwayDoneTitle => 'Chaque chose à sa place';

  @override
  String get tutPutAwayDoneBody =>
      'Personne ne doit retenir où vont les moteurs : la règle le sait. Mais le rayonnage est loin de la production, et cela coûte bien des pas. Le chapitre suivant y remédie.';

  @override
  String get tutReplenishTitle => 'L\'étagère est presque vide';

  @override
  String get tutReplenishSummary =>
      'Casquette : entrepôt. Créez une étagère de moteurs près de la production, et remplissez-la depuis le rayonnage avant qu\'elle soit vide.';

  @override
  String get tutReplenishNeedsTitle => 'D\'abord le chapitre 33';

  @override
  String get tutReplenishNeedsBody =>
      'Ce chapitre a besoin de moteurs libres dans un emplacement de stockage de l\'entrepôt MAIN, et il n\'y en a pas (encore). Terminez d\'abord le chapitre 33.';

  @override
  String get tutReplenishShelfTitle => 'Une étagère toute proche';

  @override
  String get tutReplenishShelfBody =>
      'Le rayonnage M-01 est loin, et la production a besoin de moteurs toute la journée. Une petite étagère toute proche évite bien des pas. Allez dans Stock et appuyez sur Entrepôts. À l\'entrepôt MAIN, appuyez sur l\'icône Nouvel emplacement et créez l\'emplacement P-01.';

  @override
  String get tutReplenishShelfHint =>
      'Le code doit être exactement P-01 : les étapes suivantes l\'utilisent.';

  @override
  String get tutReplenishPickingTitle => 'Un endroit où prélever';

  @override
  String get tutReplenishPickingBody =>
      'Appuyez sur l\'emplacement P-01. Choisissez Prélèvement comme Type et enregistrez. Les commandes prennent maintenant leur marchandise d\'abord sur cette étagère.';

  @override
  String get tutReplenishPickingHint =>
      'Du moins pour la marchandise ayant la même date de péremption : ce qui expire en premier part toujours en premier.';

  @override
  String get tutReplenishLevelTitle => 'Au moins 4, au plus 10';

  @override
  String get tutReplenishLevelBody =>
      'Retournez dans Stock, appuyez sur Réapprovisionner les emplacements de prélèvement puis sur Minimum et maximum. Appuyez sur Ajouter un produit. Cherchez MOT-3P-055, choisissez P-01 comme emplacement de prélèvement, 4 comme minimum et 10 comme maximum, et enregistrez.';

  @override
  String get tutReplenishLevelHint =>
      'Sous le minimum, TradoCraft propose de remplir l\'étagère jusqu\'au maximum. Ainsi, personne ne se déplace pour un seul moteur. Vous voyez un autre entrepôt ? Choisissez MAIN en haut.';

  @override
  String get tutReplenishListTitle => 'Que faut-il remplir ?';

  @override
  String get tutReplenishListBody =>
      'Allez dans Stock et appuyez sur Réapprovisionner les emplacements de prélèvement. L\'étagère est vide, elle est donc sur la liste : 10 moteurs, de M-01 à P-01.';

  @override
  String get tutReplenishListHint =>
      'Il n\'y a pas assez de stock libre au stockage ? Alors les moteurs sont réservés pour des commandes, ou doivent encore être mis en stock.';

  @override
  String get tutReplenishGoodsTitle => 'Prenez les moteurs';

  @override
  String get tutReplenishGoodsBody =>
      'Allez au rayonnage et scannez un moteur : tapez MOT-3P-055 dans le champ de scan et appuyez sur Entrée. TradoCraft vous dit où le prendre et où l\'apporter.';

  @override
  String get tutReplenishGoodsHint =>
      'Vous êtes devant un rayonnage et vous vous demandez quoi y prendre ? Scannez-le : TradoCraft le montre. Vous pouvez aussi appuyer sur les moteurs dans la liste.';

  @override
  String get tutReplenishFillTitle => 'Remplissez l\'étagère';

  @override
  String get tutReplenishFillBody =>
      'Apportez-les à l\'étagère et scannez son étiquette : tapez MAIN-P-01 et appuyez sur Entrée. Le mouvement est enregistré.';

  @override
  String get tutReplenishFillHint =>
      'Vous en prenez plus ou moins ? Changez la quantité avant de scanner l\'étagère. Tant qu\'elle en contient moins de 4, elle reste sur la liste.';

  @override
  String get tutReplenishStockTitle => 'À portée de main';

  @override
  String get tutReplenishStockBody =>
      'Voici la page de stock du moteur. Sous Stock par emplacement, vous voyez les moteurs en P-01. Le total n\'a pas changé : ils ont seulement été déplacés. Appuyez sur Suivant.';

  @override
  String get tutReplenishDoneTitle => 'Jamais d\'étagère vide';

  @override
  String get tutReplenishDoneBody =>
      'Regardez une fois par jour la liste Réapprovisionner les emplacements de prélèvement, et l\'étagère est remplie avant que quelqu\'un s\'y rende pour rien. Mais on n\'a pas besoin de moteurs seulement ici : l\'autre entrepôt en demande aussi. C\'est le chapitre suivant.';

  @override
  String get tutTransferTitle => 'En route';

  @override
  String get tutTransferSummary =>
      'Casquette : entrepôt. Envoyez des moteurs à l\'autre entrepôt, et réceptionnez-les là-bas en deux fois.';

  @override
  String get tutTransferNeedsTitle => 'Des moteurs et deux entrepôts';

  @override
  String get tutTransferNeedsBody =>
      'Ce chapitre a besoin de six moteurs libres à un même endroit de l\'entrepôt MAIN, et de l\'entrepôt de pièces détachées TUT du chapitre 21. L\'un des deux manque (encore). Terminez d\'abord les chapitres 21 et 33.';

  @override
  String get tutTransferCreateTitle => 'De MAIN à TUT';

  @override
  String get tutTransferCreateBody =>
      'L\'entrepôt de pièces détachées, TUT, demande six moteurs. Allez dans Stock, appuyez sur Transferts entre entrepôts puis sur Nouveau transfert. Choisissez MAIN sous De et TUT sous Vers, et appuyez sur Nouveau transfert.';

  @override
  String get tutTransferCreateHint =>
      'Un transfert est une liste de marchandises qui voyagent ensemble. Attendu le n\'est pas obligatoire, mais avec une date TradoCraft montre quelles marchandises sont en retard.';

  @override
  String get tutTransferGoodsTitle => 'Six moteurs';

  @override
  String get tutTransferGoodsBody =>
      'Appuyez sur Ajouter des marchandises et cherchez MOT-3P-055. Sous Pris dans, choisissez un emplacement qui en contient au moins 6, saisissez 6 et appuyez sur Ajouter des marchandises.';

  @override
  String get tutTransferGoodsHint =>
      'Vous pouvez aussi scanner : d\'abord l\'emplacement, puis chaque moteur. Le nombre n\'est pas 6 ? Supprimez la ligne avec la corbeille et ajoutez les moteurs à nouveau.';

  @override
  String get tutTransferSendTitle => 'La camionnette part';

  @override
  String get tutTransferSendBody =>
      'Appuyez sur Envoyer, et encore une fois sur Envoyer. Les moteurs quittent maintenant l\'entrepôt.';

  @override
  String get tutTransferSendHint =>
      'Tant que vous ne l\'envoyez pas, vous pouvez tout changer, ou annuler le transfert.';

  @override
  String get tutTransferUnderwayTitle => 'Ni ici, ni là-bas';

  @override
  String get tutTransferUnderwayBody =>
      'Voici la page de stock du moteur. Les moteurs envoyés ne sont plus à MAIN, et pas encore à TUT. En haut, sous En route, vous les voyez. Ainsi, rien ne se perd entre deux bâtiments. Appuyez sur Suivant.';

  @override
  String get tutTransferPartTitle => 'Seulement cinq dans la boîte';

  @override
  String get tutTransferPartBody =>
      'La camionnette arrive, et vous comptez cinq moteurs. Ouvrez le transfert, saisissez 5 pour les moteurs, choisissez MAIN sous Reçu dans, et appuyez sur Réceptionner.';

  @override
  String get tutTransferPartHint =>
      'MAIN est aussi le nom d\'un emplacement dans l\'entrepôt TUT. Vous pouvez aussi scanner chaque moteur : TradoCraft compte avec vous.';

  @override
  String get tutTransferRestTitle => 'Le dernier';

  @override
  String get tutTransferRestBody =>
      'Le sixième moteur est encore en route : TradoCraft s\'en souvient. Un jour plus tard, il arrive. Appuyez sur Tout est arrivé, puis sur Réceptionner.';

  @override
  String get tutTransferRestHint =>
      'Quelque chose n\'arrive jamais ? Alors vous le déclarez perdu, avec la raison. Et avec Renvoyer, cela retourne à l\'emplacement d\'origine.';

  @override
  String get tutTransferStockTitle => 'Bien arrivés';

  @override
  String get tutTransferStockBody =>
      'Sur la page de stock, vous voyez maintenant les moteurs arrivés dans TUT/MAIN, et plus rien n\'est en route. Appuyez sur Suivant.';

  @override
  String get tutTransferDoneTitle => 'Rien ne se perd en route';

  @override
  String get tutTransferDoneBody =>
      'Entre le départ et l\'arrivée, la marchandise a aussi une place : en route. Qui la cherche la trouve. Mais ce que dit le système se trouve-t-il vraiment dans le rayonnage ? Vous le verrez au chapitre suivant.';

  @override
  String get tutCycleTitle => 'Compter un peu chaque jour';

  @override
  String get tutCycleSummary =>
      'Laissez TradoCraft planifier les comptages, comptez deux fois un nombre erroné, et voyez si le stock est exact.';

  @override
  String get tutCycleNeedsTitle => 'D\'abord : des moteurs à MAIN';

  @override
  String get tutCycleNeedsBody =>
      'Ce chapitre a besoin de moteurs dans l\'entrepôt MAIN. Ils n\'y sont pas (encore). Terminez d\'abord le chapitre 33.';

  @override
  String get tutCyclePlanTitle => 'Plus de jour d\'inventaire';

  @override
  String get tutCyclePlanBody =>
      'Compter tout l\'entrepôt une fois par an arrête tout le travail. Un peu chaque jour, c\'est mieux. Allez dans Stock et appuyez sur Inventaires, puis sur Comptages planifiés et Paramètres. Vérifiez que l\'interrupteur en haut est activé et que 5 est indiqué sous % du stock, puis enregistrez.';

  @override
  String get tutCyclePlanHint =>
      'Vous voyez un autre entrepôt ? Choisissez d\'abord MAIN en haut. Les paramètres disent à quelle fréquence chaque classe est comptée, et à partir de quel écart on recompte.';

  @override
  String get tutCycleClassesTitle => 'A, B et C';

  @override
  String get tutCycleClassesBody =>
      'TradoCraft a fait trois classes, selon la valeur de ce qui a été consommé. La classe A contient les moteurs et les convoyeurs : le plus d\'argent, donc comptés tous les 30 jours. Les variateurs sont en B. L\'automate est en C : une fois par an suffit. Appuyez sur Suivant.';

  @override
  String get tutCycleClassesHint =>
      'Vous pouvez aussi choisir vous-même la classe d\'un produit, dans la liste de cette page.';

  @override
  String get tutCycleNowTitle => 'Le comptage du jour';

  @override
  String get tutCycleNowBody =>
      'Désormais, TradoCraft regarde chaque jour ouvrable ce qu\'il faut compter, et en fait un comptage. Inutile d\'attendre : appuyez sur Créer un comptage maintenant.';

  @override
  String get tutCycleNowHint =>
      'La liste contient quelque chose de chaque classe dont c\'est le tour. Le prochain comptage planifié ne vient que quand celui-ci est comptabilisé.';

  @override
  String get tutCycleFirstTitle => 'Deux moteurs ?';

  @override
  String get tutCycleFirstBody =>
      'Dans le rayonnage, vous ne voyez que 2 moteurs. Saisissez 2 pour les moteurs. Pour les autres produits, saisissez le nombre sous Attendu. Appuyez ensuite sur Vérifier.';

  @override
  String get tutCycleFirstHint =>
      '2 moteurs, ce n\'est pas un écart avec le nombre attendu ? Saisissez alors un nombre nettement trop bas. Les collègues qui n\'administrent pas le stock ne voient pas ce qui est attendu : ils doivent donc vraiment compter.';

  @override
  String get tutCycleSecondTitle => 'Recompter';

  @override
  String get tutCycleSecondBody =>
      'L\'écart est trop grand, donc TradoCraft demande un deuxième comptage. Vous regardez derrière le carton, et voilà le troisième moteur. Saisissez le nombre attendu pour les moteurs, appuyez sur Comptabiliser l\'inventaire et confirmez.';

  @override
  String get tutCycleSecondHint =>
      'Le deuxième comptage est retenu. Il reste un écart ? Alors la comptabilisation corrige le stock.';

  @override
  String get tutCycleAccuracyTitle => 'Le stock est-il exact ?';

  @override
  String get tutCycleAccuracyBody =>
      'Retournez à Inventaires et appuyez sur Exactitude du stock. Vous y voyez combien de lignes comptées étaient justes. Les moteurs comptent comme justes, grâce au deuxième comptage. En bas se trouve le convoyeur qui manquait au chapitre 20. Appuyez sur Suivant.';

  @override
  String get tutCycleDoneTitle => 'Un stock fiable';

  @override
  String get tutCycleDoneBody =>
      'Compter un peu chaque jour, et le plus souvent là où se trouve l\'argent : ainsi le stock reste juste toute l\'année. Au chapitre suivant, un fournisseur appelle avec une mauvaise nouvelle sur des marchandises que vous avez déjà vendues.';

  @override
  String get tutRecallTitle => 'Rappeler un mauvais lot';

  @override
  String get tutRecallSummary =>
      'Un lot se révèle mauvais : bloquez-le, voyez quels clients l\'ont, et joignez-les tous.';

  @override
  String get tutRecallGoodsTitle => 'Mauvaise nouvelle pour un lot';

  @override
  String get tutRecallGoodsBody =>
      'Voltaic appelle. Les capteurs de lumière du lot LS-2024-07 tombent en panne quand ils chauffent. Une partie est déjà vendue. Le bouton ci-dessous met ces capteurs dans TradoCraft : 20 sont entrés, 6 sont partis chez Brightwheel et 4 chez Alpha Installaties.';

  @override
  String get tutRecallGoodsHint =>
      'Le bouton crée le produit TUT-SENSOR, suivi par lot, et en met un lot dans l\'entrepôt TUT. Un lot est un groupe de marchandises fabriquées ensemble, qui partagent un numéro. Ensuite, il expédie deux commandes.';

  @override
  String get tutRecallGoodsAction => 'Préparer les capteurs';

  @override
  String get tutRecallOpenTitle => 'Trouver le lot';

  @override
  String get tutRecallOpenBody =>
      'Allez dans Stock et cliquez sur Lots. Ouvrez le lot LS-2024-07. Vous voyez qu\'il reste 10 capteurs.';

  @override
  String get tutRecallOpenHint =>
      'Vous ne le voyez pas ? Tapez LS-2024 dans le champ de recherche.';

  @override
  String get tutRecallBlockTitle => 'D\'abord l\'arrêter';

  @override
  String get tutRecallBlockBody =>
      'Personne ne doit expédier les 10 capteurs qui restent. Cliquez sur Bloquer, tapez Panne à la chaleur comme motif, et cliquez encore sur Bloquer.';

  @override
  String get tutRecallBlockHint =>
      'Un lot bloqué ne peut être ni réservé, ni expédié, ni utilisé, où qu\'il se trouve. Seul un administrateur du stock peut le libérer.';

  @override
  String get tutRecallTraceTitle => 'Qui a les autres ?';

  @override
  String get tutRecallTraceBody =>
      'Cliquez sur Traçabilité. TradoCraft suit le lot : ce qui est entré, ce qui est sorti, et quels clients l\'ont reçu. Vous voyez Alpha Installaties et Brightwheel. Cliquez sur Suivant.';

  @override
  String get tutRecallTraceHint =>
      'Les capteurs ont-ils été montés dans un produit qui a son propre numéro de lot ou de série ? Alors le suivi continue à partir de là, jusqu\'à celui qui l\'a. Si quelqu\'un peut manquer, c\'est indiqué.';

  @override
  String get tutRecallCallTitle => 'Rappelez-les';

  @override
  String get tutRecallCallBody =>
      'Sur cette page, cliquez sur Rappeler les produits. Tapez Panne à la chaleur comme motif et cliquez encore sur Rappeler les produits. TradoCraft crée un rappel, avec les deux clients et ce que chacun a reçu.';

  @override
  String get tutRecallCallHint =>
      'Un rappel garde cette liste, pour que personne ne soit oublié. Un seul numéro de série se rappelle de la même façon.';

  @override
  String get tutRecallPhoneTitle => 'Alpha au téléphone';

  @override
  String get tutRecallPhoneBody =>
      'Vous appelez Alpha Installaties, qui renvoie ses 4 capteurs aujourd\'hui. Cliquez sur le crayon à côté d\'Alpha Installaties. Tapez Appelé, renvoie les capteurs comme remarque, activez Traité, et enregistrez.';

  @override
  String get tutRecallPhoneHint =>
      'Avez-vous choisi Brightwheel par erreur ? Cliquez sur le crayon à côté de Brightwheel et désactivez Traité.';

  @override
  String get tutRecallWriteTitle => 'Un e-mail aux autres';

  @override
  String tutRecallWriteBody(String goods) {
    return 'Brightwheel ne répond pas au téléphone. Cliquez sur Écrire aux clients. Comme objet, tapez Please send back your sensors. Comme message, tapez You received: $goods et cliquez sur Enregistrer et prévisualiser.';
  }

  @override
  String tutRecallWriteHint(String goods) {
    return 'TradoCraft remplace $goods par ce que chaque client a reçu. L\'aperçu dit-il qu\'il manque quelque chose ? Brightwheel reçoit le texte dans sa propre langue, alors choisissez-la d\'abord sous Langue.';
  }

  @override
  String get tutRecallSendTitle => 'Lire, puis envoyer';

  @override
  String get tutRecallSendBody =>
      'Ouvrez Brightwheel dans l\'aperçu : voilà les 6 capteurs, avec leur lot et leur bon de livraison. Alpha n\'est pas dans la liste, car il est traité. Cliquez sur Confirmer le publipostage, puis sur Mettre en file.';

  @override
  String get tutRecallSendHint =>
      'Rien ne quitte vraiment cet environnement d\'exercice. Un rappel est aussi envoyé aux clients désabonnés des publipostages, car ils doivent le savoir.';

  @override
  String get tutRecallAnswerTitle => 'Brightwheel répond';

  @override
  String get tutRecallAnswerBody =>
      'Brightwheel renvoie aussi ses capteurs. Un e-mail envoyé ne le dit pas, alors faites-le vous-même. Revenez au rappel, cliquez sur le crayon à côté de Brightwheel, activez Traité, et enregistrez.';

  @override
  String get tutRecallAnswerHint =>
      'Le rappel montre pour chaque client si l\'e-mail a été envoyé, et ce qui a été convenu.';

  @override
  String get tutRecallCloseTitle => 'Tout le monde est joint';

  @override
  String get tutRecallCloseBody =>
      '2 sur 2 traités. C\'est seulement maintenant que vous pouvez cliquer sur Clôturer le rappel.';

  @override
  String get tutRecallCloseHint =>
      'Tant qu\'un client attend, le rappel ne peut pas être clôturé. Est-il indiqué que l\'e-mail à Brightwheel n\'a pas été envoyé ? Cet environnement d\'exercice n\'envoie pas d\'e-mails lui-même, et TradoCraft arrête un e-mail en attente quand le client est déjà traité.';

  @override
  String get tutRecallDoneTitle => 'Personne n\'a été oublié';

  @override
  String get tutRecallDoneBody =>
      'D\'un coup de téléphone à deux clients qui savent quoi faire, en quelques minutes. Ensuite : regarder plus loin, vers ce que vous allez vendre.';

  @override
  String get tutAheadTitle => 'Regarder plus loin';

  @override
  String get tutAheadSummary =>
      'Casquette : planification. Personne n\'a encore commandé, mais vous savez que cela viendra. Achetez et fabriquez à temps, même quand le fournisseur est fermé.';

  @override
  String get tutAheadForecastTitle => 'Qu\'allez-vous vendre ?';

  @override
  String get tutAheadForecastBody =>
      'Brightwheel continue de grandir. Vous pensez vendre 20 convoyeurs dans deux mois. Ouvrez Propositions de planification, cliquez sur Prévisions de vente puis sur Nouvelle prévision. Choisissez CONV-BELT-1M, prenez comme première période le mois qui suit le mois prochain, tapez 20 et enregistrez.';

  @override
  String get tutAheadForecastHint =>
      'Une prévision est ce que vous attendez, pas une commande. Avez-vous choisi un autre mois ou un autre nombre ? Supprimez la prévision avec la corbeille et ajoutez-en une nouvelle.';

  @override
  String get tutAheadRunTitle => 'Laissez TradoCraft compter';

  @override
  String get tutAheadRunBody =>
      'Revenez aux propositions de planification et cliquez sur Lancer la planification. TradoCraft compte maintenant aussi ce que vous pensez vendre.';

  @override
  String get tutAheadRunHint =>
      'La planification regarde 90 jours en avant, et le mois de votre prévision en fait partie.';

  @override
  String get tutAheadReadTitle => 'Avant toute commande';

  @override
  String get tutAheadReadBody =>
      'Fabriquer 20 convoyeurs, et acheter 20 moteurs et 18 variateurs : il en reste 2 en stock. Mais regardez les moteurs. La date de commande et la date du besoin sont les mêmes, car TradoCraft ne sait pas encore qui les livre. Cliquez sur Suivant.';

  @override
  String get tutAheadReadHint =>
      'Voyez-vous d\'autres nombres ? Alors vous avez fabriqué, acheté ou utilisé un peu plus que dans l\'histoire. Ce n\'est pas grave.';

  @override
  String get tutAheadSupplierTitle => 'Qui livre les moteurs ?';

  @override
  String get tutAheadSupplierBody =>
      'Vous achetez les moteurs chez Voltaic. Ouvrez Achats, puis Fournisseurs, et choisissez Voltaic Drives Ltd.';

  @override
  String get tutAheadSupplierHint =>
      'Deux fournisseurs vendent ce moteur. Voltaic est moins cher, et Ironbridge est plus rapide.';

  @override
  String get tutAheadPreferredTitle => 'Toujours Voltaic';

  @override
  String get tutAheadPreferredBody =>
      'Dans la liste de prix, cliquez sur le crayon à côté de MOT-3P-055. Le délai est de 14 jours. Activez Fournisseur préféré et enregistrez.';

  @override
  String get tutAheadPreferredHint =>
      'Un produit a un seul fournisseur préféré. La planification y prend le délai et le prix, et ne demande plus chez qui vous achetez.';

  @override
  String get tutAheadAgainTitle => 'Compter à nouveau';

  @override
  String get tutAheadAgainBody =>
      'Revenez aux propositions de planification et cliquez encore une fois sur Lancer la planification. Regardez la date sur la ligne des moteurs.';

  @override
  String get tutAheadAgainHint =>
      'Le délai compte les jours où le fournisseur travaille : 14 jours font donc presque trois semaines.';

  @override
  String get tutAheadClosedTitle => 'Voltaic ferme une semaine';

  @override
  String get tutAheadClosedBody =>
      'Les moteurs sont maintenant à commander environ trois semaines plus tôt. Mais Voltaic écrit qu\'il est fermé ce mois-là, du 10 au 16. Ouvrez Voltaic, cliquez sur Ajouter une fermeture, choisissez ces jours dans le mois avant votre prévision, et enregistrez.';

  @override
  String get tutAheadClosedHint =>
      'Avez-vous enregistré d\'autres jours ? Supprimez la fermeture avec la corbeille et ajoutez-la à nouveau.';

  @override
  String get tutAheadEarlierTitle => 'Autour de la semaine fermée';

  @override
  String get tutAheadEarlierBody =>
      'Lancez à nouveau la planification. Une semaine fermée ne compte pas : les moteurs sont donc à commander une semaine plus tôt.';

  @override
  String get tutAheadEarlierHint =>
      'Chez le fournisseur, vous pouvez aussi choisir les jours où il prend les commandes. La planification ne propose jamais de commander un autre jour.';

  @override
  String get tutAheadOrderTitle => 'La première vraie commande';

  @override
  String get tutAheadOrderBody =>
      'Les moteurs ont avancé d\'une semaine, et vous le savez à temps. Et voilà déjà Brightwheel, avec une commande de 5 convoyeurs dans le mois de votre prévision. Le bouton ci-dessous la met dans TradoCraft.';

  @override
  String get tutAheadOrderHint =>
      'Le bouton crée un devis, le transforme en commande et la confirme. Les convoyeurs doivent être là le 10 de ce mois.';

  @override
  String get tutAheadOrderAction => 'Prendre la commande';

  @override
  String get tutAheadSoldTitle => 'Rien ne compte deux fois';

  @override
  String get tutAheadSoldBody =>
      'Ouvrez à nouveau Prévisions de vente. Commandé : 5, encore attendu : 15. La commande utilise une partie de la prévision : vous en fabriquez donc toujours 20, et non 25. Cliquez sur Suivant.';

  @override
  String get tutAheadSoldHint =>
      'Une commande compte pour la période où elle doit être livrée.';

  @override
  String get tutAheadAutomaticTitle => 'Chaque matin, tout seul';

  @override
  String get tutAheadAutomaticBody =>
      'Ouvrez Propositions de planification et cliquez sur Planification automatique. Activez Planifier automatiquement et enregistrez. Désormais, TradoCraft compte chaque jour ouvrable, avant votre arrivée.';

  @override
  String get tutAheadAutomaticHint =>
      'La page indique quand aura lieu la prochaine fois. Dans cet environnement d\'exercice, il se peut que rien ne se passe à ce moment, car le programme qui s\'en charge n\'est généralement pas lancé ici.';

  @override
  String get tutAheadDoneTitle => 'Vous avez de l\'avance';

  @override
  String get tutAheadDoneBody =>
      'Ce que vous attendez, ce qui est commandé et quand un fournisseur est fermé : TradoCraft tient compte de tout, et c\'est vous qui décidez. Ensuite : qui fabrique tout cela, et combien coûte ce travail ?';

  @override
  String get tutBenchesTitle => 'Établis et étapes de travail';

  @override
  String get tutBenchesSummary =>
      'Casquette : planificateur de production. Indiquez à TradoCraft où un convoyeur est fabriqué, en quelles étapes et en combien de temps. Vous saurez alors ce que coûte le travail.';

  @override
  String get tutBenchesNeedsTitle => 'D\'abord le chapitre 1';

  @override
  String get tutBenchesNeedsBody =>
      'Ce chapitre a besoin du convoyeur CONV-BELT-1M avec sa nomenclature et ne l\'a pas trouvé. Terminez d\'abord le chapitre 1 (Convoyeurs & moteurs).';

  @override
  String get tutBenchesFirstTitle => 'Le premier établi';

  @override
  String get tutBenchesFirstBody =>
      'Les pièces d\'un convoyeur coûtent de l\'argent, mais le travail aussi. Ouvrez Production, puis Postes de travail, et appuyez sur Ajouter un poste de travail. Code BENCH-1, nom Établi de montage 1, coût par heure 45. Enregistrez.';

  @override
  String get tutBenchesFirstHint =>
      'Un poste de travail est un endroit où l\'on travaille : un établi, une machine ou une équipe. Vous avez enregistré un autre code ou un autre coût ? Corrigez-le avec le crayon.';

  @override
  String get tutBenchesSecondTitle => 'Et un deuxième';

  @override
  String get tutBenchesSecondBody =>
      'Il y a deux établis dans l\'atelier. Ajoutez l\'autre de la même façon : code BENCH-2, nom Établi de montage 2, coût par heure 45.';

  @override
  String get tutBenchesSecondHint =>
      'Sans horaire propre, un établi travaille du lundi au vendredi, huit heures par jour. L\'horloge sur la ligne permet de le changer.';

  @override
  String get tutBenchesRevisionTitle => 'Une nouvelle révision';

  @override
  String get tutBenchesRevisionBody =>
      'Ouvrez CONV-BELT-1M, allez dans Nomenclature et appuyez sur Nouvelle révision. Elle commence avec le même moteur et le même variateur.';

  @override
  String get tutBenchesRevisionHint =>
      'Une révision en service ne peut pas être modifiée : un ordre montre ainsi toujours comment il a vraiment été fabriqué. Vous travaillez donc sur un brouillon.';

  @override
  String get tutBenchesStepsTitle => 'Comment en fabriquer un ?';

  @override
  String get tutBenchesStepsBody =>
      'Sous Gamme, appuyez deux fois sur Ajouter une opération. D\'abord Assembler : réglage 60, durée par unité 60. Puis Essai : réglage 0, durée par unité 15. Les deux sur BENCH-1. Appuyez sur Enregistrer le brouillon.';

  @override
  String get tutBenchesStepsHint =>
      'Le réglage est le temps pour préparer l\'établi, une fois par ordre. La durée par unité est le temps pour chaque convoyeur. L\'étape est terminée quand ces nombres et l\'établi sont corrects.';

  @override
  String get tutBenchesActivateTitle => 'À partir de maintenant';

  @override
  String get tutBenchesActivateBody =>
      'Appuyez sur Activer. Chaque nouvel ordre de production pour ce convoyeur reçoit ces deux étapes.';

  @override
  String get tutBenchesActivateHint =>
      'Les ordres déjà lancés gardent la révision avec laquelle ils ont commencé.';

  @override
  String get tutBenchesCostTitle => 'Combien coûte le travail ?';

  @override
  String get tutBenchesCostBody =>
      'Appuyez sur Calcul du coût. La main-d\'œuvre pour un convoyeur coûte 101,25 euros. Tapez maintenant 10 comme quantité et appuyez sur Calculer : plus que 60,75 euros de main-d\'œuvre par pièce, car vous ne réglez l\'établi qu\'une fois. Fermez la fenêtre et appuyez sur Suivant.';

  @override
  String get tutBenchesCostHint =>
      'Le moteur et le variateur ne comptent que s\'ils ont un coût standard. Sinon, la matière est à 0 et la liste en bas le dit.';

  @override
  String get tutBenchesBuildTitle => 'Fabriquez-en un';

  @override
  String get tutBenchesBuildBody =>
      'Ouvrez Production et appuyez sur Fabriquer pour le stock. Choisissez CONV-BELT-1M, laissez la quantité à 1 et lancez.';

  @override
  String get tutBenchesBuildHint =>
      'Ce chapitre compte avec un seul convoyeur. Vous avez lancé une autre quantité ? Lancez alors encore un ordre, pour 1.';

  @override
  String get tutBenchesStartTitle => 'Démarrez la première étape';

  @override
  String get tutBenchesStartBody =>
      'L\'ordre montre maintenant deux opérations, chacune avec son établi, ses minutes et son jour. Appuyez sur le bouton de démarrage d\'Assembler.';

  @override
  String get tutBenchesStartHint =>
      'La première étape qui démarre démarre aussi l\'ordre.';

  @override
  String get tutBenchesFinishTitle => 'Cela a duré plus longtemps';

  @override
  String get tutBenchesFinishBody =>
      'Deux heures étaient prévues, mais un boulon était bloqué. Appuyez sur la coche d\'Assembler, changez les minutes en 150 et terminez.';

  @override
  String get tutBenchesFinishHint =>
      'Vous avez terminé avec d\'autres minutes ? Appuyez sur la flèche pour rouvrir l\'étape, et terminez-la à nouveau.';

  @override
  String get tutBenchesCompareTitle => 'Prévu et réel';

  @override
  String get tutBenchesCompareBody =>
      'Regardez Coût, plus bas sur la page. Prévu : 101,25 euros de main-d\'œuvre pour tout le convoyeur. Réel : déjà 112,50, et l\'essai doit encore venir. Appuyez sur Suivant.';

  @override
  String get tutBenchesCompareHint =>
      'Une étape en retard ne dit pas grand-chose. Si cela se répète, le temps de la gamme est trop court, et votre prix est donc trop bas.';

  @override
  String get tutBenchesDoneTitle => 'Maintenant, le travail compte aussi';

  @override
  String get tutBenchesDoneBody =>
      'Les établis, les étapes et les minutes : TradoCraft sait maintenant ce qu\'il faut pour fabriquer un convoyeur. Ensuite : que faire quand un établi a trop de travail ?';

  @override
  String get tutFullBenchTitle => 'Un établi trop chargé';

  @override
  String get tutFullBenchSummary =>
      'Casquette : planificateur de production. Un établi reçoit plus de travail qu\'il ne peut en faire en un jour. Trouvez de la place sur l\'autre, et décidez ce qui se fait d\'abord.';

  @override
  String get tutFullBenchNeedsTitle => 'D\'abord le chapitre 39';

  @override
  String get tutFullBenchNeedsBody =>
      'Ce chapitre a besoin des établis BENCH-1 et BENCH-2, tous deux actifs et dans la même division, et ne les a pas trouvés. Terminez d\'abord le chapitre 39 (Établis et étapes de travail), ou corrigez les établis avec le crayon sous Postes de travail.';

  @override
  String get tutFullBenchRoutingTitle => 'D\'abord le chapitre 39';

  @override
  String get tutFullBenchRoutingBody =>
      'Le convoyeur CONV-BELT-1M n\'a pas les deux étapes de travail du chapitre 39 sur BENCH-1 : Assembler (réglage 60, durée par unité 60) et Essai (réglage 0, durée par unité 15). Créez une nouvelle révision avec ces étapes et activez-la.';

  @override
  String get tutFullBenchOrdersTitle => 'Deux ordres pour un même lundi';

  @override
  String get tutFullBenchOrdersBody =>
      'Deux clients veulent des convoyeurs la même semaine. Appuyez sur le bouton ci-dessous : il lance un ordre pour 5 convoyeurs et un autre pour 2, tous deux à partir du premier lundi libre.';

  @override
  String get tutFullBenchOrdersHint =>
      'TradoCraft planifie les étapes sur l\'établi de la nomenclature. Il ne déplace pas de travail lui-même quand un jour est trop chargé : c\'est à vous de décider.';

  @override
  String get tutFullBenchOrdersAction => 'Lancer les deux ordres';

  @override
  String get tutFullBenchNoFreeDay =>
      'Dans les huit prochaines semaines, il n\'y a aucun lundi où les deux établis sont libres pendant 8 heures. Rien n\'a été lancé. Sous Production › Postes de travail, vérifiez que BENCH-1 et BENCH-2 sont ouverts 8 heures le lundi avec une capacité de 1, ou terminez d\'abord le travail qui y est prévu.';

  @override
  String get tutFullBenchOpenTitle => 'Ouvrez le planning';

  @override
  String get tutFullBenchOpenBody =>
      'Ouvrez Production, puis Capacité, puis Planning des postes de travail. Appuyez sur la flèche de droite jusqu\'à la semaine de ce lundi.';

  @override
  String get tutFullBenchOpenHint =>
      'M\'y emmener ouvre tout de suite la bonne semaine.';

  @override
  String get tutFullBenchFullTitle => 'Trop pour un seul jour';

  @override
  String get tutFullBenchFullBody =>
      'Derrière les blocs de BENCH-1, le lundi est rouge : trop de travail. Les deux ordres y demandent ensemble 645 minutes, et une journée en compte 480. BENCH-2 n\'a rien à faire. Regardez les quatre blocs et appuyez sur Suivant.';

  @override
  String get tutFullBenchFullHint =>
      'Le pourcentage à côté d\'un établi porte sur toute la semaine. Il peut donc être bas alors qu\'un jour est trop chargé.';

  @override
  String get tutFullBenchMoveTitle => 'Cherchez un créneau libre';

  @override
  String get tutFullBenchMoveBody =>
      'Appuyez sur la liste numérotée à côté de BENCH-1. Cherchez l\'assemblage de 3 heures et appuyez sur sa loupe. Appuyez sur Pas avant et choisissez ce lundi. BENCH-2 est libre le même jour, BENCH-1 seulement plus tard : appuyez sur Déplacer ici pour BENCH-2.';

  @override
  String get tutFullBenchMoveHint =>
      'Vous pouvez aussi faire glisser le bloc vers la ligne de BENCH-2 dans le planning. Si cela pose un problème, TradoCraft le dit avant que vous ne lâchiez.';

  @override
  String get tutFullBenchQueueTitle => 'Que fait-on d\'abord ?';

  @override
  String get tutFullBenchQueueBody =>
      'Le lundi tient de nouveau en une journée. Les 2 convoyeurs sont prêts à 11 heures sur BENCH-2, alors que BENCH-1 est encore occupé : testez-les donc d\'abord. Dans la liste de BENCH-1, faites glisser l\'essai de 30 minutes au-dessus de celui de 75 minutes. Appuyez ensuite sur Fermer.';

  @override
  String get tutFullBenchQueueHint =>
      'Liste fermée ? Appuyez de nouveau sur la liste numérotée à côté de BENCH-1. Un essai ne peut pas passer avant l\'assemblage du même ordre sur le même établi : TradoCraft le refuse.';

  @override
  String get tutFullBenchDoneTitle => 'La journée tient';

  @override
  String get tutFullBenchDoneBody =>
      'Aucun établi n\'est trop chargé, et chacun sait ce qui passe d\'abord. Ensuite : que se passe-t-il avant qu\'un client demande une offre ?';

  @override
  String get tutFullBenchDoneHint =>
      'Le travail qui devait être terminé avant cette semaine se trouve à droite du planning, sous Opérations en retard. Vous y verrez peut-être l\'essai du chapitre 39.';

  @override
  String get tutChancesTitle => 'Vont-ils acheter ?';

  @override
  String get tutChancesSummary =>
      'Casquette : vendeur. Brightwheel voudra peut-être un deuxième hall rempli de convoyeurs, mais rien n\'est sûr. Suivez cette chance jusqu\'à ce qu\'ils disent oui.';

  @override
  String get tutChancesNeedsTitle => 'D\'abord les chapitres précédents';

  @override
  String get tutChancesNeedsBody =>
      'Ce chapitre a besoin du client Brightwheel Logistics BV (chapitre 10) et du convoyeur CONV-BELT-1M (chapitre 1), et n\'a pas trouvé les deux. Terminez d\'abord ces chapitres.';

  @override
  String get tutChancesOpenTitle => 'Des ventes qui viendront peut-être';

  @override
  String get tutChancesOpenBody =>
      'Une vente commence bien avant l\'offre. TradoCraft appelle une vente possible une opportunité. Ouvrez Opportunités et choisissez Tableau, en haut à droite.';

  @override
  String get tutChancesAddTitle => 'Un deuxième hall';

  @override
  String get tutChancesAddBody =>
      'Brightwheel pense à un deuxième hall. Appuyez sur le + de la colonne « prospect ». Titre : Convoyeurs pour le deuxième hall. Client : Brightwheel Logistics BV. Valeur attendue : 29000. Laissez le reste et appuyez sur Enregistrer.';

  @override
  String get tutChancesAddHint =>
      'Un prospect a 10 % de chances. Ces 29 000 euros comptent donc pour 2 900 dans le montant pondéré au-dessus de la colonne : ce que vous pouvez vraiment attendre.';

  @override
  String get tutChancesCallTitle => 'N\'oubliez pas d\'appeler';

  @override
  String get tutChancesCallBody =>
      'Ouvrez la carte que vous venez de créer. Les activités sont tout en bas : Afficher la commande vous y amène. Appuyez sur Planifier une activité. Choisissez Appel, avec ce résumé : De combien de convoyeurs ont-ils besoin ? La date est déjà demain. Appuyez sur Planifier une activité.';

  @override
  String get tutChancesCallHint =>
      'Chaque collègue qui peut voir cette opportunité voit aussi l\'appel. Vous pouvez aussi le confier à quelqu\'un d\'autre.';

  @override
  String get tutChancesCalledTitle => 'Vous avez appelé';

  @override
  String get tutChancesCalledBody =>
      'Un jour plus tard, vous avez appelé. Appuyez sur la coche à côté de l\'activité. Écrivez ce qu\'il en est ressorti, par exemple : Vingt, dans deux mois. Appuyez ensuite sur Terminer.';

  @override
  String get tutChancesCalledHint =>
      'La note reste dans l\'historique de cette opportunité. Un collègue qui prend le relais lit ce qui a été dit.';

  @override
  String get tutChancesQualifyTitle => 'C\'est sérieux';

  @override
  String get tutChancesQualifyBody =>
      'Vingt convoyeurs : c\'est un vrai projet. Retournez au tableau. Maintenez la carte un instant, puis faites-la glisser vers la colonne « qualifiée ».';

  @override
  String get tutChancesQualifyHint =>
      'Pas de souris ? Utilisez les trois points sur la carte. La probabilité est maintenant de 25 %. Avec Modifier sur l\'opportunité, vous pouvez en choisir une autre.';

  @override
  String get tutChancesQuoteTitle => 'Maintenant une offre';

  @override
  String get tutChancesQuoteBody =>
      'Ouvrez de nouveau la carte et appuyez en haut sur Nouvelle offre. Le client est déjà rempli. Ajoutez 20 CONV-BELT-1M et appuyez sur Enregistrer le brouillon.';

  @override
  String get tutChancesQuoteHint =>
      'Commencez l\'offre ici, pas sous Offres : elle appartient alors à cette opportunité.';

  @override
  String get tutChancesProposalTitle => 'Déplacée toute seule';

  @override
  String get tutChancesProposalBody =>
      'Retournez au tableau. La carte est maintenant dans « proposition », et ce n\'est pas vous qui l\'avez déplacée : c\'est l\'offre. La probabilité est de 50 %, elle compte donc pour 14 500 euros. Appuyez sur Suivant.';

  @override
  String get tutChancesProposalHint =>
      'La colonne suivante, « négociation », sert quand vous discutez encore du prix. Vous pouvez sauter des colonnes.';

  @override
  String get tutChancesLostTitle => 'Toutes les chances n\'aboutissent pas';

  @override
  String get tutChancesLostBody =>
      'Bêta Industrie a acheté ses pompes ailleurs. Déplacez la carte Pump retrofit vers « perdue ». TradoCraft demande le motif, par exemple : A choisi un fournisseur moins cher.';

  @override
  String get tutChancesLostHint =>
      '« Perdue » est la dernière colonne : faites défiler le tableau vers la droite, ou utilisez les trois points sur la carte. Vous ne voyez pas Pump retrofit ? Prenez une autre carte, mais pas celle de Brightwheel.';

  @override
  String get tutChancesAcceptTitle => 'Ils disent oui';

  @override
  String get tutChancesAcceptBody =>
      'Ouvrez l\'offre pour Brightwheel. Appuyez sur Marquer comme envoyée. Une semaine plus tard, ils sont d\'accord : appuyez sur Acceptée.';

  @override
  String get tutChancesAcceptHint =>
      'Convertir en commande fait la même chose et crée aussi la commande. Nous nous arrêtons au oui : les chapitres 12 et 15 ont montré la suite.';

  @override
  String get tutChancesDoneTitle => 'Gagnée !';

  @override
  String get tutChancesDoneBody =>
      'Regardez le tableau : la carte est dans « gagnée », encore une fois toute seule. Ensuite : qui sont vos meilleurs clients ?';

  @override
  String get tutChancesDoneHint =>
      'Les opportunités gagnées et perdues restent sur le tableau. Les motifs des perdues montrent ce que vous pouvez faire mieux la prochaine fois.';

  @override
  String get tutReportTitle => 'Qui achète le plus ?';

  @override
  String get tutReportSummary =>
      'Casquette : direction. Vous avez une question, et aucune page toute faite n\'y répond. Créez votre propre rapport et recevez-le par e-mail chaque lundi.';

  @override
  String get tutReportNeedsTitle => 'D\'abord les chapitres précédents';

  @override
  String get tutReportNeedsBody =>
      'Ce chapitre compare des clients : il lui faut les commandes d\'au moins deux d\'entre eux. Terminez d\'abord les chapitres 12 et 21.';

  @override
  String get tutReportOpenTitle => 'Votre propre question';

  @override
  String get tutReportOpenBody =>
      'Qui sont vos meilleurs clients ? Ouvrez Rapports, dans le groupe Analyse, et appuyez sur Nouveau rapport.';

  @override
  String get tutReportCountTitle => 'Combien de commandes chacun ?';

  @override
  String get tutReportCountBody =>
      'Dans Rapport sur, choisissez Commandes. Appuyez sur Ajouter un regroupement et choisissez Client. Appuyez ensuite sur Ajouter une colonne : Nombre d\'enregistrements est déjà choisi. Appuyez sur Exécuter, tout en bas.';

  @override
  String get tutReportCountHint =>
      'Regrouper met toutes les commandes d\'un client sur une seule ligne. Sans cela, vous voyez chaque commande séparément.';

  @override
  String get tutReportTotalTitle => 'Combien d\'argent ?';

  @override
  String get tutReportTotalBody =>
      'Le nombre de commandes ne dit pas tout. Appuyez de nouveau sur Ajouter une colonne. Champ : Total. Synthèse : Somme. Appuyez ensuite sur Ajouter un tri, choisissez Total (somme) et activez Décroissant. Appuyez sur Exécuter.';

  @override
  String get tutReportTotalHint =>
      'Décroissant veut dire : le montant le plus élevé d\'abord. Page fermée avant d\'avoir enregistré ? Recommencez alors le rapport.';

  @override
  String get tutReportChartTitle => 'D\'un seul coup d\'œil';

  @override
  String get tutReportChartBody =>
      'Dans Graphique, choisissez Secteurs. Catégories reste sur Client. Dans Valeurs, choisissez Total (somme). Appuyez sur Exécuter. Brightwheel rapporte presque tout.';

  @override
  String get tutReportChartHint =>
      'TradoCraft dessine les parts en barres, avec le pourcentage à côté. Un très gros client, c\'est bien, mais c\'est aussi un risque : et s\'il s\'en va ?';

  @override
  String get tutReportSaveTitle => 'Gardez-le';

  @override
  String get tutReportSaveBody =>
      'Allez en haut de la page. Nom : Qui achète le plus ? Activez Partager avec toute l\'entreprise. Appuyez ensuite sur Enregistrer.';

  @override
  String get tutReportSaveHint =>
      'TradoCraft garde la question, pas la réponse. Chaque fois que vous ouvrez le rapport, il recompte. Un collègue qui ne peut pas voir les commandes ne voit pas ce rapport non plus.';

  @override
  String get tutReportPdfTitle => 'Sur papier';

  @override
  String get tutReportPdfBody =>
      'Voici votre rapport. Appuyez sur Exporter en PDF pour l\'emporter à une réunion.';

  @override
  String get tutReportPdfHint =>
      'Exporter en CSV donne un fichier pour un tableur, comme Excel.';

  @override
  String get tutReportMailTitle => 'Chaque lundi dans votre boîte mail';

  @override
  String get tutReportMailBody =>
      'Retournez à Rapports, appuyez sur Envois planifiés, puis sur Nouveau calendrier. Nom : Meilleurs clients. Rapport : Qui achète le plus ? Chaque semaine, lundi, 07:00 et PDF sont déjà remplis. Choisissez qui le reçoit, par exemple vous-même, et appuyez sur Enregistrer.';

  @override
  String get tutReportMailHint =>
      'Le fichier est créé le lundi matin, avec les chiffres de ce moment-là.';

  @override
  String get tutReportDoneTitle => 'Vous demandez, TradoCraft répond';

  @override
  String get tutReportDoneBody =>
      'Vous avez créé un rapport sans demander d\'aide à personne, et il vient à vous chaque lundi. Ce même lundi, la boîte mail du service client se remplit. Ensuite : par quoi commencer ?';

  @override
  String get tutReportDoneHint =>
      'Essayez une autre question, par exemple : combien d\'offres avez-vous faites par mois ? Choisissez Offres et regroupez par Date de l\'offre, Par mois.';

  @override
  String get tutUrgentTitle => 'Le plus urgent d\'abord';

  @override
  String get tutUrgentSummary =>
      'Casquette : responsable du service client. Le lundi matin, la boîte mail se remplit. Créez une règle qui met toute seule l\'e-mail urgent en haut.';

  @override
  String get tutUrgentNoRule =>
      'Aucune règle ne trie encore ces e-mails : rien n\'a été envoyé. Allez dans Règles d\'automatisation et vérifiez votre règle : elle est activée, Le sujet contient est panne, les autres conditions sont vides, et il y a trois actions : la priorité urgente, une étiquette et un e-mail au client.';

  @override
  String get tutUrgentNeedsTitle => 'D\'abord le chapitre 10';

  @override
  String get tutUrgentNeedsBody =>
      'Vous testerez votre règle sur le ticket du chapitre 10, et ce ticket n\'est pas là. Terminez d\'abord le chapitre 10.';

  @override
  String get tutUrgentOpenTitle => 'Le service client trie son propre courrier';

  @override
  String get tutUrgentOpenBody =>
      'Un client dont le convoyeur est en panne ne doit pas attendre derrière une question sur les heures d\'ouverture. Ouvrez Service client, dans le groupe Service. Appuyez sur Paramètres du helpdesk, puis sur Règles d\'automatisation.';

  @override
  String get tutUrgentOpenHint =>
      'Une règle fait ce que vous feriez à la main pour chaque nouveau ticket, mais tout de suite, et aussi la nuit.';

  @override
  String get tutUrgentRuleTitle => 'Quand s\'applique-t-elle ?';

  @override
  String get tutUrgentRuleBody =>
      'Appuyez sur Nouvelle règle. Nom : À l\'arrêt. À Quand, Un ticket est créé est déjà choisi. Descendez jusqu\'à Le sujet contient et tapez : panne. Laissez la fenêtre ouverte et appuyez ici sur Suivant.';

  @override
  String get tutUrgentRuleHint =>
      'Toutes les conditions remplies doivent correspondre. Laissez les autres vides. Les majuscules ne comptent pas.';

  @override
  String get tutUrgentActionsTitle => 'Que doit-il se passer ?';

  @override
  String get tutUrgentActionsBody =>
      'Descendez et appuyez sur Ajouter une action. Définir la priorité est déjà choisi : choisissez urgente à côté. Appuyez encore sur Ajouter une action, choisissez Ajouter une étiquette et tapez : panne. Laissez la fenêtre ouverte et appuyez ici sur Suivant.';

  @override
  String get tutUrgentActionsHint =>
      'Une règle peut faire plusieurs choses. Elles se font de haut en bas.';

  @override
  String get tutUrgentMailTitle => 'Prévenez le client';

  @override
  String tutUrgentMailBody(String code) {
    return 'Appuyez encore une fois sur Ajouter une action et choisissez Envoyer un e-mail. Le client est déjà choisi. Objet : Nous nous en occupons : $code. Message : Nous vous appelons dans l\'heure. Puis appuyez sur Enregistrer.';
  }

  @override
  String tutUrgentMailHint(String code) {
    return 'TradoCraft remplace $code par le vrai numéro. Vous avez enregistré et cette étape reste là ? Appuyez sur le crayon à côté de votre règle et vérifiez-la : une condition et trois actions.';
  }

  @override
  String get tutUrgentDryRunTitle => 'Essayez d\'abord';

  @override
  String get tutUrgentDryRunBody =>
      'Appuyez sur Tester sur un ticket. À Ticket, tapez CONV et choisissez le ticket du chapitre 10. Puis appuyez sur Lancer le test. Cet e-mail demandait un devis, vous voyez donc : ne correspond pas.';

  @override
  String get tutUrgentDryRunHint =>
      'Un test ne change rien et n\'envoie rien. Vous voyez ainsi sans risque ce qu\'une règle ferait.';

  @override
  String get tutUrgentMondayTitle => 'Lundi matin, 8 heures';

  @override
  String get tutUrgentMondayBody =>
      'Votre règle est prête. Fermez la fenêtre de test. Appuyez sur le bouton : trois clients vous écrivent, l\'un après l\'autre. Le deuxième message vient de Maya.';

  @override
  String get tutUrgentMondayHint =>
      'Le bouton joue les clients. Avec une vraie boîte mail, les messages arrivent tout seuls.';

  @override
  String get tutUrgentMondayAction => 'Faire arriver trois e-mails';

  @override
  String get tutUrgentListTitle => 'Qu\'y a-t-il en haut ?';

  @override
  String tutUrgentListBody(String subject) {
    return 'Ouvrez Service client et appuyez sur Tous. $subject est au-dessus des deux autres nouveaux e-mails, alors qu\'il n\'est pas arrivé en dernier. Ouvrez-le.';
  }

  @override
  String get tutUrgentListHint =>
      'La liste montre d\'abord les tickets urgents. Sans votre règle, l\'e-mail le plus récent serait en haut.';

  @override
  String get tutUrgentReadTitle => 'Trié avant même de regarder';

  @override
  String get tutUrgentReadBody =>
      'Regardez les propriétés : la priorité est urgente et l\'étiquette est là. À Première réponse, vous avez 1 heure, et non les 8 habituelles. La réponse à Maya est prête aussi. Regardez autour de vous, puis appuyez sur Suivant.';

  @override
  String get tutUrgentReadHint =>
      'La réponse attend d\'être envoyée. Dans ce tutoriel, aucun e-mail ne part vraiment.';

  @override
  String get tutUrgentDoneTitle => 'Le service client trie son courrier';

  @override
  String get tutUrgentDoneBody =>
      'Personne n\'a dû lire trois e-mails pour trouver celui qui ne pouvait pas attendre. Mais Maya attend encore une réponse. Au chapitre suivant, vous l\'écrivez une fois pour toutes.';

  @override
  String get tutUrgentDoneHint =>
      'Essayez une deuxième règle, par exemple : si le sujet contient facture, ajoutez l\'étiquette comptabilité.';

  @override
  String get tutOnceTitle => 'Écrire une seule fois';

  @override
  String get tutOnceSummary =>
      'Casquette : agent du service client. Maya attend encore une réponse. Écrivez-la une seule fois, et le service client la propose à nouveau pour le client suivant, dans sa langue.';

  @override
  String get tutOnceNoArticle =>
      'Aucun article ne convient encore, donc rien n\'a été envoyé. Ouvrez Base de connaissances et vérifiez votre article : il parle d\'un convoyeur, en deux langues, le public est Portail client, et il est publié.';

  @override
  String get tutOnceNeedsTitle => 'D\'abord le chapitre 43';

  @override
  String get tutOnceNeedsBody =>
      'L\'e-mail de Maya sur le convoyeur en panne vient du chapitre 43, et il n\'est pas là. Terminez d\'abord le chapitre 43.';

  @override
  String get tutOnceLanguagesTitle => 'Deux langues';

  @override
  String get tutOnceLanguagesBody =>
      'Vous écrivez un article en français et en anglais, et votre entreprise n\'utilise pas les deux. Ouvrez Administration, onglet Entreprise. Sous Langues du contenu, appuyez sur Ajouter une langue, choisissez la langue qui manque et appuyez sur Enregistrer.';

  @override
  String get tutOnceLanguagesHint =>
      'Après l\'enregistrement, cette étape continue toute seule.';

  @override
  String get tutOnceOpenTitle => 'Maya attend encore';

  @override
  String get tutOnceOpenBody =>
      'Le convoyeur de Maya est à l\'arrêt, et la réponse tient en trois vérifications simples. D\'autres poseront la même question, alors écrivez-la une seule fois. Ouvrez Base de connaissances, dans le groupe Service, et appuyez sur Nouvel article.';

  @override
  String get tutOnceOpenHint =>
      'Un article est une réponse que tout le service client peut retrouver.';

  @override
  String get tutOnceWriteTitle => 'Écrivez la réponse';

  @override
  String get tutOnceWriteBody =>
      'Public : Portail client. Titre : Mon convoyeur est en panne. Texte : Débloquez le bouton rouge. Retirez ce qui est coincé. Éteignez, puis rallumez. Appuyez ensuite sur Enregistrer.';

  @override
  String get tutOnceWriteHint =>
      'Laissez le reste vide. Vous avez enregistré et cette étape reste là ? Le mot convoyeur doit être dans le titre, et le public ne doit pas être Interne.';

  @override
  String get tutOnceTranslateTitle => 'Ajoutez une deuxième langue';

  @override
  String get tutOnceTranslateBody =>
      'Au-dessus du titre, il y a un onglet par langue. Appuyez sur English. Title: My conveyor has stopped. Text: Release the red button. Remove what is stuck. Switch it off and on again. Appuyez ensuite sur Enregistrer.';

  @override
  String get tutOnceTranslateHint =>
      'C\'est toujours un seul article, maintenant en deux langues.';

  @override
  String get tutOncePublishTitle => 'Publiez-le';

  @override
  String get tutOncePublishBody =>
      'Votre article est encore un brouillon, donc le service client ne le propose pas encore. Appuyez sur Publier.';

  @override
  String get tutOncePublishHint =>
      'Vous pourrez encore le modifier. TradoCraft garde les versions précédentes.';

  @override
  String get tutOnceInsertTitle => 'Trouvé pour vous';

  @override
  String tutOnceInsertBody(String subject) {
    return 'Ouvrez le ticket de Maya : $subject. Votre article se trouve maintenant sous les messages, à Articles suggérés. Appuyez sur Insérer le texte.';
  }

  @override
  String get tutOnceInsertHint =>
      'TradoCraft compare les mots de l\'e-mail avec vos articles. Le vôtre n\'est pas là ? Appuyez sur Insérer un article et choisissez-le vous-même.';

  @override
  String get tutOnceSendTitle => 'Envoyez la réponse';

  @override
  String get tutOnceSendBody =>
      'Les trois vérifications sont dans votre réponse, sans les taper à nouveau. Si votre entreprise a une adresse de portail, un lien en dessous mène à l\'article dans le portail client. Modifiez ce que vous voulez et appuyez sur Envoyer.';

  @override
  String get tutOnceSendHint =>
      'Dans ce tutoriel, le lien ne fonctionne pas et aucun e-mail ne part vraiment.';

  @override
  String get tutOnceNextTitle => 'Le client suivant';

  @override
  String get tutOnceNextBody =>
      'Une semaine plus tard, Robin Claes a le même problème et écrit dans une autre langue. Appuyez sur le bouton.';

  @override
  String get tutOnceNextHint =>
      'Le bouton joue le client. Avec une vraie boîte mail, les messages arrivent tout seuls.';

  @override
  String get tutOnceNextAction => 'Faire arriver l\'e-mail';

  @override
  String get tutOnceFindTitle => 'Retour au service client';

  @override
  String tutOnceFindBody(String subject) {
    return 'Ouvrez Service client et appuyez sur Tous. Il y a un nouveau ticket : $subject. Ouvrez-le.';
  }

  @override
  String get tutOnceFindHint =>
      'Il n\'est pas dans la liste ? Appuyez sur M\'y emmener.';

  @override
  String get tutOnceAgainTitle => 'Même réponse, autre langue';

  @override
  String get tutOnceAgainBody =>
      'Votre article est de nouveau suggéré, cette fois dans la langue de ce client. Appuyez sur Insérer le texte et regardez la réponse.';

  @override
  String get tutOnceAgainHint =>
      'TradoCraft reconnaît la langue de l\'e-mail. Sans texte dans cette langue, vous recevez le texte anglais, ou un autre s\'il n\'y a pas de texte anglais.';

  @override
  String get tutOnceDoneTitle => 'Écrit une fois, utilisé toujours';

  @override
  String get tutOnceDoneBody =>
      'Deux clients, deux langues, un seul article. Les clients sont aidés. Mais ont-ils tous payé ? Vous le verrez au chapitre suivant.';

  @override
  String get tutOnceDoneHint =>
      'Écrivez un deuxième article, par exemple sur vos heures d\'ouverture. Au chapitre 43, Tom posait une question sur le samedi.';

  @override
  String get tutLateTitle => 'Qui doit encore payer ?';

  @override
  String get tutLateSummary =>
      'Casquette : comptable. Deux clients sont en retard. Voyez qui, envoyez un rappel aimable et comptabilisez ce qu\'ils paient.';

  @override
  String get tutLateNeedsTitle => 'D\'abord le chapitre 17';

  @override
  String get tutLateNeedsBody =>
      'Ce chapitre a besoin d\'un compte bancaire en euros pour recevoir un paiement, et il n\'y en a pas encore. Terminez d\'abord le chapitre 17.';

  @override
  String get tutLateOldTitle => 'Les anciennes factures suivent';

  @override
  String get tutLateOldBody =>
      'Envoyer une facture, ce n\'est pas encore être payé. Quand vous avez commencé avec TradoCraft, deux factures de votre ancien programme étaient encore ouvertes. Appuyez sur le bouton pour les mettre dans les livres.';

  @override
  String get tutLateOldHint =>
      'Dans une vraie entreprise, vous les encodez une seule fois, comme soldes d\'ouverture.';

  @override
  String get tutLateOldAction => 'Encoder les anciennes factures';

  @override
  String get tutLateAgedTitle => 'Qui vous doit de l\'argent ?';

  @override
  String get tutLateAgedBody =>
      'Ouvrez Comptabilité, sous Back-office, et choisissez Balance âgée.';

  @override
  String get tutLateAgedHint =>
      'La liste est déjà ouverte, sans Bêta ? Choisissez un autre onglet, puis de nouveau Balance âgée.';

  @override
  String get tutLateReadTitle => 'Plus à droite, plus en retard';

  @override
  String get tutLateReadBody =>
      'Bêta a 45 jours de retard pour 1 240 euros. Alpha a 5 jours de retard pour 310 euros. Chaque colonne plus à droite, c\'est un mois de plus. Commencez donc par Bêta.';

  @override
  String get tutLateReadHint =>
      'Brightwheel est en négatif ? Ce sont les 200 euros de la note de crédit du chapitre 29. Cette fois, c\'est vous qui leur devez de l\'argent.';

  @override
  String get tutLatePdfTitle => 'Tout sur une page';

  @override
  String get tutLatePdfBody =>
      'Cliquez sur Bêta. Vous voyez ce qui reste ouvert. Appuyez ensuite sur Relevé en PDF, et regardez la page que reçoit votre client.';

  @override
  String get tutLatePdfHint =>
      'Elle est en français, la langue de Bêta, avec les jours de retard et votre compte bancaire. La première date est le jour où vous avez mis la facture dans TradoCraft.';

  @override
  String get tutLateMailTitle => 'Envoyez un rappel';

  @override
  String get tutLateMailBody =>
      'Appuyez sur Envoyer le relevé. L\'adresse de Bêta y est déjà. Appuyez sur Envoyer.';

  @override
  String get tutLateMailHint =>
      'Dans ce tutoriel, aucun e-mail ne part vraiment.';

  @override
  String get tutLatePaysTitle => 'Bêta paie une partie';

  @override
  String get tutLatePaysBody =>
      'Fermez la fenêtre. Quelques jours plus tard, 500 euros arrivent à votre banque. Appuyez sur le bouton pour recevoir l\'extrait.';

  @override
  String get tutLatePaysHint =>
      'Le bouton joue la banque. Normalement, vous appuyez sur Importer un extrait.';

  @override
  String get tutLatePaysAction => 'Recevoir le paiement';

  @override
  String get tutLateBookTitle => 'Vérifiez et confirmez';

  @override
  String get tutLateBookBody =>
      'Choisissez Banque et ouvrez l\'extrait du haut. Bêta a tapé le numéro de la facture, mais le montant est différent. TradoCraft fait donc une proposition et vous demande de la vérifier. C\'est juste ? Appuyez sur Confirmer.';

  @override
  String get tutLateBookHint =>
      'TradoCraft n\'est certain que si votre référence de paiement et le montant correspondent tous les deux.';

  @override
  String get tutLateAgainTitle => 'Que reste-t-il ?';

  @override
  String get tutLateAgainBody =>
      'Choisissez de nouveau Balance âgée, et regardez Bêta.';

  @override
  String get tutLateAgainHint =>
      'Tout ce que vous comptabilisez est aussitôt dans cette liste.';

  @override
  String get tutLateDoneTitle => 'Vous savez qui doit encore payer';

  @override
  String get tutLateDoneBody =>
      'Bêta doit encore 740 euros, et vous le savez sans chercher. De la première idée au dernier boulon, et jusqu\'au dernier euro : vous avez maintenant vu toute l\'entreprise au travail. Tout ce que vous avez créé ici reste en place, alors regardez autour de vous autant que vous voulez.';

  @override
  String get tutLateDoneHint =>
      'Envoyez aussi un relevé à Alpha. Il est en néerlandais, sans que vous le choisissiez.';

  @override
  String get cbAddLine => 'Ajouter une ligne';

  @override
  String get cbAddSchedule => 'Ajouter un barème';

  @override
  String get cbAddTier => 'Ajouter un palier';

  @override
  String get cbAnnualRebates => 'Remises annuelles';

  @override
  String get cbApproveRate => 'Approuver le taux';

  @override
  String get cbApprovedRate => 'Taux approuvé';

  @override
  String get cbAssignedSchedule => 'Barème attribué';

  @override
  String get cbConversionBlocked =>
      'Expédiée avant l’enregistrement des conversions d’unités : ne peut être facturée qu’après l’enregistrement de la quantité commandée en unité de stock.';

  @override
  String cbConversionIntro(
    String product,
    String ordered,
    String orderUnit,
    String shipped,
    String stockUnit,
  ) {
    return '$product : commandé $ordered $orderUnit, expédié $shipped $stockUnit. Saisissez la quantité commandée totale en $stockUnit, vérifiée dans un document source. Elle ne pourra plus être modifiée.';
  }

  @override
  String get cbConversionNote => 'Note : comment la conversion a été vérifiée';

  @override
  String get cbCredit => 'Note de crédit';

  @override
  String get cbCreditReason => 'Motif de la note de crédit';

  @override
  String get cbCurrency => 'Devise';

  @override
  String get cbCustomerInvoices => 'Factures clients';

  @override
  String get cbCutoff => 'Date de clôture';

  @override
  String get cbDate => 'Date du document';

  @override
  String get cbDescription => 'Description';

  @override
  String get cbDiscard => 'Supprimer le brouillon';

  @override
  String get cbDomestic => 'National';

  @override
  String get cbDraft => 'Brouillon';

  @override
  String get cbEligible => 'Compte dans le CA éligible';

  @override
  String get cbEligibleSales => 'Chiffre d’affaires éligible';

  @override
  String get cbEvidence => 'Référence du justificatif comptable';

  @override
  String get cbHidden => 'Masqué sur les factures';

  @override
  String get cbHighestTierWording => 'Texte du dernier palier';

  @override
  String get cbImportBalance => 'Importer un solde vérifié';

  @override
  String get cbIntraEu => 'Intracommunautaire';

  @override
  String get cbInvoice => 'Facture';

  @override
  String get cbInvoiceWording => 'Texte sur les factures';

  @override
  String get cbLegacyInvoice => 'Facture historique';

  @override
  String get cbNet => 'Hors TVA';

  @override
  String get cbNewCredit => 'Nouvelle note de crédit';

  @override
  String get cbNewInvoice => 'Nouvelle facture client';

  @override
  String get cbNextTierWording => 'Texte du prochain palier';

  @override
  String get cbNoDocuments => 'Aucune facture client ni note de crédit';

  @override
  String get cbNoSchedule => 'Aucun barème';

  @override
  String get cbOpeningBalances => 'Soldes d’ouverture vérifiés';

  @override
  String get cbOrderedStockQuantity => 'Quantité commandée en unité de stock';

  @override
  String get cbOriginal => 'Numéro de la facture d’origine';

  @override
  String get cbOutsideEu => 'Hors UE';

  @override
  String get cbPost => 'Comptabiliser le document';

  @override
  String get cbProductCode => 'Code produit';

  @override
  String get cbQuantity => 'Quantité';

  @override
  String get cbRate => 'Remise (%)';

  @override
  String get cbRateUnavailable => 'Taux acquis indisponible';

  @override
  String get cbRateYear => 'Année d’application';

  @override
  String get cbRecordConversion => 'Enregistrer la conversion vérifiée';

  @override
  String get cbRegisterLegacy => 'Enregistrer une facture historique';

  @override
  String get cbRemoveLine => 'Supprimer';

  @override
  String get cbReverseCharge => 'Autoliquidation nationale';

  @override
  String get cbReviewRate => 'Vérifier le taux acquis';

  @override
  String get cbSalesYear => 'Année de ventes';

  @override
  String get cbSave => 'Enregistrer';

  @override
  String get cbSaveDraft => 'Enregistrer le brouillon';

  @override
  String get cbScheduleName => 'Nom du barème';

  @override
  String get cbSchedules => 'Barèmes de remise';

  @override
  String get cbShippedDelivery => 'Livraison expédiée';

  @override
  String get cbShowProgress => 'Afficher la progression sur les factures';

  @override
  String get cbStockUnit => 'Unité de stock';

  @override
  String get cbThreshold => 'Seuil de CA éligible';

  @override
  String get cbTotal => 'Total';

  @override
  String get cbUnit => 'Unité';

  @override
  String get cbVatRate => 'Taux de TVA (%)';

  @override
  String get cbVatRegime => 'Régime de TVA';

  @override
  String get cbVatTotal => 'Montant de la TVA';

  @override
  String get cbVisible => 'Affiché sur les factures';

  @override
  String get cbWordingHelp =>
      'Utilisez ces variables dans le texte de la facture.';

  @override
  String get defaultMultiplier => 'Multiplicateur par défaut';

  @override
  String get defaultMultiplierHelp =>
      'Par rapport à la première zone (ex. 1.15 = +15 %)';

  @override
  String get defaultMultiplierInvalid =>
      'Le multiplicateur doit être un nombre positif';

  @override
  String get defaultRounding => 'Arrondi';

  @override
  String get roundingNone => 'Aucun';

  @override
  String get baseZone => 'Base';

  @override
  String get formula => 'Formule';

  @override
  String get enterAtLeastOnePrice => 'Saisissez au moins un prix';

  @override
  String get resetToFormula => 'Réinitialiser selon la formule';

  @override
  String get applyFormulas => 'Appliquer les formules';

  @override
  String get copyFromProduct => 'Copier depuis un produit...';

  @override
  String copiedFromProduct(String code) {
    return 'Copié depuis $code';
  }

  @override
  String get selectProductToCopy =>
      'Sélectionner un produit dont copier les propriétés';

  @override
  String get filterSelectAll => 'Tout sélectionner';

  @override
  String get listDeselectAll => 'Tout désélectionner';

  @override
  String get userPreferences => 'Préférences';

  @override
  String get shortcutsTab => 'Raccourcis';

  @override
  String get shortcutSelectAll => 'Tout sélectionner / désélectionner';

  @override
  String get shortcutResetDefaults => 'Tout réinitialiser';

  @override
  String get shortcutReset => 'Réinitialiser';

  @override
  String get shortcutPressKeys => 'Appuyez sur une combinaison de touches...';

  @override
  String shortcutConflict(String action, String keys) {
    return 'Conflit avec : $action ($keys)';
  }

  @override
  String get shortcutNeedsModifier =>
      'Utilisez Ctrl, Alt ou Cmd avec une touche';

  @override
  String get shortcutCustom => 'Personnalisé';

  @override
  String get tutConveyorsTitle => 'Convoyeurs & moteurs';

  @override
  String get tutConveyorsSummary =>
      'Créez des moteurs monophasés et triphasés, un variateur VFD et un convoyeur avec schéma SVG et nomenclature.';

  @override
  String get tutConveyorsOpenTitle => 'Produits';

  @override
  String get tutConveyorsOpenBody =>
      'Ouvrez la section Produits pour créer la gamme de convoyeurs et moteurs.';

  @override
  String get tutConveyorsMotor1pTitle => 'Moteur AC monophasé';

  @override
  String get tutConveyorsMotor1pBody =>
      'Créez le code MOT-1P-037, nom Single-Phase AC Motor, type Acheté.';

  @override
  String get tutConveyorsMotorTitle => 'Moteur AC triphasé';

  @override
  String get tutConveyorsMotorBody =>
      'Créez le code MOT-3P-055, nom 3-Phase AC Motor, type Acheté.';

  @override
  String get tutConveyorsMotorHint =>
      'Les codes produits n’ont pas besoin de préfixe ; gardez-les clairs et descriptifs.';

  @override
  String get tutConveyorsVfdTitle => 'Variateur de fréquence (VFD)';

  @override
  String get tutConveyorsVfdBody =>
      'Créez le code VFD-3P-055, nom Variable Frequency Drive, type Acheté.';

  @override
  String get tutConveyorsConveyorTitle => 'Ensemble convoyeur';

  @override
  String get tutConveyorsConveyorBody =>
      'Créez le code CONV-BELT-1M, nom Conveyor Belt Assembly, type Fabriqué.';

  @override
  String get tutConveyorsOpenConveyorTitle => 'Ouvrir le convoyeur';

  @override
  String get tutConveyorsOpenConveyorBody =>
      'Ouvrez CONV-BELT-1M pour voir son schéma SVG et sa nomenclature.';

  @override
  String get tutConveyorsSvgPreviewTitle => 'Aperçu SVG (avec ou sans moteur)';

  @override
  String get tutConveyorsSvgPreviewBody =>
      'Utilisez les boutons ci-dessous pour afficher le convoyeur avec ou sans moteur (1-phase ou 3-phases + VFD). Vous pouvez aussi importer des fichiers image/svg+xml dans Médias.';

  @override
  String get tutConveyorsBomTabTitle => 'Nomenclature';

  @override
  String get tutConveyorsBomTabBody =>
      'Ouvrez l’onglet Nomenclature de CONV-BELT-1M, puis cliquez sur Suivant.';

  @override
  String get tutConveyorsRevisionTitle => 'Créer une révision';

  @override
  String get tutConveyorsRevisionBody =>
      'Cliquez sur Nouvelle révision pour démarrer un brouillon.';

  @override
  String get tutConveyorsLinesTitle => 'Ajouter moteur et VFD';

  @override
  String get tutConveyorsLinesBody =>
      'Ajoutez MOT-3P-055 et VFD-3P-055 au brouillon et enregistrez.';

  @override
  String get tutConveyorsLinesHint =>
      'Recherchez MOT-3P-055 et VFD-3P-055 dans la liste des composants.';

  @override
  String get tutConveyorsActivateTitle => 'Activer la nomenclature';

  @override
  String get tutConveyorsActivateBody =>
      'Cliquez sur Activer pour rendre la nomenclature utilisable en production.';

  @override
  String get tutConveyorsDoneTitle => 'Convoyeur prêt';

  @override
  String get tutConveyorsDoneBody =>
      'Vous avez créé le convoyeur, les moteurs, le VFD, l’aperçu SVG et la nomenclature active.';

  @override
  String get tutPlcTitle => 'Automates PLC, licences parallèles & réseau';

  @override
  String get tutPlcSummary =>
      'Modélisez les PLC standard (10 sorties), les licences (30/50/100), l’extension RS-485 et le contrôleur maître.';

  @override
  String get tutPlcOpenTitle => 'Ouvrir Produits';

  @override
  String get tutPlcOpenBody =>
      'Ouvrez Produits pour ajouter la famille PLC et ses licences parallèles.';

  @override
  String get tutPlcBaseTitle => 'PLC standard (10 sorties)';

  @override
  String get tutPlcBaseBody =>
      'Créez le code PLC-BASE, nom Standard PLC (10 Outputs), type Acheté.';

  @override
  String get tutPlcBaseHint =>
      'Le PLC standard dispose de 10 sorties ; les licences parallèles débloquent 30, 50 ou 100 sorties.';

  @override
  String get tutPlcLic30Title => 'Licence parallèle 30 sorties';

  @override
  String get tutPlcLic30Body =>
      'Créez le code PLC-LIC-30, nom PLC 30-Output Parallel License, type Service.';

  @override
  String get tutPlcLic50Title => 'Licence parallèle 50 sorties';

  @override
  String get tutPlcLic50Body =>
      'Créez le code PLC-LIC-50, nom PLC 50-Output Parallel License, type Service.';

  @override
  String get tutPlcLic100Title => 'Licence parallèle 100 sorties';

  @override
  String get tutPlcLic100Body =>
      'Créez le code PLC-LIC-100, nom PLC 100-Output Parallel License, type Service.';

  @override
  String get tutPlcExpansionTitle => 'Module d’extension RS-485';

  @override
  String get tutPlcExpansionBody =>
      'Créez le code PLC-EXP-RS485, nom RS-485 I/O Expansion Module, type Acheté.';

  @override
  String get tutPlcMasterTitle => 'Contrôleur réseau maître';

  @override
  String get tutPlcMasterBody =>
      'Créez le code PLC-MASTER, nom Master Network Controller, type Acheté.';

  @override
  String get tutPlcDoneTitle => 'Catalogue PLC & licences prêt';

  @override
  String get tutPlcDoneBody =>
      'Le configurateur PLC-CONVEYOR-LINE vérifie les sorties requises par rapport à la licence 10/30/50/100.';

  @override
  String get tutDisplaysTitle => 'Afficheurs RS-485 & bus I2C';

  @override
  String get tutDisplaysSummary =>
      'Ajoutez des afficheurs sur bus RS-485 avec lecteur de badge et capteur de température I2C.';

  @override
  String get tutDisplaysOpenTitle => 'Ouvrir Produits';

  @override
  String get tutDisplaysOpenBody =>
      'Ouvrez Produits pour ajouter l’afficheur RS-485 et les modules I2C.';

  @override
  String get tutDisplaysDisplayTitle => 'Afficheur opérateur RS-485';

  @override
  String get tutDisplaysDisplayBody =>
      'Créez le code DISP-RS485, nom RS-485 Operator Display, type Acheté.';

  @override
  String get tutDisplaysDisplayHint =>
      'DISP-RS485 se connecte en RS-485 et expose un bus I2C pour les périphériques locaux.';

  @override
  String get tutDisplaysSwipeTitle => 'Lecteur de badge I2C';

  @override
  String get tutDisplaysSwipeBody =>
      'Créez le code MOD-I2C-SWIPE, nom I2C Swipe Card Reader, type Acheté.';

  @override
  String get tutDisplaysTempTitle => 'Capteur de température I2C';

  @override
  String get tutDisplaysTempBody =>
      'Créez le code SENS-I2C-TEMP, nom I2C Temperature Sensor, type Acheté.';

  @override
  String get tutDisplaysDoneTitle => 'Afficheurs & bus I2C prêts';

  @override
  String get tutDisplaysDoneBody =>
      'Les opérateurs peuvent s’authentifier par badge et mesurer la température via le bus I2C.';

  @override
  String get tutSensorsTitle => 'Capteurs & dispositifs PowerFET';

  @override
  String get tutSensorsSummary =>
      'Ajoutez les capteurs IR, les capteurs 4-20 mA et les solénoïdes pilotés par PowerFET.';

  @override
  String get tutSensorsOpenTitle => 'Ouvrir Produits';

  @override
  String get tutSensorsOpenBody =>
      'Ouvrez Produits pour ajouter les capteurs et actionneurs PowerFET.';

  @override
  String get tutSensorsIrTitle => 'Capteur photoélectrique IR';

  @override
  String get tutSensorsIrBody =>
      'Créez le code SENS-IR-24V, nom IR Photoelectric Sensor, type Acheté.';

  @override
  String get tutSensorsIrHint =>
      'Détecte les produits sur le convoyeur via une entrée numérique du PLC.';

  @override
  String get tutSensorsAnalogTitle => 'Capteur analogique 4-20 mA';

  @override
  String get tutSensorsAnalogBody =>
      'Créez le code SENS-420MA, nom 4-20 mA Analog Sensor, type Acheté.';

  @override
  String get tutSensorsPusherTitle => 'Poussoir solénoïde PowerFET';

  @override
  String get tutSensorsPusherBody =>
      'Créez le code SOL-PUSH, nom PowerFET Solenoid Pusher, type Acheté.';

  @override
  String get tutSensorsLabelerTitle => 'Applicateur d’étiquettes PowerFET';

  @override
  String get tutSensorsLabelerBody =>
      'Créez le code SOL-LABEL, nom PowerFET Label Stamper, type Acheté.';

  @override
  String get tutSensorsDoneTitle => 'Capteurs & actionneurs prêts';

  @override
  String get tutSensorsDoneBody =>
      'Votre catalogue couvre désormais convoyeurs, moteurs, PLC, bus, capteurs et dispositifs PowerFET.';

  @override
  String get tutAttributesAnalog420Title =>
      'Définir les entrées analogiques 4-20 mA';

  @override
  String get tutAttributesAnalog420Body =>
      'Créez une propriété Nombre avec clé analog_4_20ma_inputs, libellé 4-20 mA analog inputs, portée Produit.';

  @override
  String get tutAttributesRs485PortsTitle => 'Définir les ports RS-485';

  @override
  String get tutAttributesRs485PortsBody =>
      'Créez une propriété Nombre avec clé rs485_ports, libellé RS-485 ports, portée Produit.';

  @override
  String get tutAttributesI2cBusTitle => 'Définir le bus I2C';

  @override
  String get tutAttributesI2cBusBody =>
      'Créez une propriété Oui/Non avec clé i2c_bus, libellé I2C peripheral bus, portée Produit.';

  @override
  String get tutAttributesLicensedOutputsTitle =>
      'Définir le palier de sorties sous licence';

  @override
  String get tutAttributesLicensedOutputsBody =>
      'Créez une propriété Nombre avec clé licensed_outputs_tier, libellé Licensed outputs tier, portée Produit.';

  @override
  String get tutConveyorsSvgWithMotor => 'Avec moteur';

  @override
  String get tutConveyorsSvgThreePhase => 'Triphasé + VFD';

  @override
  String get tutConveyorsSvgOnePhase => 'Monophasé';

  @override
  String get tutConveyorsSvgWithoutMotor => 'sans moteur';

  @override
  String get quotationLineLayoutTitle => 'Affichage des lignes de devis';

  @override
  String get quotationSingleLineLabel => 'Une seule ligne par article';

  @override
  String get quotationSingleLineHelp =>
      'Afficher chaque article sur une ligne compacte avec les remarques dans une fenêtre ; désactiver pour afficher les remarques sur une deuxième ligne.';

  @override
  String get quotationSettingsSaved =>
      'Paramètres de l\'entreprise enregistrés';

  @override
  String get remarks => 'Remarques';

  @override
  String get autosaveTitle => 'Enregistrement automatique des brouillons';

  @override
  String get autosaveOff => 'Désactivé';

  @override
  String autosaveMinutes(int minutes) {
    return '$minutes min';
  }

  @override
  String autosaveDefault(int minutes) {
    return 'Par défaut ($minutes min)';
  }

  @override
  String get autosaveDefaultOff => 'Par défaut (Désactivé)';

  @override
  String get autosaveUserHelp =>
      'Remplacer la fréquence d\'enregistrement automatique des brouillons.';

  @override
  String get autosaveAdminHelp =>
      'Intervalle par défaut pour l\'enregistrement automatique des brouillons (les utilisateurs peuvent le remplacer dans leurs préférences).';

  @override
  String get listGroupBy => 'Grouper par';

  @override
  String get listGroupNone => 'Aucun';

  @override
  String listGroupChip(String group) {
    return 'Groupe : $group';
  }

  @override
  String listRemoveGrouping(String group) {
    return 'Supprimer le regroupement $group';
  }

  @override
  String listGroupExpanded(String label, int count) {
    return '$label, $count lignes, développé';
  }

  @override
  String listGroupCollapsed(String label, int count) {
    return '$label, $count lignes, réduit';
  }

  @override
  String get adminLanguagesTitle => 'Langues du contenu';

  @override
  String get adminLanguagesHelp =>
      'Les langues dans lesquelles votre entreprise rédige et imprime : textes produits, listes de prix, base de connaissances, réponses, e-mails et documents. Les sélecteurs de langue proposent ces langues dans cet ordre.';

  @override
  String get adminLanguagesDefault => 'Par défaut';

  @override
  String get adminLanguagesMakeDefault => 'Définir par défaut';

  @override
  String get adminLanguagesRemove => 'Retirer la langue';

  @override
  String get adminLanguagesAdd => 'Ajouter une langue';

  @override
  String get adminLanguagesSearch => 'Rechercher par nom ou code';

  @override
  String get adminLanguagesSaved => 'Langues enregistrées';

  @override
  String get adminTranslations => 'Traductions';

  @override
  String get translationsTitle => 'Traductions';

  @override
  String get translationsHelp =>
      'Ajoutez une langue d\'interface ou corrigez des textes sans nouvelle version : exportez le modèle anglais, traduisez-le et importez le fichier. Les textes manquants s\'affichent en anglais.';

  @override
  String get translationsDomainApp => 'Interface';

  @override
  String get translationsDomainDocuments => 'Documents';

  @override
  String get translationsDomainMail => 'E-mails système';

  @override
  String get translationsExportTemplate => 'Exporter le modèle anglais';

  @override
  String get translationsImport => 'Importer un fichier';

  @override
  String get translationsExport => 'Exporter';

  @override
  String get translationsDelete => 'Supprimer les textes de l\'entreprise';

  @override
  String get translationsShipped => 'Inclus';

  @override
  String translationsCompanyTexts(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count textes de l\'entreprise',
      one: '1 texte de l\'entreprise',
      zero: 'aucun texte de l\'entreprise',
    );
    return '$_temp0';
  }

  @override
  String get translationsSaved => 'Traductions enregistrées';

  @override
  String get translationsDeleted => 'Textes de l\'entreprise supprimés';

  @override
  String get translationsExported => 'Fichier exporté';

  @override
  String get translationsBadFile =>
      'Le fichier n\'est pas un fichier ARB ou JSON contenant des textes.';

  @override
  String translationsBadKeys(String keys) {
    return 'Clés inconnues ou messages invalides : $keys';
  }

  @override
  String get translationsMissingOnly => 'Manquants seulement';

  @override
  String get adminServiceAccounts => 'Comptes de service';

  @override
  String get saHelp =>
      'Un compte de service est un accès pour un outil externe, pas pour une personne. Donnez-lui des rôles et une clé d\'accès ; l\'outil envoie la clé avec chaque requête. Quels que soient ses rôles, un compte de service ne peut pas gérer les utilisateurs, les clés d\'accès ou la connexion.';

  @override
  String get saNew => 'Nouveau compte de service';

  @override
  String get saEdit => 'Modifier le compte de service';

  @override
  String get saNone => 'Aucun compte de service pour l\'instant.';

  @override
  String get saRolesHelp => 'Ne donnez que les rôles dont l\'outil a besoin.';

  @override
  String get saActiveHelp =>
      'Un compte désactivé ne peut pas se connecter ; ses clés d\'accès sont conservées.';

  @override
  String get saNewKey => 'Nouvelle clé d\'accès';

  @override
  String get saKeyLabel => 'À quoi sert-elle ?';

  @override
  String get saKeyDays => 'Valable pendant (jours, 1 à 366)';

  @override
  String get saKeyCreate => 'Créer la clé d\'accès';

  @override
  String get saKeyShownOnce =>
      'Copiez la clé d\'accès maintenant et conservez-la dans le coffre de secrets de l\'outil. Elle n\'est affichée que cette fois.';

  @override
  String get saCopy => 'Copier';

  @override
  String get saCopied => 'Copié';

  @override
  String get saRevoke => 'Révoquer';

  @override
  String get saRevokeConfirm =>
      'Révoquer cette clé d\'accès ? L\'outil qui l\'utilise ne pourra plus se connecter.';

  @override
  String get saNoKeys =>
      'Aucune clé d\'accès : ce compte ne peut pas encore se connecter.';

  @override
  String saKeyExpires(String date) {
    return 'expire le $date';
  }

  @override
  String saKeyExpired(String date) {
    return 'expirée le $date';
  }

  @override
  String saKeyRevoked(String date) {
    return 'révoquée le $date';
  }

  @override
  String saKeyLastUsed(String date) {
    return 'dernière utilisation le $date';
  }

  @override
  String get saKeyNeverUsed => 'jamais utilisée';

  @override
  String get adminPacks => 'Packs';

  @override
  String get packHelp =>
      'Un pack est un fichier de votre intégrateur contenant des familles de produits, des zones de prix et leurs majorations, des types d\'existant, des attributs, des règles de correspondance, des correspondances d\'import, des configurateurs et des modèles de documents. Choisissez le fichier pour voir ce que ferait le chargement ; rien n\'est enregistré avant le chargement. Le chargement crée ce qui manque et met à jour ce qui diffère. Ce qui n\'est pas dans le pack est conservé, à une exception près : pour chaque zone de prix que le pack mentionne dans les majorations, ses majorations sont remplacées, donc les majorations que le pack n\'indique pas pour cette zone sont supprimées. Le chargement des majorations ne change aucun prix. Recharger le même pack ne change rien.';

  @override
  String get packChoose => 'Choisir le fichier du pack';

  @override
  String get packChooseOther => 'Choisir un autre fichier de pack';

  @override
  String get packNotJson => 'Ce fichier n\'est pas un document JSON.';

  @override
  String get packNotObject =>
      'Ce fichier n\'est pas un pack : il doit contenir un objet JSON.';

  @override
  String get packTooLarge =>
      'Le fichier est trop volumineux : un pack peut faire jusqu\'à 50 Mio.';

  @override
  String packSubtitle(String code, String version, String file) {
    return '$code · version $version · $file';
  }

  @override
  String get packCanLoad =>
      'Le pack peut être chargé. Rien n\'est encore enregistré.';

  @override
  String get packInPlace =>
      'Tout ce que contient ce pack est déjà en place. Le charger ne change rien.';

  @override
  String get packHasProblems =>
      'Le pack présente des problèmes et ne peut pas être chargé. Rien n\'a été enregistré.';

  @override
  String get packWasLoaded => 'Le pack a été chargé.';

  @override
  String packCounts(int created, int updated, int unchanged, int errors) {
    return 'Nouveaux : $created · Modifiés : $updated · Inchangés : $unchanged · Problèmes : $errors';
  }

  @override
  String packUnchangedHidden(int count) {
    return 'Les éléments inchangés ne sont pas affichés ($count).';
  }

  @override
  String get packLoad => 'Charger le pack';

  @override
  String get packKindFamily => 'Famille de produits';

  @override
  String get packKindAttribute => 'Attribut';

  @override
  String get packKindMapping => 'Correspondance d\'import';

  @override
  String get packKindConfigurator => 'Configurateur';

  @override
  String get packOutcomeCreated => 'Nouveau';

  @override
  String get packOutcomeUpdated => 'Modifié';

  @override
  String get packOutcomeUnchanged => 'Inchangé';

  @override
  String get packOutcomeError => 'Problème';

  @override
  String get packLoadedTitle => 'Packs chargés';

  @override
  String get packNoneLoaded => 'Aucun pack n\'a encore été chargé.';

  @override
  String packLoadedLine(String code, String version, String date) {
    return '$code · version $version · chargé le $date';
  }

  @override
  String packLastLoad(int created, int updated, int unchanged) {
    return 'Dernier chargement : $created nouveaux, $updated modifiés, $unchanged inchangés';
  }

  @override
  String get packExportTitle => 'Exporter comme pack';

  @override
  String get packExportHelp =>
      'Écrit la configuration de cette société dans un fichier de pack : toutes les familles de produits, les zones de prix avec leurs majorations, les types d\'existant, les attributs, les règles de correspondance et les correspondances d\'import enregistrées, la révision active de chaque configurateur utilisé, ainsi que les modèles de documents propres à la société. Conservez le fichier dans un dépôt ou chargez-le dans une autre installation. Le recharger ici ne change rien, sauf si un configurateur du fichier a un brouillon : le chargement est alors refusé, pour ne pas écraser le brouillon.';

  @override
  String get packExportCode => 'Code (minuscules, chiffres, . _ -)';

  @override
  String get packExportName => 'Nom (vide : le code)';

  @override
  String get packExportVersion => 'Version (vide : la date du jour)';

  @override
  String get packExport => 'Exporter';

  @override
  String packExportSaved(String file) {
    return 'Enregistré sous $file';
  }

  @override
  String get packKindZone => 'Zone de prix';

  @override
  String get packKindBaselineType => 'Type d\'existant';

  @override
  String get packKindMatchRule => 'Règle de correspondance';

  @override
  String get packKindZoneMarkups => 'Majorations de la zone de prix';

  @override
  String get packKindDocumentTemplate => 'Modèle de document';

  @override
  String get adminTemplates => 'Modèles de documents';

  @override
  String get tplHelp =>
      'Les documents sont mis en page par des modèles écrits en Typst. Cette société peut avoir son propre modèle pour chaque document ; les autres sont créés avec le modèle fourni avec TradoCraft. Un modèle n\'est pas vérifié à l\'enregistrement. L\'aperçu crée un PDF du contenu de l\'éditeur avec des données d\'exemple, avant tout enregistrement. Un vrai document peut contenir des données absentes de l\'exemple : créez-en un aussi après l\'enregistrement. En cas d\'échec, corrigez le modèle ou revenez au modèle fourni.';

  @override
  String get tplShipped => 'Modèle fourni';

  @override
  String get tplOwn => 'Modèle propre';

  @override
  String tplOwnChanged(String date) {
    return 'Modèle propre, modifié le $date';
  }

  @override
  String get tplEdit => 'Modifier';

  @override
  String get tplIsOwn => 'Ceci est le modèle propre à la société.';

  @override
  String get tplIsOwnDirty =>
      'Le modèle propre à la société, avec des modifications non enregistrées.';

  @override
  String get tplIsShipped =>
      'Ceci est le modèle fourni. Modifiez-le et enregistrez pour donner à la société le sien.';

  @override
  String get tplIsShippedDirty =>
      'Le modèle fourni, avec des modifications non enregistrées.';

  @override
  String get tplSource => 'Source Typst';

  @override
  String get tplSave => 'Enregistrer comme modèle de la société';

  @override
  String get tplSaved =>
      'Enregistré. Le prochain document de ce type est créé avec ce modèle : créez-en un pour le vérifier.';

  @override
  String get tplChooseFile => 'Reprendre depuis un fichier (.typ)';

  @override
  String get tplDownload => 'Télécharger';

  @override
  String get tplUndo => 'Annuler les modifications';

  @override
  String get tplReset => 'Utiliser de nouveau le modèle fourni';

  @override
  String get tplResetBody =>
      'Le modèle propre à la société est supprimé et ne peut pas être récupéré d\'ici. Si vous pouvez encore en avoir besoin, téléchargez-le d\'abord. Le téléchargement prend le texte de l\'éditeur : pour conserver le modèle enregistré, annulez vos modifications avant de télécharger, ce qui les abandonne.';

  @override
  String get tplResetConfirm => 'Supprimer le modèle propre';

  @override
  String get tplResetDone => 'Le modèle fourni est de nouveau utilisé.';

  @override
  String get tplDiscardTitle => 'Abandonner les modifications ?';

  @override
  String tplDiscardBody(String document) {
    return 'Vos modifications du modèle de $document ne sont pas enregistrées.';
  }

  @override
  String get tplDiscard => 'Abandonner les modifications';

  @override
  String get tplKeep => 'Continuer la modification';

  @override
  String get tplEmpty => 'Le modèle est vide.';

  @override
  String get tplTooLarge =>
      'Le modèle est trop volumineux : il peut faire jusqu\'à 256 Kio.';

  @override
  String get tplNotText =>
      'Ce fichier n\'est pas du texte brut (UTF-8), ce n\'est donc pas un modèle Typst.';

  @override
  String get tplDocCustomerInvoice => 'Facture client et note de crédit';

  @override
  String get tplDocDeliveryNote => 'Bon de livraison';

  @override
  String get tplDocOrderConfirmation => 'Confirmation de commande';

  @override
  String get tplDocPriceList => 'Liste de prix';

  @override
  String get tplDocProductionOrder => 'Ordre de fabrication';

  @override
  String get tplDocQuotation => 'Devis';

  @override
  String get tplDocReport => 'Rapport';

  @override
  String get tplDocServiceReport => 'Rapport d\'intervention';

  @override
  String get tplPreviewSaved =>
      'Aperçu enregistré : un PDF avec des données d\'exemple. Rien n\'a été enregistré.';

  @override
  String get loginErrInsecure =>
      'Un jeton d\'accès n\'est pas envoyé par une connexion non chiffrée vers un autre ordinateur. Utilisez une adresse https:// (http simple n\'est autorisé que pour localhost).';

  @override
  String get portalSignOutNotForgotten =>
      'Vous êtes déconnecté, mais cet appareil n\'a pas pu oublier la connexion. Elle peut revenir après un redémarrage ; effacez les données du site dans ce navigateur pour en être sûr.';

  @override
  String get portalSessionEnded =>
      'Votre session a pris fin : vous êtes déconnecté après une heure sans activité, et au plus tard après un jour. Demandez un nouveau lien de connexion pour continuer.';

  @override
  String get portalSignOutEverywhere => 'Se déconnecter partout';

  @override
  String get portalSignOutEverywhereHelp =>
      'Connecté sur un appareil que vous n\'utilisez plus ? Cela vous déconnecte sur chaque appareil et navigateur, y compris celui-ci.';

  @override
  String get signOutNotForgotten =>
      'Vous êtes déconnecté, mais cet appareil n\'a pas pu oublier la connexion. Elle peut revenir au prochain démarrage de l\'application.';

  @override
  String get signOutEverywhere => 'Se déconnecter partout';

  @override
  String get signOutEverywhereBody =>
      'Se déconnecter sur chaque appareil et navigateur où vous êtes connecté maintenant, celui-ci compris ? Pour continuer à travailler quelque part, reconnectez-vous là-bas.';

  @override
  String signOutEverywhereFailed(String error) {
    return 'Impossible de confirmer la déconnexion partout : $error';
  }

  @override
  String get baselineItemChangedElsewhere =>
      'Quelqu\'un d\'autre a modifié cet élément entre-temps. Fermez cette fenêtre pour voir sa modification, puis refaites la vôtre.';

  @override
  String get plGenCancelled => 'non enregistré (annulé)';

  @override
  String cbSavedNotRefreshed(String error) {
    return 'Enregistré. La liste n\'a pas pu être actualisée : $error';
  }

  @override
  String get rsDayOfMonthInvalid => 'Saisissez un jour du mois de 1 à 28.';

  @override
  String get adminCustomFields => 'Champs supplémentaires';

  @override
  String get cfEntityCustomer => 'Clients';

  @override
  String get cfEntityContact => 'Contacts';

  @override
  String get cfEntitySupplier => 'Fournisseurs';

  @override
  String get cfEntityProduct => 'Produits';

  @override
  String get cfEntityLabel => 'Champs de';

  @override
  String get cfKindText => 'Texte';

  @override
  String get cfKindNumber => 'Nombre';

  @override
  String get cfKindBoolean => 'Oui/Non';

  @override
  String get cfKindDate => 'Date';

  @override
  String get cfKindChoice => 'Choix';

  @override
  String get cfNew => 'Nouveau champ';

  @override
  String get cfEdit => 'Modifier le champ supplémentaire';

  @override
  String get cfEmpty => 'Aucun champ supplémentaire défini pour le moment.';

  @override
  String get cfKey => 'Clé';

  @override
  String get cfKeyInvalid =>
      'La clé se compose de minuscules, de chiffres et de tirets bas, commence par une lettre et compte au plus 64 caractères.';

  @override
  String cfLabelIn(String language) {
    return 'Libellé ($language)';
  }

  @override
  String get cfLabelRequired =>
      'Donnez au champ un libellé dans au moins une langue.';

  @override
  String get cfOptionsNeeded => 'Un choix demande entre 1 et 200 options.';

  @override
  String get cfOptionValueBlank => 'Chaque option a besoin d\'une valeur.';

  @override
  String get cfOptionDuplicate =>
      'Les valeurs des options doivent être uniques.';

  @override
  String get cfOptionsTooMany => 'Un choix peut avoir au plus 200 options.';

  @override
  String cfDeleteConfirm(String key) {
    return 'Supprimer le champ supplémentaire « $key » ? Si des enregistrements ont déjà une valeur, désactivez-le plutôt (décochez Actif).';
  }

  @override
  String get cfDeleted => 'Champ supplémentaire supprimé.';

  @override
  String cfLoadFailed(String error) {
    return 'Les champs supplémentaires n\'ont pas pu être chargés : $error';
  }

  @override
  String get cfSection => 'Champs supplémentaires';

  @override
  String cfSectionFor(String name) {
    return 'Champs supplémentaires · $name';
  }

  @override
  String get cfLoading => 'Chargement des champs supplémentaires...';

  @override
  String get cfSave => 'Enregistrer les champs supplémentaires';

  @override
  String get cfSaved => 'Champs supplémentaires enregistrés.';

  @override
  String get cfChanged =>
      'Ces champs ont été modifiés par quelqu\'un d\'autre. Les dernières valeurs sont affichées ; refaites votre modification.';

  @override
  String get cfFix => 'Corrigez les champs signalés et enregistrez à nouveau.';

  @override
  String get cfErrNumber => 'Saisissez un nombre, par exemple 12,5.';

  @override
  String get cfErrText => 'Utilisez au plus 2000 caractères.';

  @override
  String get cfErrDate => 'Saisissez une date au format AAAA-MM-JJ.';

  @override
  String get cfUnset => 'Non défini';

  @override
  String get cfYes => 'Oui';

  @override
  String get cfNo => 'Non';

  @override
  String cfInactiveLabel(String label) {
    return '$label (inactif)';
  }

  @override
  String get cfPickDate => 'Choisir une date';

  @override
  String get cfClear => 'Effacer';

  @override
  String get cfReload => 'Recharger';

  @override
  String get cfUnsavedTitle => 'Champs supplémentaires non enregistrés';

  @override
  String get cfUnsavedBody =>
      'Les champs supplémentaires contiennent des modifications non enregistrées. Revenez en arrière pour les enregistrer avec \"Enregistrer les champs supplémentaires\", ou abandonnez-les.';

  @override
  String get cfGoBack => 'Revenir';

  @override
  String get cfDiscard => 'Abandonner';

  @override
  String impCustomMissing(String fields) {
    return 'Le mappage enregistré utilise des champs supplémentaires qui n\'existent plus ou sont inactifs : $fields. Ces colonnes associées sont ignorées et les valeurs fixes de ces champs sont exclues de l\'import.';
  }

  @override
  String impCustomUnknown(String fields) {
    return 'Champ supplémentaire inconnu : $fields. Choisissez un autre champ ou Ignorer.';
  }

  @override
  String impCustomLoadFailed(String error) {
    return 'Les champs supplémentaires n\'ont pas pu être chargés et ne peuvent donc pas être associés : $error';
  }

  @override
  String get custMobile => 'Mobile';

  @override
  String get custFax => 'Fax';

  @override
  String get custWebsite => 'Site web';

  @override
  String get custDeliveryAddress => 'Adresse de livraison';

  @override
  String get custDeliverySame => 'Identique à l\'adresse principale';

  @override
  String get custDeliveryCountryRequired =>
      'Un pays de livraison est requis lorsqu\'une adresse de livraison est renseignée.';

  @override
  String get custBlocked => 'Bloqué';

  @override
  String get custNotBlocked => 'Non bloqué';

  @override
  String get custBlockedReason => 'Motif du blocage';

  @override
  String get custBlockedHelp =>
      'Aucune nouvelle offre ni commande. Les documents existants restent accessibles.';

  @override
  String custMaxChars(int max) {
    return '$max caractères au maximum';
  }

  @override
  String get impChangeValues => 'Modifier les valeurs';

  @override
  String impChangeTranslate(int count) {
    return 'Traduire ($count)';
  }

  @override
  String impChangeDate(String pattern) {
    return 'Date $pattern';
  }

  @override
  String impChangeLookup(String entity) {
    return 'Rechercher $entity';
  }

  @override
  String impChangeTitle(String column) {
    return 'Modifier les valeurs de $column';
  }

  @override
  String get impChangeKind => 'Que faire des valeurs';

  @override
  String get impChangeNone => 'Laisser les valeurs telles quelles';

  @override
  String get impChangeKindTranslate => 'Traduire des valeurs';

  @override
  String get impChangeKindDate => 'Format de date';

  @override
  String get impChangeKindLookup => 'Rechercher un autre enregistrement';

  @override
  String get impChangeSuggestDate =>
      'Ce champ est une date : un format de date est proposé.';

  @override
  String get impTrFrom => 'Dans le fichier';

  @override
  String get impTrTo => 'Devient';

  @override
  String get impTrAdd => 'Ajouter une valeur';

  @override
  String impTrRemove(int n) {
    return 'Supprimer la ligne $n';
  }

  @override
  String get impTrLoad => 'Charger les valeurs du fichier';

  @override
  String impTrLoaded(int count) {
    return '$count valeurs du fichier ajoutées.';
  }

  @override
  String get impTrTruncated =>
      'Le fichier a plus de 500 valeurs différentes : seules les 500 premières ont été chargées.';

  @override
  String impTrRowCount(int count) {
    return '$count lignes';
  }

  @override
  String get impTrCompareHelp =>
      'Les valeurs sont comparées sans espaces autour et sans tenir compte de la casse. Laissez la première case vide pour donner une valeur par défaut aux cellules vides.';

  @override
  String get impTrOtherwise => 'Autres valeurs';

  @override
  String get impTrKeep => 'Garder tels quels';

  @override
  String get impTrMakeEmpty => 'Vider';

  @override
  String get impTrReportError => 'Signaler une erreur';

  @override
  String get impTrOtherwiseHelp =>
      'Ce choix concerne les valeurs non vides absentes de la liste. Une cellule vide garde sa valeur vide sauf si une valeur par défaut est définie.';

  @override
  String get impTrNoEntries => 'Ajoutez au moins une valeur.';

  @override
  String impTrTooMany(int max) {
    return 'Au plus $max valeurs.';
  }

  @override
  String impTrFromLong(int max) {
    return 'Au plus $max caractères.';
  }

  @override
  String impTrToLong(int max) {
    return 'Au plus $max caractères.';
  }

  @override
  String get impTrDuplicate =>
      'Cette valeur figure deux fois dans la liste (espaces et casse ignorés).';

  @override
  String get impDateHelp =>
      'Choisissez comment le fichier écrit les dates, par exemple 31/01/2026 est DD/MM/YYYY. Les cellules deviennent YYYY-MM-DD. Les cellules de date d\'un tableur n\'ont pas besoin de format.';

  @override
  String get impDatePattern => 'Modèle de date';

  @override
  String get impDateOther => 'Autre modèle';

  @override
  String get impDateCustom => 'Votre modèle';

  @override
  String get impDateCustomHelp =>
      'Utilisez YYYY ou YY, MM ou M, DD ou D, et des séparateurs.';

  @override
  String get impDateTime => 'Les valeurs peuvent contenir une heure';

  @override
  String get impDateTimeHelp =>
      'La conversion vérifie puis ignore l’heure du texte. Les cellules de type date et heure conservent leur heure.';

  @override
  String get impDatePreview => 'Aperçu';

  @override
  String get impDateNotRecognised => 'non reconnu';

  @override
  String get impDateNoSamples => 'Aucune valeur d\'exemple à afficher.';

  @override
  String get impDateErrEmpty => 'Saisissez un modèle de date.';

  @override
  String impDateErrTooLong(int max) {
    return 'Au plus $max caractères.';
  }

  @override
  String impDateErrToken(String token) {
    return 'Élément inconnu « $token » dans le modèle.';
  }

  @override
  String get impDateErrParts =>
      'Un modèle doit contenir une année (YYYY ou YY), un mois (MM ou M) et un jour (DD ou D), une fois chacun.';

  @override
  String get impDateErrAdjacent =>
      'M et D doivent être séparés du nombre suivant par un séparateur, par exemple D/M/YYYY.';

  @override
  String get impLkHelp =>
      'Les cellules contiennent l\'identifiant qu\'un autre système a donné à un enregistrement. Elles deviennent la clé de cet enregistrement. Importez d\'abord ces enregistrements, avec leurs identifiants externes et la même source ; il faut aussi le droit de les lire.';

  @override
  String get impLkEntity => 'Rechercher dans';

  @override
  String get impLkSource => 'Source';

  @override
  String get impLkSourceHelp =>
      'Le libellé de l\'autre système, tel que donné lors de l\'import de ces enregistrements.';

  @override
  String get impLkNoEntities =>
      'Aucune entité que vous pouvez lire ne garde de références externes.';

  @override
  String get impLkNoSources =>
      'Aucun enregistrement de ce type n\'a encore été importé avec un identifiant externe. Importez-les d\'abord, avec leur identifiant externe et une source.';

  @override
  String impLkSourcesInUse(String sources) {
    return 'Utilisées : $sources';
  }

  @override
  String impLkNamesLong(int max) {
    return 'La source fait au plus $max caractères.';
  }

  @override
  String get impSkipRaw =>
      'Les conditions regardent les valeurs telles qu\'elles sont dans le fichier, avant tout changement de valeurs.';

  @override
  String get impProfExport => 'Exporter un profil…';

  @override
  String get impProfImport => 'Importer un profil…';

  @override
  String get impProfExportTitle => 'Exporter un profil d\'importation';

  @override
  String get impProfExportHelp =>
      'Un profil est un seul fichier avec les correspondances enregistrées que vous choisissez (colonnes, modifications de valeurs, valeurs fixes, conditions et règles) et les champs supplémentaires qu\'elles utilisent. Il ne contient aucun enregistrement importé ni aucune information sur la société, mais les valeurs fixes, les conditions et les valeurs traduites sont copiées telles quelles : vérifiez-les avant de partager le fichier.';

  @override
  String get impProfName => 'Nom du profil';

  @override
  String get impProfChoose =>
      'Correspondances enregistrées à mettre dans le profil';

  @override
  String get impProfNoMappings =>
      'Il n\'y a pas encore de correspondance enregistrée. Enregistrez d\'abord une correspondance à l\'étape Colonnes.';

  @override
  String impProfTooMany(int max) {
    return 'Un profil contient au plus $max correspondances.';
  }

  @override
  String get impProfExportAction => 'Exporter';

  @override
  String get impProfSaved => 'Profil enregistré.';

  @override
  String get impProfWarnings => 'Bon à savoir :';

  @override
  String get impProfImportTitle => 'Importer un profil d\'importation';

  @override
  String get impProfImportHelp =>
      'Choisissez un fichier de profil pour voir ce que son importation ferait. Rien n\'est enregistré tant que vous n\'avez pas choisi Importer. Les champs supplémentaires manquants sont créés ; les champs et correspondances existants ne sont jamais modifiés sans votre accord.';

  @override
  String get impProfChooseFile => 'Choisir le fichier de profil';

  @override
  String get impProfNotJson => 'Ce fichier n\'est pas un document JSON.';

  @override
  String get impProfNotObject =>
      'Ce fichier n\'est pas un profil d\'importation : il doit contenir un seul objet JSON.';

  @override
  String get impProfApply => 'Importer';

  @override
  String get impProfExisting =>
      'Correspondances enregistrées du même nom qui diffèrent';

  @override
  String get impProfExistingSkip =>
      'Conserver les correspondances de cette société';

  @override
  String get impProfExistingReplace =>
      'Les remplacer par les correspondances du profil';

  @override
  String get impProfFields => 'Champs supplémentaires';

  @override
  String get impProfMappings => 'Correspondances enregistrées';

  @override
  String get impProfCreated => 'Créé';

  @override
  String get impProfReplaced => 'Remplacé';

  @override
  String get impProfSkipped => 'Conservé (diffère du profil)';

  @override
  String get impProfUnchanged => 'Déjà identique';

  @override
  String get impProfExists => 'Existe déjà, conservé tel quel';

  @override
  String get impProfConflict => 'Problème';

  @override
  String get impProfWouldCreate => 'Sera créé';

  @override
  String get impProfWouldReplace => 'Sera remplacé';

  @override
  String get impProfVerdictApplied => 'Le profil a été importé.';

  @override
  String get impProfVerdictConflicts =>
      'Le profil présente des problèmes et ne peut pas être importé. Rien n\'a été enregistré.';

  @override
  String get impProfVerdictReady =>
      'Le profil peut être importé. Rien n\'est encore enregistré.';

  @override
  String get impProfVerdictNothing =>
      'Importer ce profil avec les options choisies ne change rien.';

  @override
  String get impSuggested => 'Suggéré';

  @override
  String get impNewField => 'Nouveau champ supplémentaire…';

  @override
  String impNewFieldFor(String column) {
    return 'Nouveau champ supplémentaire pour $column';
  }

  @override
  String get impNewFields =>
      'Nouveaux champs supplémentaires pour les colonnes non associées…';

  @override
  String get impNewFieldsTitle =>
      'Nouveaux champs supplémentaires pour les colonnes non associées';

  @override
  String get impNewFieldLabel => 'Libellé';

  @override
  String get impNewFieldKind => 'Type';

  @override
  String get impNewFieldOptions => 'Options, une par ligne';

  @override
  String get impNewFieldReading => 'Lecture des valeurs de la colonne…';

  @override
  String impNewFieldValuesFailed(String error) {
    return 'Les valeurs de la colonne n\'ont pas pu être lues, le type n\'est donc pas proposé : $error';
  }

  @override
  String impNewFieldDateFormat(String pattern) {
    return 'Les dates sont écrites comme $pattern : la colonne sera lue avec ce modèle.';
  }

  @override
  String get impNewFieldCreate => 'Créer';

  @override
  String get impNewFieldKeyTaken =>
      'Un autre champ supplémentaire de cette entité a cette clé.';

  @override
  String get impNewFieldLabelInvalid =>
      'Indiquez un libellé de 1 à 200 caractères.';

  @override
  String get impNewFieldOptionsInvalid =>
      'Une liste de choix nécessite de 1 à 200 options de 200 caractères au plus chacune.';

  @override
  String impNewFieldCreated(String key, String column) {
    return 'Champ supplémentaire $key créé et choisi pour $column.';
  }

  @override
  String impNewFieldExisted(String key, String column) {
    return 'Le champ supplémentaire $key existait déjà et a été choisi pour $column.';
  }

  @override
  String impNewFieldNotPaired(String key, String column) {
    return 'Le champ supplémentaire $key existe, mais $column ne lui a pas été associée : choisissez-le dans la liste de la colonne.';
  }

  @override
  String get impNewFieldsHelp =>
      'Cochez les colonnes pour lesquelles créer un champ supplémentaire. Chaque champ est créé à son tour et choisi pour sa colonne.';

  @override
  String get impNewFieldsNone => 'Chaque colonne a un champ.';

  @override
  String get impNewFieldsCreateChecked => 'Créer les champs cochés';

  @override
  String impNewFieldsSelect(String column) {
    return 'Créer un champ supplémentaire pour $column';
  }

  @override
  String get impColLanguage => 'Langue';

  @override
  String get impNewFieldsUndo => 'Annuler (supprimer ce champ)';

  @override
  String get impNewFieldsRowCreated => 'Créé';

  @override
  String get impNewFieldsRowExisted => 'Existait déjà, choisi pour la colonne';

  @override
  String get impNewFieldsRowNotPaired =>
      'Existe, mais pas choisi pour la colonne : choisissez-le dans sa liste';

  @override
  String impNewFieldsRowFailed(String error) {
    return 'Échec : $error';
  }

  @override
  String impNewFieldsDone(int created, int failed) {
    String _temp0 = intl.Intl.pluralLogic(
      created,
      locale: localeName,
      other: '$created créés',
      one: '1 créé',
      zero: '0 créé',
    );
    return '$_temp0, $failed en échec.';
  }

  @override
  String get impLeaveRow => 'Écarter cette ligne';

  @override
  String impLeaveRowHelp(String column, String value) {
    return 'Ajoute une condition sous Ignorer des lignes : toute ligne où $column vaut « $value » est écartée.';
  }

  @override
  String get impBlankValue => 'Importer sans cette valeur';

  @override
  String impBlankValueHelp(String column, String value) {
    return 'Modifie les valeurs de $column : « $value » est lu comme une cellule vide. Sur un enregistrement existant, le champ est vidé, ou garde sa valeur s’il ne peut pas être vide.';
  }

  @override
  String get scanWithCamera => 'Scanner avec la caméra';

  @override
  String get scanTorch => 'Lampe';

  @override
  String scanCameraUnavailable(String error) {
    return 'La caméra ne peut pas être utilisée : $error';
  }

  @override
  String get scanFieldLabel => 'Scanner';

  @override
  String get scanFieldHint => 'Scannez, ou tapez un code et appuyez sur Entrée';

  @override
  String get scanSettings => 'Réglages du scanner';

  @override
  String get scanSettingsHelp =>
      'Ces réglages ne valent que pour cet appareil. Un scanner en mode clavier doit terminer chaque code par Entrée.';

  @override
  String get scanSettingsMaxGap =>
      'Pause maximale entre deux caractères d’un scan (ms)';

  @override
  String get scanSettingsMinLength => 'Code le plus court';

  @override
  String get scanSettingsSeparator =>
      'Caractère envoyé par le scanner pour le séparateur GS1';

  @override
  String get scanSettingsIntentAction =>
      'Action de l’intent (terminal Android)';

  @override
  String get scanSettingsIntentExtras =>
      'Extras de l’intent contenant le code, séparés par des virgules';

  @override
  String scanLocationSet(String location) {
    return 'Emplacement $location';
  }

  @override
  String scanAmbiguous(String code) {
    return '$code correspond à plusieurs enregistrements : choisissez vous-même.';
  }

  @override
  String scanDoesNotFit(String code) {
    return '$code ne convient pas ici.';
  }

  @override
  String scanClearQuantityFirst(String code) {
    return '$code : effacez d\'abord la quantité, qui est pour un autre produit, lot ou unité.';
  }

  @override
  String scanNotInStock(String code) {
    return '$code n\'est pas en stock : aucun lot ou unité sérialisée à prendre.';
  }

  @override
  String productBarcodeGs1WithoutGtin(String code) {
    return '$code est un code GS1 sans GTIN ; scannez ou saisissez le code-barres propre du produit.';
  }

  @override
  String scanNothingFound(String code) {
    return 'Rien n’est connu sous le code $code.';
  }

  @override
  String scanOtherProduct(String code, String product) {
    return '$code est le produit $product, pas celui de ce mouvement.';
  }

  @override
  String get productBarcodes => 'Codes-barres';

  @override
  String get productBarcodeAdd => 'Ajouter un code-barres';

  @override
  String productBarcodeCheckDigit(String code, String kind, String digit) {
    return '$code ressemble à un $kind, mais sa clé de contrôle est fausse : le dernier chiffre devrait être $digit.';
  }

  @override
  String productBarcodeTwice(String code) {
    return '$code est déjà un code-barres de ce produit.';
  }

  @override
  String countScanAt(String location) {
    return 'Scan à $location';
  }

  @override
  String countScanCounted(String product, String quantity, String location) {
    return '$product : $quantity compté(s) à $location';
  }

  @override
  String countScanWhichLocation(String product) {
    return '$product est compté à plusieurs emplacements : scannez d’abord l’emplacement.';
  }

  @override
  String countScanNoLine(String product) {
    return '$product n’a pas encore de ligne ici : ajoutez-la.';
  }

  @override
  String get labelsPrint => 'Imprimer des étiquettes';

  @override
  String get labelsSize => 'Format d’étiquette';

  @override
  String get labelsSizeSheet => 'Feuille A4, 3 × 8 étiquettes';

  @override
  String get locationBarcode => 'Code à scanner';

  @override
  String get tplDocLabels =>
      'Étiquettes d’emplacements, de lots, de numéros de série et de produits';

  @override
  String get calTitle => 'Agenda';

  @override
  String get moduleCalendar => 'Agenda';

  @override
  String get moduleAccounting => 'Comptabilité';

  @override
  String get calToday => 'Aujourd\'hui';

  @override
  String get calDay => 'Jour';

  @override
  String get calWeek => 'Semaine';

  @override
  String get calMonth => 'Mois';

  @override
  String get calPrevious => 'Précédent';

  @override
  String get calNext => 'Suivant';

  @override
  String get calNewMeeting => 'Nouvelle réunion';

  @override
  String get calPlanMeeting => 'Planifier une réunion';

  @override
  String get calPeople => 'Personnes';

  @override
  String get calMe => 'Moi';

  @override
  String get calOnlyMe => 'Moi seulement';

  @override
  String calPeopleCount(int count) {
    return '$count personnes';
  }

  @override
  String get calColleagues => 'Collègues';

  @override
  String get calTeams => 'Équipes';

  @override
  String get calShow => 'Afficher';

  @override
  String get calTruncated =>
      'Tout n\'est pas affiché. Choisissez moins de personnes ou une période plus courte.';

  @override
  String get calEmptyDay => 'Rien de prévu';

  @override
  String get calBusy => 'Occupé';

  @override
  String get calKindMeeting => 'Réunion';

  @override
  String get calKindFieldJob => 'Intervention';

  @override
  String get calKindActivity => 'Activité';

  @override
  String get calKindAbsence => 'Absence';

  @override
  String get calLoadFailed => 'L\'agenda n\'a pas pu être chargé.';

  @override
  String get calRetry => 'Réessayer';

  @override
  String get calAllDay => 'Toute la journée';

  @override
  String get calSettings => 'Réglages de l\'agenda';

  @override
  String get calSettingsTimeZone => 'Mon fuseau horaire';

  @override
  String calSettingsTimeZoneHint(String zone) {
    return 'Sans fuseau propre, celui de l\'entreprise ($zone) s\'applique';
  }

  @override
  String get calSettingsReminder => 'Rappel avant une réunion';

  @override
  String get calReminderOff => 'Pas de rappel';

  @override
  String calReminderMinutes(int minutes) {
    return '$minutes minutes avant';
  }

  @override
  String get calSettingsMail =>
      'M\'envoyer un e-mail pour les invitations et les modifications';

  @override
  String get calSettingsActivities => 'M\'envoyer mes activités échues';

  @override
  String get calSettingsCompanyZone => 'Fuseau horaire de l\'entreprise';

  @override
  String get calSettingsSaved => 'Réglages enregistrés';

  @override
  String get calMeetingNew => 'Nouvelle réunion';

  @override
  String get calMeetingEdit => 'Modifier la réunion';

  @override
  String get calFieldTitle => 'Titre';

  @override
  String get calStartDate => 'Premier jour';

  @override
  String get calEndDate => 'Dernier jour';

  @override
  String get calFrom => 'De';

  @override
  String get calUntilTime => 'Jusqu\'à';

  @override
  String get calDate => 'Date';

  @override
  String get calTimeZone => 'Fuseau horaire';

  @override
  String calTimesIn(String zone) {
    return 'Heures en $zone';
  }

  @override
  String get calZoneHint =>
      'L\'agenda affiche les heures dans ce fuseau. Modifiez-le dans les paramètres de l\'agenda.';

  @override
  String calMovedTo(String when) {
    return 'Réunion déplacée au $when';
  }

  @override
  String get calMoveHint =>
      'Maintenez appuyée l\'une de vos réunions pour la déplacer.';

  @override
  String get calZonePick => 'Choisir un fuseau horaire';

  @override
  String get calZoneSearch => 'Rechercher une ville ou une région';

  @override
  String get calZoneNoMatch => 'Aucun fuseau ne correspond.';

  @override
  String calZoneCompany(String zone) {
    return 'Le fuseau de l\'entreprise ($zone)';
  }

  @override
  String get calRepeat => 'Répéter';

  @override
  String get calRepeatNone => 'Ne se répète pas';

  @override
  String get calRepeatDaily => 'Tous les jours';

  @override
  String get calRepeatWeekly => 'Toutes les semaines';

  @override
  String get calRepeatMonthly => 'Tous les mois';

  @override
  String get calRepeatCustom => 'Règle personnalisée (conservée telle quelle)';

  @override
  String get calRepeatEvery => 'Tous les';

  @override
  String get calUnitDays => 'jour(s)';

  @override
  String get calUnitWeeks => 'semaine(s)';

  @override
  String get calUnitMonths => 'mois';

  @override
  String get calRepeatOn => 'Le';

  @override
  String get calRepeatEnds => 'Se termine';

  @override
  String get calEndsNever => 'Jamais';

  @override
  String get calEndsOnDate => 'À une date';

  @override
  String get calEndsAfter => 'Après un nombre de fois';

  @override
  String get calCount => 'Fois';

  @override
  String get calLocation => 'Lieu';

  @override
  String get calOnlineUrl => 'Lien vers la réunion en ligne';

  @override
  String get calDescription => 'Description';

  @override
  String get calVisibility => 'Visibilité';

  @override
  String get calPublic => 'Public : les collègues voient les détails';

  @override
  String get calPrivate => 'Privé : les autres voient seulement « occupé »';

  @override
  String get calAbout => 'Concerne';

  @override
  String get calNoRecord => 'Rien';

  @override
  String get calAttendees => 'Invités';

  @override
  String get calAddColleague => 'Ajouter un collègue';

  @override
  String get calAddTeam => 'Ajouter une équipe';

  @override
  String get calAddContact => 'Ajouter un contact';

  @override
  String get calAddEmail => 'Ajouter une adresse e-mail';

  @override
  String get calEmail => 'Adresse e-mail';

  @override
  String get calRequired => 'Obligatoire';

  @override
  String get calOptional => 'Facultatif';

  @override
  String get calRemove => 'Retirer';

  @override
  String calConflict(String names) {
    return 'Occupé à ce moment : $names';
  }

  @override
  String get calNoConflict => 'Les collègues invités sont libres à ce moment.';

  @override
  String calOutsideHours(String names) {
    return 'En dehors des heures de travail : $names';
  }

  @override
  String get calFindTime => 'Trouver un moment';

  @override
  String get calFindLength =>
      'Les moments libres sont cherchés pour des réunions de 5 minutes à une journée.';

  @override
  String get calNoFreeTime =>
      'Aucun moment trouvé pendant les heures de travail dans les deux semaines à partir du jour choisi.';

  @override
  String get calResources => 'Salles et ressources';

  @override
  String get calResourcesHint =>
      'Salles, véhicules et matériel réservables avec une réunion. Chacun est réservé par une seule réunion à la fois ; désactivez-en un pour arrêter les nouvelles réservations.';

  @override
  String get calResourceRoom => 'Salle';

  @override
  String get calResourceVehicle => 'Véhicule';

  @override
  String get calResourceEquipment => 'Matériel';

  @override
  String get calResourceName => 'Nom';

  @override
  String get calResourceCapacity => 'Places';

  @override
  String get calResourceAdd => 'Ajouter';

  @override
  String calResourceSeats(int count) {
    return '$count places';
  }

  @override
  String get calErrTitle => 'Saisissez un titre';

  @override
  String get calErrEnd => 'La fin doit être après le début';

  @override
  String get calErrUrl => 'Le lien doit commencer par http:// ou https://';

  @override
  String get calErrEmail => 'Adresse e-mail non valide';

  @override
  String get calErrCount => 'Saisissez un nombre d\'au moins 1';

  @override
  String get calErrWeekdays => 'Choisissez au moins un jour de la semaine';

  @override
  String get calErrUntil =>
      'Le dernier jour ne peut pas précéder la première réunion';

  @override
  String calOrganizer(String name) {
    return 'Organisateur : $name';
  }

  @override
  String get calYourAnswer => 'Votre réponse';

  @override
  String get calAccept => 'Accepter';

  @override
  String get calTentative => 'Peut-être';

  @override
  String get calDecline => 'Refuser';

  @override
  String get calRespNeedsAction => 'Pas encore de réponse';

  @override
  String get calRespAccepted => 'Accepté';

  @override
  String get calRespDeclined => 'Refusé';

  @override
  String get calRespTentative => 'Peut-être';

  @override
  String get calEdit => 'Modifier';

  @override
  String get calCancelMeeting => 'Annuler la réunion';

  @override
  String calCancelConfirm(String title) {
    return 'Annuler « $title » ? Les clients et invités externes ayant une adresse e-mail reçoivent une annulation pour leur agenda ; les collègues sont prévenus s’ils reçoivent les e-mails de réunion.';
  }

  @override
  String get calKeep => 'Conserver';

  @override
  String get calScopeTitle => 'Réunion récurrente';

  @override
  String get calScopeChange => 'Quelles réunions voulez-vous modifier ?';

  @override
  String get calScopeCancel => 'Quelles réunions voulez-vous annuler ?';

  @override
  String get calScopeThis => 'Cette réunion seulement';

  @override
  String get calScopeFollowing => 'Celle-ci et les suivantes';

  @override
  String get calScopeAll => 'Toutes les réunions';

  @override
  String calOpenRecord(String label) {
    return 'Ouvrir $label';
  }

  @override
  String get calJoin => 'Rejoindre en ligne';

  @override
  String get calSaved => 'Réunion enregistrée';

  @override
  String get calCancelled => 'Réunion annulée';

  @override
  String get calAnswered => 'Réponse envoyée';

  @override
  String get calClose => 'Fermer';

  @override
  String get calSave => 'Enregistrer';

  @override
  String get calRepeating => 'Récurrent';

  @override
  String get calOrganizerShort => 'Organisateur';

  @override
  String get calPickDate => 'Choisir la date';

  @override
  String get calPickTime => 'Choisir l\'heure';

  @override
  String chatterMeetingScheduled(String who, String title) {
    return '$who a planifié la réunion « $title »';
  }

  @override
  String chatterMeetingRescheduled(String who, String title) {
    return '$who a modifié l\'horaire de la réunion « $title »';
  }

  @override
  String chatterMeetingCancelled(String who, String title) {
    return '$who a annulé la réunion « $title »';
  }

  @override
  String get calSettingsInvites => 'Invitations en fichier d\'agenda';

  @override
  String get calSettingsInvitesHint =>
      'Recevez une vraie invitation que votre agenda ajoute et à laquelle il répond, au lieu d\'un simple e-mail';

  @override
  String get calFeedTitle => 'S\'abonner dans votre application d\'agenda';

  @override
  String get calFeedHint =>
      'Un lien privé vers vos réunions, des 30 derniers jours à un an à l\'avance. Toute personne qui a le lien peut les lire.';

  @override
  String get calFeedNone => 'Vous n\'avez pas encore de lien.';

  @override
  String calFeedActive(String date) {
    return 'Lien créé le $date.';
  }

  @override
  String get calFeedCreate => 'Créer le lien';

  @override
  String get calFeedRotate => 'Nouveau lien';

  @override
  String get calFeedRevoke => 'Révoquer le lien';

  @override
  String get calFeedCopy => 'Copier le lien';

  @override
  String get calFeedCopied => 'Copié';

  @override
  String get calFeedShownOnce =>
      'Copiez le lien maintenant et ajoutez-le comme abonnement dans votre application d\'agenda : il n\'est affiché qu\'une fois. Un nouveau lien désactive l\'ancien.';

  @override
  String get calFeedRevoked => 'Le lien ne fonctionne plus.';

  @override
  String chatterMeetingAnswered(String who, String answer, String title) {
    return '$who a répondu « $answer » à l\'invitation à la réunion « $title »';
  }

  @override
  String get calErrInterval => 'Saisissez un intervalle d\'au moins 1';

  @override
  String get calErrOccurrenceOnly =>
      'Pour cette réunion seulement, vous pouvez modifier l\'heure, le titre, le lieu, le lien et la description. Pour modifier la journée entière, les invités, la visibilité, le fuseau horaire ou la répétition, choisissez les réunions suivantes ou toutes les réunions.';

  @override
  String calRepeatOnZone(String zone) {
    return 'Le (jours selon $zone)';
  }

  @override
  String get calSettingsMicrosoft =>
      'Mettre mes réunions dans mon agenda Microsoft 365';

  @override
  String get calSettingsMicrosoftHint =>
      'Les réunions que vous organisez à partir de maintenant vont dans l\'agenda Outlook de votre adresse e-mail dans TradoCraft, et Outlook envoie les invitations et recueille les réponses. Une réunion qui se répète d\'une façon qu\'Outlook ne permet pas (par exemple le 31) garde ses invitations par e-mail.';

  @override
  String get calMicrosoftTitle => 'Agendas Microsoft 365';

  @override
  String get calMicrosoftHint =>
      'L\'application Entra de l\'entreprise (autorisation d\'application Calendars.ReadWrite). Le worker lit son secret dans MAILBOX_SECRET_<nom>, autorisé par MAILBOX_BIND_<nom>, comme pour une boîte du helpdesk.';

  @override
  String get calMicrosoftTenant => 'Locataire (ID d\'annuaire ou domaine)';

  @override
  String get calMicrosoftClient => 'ID d\'application (client)';

  @override
  String get calMicrosoftSecretRef => 'Nom du secret';

  @override
  String get calMicrosoftActive => 'Synchronisation activée';

  @override
  String get calMicrosoftSave => 'Enregistrer la connexion';

  @override
  String get calMicrosoftRemove => 'Supprimer la connexion';

  @override
  String get calMicrosoftSaved => 'Connexion enregistrée.';

  @override
  String calMicrosoftError(String error) {
    return 'Dernière tentative échouée : $error';
  }

  @override
  String calMicrosoftOk(String at) {
    return 'Dernière synchronisation : $at';
  }

  @override
  String get calMicrosoftWaiting => 'Pas encore synchronisé.';

  @override
  String get calSettingsGoogle => 'Mettre mes réunions dans mon agenda Google';

  @override
  String get calSettingsGoogleHint =>
      'Les réunions que vous organisez à partir de maintenant vont dans l\'agenda Google de votre adresse e-mail dans TradoCraft, et Google envoie les invitations et recueille les réponses. Vos réunions vont dans un seul agenda : Microsoft 365 ou Google.';

  @override
  String get calGoogleTitle => 'Agendas Google';

  @override
  String get calGoogleHint =>
      'Le compte de service Google Workspace de l\'entreprise, avec la délégation à l\'échelle du domaine pour le champ d\'application https://www.googleapis.com/auth/calendar.events. Le worker lit sa clé (le fichier de clé JSON) dans MAILBOX_SECRET_<nom>, autorisé par MAILBOX_BIND_<nom>.';

  @override
  String get calGoogleAccount => 'Compte de service (adresse)';

  @override
  String get accTitle => 'Comptabilité';

  @override
  String get accEntries => 'Écritures';

  @override
  String get accEntry => 'Écriture comptable';

  @override
  String get accChart => 'Plan comptable';

  @override
  String get accJournals => 'Journaux';

  @override
  String get accJournal => 'Journal';

  @override
  String get accKind => 'Type';

  @override
  String get accKindAsset => 'Actif';

  @override
  String get accKindLiability => 'Passif';

  @override
  String get accKindEquity => 'Capitaux propres';

  @override
  String get accKindIncome => 'Produit';

  @override
  String get accKindExpense => 'Charge';

  @override
  String get accKindFixedWhenUsed =>
      'Le type ne peut plus changer une fois que le compte a des écritures.';

  @override
  String get accSubkind => 'Sous-type';

  @override
  String get accSubkindHint =>
      'Par exemple receivable, payable, bank, cash, stock ou vat';

  @override
  String get accReconcilable => 'Lettrable';

  @override
  String get accNewAccount => 'Nouveau compte';

  @override
  String get accLedger => 'Grand livre';

  @override
  String get accNewJournal => 'Nouveau journal';

  @override
  String get accJournalGeneral => 'Opérations diverses';

  @override
  String get accJournalSales => 'Ventes';

  @override
  String get accJournalPurchase => 'Achats';

  @override
  String get accJournalBank => 'Banque';

  @override
  String get accJournalCash => 'Caisse';

  @override
  String get accJournalStock => 'Stock';

  @override
  String get accJournalOpening => 'Ouverture';

  @override
  String get accJournalClosing => 'Clôture';

  @override
  String get accDraft => 'Brouillon';

  @override
  String get accPosted => 'Comptabilisée';

  @override
  String get accNumber => 'Numéro';

  @override
  String get accReference => 'Référence';

  @override
  String get accMemo => 'Libellé de l\'écriture';

  @override
  String get accDebit => 'Débit';

  @override
  String get accCredit => 'Crédit';

  @override
  String get accBalance => 'Solde';

  @override
  String get accAccount => 'Compte';

  @override
  String get accAccountHint => 'Numéro ou nom';

  @override
  String get accLabel => 'Libellé';

  @override
  String get accNewEntry => 'Nouvelle écriture';

  @override
  String get accAddLine => 'Ajouter une ligne';

  @override
  String get accRemoveLine => 'Supprimer la ligne';

  @override
  String get accSaveDraft => 'Enregistrer le brouillon';

  @override
  String get accPost => 'Comptabiliser';

  @override
  String get accEntryPosted => 'L\'écriture est comptabilisée.';

  @override
  String get accReverse => 'Extourner';

  @override
  String get accReversalOf => 'Extourne de';

  @override
  String get accReversedBy => 'Extournée par';

  @override
  String get accSourceDocument => 'Pièce d\'origine';

  @override
  String get accDeleteDraft => 'Supprimer le brouillon';

  @override
  String get accDeleteDraftConfirm =>
      'Supprimer ce brouillon d\'écriture ? Cette action est définitive.';

  @override
  String get accEntryChangedElsewhere =>
      'Cette écriture a été modifiée par quelqu\'un d\'autre. Rechargez-la pour voir la dernière version.';

  @override
  String get accJournalRequired => 'Choisissez un journal.';

  @override
  String get accDateInvalid => 'Saisissez une date au format jj/mm/aaaa.';

  @override
  String get accAccountRequired =>
      'Chaque ligne avec un montant doit avoir un compte.';

  @override
  String get accAmountInvalid =>
      'Un montant n\'est pas un nombre ; corrigez-le ou videz-le.';

  @override
  String get accBalanced => 'Équilibrée';

  @override
  String get accEntryShortcuts =>
      'Ctrl+S enregistre le brouillon, Ctrl+Entrée le comptabilise, Ctrl+L ajoute une ligne ; Entrée sur le dernier crédit aussi.';

  @override
  String get accOpening => 'Solde d\'ouverture';

  @override
  String get accClosing => 'Solde de clôture';

  @override
  String get accLedgerEmpty => 'Aucune ligne comptabilisée.';

  @override
  String get accLedgerTruncated =>
      'Seules les premières lignes sont affichées ; réduisez la période pour voir la suite.';

  @override
  String accOutOfBalance(String amount) {
    return 'Déséquilibre de $amount';
  }

  @override
  String get accPosting => 'Comptabilisation';

  @override
  String get accAutomaticPosting => 'Comptabilisation automatique';

  @override
  String get accAutomaticPostingHint =>
      'Les factures clients et les avoirs sont comptabilisés au grand livre lorsque le document est comptabilisé, les réceptions de marchandises lorsqu\'elles sont enregistrées et les factures fournisseurs lorsqu\'elles sont approuvées. Elle ne peut être activée que si chaque rôle comptable a un compte.';

  @override
  String get accSetupTitle => 'Commencez avec un jeu de comptes standard';

  @override
  String get accSetupHint =>
      'Ajoute un plan comptable générique, les journaux, un compte pour chaque rôle comptable, les taux de TVA de votre pays et un exercice pour l\'année civile en cours. Ce qui existe déjà reste tel quel.';

  @override
  String get accSetupRun => 'Configurer la comptabilité';

  @override
  String accSetupDone(int accounts, int journals) {
    return 'La comptabilité est configurée : $accounts comptes et $journals journaux ajoutés.';
  }

  @override
  String get accBackfill => 'Comptabiliser les documents antérieurs';

  @override
  String get accBackfillHint =>
      'Comptabilise ce qui a été enregistré pendant que la comptabilisation automatique était désactivée, chaque document à sa propre date, avec les comptes associés maintenant : vérifiez-les d\'abord. Vous voyez d\'abord ce qui serait comptabilisé.';

  @override
  String accBackfillPreview(int count) {
    return '$count écritures seraient passées. Leurs dates doivent être dans des périodes ouvertes.';
  }

  @override
  String accBackfillDone(int count) {
    return '$count écritures passées.';
  }

  @override
  String get accBackfillNothing => 'Aucun document antérieur à comptabiliser.';

  @override
  String get accBackfillBlocked =>
      'Ceux-ci ne peuvent pas être comptabilisés automatiquement, car l\'écriture du document entre parenthèses a été extournée ou se trouve sur un autre compte. Comptabilisez-les à la main :';

  @override
  String get accBackfillRun => 'Comptabiliser';

  @override
  String accBackfillKind(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'customer_invoice': 'Factures clients',
      'customer_credit_note': 'Avoirs',
      'goods_receipt': 'Réceptions de marchandises',
      'stock_opening_value': 'Valeur d\'ouverture du stock',
      'delivery_note': 'Livraisons',
      'production_order': 'Ordres de fabrication',
      'stock_count': 'Inventaires',
      'stock_move': 'Mouvements de stock',
      'supplier_invoice': 'Factures fournisseurs',
      'replaced_invoice_lines': 'Réévaluations de lignes de facture remplacées',
      'landed_cost': 'Frais accessoires d\'achat',
      'deleted_landed_cost': 'Frais accessoires repris de factures supprimées',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get accExports => 'Exports';

  @override
  String get accExportHint =>
      'Exporte les écritures comptabilisées pas encore exportées, pour votre logiciel comptable, en CSV ou en XML. Chaque écriture va dans un seul export ; un fichier antérieur peut être téléchargé à nouveau.';

  @override
  String accExportPending(int count, String total) {
    return '$count écritures à exporter, $total au débit.';
  }

  @override
  String get accExportNothing =>
      'Il ne reste aucune écriture comptabilisée à exporter.';

  @override
  String get accExportRun => 'Exporter';

  @override
  String get accExportAllJournals => 'Tous les journaux';

  @override
  String accExportDone(int number, int count) {
    return 'L\'export $number contient $count écritures.';
  }

  @override
  String accExportNumber(int number) {
    return 'Export $number';
  }

  @override
  String accExportLine(int count, String total, String name, String date) {
    return '$count écritures, $total, par $name le $date';
  }

  @override
  String get accExportNone => 'Aucun export pour l\'instant.';

  @override
  String get accExportDownload => 'Télécharger';

  @override
  String get accBank => 'Banque';

  @override
  String get accBankHint =>
      'Importez les extraits de votre banque et indiquez ce qu’est chaque mouvement. Rien n’est comptabilisé avant votre confirmation.';

  @override
  String get accBankImport => 'Importer un extrait';

  @override
  String accBankImported(int count) {
    return 'Extraits importés : $count';
  }

  @override
  String get accBankAccounts => 'Comptes bancaires';

  @override
  String get accBankNoAccounts =>
      'Ajoutez d’abord votre compte bancaire, puis importez ses extraits.';

  @override
  String get accBankNewAccount => 'Nouveau compte bancaire';

  @override
  String get accBankJournalNeeded => 'Journal de banque';

  @override
  String get accBankNoJournal =>
      'Il n’y a pas de journal de banque avec un compte par défaut. Ajoutez-en d’abord un sous Journaux.';

  @override
  String get accBankJournalOff =>
      'Ce journal est désactivé ou n’a pas de compte par défaut. Choisissez-en un autre, ou désactivez le compte bancaire.';

  @override
  String get accBankNone => 'Aucun extrait pour l’instant.';

  @override
  String accBankToDo(int open, int lines) {
    return '$open sur $lines à traiter';
  }

  @override
  String get accBankDone => 'Terminé';

  @override
  String get accBankGap => 'Un extrait précédant celui-ci manque.';

  @override
  String accBankDuplicate(String date) {
    return 'Figure aussi sur l’extrait du $date. Rien à faire.';
  }

  @override
  String accBankMaybeDuplicate(String date) {
    return 'Figure peut-être aussi sur l’extrait du $date. Est-ce le même paiement ?';
  }

  @override
  String get accBankSamePayment => 'Même paiement';

  @override
  String accBankDuplicates(int count) {
    return '$count aussi sur un autre extrait';
  }

  @override
  String accBankBalance(String opening, String closing) {
    return 'Solde $opening → $closing';
  }

  @override
  String get accBankAll => 'Tous les extraits';

  @override
  String accBankConfirmCertain(int count) {
    return 'Confirmer $count certains';
  }

  @override
  String get accBankDelete => 'Supprimer l’extrait';

  @override
  String get accBankDeleteAsk =>
      'Supprimer cet extrait ? Vous pourrez l’importer à nouveau.';

  @override
  String get accBankCertain => 'Certain';

  @override
  String get accBankLikely => 'À vérifier';

  @override
  String get accBankWhyReference => 'référence de paiement';

  @override
  String get accBankWhyBatch => 'références de paiement du lot';

  @override
  String accBankWhyRegistered(String number) {
    return 'déjà enregistré sous $number';
  }

  @override
  String get accBankWhyNumber => 'numéro de facture dans la communication';

  @override
  String get accBankWhyAccount => 'compte déjà utilisé';

  @override
  String get accBankConfirm => 'Confirmer';

  @override
  String get accBankMatch => 'Attribuer…';

  @override
  String accBankLinked(String number) {
    return 'Lié à $number';
  }

  @override
  String accBankBooked(String number) {
    return 'Comptabilisé sous $number';
  }

  @override
  String get accBankUndoAsk =>
      'Annuler ceci ? L’écriture est extournée et les pièces soldées sont à nouveau ouvertes.';

  @override
  String accBankBatch(int count) {
    return 'Lot de $count';
  }

  @override
  String get accBankPartner => 'Chercher un client ou un fournisseur';

  @override
  String get accBankForPartner => 'Montant pour ces pièces';

  @override
  String accBankSettles(String currency) {
    return 'Solde en $currency';
  }

  @override
  String accBankRest(String amount) {
    return '$amount va sur un compte :';
  }

  @override
  String get accBankRestLabel => 'Description';

  @override
  String accBankAdvance(String name) {
    return 'Aucune pièce choisie : le montant reste ouvert pour $name.';
  }

  @override
  String get accBankBook => 'Comptabiliser';

  @override
  String get accOpenItems => 'Pièces ouvertes';

  @override
  String get accOpenItemsHint =>
      'Factures, factures fournisseur et paiements pas encore soldés. Sélectionnez des pièces d\'un même tiers pour les lettrer, ou pour enregistrer ce qui a été reçu ou payé pour elles.';

  @override
  String get accOpenCustomers => 'Clients';

  @override
  String get accOpenSuppliers => 'Fournisseurs';

  @override
  String get accOpenNone => 'Rien n\'est ouvert.';

  @override
  String accOpenDue(String date) {
    return 'échéance $date';
  }

  @override
  String accOpenResidual(String residual, String amount) {
    return '$residual ouvert sur $amount';
  }

  @override
  String accOpenSelected(int count, String total) {
    return '$count sélectionnées, $total';
  }

  @override
  String get accOnePartner => 'Sélectionnez des pièces d\'un même tiers.';

  @override
  String get accReconcile => 'Lettrer';

  @override
  String get accReconciled => 'Le lettrage est enregistré.';

  @override
  String get accUndo => 'Annuler';

  @override
  String get accRegisterPayment => 'Enregistrer un paiement';

  @override
  String get accPaymentDiscount => 'Escompte';

  @override
  String get accPaymentReference => 'Référence';

  @override
  String accPaymentRegistered(String number) {
    return '$number est enregistré.';
  }

  @override
  String get accAccountMappings => 'Affectation des comptes';

  @override
  String get accTaxMappings => 'Affectation des taxes';

  @override
  String get accAddOverride => 'Ajouter une exception';

  @override
  String get accCompanyWide => 'Toute la société';

  @override
  String get accNoAccount => 'Aucun compte';

  @override
  String get accRole => 'Rôle comptable';

  @override
  String get accDirection => 'Sens';

  @override
  String get accDirectionSales => 'Ventes';

  @override
  String get accDirectionPurchase => 'Achats';

  @override
  String get accVatRate => 'Taux de TVA';

  @override
  String get accTaxCode => 'Code de taxe';

  @override
  String get accBaseTags => 'Grilles de la base';

  @override
  String get accTaxTags => 'Grilles de la TVA';

  @override
  String get accTagsHint => 'Séparées par des virgules';

  @override
  String get accNewTaxMapping => 'Nouvelle affectation de taxe';

  @override
  String get accRemoveMappingConfirm => 'Retirer cette affectation ?';

  @override
  String signInWith(String name) {
    return 'Se connecter avec $name';
  }

  @override
  String get signInOrOther => 'ou';

  @override
  String get signInWaiting =>
      'Continuez dans votre navigateur. Cette fenêtre attend que vous vous y soyez connecté.';

  @override
  String get signInNoBrowserHint =>
      'Aucun navigateur ne s\'est ouvert ? Copiez le lien et ouvrez-le vous-même.';

  @override
  String get signInCopyLink => 'Copier le lien';

  @override
  String get signInLinkCopied => 'Lien copié';

  @override
  String get signInErrNoBrowserAnswer =>
      'Aucune réponse n\'est revenue du navigateur. Le fournisseur d\'identité n\'accepte peut-être pas l\'adresse de connexion de cette application ; contactez votre administrateur.';

  @override
  String get signInErrRejected =>
      'Le fournisseur d\'identité a refusé la connexion.';

  @override
  String get signInErrUnreachable =>
      'Le fournisseur d\'identité est injoignable. Vérifiez la connexion et réessayez.';

  @override
  String get signInErrInsecure =>
      'Les jetons de connexion ne sont pas envoyés par une connexion non chiffrée vers un autre ordinateur. Utilisez une adresse https:// (http simple n\'est autorisé que pour localhost).';

  @override
  String get signInExpired =>
      'Votre session a pris fin. Reconnectez-vous pour continuer.';

  @override
  String get signInMemoryOnly =>
      'La connexion n\'a pas pu être enregistrée de façon sécurisée sur cet appareil ; elle ne dure donc que jusqu\'à la fermeture de l\'application.';

  @override
  String get finMatchOverCredited => 'crédite plus que facturé';

  @override
  String get finCreditNote => 'Avoir';

  @override
  String get finLandedSpread => 'Répartir sur les réceptions';

  @override
  String get finLandedCosts => 'Frais accessoires d\'achat';

  @override
  String get finLandedHelp =>
      'Les frais entrent dans la valeur des marchandises choisies. Pour les marchandises déjà sorties du stock, ils sont comptabilisés en écart de prix.';

  @override
  String get finLandedBasis => 'Répartir selon';

  @override
  String get finLandedByValue => 'Valeur';

  @override
  String get finLandedByQuantity => 'Quantité';

  @override
  String get finLandedByWeight => 'Poids';

  @override
  String get finLandedSearch =>
      'Chercher une réception, une commande, un fournisseur ou un produit';

  @override
  String get finLandedNone => 'Aucune réception trouvée.';

  @override
  String get finLandedPreview => 'Afficher la répartition';

  @override
  String finLandedChosen(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count lignes choisies',
      one: '1 ligne choisie',
      zero: 'Rien de choisi',
    );
    return '$_temp0';
  }

  @override
  String get finLandedShare => 'Part';

  @override
  String get finLandedInStock => 'Dans la valeur du stock';

  @override
  String get finLandedIssued => 'Écart de prix';

  @override
  String finLandedEarlier(String amount) {
    return 'déjà $amount de frais accessoires';
  }

  @override
  String get finLandedNoWeight => 'sans poids';

  @override
  String get finLandedTakeBack => 'Reprendre';

  @override
  String get finLandedTakeBackConfirm =>
      'La part des frais encore en stock quitte la valeur du stock, et le montant entier redevient une charge. Vous pouvez ensuite les répartir autrement.';

  @override
  String finLandedTakenBack(String date) {
    return 'Repris le $date';
  }

  @override
  String get finCreateCreditNote => 'Saisir un avoir';

  @override
  String finCreditsInvoice(String number) {
    return 'Crédite la facture $number';
  }

  @override
  String get finCreditNoteHelp =>
      'Saisissez ce que le fournisseur crédite sur chaque ligne de la facture. Une ligne laissée vide n\'est pas créditée.';

  @override
  String get finCreditNoteNoLines =>
      'Saisissez une quantité sur au moins une ligne.';

  @override
  String get finCreditNoteNumber => 'Numéro de l\'avoir';

  @override
  String get finCreditNotes => 'Avoirs';

  @override
  String get payRuns => 'Lots de paiement';

  @override
  String get payHint =>
      'Un lot de paiement paie les factures fournisseurs approuvées échues à une date, moins leurs notes de crédit, dans un seul fichier de virements SEPA. Une deuxième personne approuve le lot avant que le fichier soit créé, sauf si les paramètres financiers permettent à une personne de payer seule ; le paiement du lot sur l\'extrait bancaire le comptabilise ensuite.';

  @override
  String get payNew => 'Nouveau lot de paiement';

  @override
  String get payNone => 'Aucun lot de paiement.';

  @override
  String get payNoBankAccount =>
      'Enregistrez d\'abord un compte bancaire en euros, avec un journal de banque actif, sous Comptabilité › Extraits bancaires.';

  @override
  String paySkipped(String reasons) {
    return 'Hors de ce lot : $reasons';
  }

  @override
  String get payStatusDraft => 'Brouillon';

  @override
  String get payStatusApproved => 'Approuvé';

  @override
  String get payStatusExported => 'Fichier créé';

  @override
  String get payStatusExecuted => 'Exécuté';

  @override
  String get payStatusCancelled => 'Annulé';

  @override
  String payExecutionOn(String date) {
    return 'Payé le $date';
  }

  @override
  String payPlannedOn(String date) {
    return 'À payer le $date';
  }

  @override
  String payDueByOn(String date) {
    return 'Échues au $date';
  }

  @override
  String payTransfers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count virements',
      one: '$count virement',
      zero: 'aucun virement',
    );
    return '$_temp0';
  }

  @override
  String get payBankAccount => 'Payer depuis';

  @override
  String get payDueBy => 'Factures échues au';

  @override
  String get payExecutionDate => 'Jour où la banque paie';

  @override
  String get payPrepare => 'Préparer';

  @override
  String get payApprove => 'Approuver';

  @override
  String get payExport => 'Créer le fichier';

  @override
  String get payDownload => 'Télécharger le fichier';

  @override
  String get payExecute => 'Comptabiliser comme payé';

  @override
  String get payCancelRun => 'Annuler le lot';

  @override
  String payCancelTitle(String number) {
    return 'Annuler $number ?';
  }

  @override
  String get payCancelBody =>
      'Ses factures redeviennent ouvertes et peuvent être payées dans un autre lot.';

  @override
  String get payNotUploaded => 'Le fichier n\'a pas été envoyé à la banque';

  @override
  String get payRemove => 'Retirer du lot';

  @override
  String get payRemoved => 'retiré';

  @override
  String payRejectTitle(String supplier) {
    return 'Retirer $supplier du lot ?';
  }

  @override
  String get payRejectBody =>
      'Uniquement pour un virement que la banque a refusé. Ses factures redeviennent ouvertes et le fichier de ce lot ne peut plus être téléchargé. Si le fichier n\'a pas encore été envoyé, annulez plutôt le lot.';

  @override
  String get payBankRejected => 'La banque a refusé ce virement';

  @override
  String get payUndo => 'Annuler la comptabilisation';

  @override
  String payUndoTitle(String number) {
    return 'Annuler la comptabilisation de $number ?';
  }

  @override
  String get payUndoBody =>
      'Son écriture est extournée et ses factures sont de nouveau en cours de paiement.';

  @override
  String get payCreditNote => 'note de crédit';

  @override
  String payDue(String date) {
    return 'Échéance $date';
  }

  @override
  String payEntry(String number) {
    return 'Écriture $number';
  }

  @override
  String get sbaTitle => 'Comptes bancaires des fournisseurs';

  @override
  String get sbaHint =>
      'Les lots de paiement paient les fournisseurs sur ces comptes. Un compte nouveau ou modifié n\'est payé qu\'une fois confirmé par une deuxième personne, de préférence en appelant le fournisseur à un numéro que vous aviez déjà. Si les paramètres financiers permettent à une personne de payer seule, elle le confirme elle-même.';

  @override
  String get sbaAdd => 'Ajouter un compte bancaire';

  @override
  String get sbaNone => 'Aucun compte bancaire de fournisseur.';

  @override
  String get sbaUnconfirmedOnly => 'En attente de confirmation';

  @override
  String get sbaUnconfirmed => 'En attente de confirmation';

  @override
  String get sbaConfirmed => 'Confirmé';

  @override
  String sbaChangedOn(String date) {
    return 'modifié le $date';
  }

  @override
  String sbaConfirmedOn(String date) {
    return 'confirmé le $date';
  }

  @override
  String get sbaConfirm => 'Confirmer';

  @override
  String sbaConfirmTitle(String supplier) {
    return 'Confirmer le compte de $supplier ?';
  }

  @override
  String sbaConfirmBody(String iban) {
    return 'Ne confirmez qu\'après avoir vérifié vous-même $iban auprès du fournisseur.';
  }

  @override
  String sbaDeleteConfirm(String supplier) {
    return 'Supprimer le compte bancaire de $supplier ?';
  }

  @override
  String get sbaIban => 'IBAN';

  @override
  String get sbaBic => 'BIC (facultatif)';

  @override
  String get sbaHolder => 'Titulaire du compte (facultatif)';

  @override
  String get sbaHolderHelp => 'S\'il diffère du nom du fournisseur';

  @override
  String get sbaNeedsConfirmation =>
      'Une deuxième personne confirme le compte avant qu\'il soit payé, sauf si une personne peut payer seule.';

  @override
  String get finPaymentInPayment => 'En paiement';

  @override
  String get finPaymentsOnePerson => 'Une seule personne peut payer';

  @override
  String get finPaymentsOnePersonHelp =>
      'Permet à qui a préparé un lot de paiement de l\'approuver, et à qui a saisi un compte bancaire de fournisseur de le confirmer. Uniquement pour les entreprises avec une seule personne aux finances.';

  @override
  String get finRemittanceReference => 'Référence de paiement';

  @override
  String get finRemittanceReferenceHelp =>
      'La référence avec laquelle le fournisseur veut être payé : +++090/9337/55493+++, RF… ou un texte ; un lot de paiement l\'envoie quand le virement ne paie que cette facture';

  @override
  String accBankWhyRun(String number, int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count virements',
      one: '$count virement',
    );
    return 'lot de paiement $number, $_temp0';
  }

  @override
  String get tplDocCustomerStatement => 'Relevé de compte client';

  @override
  String get accAged => 'Balance âgée';

  @override
  String get accAgedHint =>
      'Ce qui est ouvert à la fin d\'une journée, selon le retard, dans la devise de l\'entreprise. Les paiements et avoirs qui ne règlent encore aucune facture sont déduits. Sélectionnez une ligne pour voir ses postes.';

  @override
  String accAgedOn(String date) {
    return 'Au $date';
  }

  @override
  String get accAgedPartner => 'Nom';

  @override
  String get accAgedNotDue => 'Non échu';

  @override
  String accAgedDays(String range) {
    return '$range jours';
  }

  @override
  String get accAgedNoPartner => 'Sans client ni fournisseur';

  @override
  String accAgedAgrees(String accounts) {
    return 'Le total est le solde de $accounts ce jour-là.';
  }

  @override
  String accAgedDiffers(String account, String open, String balance) {
    return '$account : les postes totalisent $open, mais le solde est de $balance.';
  }

  @override
  String get accStatementPdf => 'Relevé en PDF';

  @override
  String get accStatementMail => 'Envoyer le relevé';

  @override
  String get accStatementTo => 'Envoyer à';

  @override
  String accStatementSent(String to) {
    return 'Le relevé est en route vers $to.';
  }

  @override
  String get accRevalue => 'Réévaluer les devises';

  @override
  String get accRevalueHint =>
      'Comptabilise ce que les factures ouvertes en devise valent en plus ou en moins aux cours d\'un jour, et l\'extourne le lendemain.';

  @override
  String accRevalueLine(String booked, String value, String rate, String date) {
    return 'comptabilisé à $booked, vaut $value à $rate (cours du $date)';
  }

  @override
  String accRevalueTotals(String gain, String loss) {
    return 'Gain $gain, perte $loss';
  }

  @override
  String get accRevalueNothing => 'Il n\'y a rien à réévaluer ce jour-là.';

  @override
  String get accRevalueBooked =>
      'Ce jour est déjà réévalué. Annulez d\'abord cette réévaluation pour recommencer.';

  @override
  String get accRevalueBook => 'Comptabiliser';

  @override
  String get accRevalueEarlier => 'Réévaluations précédentes';

  @override
  String get accRevalueUndone => 'Annulée';

  @override
  String accRevalueUndoAsk(String date) {
    return 'Annuler la réévaluation du $date ? Les écritures inverses sont passées aux mêmes dates.';
  }

  @override
  String get accReports => 'Rapports financiers';

  @override
  String get accReportProfitLoss => 'Compte de résultats';

  @override
  String get accReportBalanceSheet => 'Bilan';

  @override
  String get accReportTrialBalance => 'Balance des comptes';

  @override
  String get accReportVat => 'TVA par grille';

  @override
  String get accReportGeneralLedger => 'Grand livre';

  @override
  String get accReportYear => 'Exercice';

  @override
  String get accReportFrom => 'De la période';

  @override
  String get accReportTo => 'À la période';

  @override
  String get accReportFirst => 'La première';

  @override
  String get accReportLast => 'La dernière';

  @override
  String get accReportCompare => 'Comparer avec';

  @override
  String get accReportNoCompare => 'Rien';

  @override
  String get accReportPreviousYear => 'Les mêmes périodes de l\'an dernier';

  @override
  String get accReportPreviousPeriod => 'Les périodes précédentes';

  @override
  String get accReportPerPeriod => 'Une colonne par période';

  @override
  String get accReportAnalytic => 'Analytique';

  @override
  String get accReportAll => 'Toute l\'entreprise';

  @override
  String accReportPerValue(String dimension) {
    return 'Une colonne par valeur de $dimension';
  }

  @override
  String get accReportWithoutValue => 'Sans valeur';

  @override
  String get accReportLayout => 'Schéma';

  @override
  String get accReportDefaultLayout => 'Celui par défaut';

  @override
  String get accReportAccounts => 'Afficher les comptes';

  @override
  String get accReportFileOnly =>
      'Ce rapport peut être long : il est établi sous forme de fichier. Un seul compte peut être consulté à l\'écran depuis le plan comptable.';

  @override
  String get accReportUnassigned => 'Hors du schéma';

  @override
  String get accReportUnassignedHint =>
      'Le schéma n\'a pas de ligne pour certains comptes. Les totaux ne les comprennent pas ; ils sont indiqués en débit moins crédit.';

  @override
  String get accReportOpening => 'Solde d\'ouverture';

  @override
  String get accReportClosing => 'Solde de clôture';

  @override
  String get accReportBalance => 'Solde';

  @override
  String get accReportGrid => 'Grille';

  @override
  String get accReportVatHint =>
      'Ce qui a été comptabilisé avec chaque grille des correspondances de TVA, à comparer à la déclaration. Choisissez une ligne pour le détail.';

  @override
  String get accReportNoGrids =>
      'Rien n\'a été comptabilisé avec une grille. Complétez les grilles des correspondances de TVA dans les paramètres de comptabilisation ; elles valent pour les écritures suivantes.';

  @override
  String get accReportBelgianVat => 'Déclaration TVA (Belgique)';

  @override
  String get accReportBelgianVatHint =>
      'Les montants des grilles de la déclaration périodique, d’après les factures et notes de crédit comptabilisées. Les écritures manuelles comptent si leurs lignes ont une grille. Choisissez un mois ou un trimestre. Sélectionnez une grille pour voir ses écritures.';

  @override
  String get accReportBelgianVatEmpty => 'Aucun montant pour ces périodes.';

  @override
  String get accReportClientListing => 'Listing clients (Belgique)';

  @override
  String get accReportClientListingHint =>
      'Clients avec un numéro de TVA belge et plus de 250 euros de chiffre d’affaires dans l’année, notes de crédit déduites, ou moins de -250. À déposer dans Intervat avant le 31 mars.';

  @override
  String get accReportIntraEuListing => 'Relevé intracommunautaire (Belgique)';

  @override
  String get accReportIntraEuListingHint =>
      'Ventes à des clients avec un numéro de TVA d’un autre pays de l’UE. L pour les biens, S pour les services. Choisissez le mois ou le trimestre de votre déclaration TVA.';

  @override
  String get accReportListingEmpty => 'Aucun client à déclarer.';

  @override
  String get accReportCalendarYear => 'Année civile';

  @override
  String get accReportTurnover => 'Chiffre d’affaires hors TVA';

  @override
  String get accReportVatAmount => 'TVA';

  @override
  String get accReportListingCode => 'Code';

  @override
  String get accReportCorrects => 'Corrige';

  @override
  String get accReportIntervat => 'Fichier pour Intervat';

  @override
  String get accIntervatHint =>
      'Crée le fichier XML à déposer dans Intervat. TradoCraft ne l’envoie pas. Vérifiez d’abord les chiffres et les messages au-dessus du rapport.';

  @override
  String get accIntervatRefund => 'Demander le remboursement de la TVA';

  @override
  String get accIntervatNoListing =>
      'Il n’y a pas de clients pour le listing annuel';

  @override
  String get accIntervatReplaces => 'Remplace le dépôt avec cette référence';

  @override
  String get accIntervatReplacesHint =>
      'Uniquement pour corriger un dépôt précédent. La référence figure sur l’accusé de réception d’Intervat.';

  @override
  String get accIntervatMake => 'Créer le fichier';

  @override
  String get finNature => 'Type d’achat';

  @override
  String get finNatureAutomatic => 'Selon le produit';

  @override
  String get finNatureGoods => 'Marchandises et matières';

  @override
  String get finNatureOtherGoods => 'Autres biens';

  @override
  String get finNatureServices => 'Services';

  @override
  String get finNatureInvestment => 'Biens d’investissement';

  @override
  String get accReportWithoutGrid => 'Sur des comptes de TVA sans grille';

  @override
  String get accReportWithoutGridHint =>
      'Des écritures manuelles, comme le paiement de la TVA, ou des correspondances de TVA sans grilles.';

  @override
  String accReportTruncated(int count) {
    return 'Seules les $count premières lignes sont affichées.';
  }

  @override
  String get tplDocFinancialReport => 'Rapport financier';

  @override
  String get accReportLedgerResult => 'Résultat dans la comptabilité';

  @override
  String get accReportLedgerScope =>
      'Le détail d\'un compte montre toutes ses écritures de ces jours, pas seulement celles de la valeur analytique.';

  @override
  String get accReportCashFlow => 'Flux de trésorerie';

  @override
  String get rsSourceFinancial => 'Rapport financier';

  @override
  String get rsPeriodLastFiscal => 'La dernière période terminée';

  @override
  String get rsPeriodYearToDate => 'L\'exercice jusqu\'à cette période incluse';

  @override
  String get rsPeriodLastYear => 'Le dernier exercice terminé';

  @override
  String get accAssets => 'Immobilisations';

  @override
  String get accNewAsset => 'Nouvelle immobilisation';

  @override
  String get accAssetCategories => 'Catégories d\'immobilisations';

  @override
  String get accNewAssetCategory => 'Nouvelle catégorie';

  @override
  String get accAssetNoCategory =>
      'Il n\'y a pas encore de catégorie d\'immobilisations. Ajoutez-en une sous Comptabilité > Immobilisations > Catégories d\'immobilisations.';

  @override
  String get accAssetAccount => 'Compte d\'immobilisation';

  @override
  String get accDepreciationAccount => 'Compte d\'amortissements cumulés';

  @override
  String get accDepreciationExpense => 'Compte de charges';

  @override
  String get accAssetStart => 'En service depuis';

  @override
  String get accSalvageValue => 'Valeur résiduelle';

  @override
  String get accAssetMethod => 'Méthode';

  @override
  String get accMethodStraight => 'Linéaire';

  @override
  String get accMethodDeclining => 'Dégressif';

  @override
  String get accLifeMonths => 'Durée d\'utilisation en mois';

  @override
  String get accDecliningRate => 'Taux par an (%)';

  @override
  String get accDecliningRateHint => 'Vide : deux fois le taux linéaire';

  @override
  String get accProration => 'Premier mois';

  @override
  String get accProrationMonth => 'Compte en entier';

  @override
  String get accProrationDay => 'Compte par jour';

  @override
  String get accAssetFromAccount => 'Acheté sur le compte';

  @override
  String get accAssetFromAccountHint =>
      'L\'activation transfère la valeur de ce compte vers le compte d\'immobilisation. Laissez vide si elle s\'y trouve déjà.';

  @override
  String get accPriorDepreciation => 'Amorti auparavant, hors de TradoCraft';

  @override
  String get accPriorUntil => 'Amorti auparavant jusqu\'au';

  @override
  String get accDepreciated => 'Amorti';

  @override
  String get accBookValue => 'Valeur comptable';

  @override
  String get accAssetEntry => 'Écriture';

  @override
  String get accAssetActivate => 'Activer';

  @override
  String accAssetActivateAsk(String number) {
    return 'Activer $number ? Sa valeur et sa date de début sont alors fixées et ses amortissements peuvent être comptabilisés.';
  }

  @override
  String get accAssetToDraft => 'Remettre en brouillon';

  @override
  String accAssetToDraftAsk(String number) {
    return 'Remettre $number en brouillon ? L\'écriture qui a transféré sa valeur, s\'il y en a une, est extournée.';
  }

  @override
  String get accAssetUndo => 'Annuler le dernier mois';

  @override
  String accAssetUndoAsk(String date) {
    return 'Annuler l\'amortissement du $date ? L\'écriture est extournée.';
  }

  @override
  String accAssetDeleteAsk(String number) {
    return 'Supprimer $number ?';
  }

  @override
  String get accAssetOtherDate => 'Autre date pour l\'écriture';

  @override
  String get accDepreciation => 'Amortissement';

  @override
  String get accDepreciationHint =>
      'Comptabilise une écriture par immobilisation et par mois, pour chaque mois qui ne l\'est pas encore.';

  @override
  String accDepreciationThrough(String date) {
    return 'Jusqu\'au $date inclus';
  }

  @override
  String get accDepreciationMonth => 'Mois se terminant le';

  @override
  String accDepreciationMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count mois',
      one: '1 mois',
    );
    return '$_temp0';
  }

  @override
  String accDepreciationTotal(String amount) {
    return 'Total : $amount';
  }

  @override
  String get accDepreciationNothing => 'Il n\'y a rien à comptabiliser.';

  @override
  String accDepreciationDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count écritures comptabilisées',
      one: '1 écriture comptabilisée',
    );
    return '$_temp0';
  }

  @override
  String get accDepreciationPlanned => 'Prévu';

  @override
  String get accDepreciationAutomatic =>
      'Comptabiliser automatiquement chaque mois';

  @override
  String get accDepreciationAutomaticHint =>
      'À la fin d\'un mois, son amortissement est comptabilisé au nom de la personne qui active ceci.';

  @override
  String get accDepreciationProblem =>
      'La dernière exécution automatique n\'a pas pu tout faire :';

  @override
  String get accAssetFromLine => 'Créer une immobilisation';

  @override
  String get accAssetPerUnit => 'Une immobilisation par unité';

  @override
  String accAssetsMade(String numbers) {
    return 'Ajoutées comme brouillons : $numbers';
  }

  @override
  String get accAssetDispose => 'Vendre ou sortir';

  @override
  String get accAssetDisposed => 'Vendue ou sortie';

  @override
  String get accAssetDisposedOn => 'Jour de sortie';

  @override
  String get accAssetProceeds => 'Vendue pour, hors TVA';

  @override
  String get accAssetProceedsHint =>
      'Laissez ce champ vide si elle a été mise au rebut.';

  @override
  String get accAssetProceedsAccount => 'La vente est comptabilisée sur';

  @override
  String get accAssetProceedsAccountHint =>
      'En général le compte de produits de la facture de vente. Le prix passe de là au bénéfice ou à la perte sur l\'immobilisation.';

  @override
  String accAssetDisposalDepreciation(String amount) {
    return 'Amortissement comptabilisé d\'abord : $amount';
  }

  @override
  String accAssetDisposalBookValue(String amount) {
    return 'Valeur comptable alors : $amount';
  }

  @override
  String accAssetDisposalGain(String amount) {
    return 'Bénéfice : $amount';
  }

  @override
  String accAssetDisposalLoss(String amount) {
    return 'Perte : $amount';
  }

  @override
  String get accAssetResult => 'Bénéfice ou perte';

  @override
  String get accAssetDisposalEntry => 'Écriture de sortie';

  @override
  String get accAssetDisposalUndo => 'Annuler la sortie';

  @override
  String accAssetDisposalUndoAsk(String number) {
    return 'Annuler la sortie de $number ? Son écriture et l\'amortissement comptabilisé avec elle sont extournés, et l\'immobilisation redevient active.';
  }

  @override
  String get accAssetGainAccount => 'Compte de bénéfice sur cession';

  @override
  String get accAssetLossAccount => 'Compte de perte sur sortie';

  @override
  String get accReportFixedAssets => 'Tableau d\'amortissement';

  @override
  String get whPickLists => 'Listes de prélèvement';

  @override
  String get whPickList => 'Liste de prélèvement';

  @override
  String get whWavePlan => 'Planifier le prélèvement';

  @override
  String get whWaveCreate => 'Créer les listes';

  @override
  String get whWaveHelp =>
      'Choisissez les bons de livraison à prélever en une tournée. Seuls les bons planifiés dont des lignes ne sont pas encore sur une liste sont affichés.';

  @override
  String get whWaveSplit => 'Une liste par zone';

  @override
  String get whWaveSplitHelp =>
      'Pour que plusieurs personnes prélèvent en même temps';

  @override
  String whWaveMade(String numbers) {
    return 'Créé : $numbers';
  }

  @override
  String get whWaveNothing => 'Rien à prélever.';

  @override
  String get whWave => 'Vague';

  @override
  String get whZone => 'Zone';

  @override
  String get whAllZones => 'Toutes les zones';

  @override
  String get whAllWarehouses => 'Tous les entrepôts';

  @override
  String whPlannedFrom(String date) {
    return 'À partir du $date';
  }

  @override
  String whPlannedTo(String date) {
    return 'Jusqu’au $date';
  }

  @override
  String get whLinesToPick => 'À prélever';

  @override
  String get whAssignedTo => 'Prélevé par';

  @override
  String get whAnybody => 'Tout le monde';

  @override
  String get whMine => 'Qui me sont attribuées';

  @override
  String get whTake => 'Je prélève cette liste';

  @override
  String get whStatusOpen => 'ouverte';

  @override
  String get whStatusCompleted => 'terminée';

  @override
  String get whProgress => 'Avancement';

  @override
  String get whLinePicked => 'prélevé';

  @override
  String whLineShort(String picked, String asked) {
    return 'manquant : $picked prélevés sur $asked';
  }

  @override
  String get whLineReleased => 'libérée';

  @override
  String whScanLocation(String location) {
    return 'Scannez l’emplacement $location';
  }

  @override
  String whScanProduct(String product) {
    return 'Scannez $product';
  }

  @override
  String whScanLot(String lot) {
    return 'Scannez le lot $lot';
  }

  @override
  String get whScanAnyLot => 'Scannez le lot';

  @override
  String get whScanSerial => 'Scannez le numéro de série';

  @override
  String whWrongLocation(String location) {
    return 'Mauvais emplacement : ce prélèvement se trouve à $location.';
  }

  @override
  String whLocationFirst(String location) {
    return 'Scannez d’abord l’emplacement $location.';
  }

  @override
  String whWrongLot(String lot) {
    return 'Mauvais lot : prenez le lot $lot.';
  }

  @override
  String whWrongSerial(String serial) {
    return 'Mauvaise unité : prenez le numéro de série $serial.';
  }

  @override
  String whTooMany(String quantity) {
    return 'Plus que demandé : seulement $quantity à prélever.';
  }

  @override
  String whCounted(String counted, String asked) {
    return '$counted sur $asked scannés';
  }

  @override
  String whPickedAll(String quantity) {
    return '$quantity prélevés';
  }

  @override
  String get whPickLess => 'Moins trouvé';

  @override
  String get whSkip => 'Plus tard';

  @override
  String get whFoundQuantity => 'Combien avez-vous prélevé ?';

  @override
  String get whShortReason => 'Pourquoi est-ce moins ?';

  @override
  String get whReasonNotFound => 'Introuvable';

  @override
  String get whReasonTooFew => 'Pas assez sur place';

  @override
  String get whReasonDamaged => 'Endommagé';

  @override
  String get whReasonOther => 'Autre';

  @override
  String get whShortRest => 'Et le reste ?';

  @override
  String get whBackOrder => 'Livrer plus tard';

  @override
  String get whBackOrderHelp =>
      'Il reste ouvert sur la commande pour une prochaine livraison.';

  @override
  String get whReallocate => 'Chercher ailleurs';

  @override
  String get whReallocateHelp =>
      'Ce qui est en stock ailleurs est ajouté à cette liste.';

  @override
  String whReallocated(String quantity) {
    return '$quantity trouvés ailleurs et ajoutés à la liste';
  }

  @override
  String get whNothingElsewhere =>
      'Rien trouvé ailleurs : cela reste ouvert sur la commande.';

  @override
  String get whListDone => 'Tout est fait sur cette liste.';

  @override
  String get whListClose => 'Clôturer la liste';

  @override
  String get whListCloseConfirm =>
      'Les lignes pas encore prélevées sont libérées pour une autre liste.';

  @override
  String get whPack => 'Emballer';

  @override
  String get whPackages => 'Colis';

  @override
  String whPackage(int position) {
    return 'Colis $position';
  }

  @override
  String get whNewPackage => 'Nouveau colis';

  @override
  String get whPackageType => 'Type';

  @override
  String get whTypeBox => 'Carton';

  @override
  String get whTypePallet => 'Palette';

  @override
  String get whTypeCrate => 'Caisse';

  @override
  String get whTypeEnvelope => 'Enveloppe';

  @override
  String get whTypeOther => 'Autre';

  @override
  String get whWeight => 'Poids (kg)';

  @override
  String get whLength => 'Longueur (cm)';

  @override
  String get whWidth => 'Largeur (cm)';

  @override
  String get whHeight => 'Hauteur (cm)';

  @override
  String get whSscc => 'SSCC';

  @override
  String get whSsccHelp =>
      '18 chiffres ; scannez l’étiquette ou saisissez-le. Facultatif.';

  @override
  String get whSsccGenerate => 'Générer un SSCC';

  @override
  String get whPackageRemove => 'Supprimer le colis';

  @override
  String get whPackageRemoveConfirm => 'Son contenu devra être remballé.';

  @override
  String get whPackageEmpty => 'Vide';

  @override
  String get whToPack => 'À emballer';

  @override
  String whPackedOf(String packed, String quantity) {
    return '$packed sur $quantity emballés';
  }

  @override
  String whPackRest(int position) {
    return 'Le reste dans le colis $position';
  }

  @override
  String whPackedInto(String product, int position) {
    return '$product dans le colis $position';
  }

  @override
  String whPackingInto(int position) {
    return 'Scannez dans le colis $position';
  }

  @override
  String whPackedAlready(String product) {
    return '$product est entièrement emballé.';
  }

  @override
  String get whStillToPick => 'encore à prélever';

  @override
  String get whPackComplete => 'Tout est emballé.';

  @override
  String get whPackingSlips => 'Listes de colisage';

  @override
  String get whPackageLabels => 'Étiquettes de colis';

  @override
  String get whScanTracking =>
      'Scannez ou saisissez le numéro de suivi du transporteur.';

  @override
  String whBeingPicked(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count lignes sont encore à prélever sur une liste. Les lignes ne peuvent pas changer d’ici là.',
      one: '1 ligne est encore à prélever sur une liste. Les lignes ne peuvent pas changer d’ici là.',
    );
    return '$_temp0';
  }

  @override
  String get whPickSequence => 'Ordre de prélèvement';

  @override
  String get whPickSequenceHelp =>
      'Les listes suivent ces numéros du plus petit au plus grand ; 0 vient en dernier.';

  @override
  String get whPickSequenceInvalid =>
      'Saisissez un nombre entier de 0 ou plus.';

  @override
  String get putAwayTitle => 'Mise en stock';

  @override
  String get putAwayRules => 'Règles de mise en stock';

  @override
  String get putAwayRulesHelp =>
      'La règle du produit passe d’abord, puis celle de sa famille, puis celle pour tout. Sans règle, le produit va là où il se trouve déjà.';

  @override
  String get putAwayNewRule => 'Nouvelle règle';

  @override
  String get putAwayNoRules => 'Il n’y a pas encore de règles.';

  @override
  String get putAwayGoods => 'Pour';

  @override
  String get putAwayFamily => 'Famille de produits';

  @override
  String get putAwayEverything => 'Tout';

  @override
  String get putAwayOrder => 'Ordre';

  @override
  String get putAwayOrderHelp =>
      'Les règles pour les mêmes marchandises sont essayées dans l’ordre croissant.';

  @override
  String get putAwayRuleIncomplete =>
      'Choisissez pour quoi vaut la règle et la destination.';

  @override
  String get putAwayNoPlace => 'Choisissez la destination.';

  @override
  String get putAwayNoProposal =>
      'Aucune règle n’indique un emplacement libre. Choisissez-en un.';

  @override
  String get putAwayNothing => 'Rien n’attend d’être mis en stock.';

  @override
  String get putAwayNoReceiving =>
      'Cet entrepôt n’a pas d’emplacement de réception. Donnez le type Réception à un emplacement sous Entrepôts.';

  @override
  String get putAwayScanGoods => 'Scannez la marchandise';

  @override
  String get putAwayScanPlace => 'Scannez l’emplacement';

  @override
  String get putAwayGoodsFirst =>
      'Scannez ou choisissez d’abord la marchandise.';

  @override
  String get putAwayWrongPlace =>
      'On n’y met pas de marchandise en stock : ce n’est pas un emplacement de stockage, de prélèvement ou de quarantaine de cet entrepôt.';

  @override
  String get locationPurposeLabel => 'Type';

  @override
  String get locationPurposeReceiving => 'Réception';

  @override
  String get locationPurposeStorage => 'Stockage';

  @override
  String get locationPurposePicking => 'Prélèvement';

  @override
  String get locationPurposePacking => 'Emballage';

  @override
  String get locationPurposeShipping => 'Expédition';

  @override
  String get locationPurposeQuarantine => 'Quarantaine';

  @override
  String get locationReceivingHelp =>
      'La marchandise arrive ici et attend d’être mise en stock.';

  @override
  String get locationQuarantineHelp =>
      'Le stock ici ne peut pas être réservé, expédié ou utilisé.';

  @override
  String get locationMaxQuantity => 'Unités de stock maximum';

  @override
  String get locationMaxWeight => 'Poids maximum (kg)';

  @override
  String get locationMaxVolume => 'Volume maximum (m³)';

  @override
  String get locationLimitHelp =>
      'Vide : pas de limite. Seule la mise en stock respecte les limites. Un produit sans poids ou dimensions ne compte pas pour cette limite, mais compte toujours pour les unités.';

  @override
  String get locationMixedProducts => 'Accepte plusieurs produits';

  @override
  String get locationMixedLots => 'Accepte plusieurs lots d’un produit';

  @override
  String putAwayNotHere(String code) {
    return '$code n’attend pas d’être mis en stock ici.';
  }

  @override
  String putAwayOtherPlace(String place) {
    return '$place n’est pas l’emplacement proposé. Scannez-le à nouveau ou appuyez sur le bouton pour l’utiliser.';
  }

  @override
  String putAwayReserved(String amount) {
    return '$amount réservé pour des commandes reste ici';
  }

  @override
  String putAwayAnyOf(String zone) {
    return 'Tout emplacement de la zone $zone';
  }

  @override
  String putAwayDone(String goods, String place) {
    return '$goods mis en stock à $place';
  }

  @override
  String get whGs1Prefix => 'Préfixe entreprise GS1';

  @override
  String get whGs1PrefixHelp =>
      '4 à 12 chiffres, de votre adhésion GS1. Nécessaire uniquement pour générer des SSCC pour les étiquettes de colis.';

  @override
  String get tplDocPackingSlip => 'Liste de colisage';

  @override
  String get tplDocPackageLabels => 'Étiquettes de colis';

  @override
  String whWrongProduct(String product) {
    return 'Mauvais produit : prenez $product.';
  }

  @override
  String get accBudget => 'Budget';

  @override
  String get accBudgets => 'Budgets';

  @override
  String get accNewBudget => 'Nouveau budget';

  @override
  String get accBudgetApproved => 'Approuvé';

  @override
  String get accBudgetApprove => 'Approuver';

  @override
  String accBudgetApproveAsk(String name) {
    return 'Approuver le budget $name ? Il ne peut plus changer, et les rapports de son exercice l’utilisent sauf si vous en choisissez un autre.';
  }

  @override
  String get accBudgetToDraft => 'Remettre en brouillon';

  @override
  String accBudgetToDraftAsk(String name) {
    return 'Remettre le budget $name en brouillon ? Les rapports ne l’utilisent alors plus d’eux-mêmes.';
  }

  @override
  String accBudgetDeleteAsk(String name) {
    return 'Supprimer le budget $name avec toutes ses lignes ?';
  }

  @override
  String get accBudgetCopy => 'Copier';

  @override
  String get accBudgetCopyFrom => 'Copier les lignes de';

  @override
  String get accBudgetRaise => 'Augmenter les montants de';

  @override
  String get accBudgetRaiseHint =>
      'Négatif pour les baisser ; vide pour les garder.';

  @override
  String get accBudgetIncome => 'Produits';

  @override
  String get accBudgetExpense => 'Charges';

  @override
  String get accBudgetResult => 'Résultat';

  @override
  String get accBudgetActual => 'Réel';

  @override
  String get accBudgetDifference => 'Écart';

  @override
  String get accBudgetPercentage => '% du budget';

  @override
  String get accBudgetAddLine => 'Ajouter une ligne';

  @override
  String get accBudgetLine => 'Ligne de budget';

  @override
  String get accBudgetNoLines => 'Ce budget n’a pas encore de lignes.';

  @override
  String get accBudgetAnalytics => 'Comptes analytiques';

  @override
  String get accBudgetPerYear => 'Par exercice';

  @override
  String get accBudgetPerPeriod => 'Par période';

  @override
  String get accBudgetYearAmount => 'Montant de l’exercice';

  @override
  String get accBudgetYearHint => 'Réparti également sur les périodes.';

  @override
  String get accBudgetImport => 'Importer des lignes de budget';

  @override
  String get accReportBudget => 'Budget et réel';

  @override
  String get accReportLatestBudget => 'Dernier approuvé';

  @override
  String get accLedgerAnalyticOnly => 'Seulement la valeur analytique choisie';

  @override
  String get accLedgerWithoutOnly => 'Seulement sans valeur analytique';

  @override
  String get impEntityBudgetLines => 'Lignes de budget';

  @override
  String get accLedgerNoClosing => 'Sans écritures de clôture';

  @override
  String get analyticChoose => 'Choisir';

  @override
  String purchBudgetOver(String name, String amount) {
    return '$name dépasse son budget de $amount';
  }

  @override
  String purchBudgetDetail(String budget, String used, String order) {
    return 'Budget $budget, déjà comptabilisé et commandé $used, cette commande $order';
  }

  @override
  String purchBudgetCheckFailed(String error) {
    return 'Le budget n’a pas pu être vérifié : $error';
  }

  @override
  String get purchBudgetConfirm => 'Approuver quand même cette commande ?';

  @override
  String get accReportOrderBudget => 'Budget avec commandes';

  @override
  String get accOrderBudgetReceived => 'Reçu';

  @override
  String get accOrderBudgetOpen => 'Reste à recevoir';

  @override
  String get accOrderBudgetAvailable => 'Disponible';

  @override
  String get accOrderBudgetHint =>
      'Charges de toute l’année, avec les commandes de cette année à leurs prix hors TVA. Les marchandises reçues sont en stock, pas dans les charges réelles. Si vous les comptabilisez ensuite en charge du même projet, elles comptent deux fois.';

  @override
  String get accOrderBudgetEmpty =>
      'Rien de prévu, comptabilisé ou commandé cette année.';

  @override
  String get accCostCentres => 'Centres de coûts';

  @override
  String get accAnalyticAccounts => 'Centres de coûts et projets';

  @override
  String get accNewAnalyticAccount => 'Nouveau centre de coûts ou projet';

  @override
  String get accAnalyticDimension => 'Type';

  @override
  String get accAnalyticActiveHint =>
      'Désactivé, il ne peut plus être choisi. Ce qui y est comptabilisé reste.';

  @override
  String get accYears => 'Exercices';

  @override
  String get accYearNew => 'Nouvel exercice';

  @override
  String get accYearStart => 'Premier jour de l’exercice';

  @override
  String get accYearNone => 'Il n’y a pas encore d’exercice.';

  @override
  String get accYearOpen => 'Ouvert';

  @override
  String get accYearClosed => 'Clôturé';

  @override
  String get accYearLocked => 'Verrouillé';

  @override
  String accYearResult(String amount) {
    return 'résultat $amount';
  }

  @override
  String get accYearClose => 'Clôturer l’exercice';

  @override
  String accYearEntry(String number) {
    return 'Écriture de clôture $number';
  }

  @override
  String get accYearReopen => 'Rouvrir l’exercice';

  @override
  String accYearReopenAsk(String name) {
    return 'Rouvrir $name ? Son écriture de clôture est extournée. Les mois restent clôturés : rouvrez ceux dont vous avez besoin.';
  }

  @override
  String get accYearLock => 'Verrouiller définitivement';

  @override
  String accYearLockAsk(String name) {
    return 'Verrouiller $name définitivement ? Personne ne pourra plus le rouvrir.';
  }

  @override
  String get accPeriodClose => 'Clôturer';

  @override
  String get accPeriodReopen => 'Rouvrir';

  @override
  String get accBookOfRecord => 'TradoCraft est notre comptabilité officielle';

  @override
  String get accBookOfRecordHint =>
      'Désactivé : vos écritures vont vers un autre logiciel comptable, et l’exercice y est clôturé.';

  @override
  String get accBookOfRecordOnAsk =>
      'Faire de TradoCraft votre comptabilité officielle ? Demandez d’abord à votre comptable.';

  @override
  String get accBookOfRecordOffAsk =>
      'Tenir votre comptabilité officielle dans un autre logiciel ? Vous ne pourrez plus clôturer d’exercice ici.';

  @override
  String get accYearCloseHint =>
      'Le résultat de l’exercice est transféré aux capitaux propres et tous ses mois sont clôturés. Les autres soldes passent d’eux-mêmes à l’exercice suivant.';

  @override
  String get accYearIncome => 'Produits';

  @override
  String get accYearExpenses => 'Charges';

  @override
  String accYearProfit(String amount, String account) {
    return 'Bénéfice de $amount vers $account';
  }

  @override
  String accYearLoss(String amount, String account) {
    return 'Perte de $amount vers $account';
  }

  @override
  String get accYearProblems => 'À corriger d’abord :';

  @override
  String get accYearWarnings => 'À vérifier avant de clôturer :';

  @override
  String get accYearIssueExportMode =>
      'TradoCraft n’est pas votre comptabilité officielle. Activez-le sous Exercices, ou clôturez dans votre logiciel comptable.';

  @override
  String get accYearIssueNotEnded => 'L’exercice n’est pas encore terminé.';

  @override
  String get accYearIssueEarlier =>
      'Un exercice antérieur est encore ouvert. Clôturez-le d’abord.';

  @override
  String get accYearIssueDrafts =>
      'Il y a des écritures en brouillon dans cet exercice. Validez-les ou supprimez-les.';

  @override
  String get accYearIssueLedger =>
      'Les soldes ne correspondent pas aux écritures. Demandez à votre administrateur de les reconstruire.';

  @override
  String get accYearIssueAccount =>
      'Aucun compte de capitaux propres n’est défini pour le résultat. Choisissez-en un sous la comptabilisation, à retained_earnings.';

  @override
  String get accYearIssueJournal =>
      'Il n’y a pas de journal actif de type Clôture. Ajoutez-en un sous Journaux.';

  @override
  String get accYearIssueDepreciation =>
      'Des amortissements de cet exercice restent à comptabiliser.';

  @override
  String get accYearIssuePostingOff =>
      'La comptabilisation automatique est désactivée : des factures et des mouvements de stock peuvent manquer.';

  @override
  String get accYearIssueNextYear =>
      'L’exercice suivant n’existe pas encore. Ajoutez-le, sinon rien ne peut être comptabilisé après cet exercice.';

  @override
  String get purchRegimeDomestic => 'TVA sur la facture, ou aucune due';

  @override
  String get purchRegimeReverseCharge => 'Autoliquidation dans notre pays';

  @override
  String get purchRegimeIntraEu => 'Autre pays de l’UE, sans TVA facturée';

  @override
  String get purchRegimeOutsideEu => 'Hors UE, sans TVA facturée';

  @override
  String get finVatRegimeAuto => 'Automatique, selon le pays du fournisseur';

  @override
  String get finVatChargedHint =>
      'Saisissez 0 comme TVA % si le fournisseur n’en a pas facturé.';

  @override
  String get finReverseChargeHint =>
      'Vous devez cette TVA vous-même. Elle est comptabilisée comme due et comme déductible, et ne s’ajoute pas à ce que vous payez au fournisseur.';

  @override
  String get finReverseChargeRate => 'TVA due %';

  @override
  String get finReverseChargeVat => 'TVA due par vous-même';

  @override
  String get accVatDueAccount => 'Compte de la TVA due';

  @override
  String get accVatDeductible => 'Compte de la TVA déductible';

  @override
  String get accDueTags => 'Étiquettes de la TVA due';

  @override
  String get transferTitle => 'Transferts entre entrepôts';

  @override
  String get transferNew => 'Nouveau transfert';

  @override
  String get transferTwoWarehouses => 'Choisissez deux entrepôts différents.';

  @override
  String get transferExpected => 'Attendu le';

  @override
  String get transferLate => 'Ces marchandises auraient déjà dû arriver.';

  @override
  String get transferStatusInTransit => 'en route';

  @override
  String get transferInTransit => 'En route';

  @override
  String get transferSend => 'Envoyer';

  @override
  String transferSendAsk(String from, String to) {
    return 'Les marchandises quittent $from maintenant. Elles sont en route jusqu\'à leur réception à $to.';
  }

  @override
  String get transferCancel => 'Annuler le transfert';

  @override
  String get transferCancelAsk =>
      'Rien n\'a encore été envoyé. Le transfert ne pourra plus être utilisé.';

  @override
  String get transferAdd => 'Ajouter des marchandises';

  @override
  String get transferNoGoods =>
      'Ce transfert ne contient pas encore de marchandises.';

  @override
  String get transferTakenFrom => 'Pris dans';

  @override
  String get transferChooseFrom =>
      'Choisissez d\'où viennent les marchandises.';

  @override
  String get transferScanFrom =>
      'Scannez ou choisissez d\'abord l\'emplacement d\'où viennent les marchandises.';

  @override
  String transferNoStock(String product) {
    return '$product n\'est pas en stock dans cet entrepôt.';
  }

  @override
  String transferAlreadyOnIt(String code) {
    return '$code est déjà sur ce transfert.';
  }

  @override
  String transferNotOnIt(String code) {
    return '$code n\'est pas sur ce transfert.';
  }

  @override
  String get transferSent => 'Envoyé';

  @override
  String get transferReceived => 'reçu';

  @override
  String get transferReturned => 'retourné';

  @override
  String get transferLost => 'perdu';

  @override
  String get transferReceiveInto => 'Reçu dans';

  @override
  String get transferChooseInto =>
      'Choisissez l\'emplacement où les marchandises sont reçues.';

  @override
  String get transferEverything => 'Tout est arrivé';

  @override
  String get transferEnterQuantities =>
      'Saisissez la quantité d\'au moins une ligne.';

  @override
  String transferTooMany(String quantity, String product) {
    return 'Il ne reste que $quantity de $product en route.';
  }

  @override
  String transferCounted(String goods, String quantity, String open) {
    return '$goods : $quantity sur $open';
  }

  @override
  String get transferReturn => 'Renvoyer';

  @override
  String get transferReturnAsk =>
      'Les quantités saisies retournent en stock à l\'emplacement d\'où elles venaient.';

  @override
  String get transferWriteOff => 'Déclarer perdu';

  @override
  String get transferWriteOffHelp =>
      'Les quantités saisies quittent définitivement le stock. Si la comptabilisation automatique est activée, leur valeur est passée en charge.';

  @override
  String get transferLossNote => 'Que s\'est-il passé ?';

  @override
  String get stockReasonTransferSent => 'Envoyé vers un autre entrepôt';

  @override
  String get stockReasonTransferReceived => 'Reçu d\'un autre entrepôt';

  @override
  String get stockReasonTransferReturned => 'Transfert renvoyé';

  @override
  String get stockReasonTransitLoss => 'Perdu en route';

  @override
  String get transferScanAgain =>
      'Ce scan n\'a pas été pris en compte. Terminez d\'abord cette étape, puis scannez à nouveau.';

  @override
  String get transferUnanswered =>
      'Le serveur n\'a pas répondu : la dernière étape est peut-être déjà enregistrée. Réessayez d\'abord ; rien n\'est enregistré deux fois.';

  @override
  String get stockValueTitle => 'Valeur du stock';

  @override
  String stockValueOn(String date) {
    return 'Au $date';
  }

  @override
  String get stockValueTotal => 'Valeur totale';

  @override
  String get stockAverageCost => 'Coût moyen';

  @override
  String get stockValueHint =>
      'Ce que les marchandises en stock ont coûté, y compris celles en route entre entrepôts.';

  @override
  String stockValueNoCost(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count produits en stock n’ont pas de coût : le total peut être trop bas.',
      one: '1 produit en stock n’a pas de coût : le total peut être trop bas.',
    );
    return '$_temp0';
  }

  @override
  String get stockValueNone => 'Aucun stock ce jour-là';

  @override
  String get stockNoCost => 'Pas de coût';

  @override
  String get stockCostTitle => 'Prix de revient';

  @override
  String get stockCostNoChanges => 'Rien n’a encore changé le prix de revient';

  @override
  String stockCostChanged(String before, String after) {
    return 'Coût moyen $before → $after';
  }

  @override
  String stockCostSame(String cost) {
    return 'Le coût moyen reste $cost';
  }

  @override
  String stockCostFirst(String cost) {
    return 'Coût moyen $cost';
  }

  @override
  String get stockCostNothingLeft => 'Plus rien en stock';

  @override
  String stockCostDifference(String amount) {
    return '$amount pour des marchandises déjà sorties';
  }

  @override
  String get stockCostReasonInvoice => 'Prix sur la facture fournisseur';

  @override
  String get stockCostReasonLanded => 'Frais supplémentaires';

  @override
  String get stockCostReasonOpening => 'Valeur d’ouverture';

  @override
  String get stockCostKeepsChanging =>
      'Des mouvements sont en cours d’enregistrement, la liste n’a donc pas pu être relue. Réessayez.';

  @override
  String get replenishTitle =>
      'Réapprovisionner les emplacements de prélèvement';

  @override
  String get replenishConfirm => 'Déplacer';

  @override
  String replenishDone(String goods, String place) {
    return '$goods déplacé vers $place';
  }

  @override
  String replenishTake(String product, String from, String to) {
    return '$product : de $from à $to';
  }

  @override
  String replenishNotHere(String code) {
    return '$code n\'est pas dans cette liste.';
  }

  @override
  String replenishHolds(String quantity, String min) {
    return 'contient $quantity, minimum $min';
  }

  @override
  String get replenishNoRoom =>
      'il y en a encore au stockage, mais cela ne rentre pas ici';

  @override
  String get replenishNoStock => 'pas assez de stock libre au stockage';

  @override
  String get replenishNothing =>
      'Aucun emplacement avec un minimum n\'est à réapprovisionner.';

  @override
  String get replenishLevels => 'Minimum et maximum';

  @override
  String get replenishLevelsHelp =>
      'Quand un emplacement de prélèvement contient moins que le minimum d\'un produit, des déplacements depuis le stockage sont proposés pour le remplir jusqu\'au maximum.';

  @override
  String get replenishNoLevels =>
      'Aucun minimum ni maximum n\'est encore défini.';

  @override
  String get replenishNoPicking =>
      'Cet entrepôt n\'a pas d\'emplacement de prélèvement. Choisissez le type Prélèvement pour un emplacement, sous Entrepôts.';

  @override
  String get replenishNewLevel => 'Ajouter un produit';

  @override
  String get replenishPickingLocation => 'Emplacement de prélèvement';

  @override
  String get replenishMin => 'Minimum';

  @override
  String get replenishMax => 'Maximum';

  @override
  String get replenishLevelIncomplete =>
      'Choisissez un produit et un emplacement de prélèvement.';

  @override
  String get replenishMinMax =>
      'Saisissez un minimum supérieur à 0 et un maximum qui n\'est pas inférieur.';

  @override
  String get countPlanTitle => 'Comptages planifiés';

  @override
  String get countPlanHelp =>
      'Les produits reçoivent une classe selon la valeur de ce qui en a été consommé. Chaque classe est comptée une fois dans son nombre de jours, et chaque jour ouvrable un comptage est créé avec une partie de ce qui est à compter. Les produits avec numéro de série ne sont pas planifiés ; comptez-les séparément.';

  @override
  String get countPlanNone =>
      'Aucun comptage n\'est encore planifié pour cet entrepôt.';

  @override
  String get countPlanPaused => 'Aucun comptage n\'est créé automatiquement.';

  @override
  String get countPlanSettings => 'Paramètres';

  @override
  String get countPlanActive => 'Créer un comptage chaque jour ouvrable';

  @override
  String get countPlanMonths => 'Consommation des derniers mois';

  @override
  String get countPlanAShare => 'Classe A jusqu\'à % de la valeur';

  @override
  String get countPlanBShare => 'Classe B jusqu\'à % de la valeur';

  @override
  String countPlanDays(String name) {
    return 'Compter la classe $name tous les (jours)';
  }

  @override
  String get countPlanInvalid =>
      'Indiquez des mois (1 à 36) et des jours (1 à 1095) entiers, et des pourcentages supérieurs à 0 et jusqu\'à 100, la classe A étant inférieure à la classe B.';

  @override
  String get countPlanNow => 'Créer un comptage maintenant';

  @override
  String countPlanOpen(String number) {
    return 'Ouvrir le comptage $number';
  }

  @override
  String countPlanClass(String name) {
    return 'Classe $name';
  }

  @override
  String countPlanProgress(int due, int places, int perDay, int days) {
    return '$due emplacements sur $places à compter · $perDay par jour ouvrable · tous les $days jours';
  }

  @override
  String countPlanProducts(int count) {
    return '$count produits';
  }

  @override
  String countPlanClassified(String date) {
    return 'Classes du $date';
  }

  @override
  String countPlanOlder(String share) {
    return '$share % de la valeur date d\'avant le coût moyen et utilise le coût standard de l\'époque.';
  }

  @override
  String countPlanUnknown(int count) {
    return '$count produit(s) consommé(s) sans coût connu. Vérifiez leur classe.';
  }

  @override
  String countPlanUnknownUse(String quantity) {
    return 'consommé sans coût connu : $quantity';
  }

  @override
  String countPlanUsed(String value) {
    return 'consommé : $value';
  }

  @override
  String countPlanAuto(String name) {
    return 'Automatique ($name)';
  }

  @override
  String get countPlanAllClasses => 'Toutes les classes';

  @override
  String get countPlanNoCost => 'Sans coût connu';

  @override
  String get countPlanned => 'Planifié';

  @override
  String get countBlind => 'Vous comptez sans voir ce qui est attendu.';

  @override
  String get countCheck => 'Vérifier';

  @override
  String get countChecked => 'Rien ne doit être recompté.';

  @override
  String countRecount(int count) {
    return '$count ligne(s) doivent être recomptées.';
  }

  @override
  String get countAgain => 'À recompter';

  @override
  String get countTwice => 'Compté deux fois';

  @override
  String countFirst(String quantity) {
    return 'Premier comptage : $quantity';
  }

  @override
  String get countPlanTolerance => 'Recompter quand l\'écart dépasse';

  @override
  String get countPlanTolerancePercent => '% du stock (vide : non vérifié)';

  @override
  String countPlanToleranceValue(String currency) {
    return 'Valeur en $currency (vide : non vérifiée)';
  }

  @override
  String get countPlanToleranceInvalid =>
      'Indiquez un pourcentage jusqu\'à 100 et une valeur de 0 ou plus, ou laissez-les vides.';

  @override
  String get accuracyTitle => 'Exactitude du stock';

  @override
  String get accuracyHelp =>
      'Combien de fois le stock du système correspondait exactement au comptage, selon les comptages comptabilisés.';

  @override
  String get accuracyNone => 'Rien n\'a été compté pendant cette période.';

  @override
  String accuracyMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count derniers mois',
      one: 'Dernier mois',
    );
    return '$_temp0';
  }

  @override
  String get accuracyAllWarehouses => 'Tous les entrepôts';

  @override
  String accuracyShare(String share) {
    return '$share % exact';
  }

  @override
  String accuracyLines(int correct, int counted) {
    return '$correct lignes sur $counted';
  }

  @override
  String accuracyRecounted(int count) {
    return '$count comptées deux fois';
  }

  @override
  String accuracySurplus(String value) {
    return 'surplus $value';
  }

  @override
  String accuracyShortage(String value) {
    return 'manquant $value';
  }

  @override
  String get accuracyByClass => 'Par classe';

  @override
  String get accuracyByMonth => 'Par mois';

  @override
  String get accuracyProducts => 'Produits avec les plus grands écarts';

  @override
  String get serialCountTitle => 'Comptages de numéros de série';

  @override
  String get serialCountNew => 'Nouveau comptage de numéros de série';

  @override
  String get serialCountHelp =>
      'Scannez chaque unité avec un numéro de série à un emplacement. Le comptage montre ensuite ce qui manque et ce qui devrait être ailleurs.';

  @override
  String get serialCountLocationRequired => 'Choisissez un emplacement.';

  @override
  String get serialCountScanned => 'Scannées';

  @override
  String get serialCountBlind =>
      'Scannez chaque unité que vous voyez. Un administrateur des stocks voit ce qui manque.';

  @override
  String serialCountOtherLocation(String scanned, String location) {
    return 'Ceci est $scanned. Le comptage concerne $location.';
  }

  @override
  String serialCountAgain(String serial) {
    return '$serial a déjà été scannée.';
  }

  @override
  String serialCountChooseLocation(String serial) {
    return 'Choisissez où se trouve $serial.';
  }

  @override
  String serialCountPostConfirm(int found, int scrapped, int moved, int kept) {
    return 'Trouvées et enregistrées à cet emplacement : $found. Manquantes : $scrapped mises au rebut, $moved déplacées, $kept inchangées.';
  }

  @override
  String get serialGroupMissing => 'Manquantes';

  @override
  String get serialGroupToBook =>
      'Trouvées, seront enregistrées à cet emplacement';

  @override
  String get serialGroupFound => 'Trouvées, pas ici selon le système';

  @override
  String get serialGroupNotBooked => 'Scannées, rien n\'est enregistré';

  @override
  String get serialGroupHere => 'À leur place';

  @override
  String get serialGroupLeft => 'Parties pendant le comptage';

  @override
  String get serialAllMissing => 'Toutes les unités manquantes';

  @override
  String get serialKeep => 'Laisser tel quel';

  @override
  String get serialWriteOff => 'Mettre au rebut';

  @override
  String get serialMoveElsewhere => 'Elle est à un autre emplacement';

  @override
  String get serialWrittenOff => 'Mise au rebut';

  @override
  String serialMovedTo(String location) {
    return 'Déplacée vers $location';
  }

  @override
  String get serialMissing => 'Pas scannée';

  @override
  String serialElsewhere(String location) {
    return 'À $location selon le système';
  }

  @override
  String get serialUnlocated => 'En stock, mais sans emplacement';

  @override
  String get serialScrappedBefore => 'Avait été mise au rebut';

  @override
  String serialUnavailable(String status) {
    return '$status selon le système : vérifiez ce qui s\'est passé';
  }

  @override
  String get serialOnItsWay => 'en route vers un autre entrepôt';

  @override
  String get serialMoved =>
      'Déplacée après avoir été scannée. Scannez-la de nouveau si elle est encore ici.';

  @override
  String get serialLeft => 'A quitté cet emplacement pendant le comptage';

  @override
  String get serialHere => 'À sa place';

  @override
  String get serialUnscan => 'Annuler ce scan';

  @override
  String get lotsTitle => 'Lots';

  @override
  String get lotStatusAvailable => 'Disponible';

  @override
  String get lotStatusQuarantine => 'En quarantaine';

  @override
  String get lotStatusBlocked => 'Bloqué';

  @override
  String get lotToQuarantine => 'Mettre en quarantaine';

  @override
  String get lotBlock => 'Bloquer';

  @override
  String get lotRelease => 'Libérer';

  @override
  String get lotReason => 'Motif';

  @override
  String get lotReasonRequired => 'Indiquez un motif.';

  @override
  String get lotRestrictedHelp =>
      'Ce lot compte dans le stock, mais ne peut être ni réservé, ni expédié, ni utilisé. Il peut être déplacé, compté et mis au rebut.';

  @override
  String lotReservedHelp(String quantity) {
    return '$quantity est réservé dans ce lot et ne couvre rien. Réservez à nouveau sur les commandes pour prendre un autre stock.';
  }

  @override
  String get lotReleaseHelp => 'Un administrateur des stocks peut le libérer.';

  @override
  String get lotHistory => 'Ce qui a été décidé';

  @override
  String get lotArrivedInQuarantine => 'Arrivé en quarantaine';

  @override
  String get lotRulesTitle => 'Quarantaine à la réception';

  @override
  String get lotRulesHelp =>
      'Les nouveaux lots de ces produits et de ces fournisseurs commencent en quarantaine. Les lots existants gardent leur statut.';

  @override
  String get lotRulesNone => 'Aucun lot ne commence en quarantaine.';

  @override
  String get lotRuleProduct => 'Ajouter un produit';

  @override
  String get lotRuleSupplier => 'Ajouter un fournisseur';

  @override
  String get traceTitle => 'Traçabilité';

  @override
  String get traceCustomers => 'Clients qui l’ont reçu';

  @override
  String get traceNoCustomers => 'Aucun client ne l’a reçu.';

  @override
  String get traceInAndOut => 'Entrées et sorties de stock';

  @override
  String get traceNoMoves => 'Rien n’est entré ni sorti.';

  @override
  String get traceMadeOf => 'De quoi il est fait';

  @override
  String get traceNoSources =>
      'Aucune pièce avec un numéro de lot ou de série n’est connue.';

  @override
  String get traceUsedIn => 'Dans quoi il a été utilisé';

  @override
  String get traceNoUses => 'Il n’a été utilisé dans rien.';

  @override
  String get traceIn => 'Entrée en stock';

  @override
  String get traceOut => 'Sortie de stock';

  @override
  String traceMadeWith(String what) {
    return 'Fait avec $what';
  }

  @override
  String traceUsedFor(String what) {
    return 'Utilisé pour $what';
  }

  @override
  String traceRemoved(String date) {
    return 'retiré le $date';
  }

  @override
  String get traceUntracked =>
      'N’a ni lot ni numéro de série et ne peut donc pas être suivi plus loin.';

  @override
  String get traceOpenEnds =>
      'Une partie est entrée dans des produits sans lot ni numéro de série. On ne sait pas qui les a reçus.';

  @override
  String traceWithoutCustomer(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          'Il est sorti $count fois sans indication de client, par exemple pour une réparation.',
      one: 'Il est sorti une fois sans indication de client, par exemple pour une réparation.',
    );
    return '$_temp0';
  }

  @override
  String get traceHidden =>
      'Certains numéros ou noms sont omis, car vous ne pouvez pas les voir.';

  @override
  String get traceTruncated =>
      'Ce n’est pas tout : il y a trop de lots et d’unités à suivre.';

  @override
  String get stockReasonOpeningBalance => 'Stock initial';

  @override
  String get recallsTitle => 'Rappels';

  @override
  String get recallTitle => 'Rappel';

  @override
  String get recallStart => 'Rappeler les produits';

  @override
  String get recallOpen => 'Ouvert';

  @override
  String get recallClosed => 'Clôturé';

  @override
  String get recallStarted => 'Commencé';

  @override
  String get recallCustomers => 'Clients';

  @override
  String recallProgress(int handled, int total) {
    return '$handled sur $total traités';
  }

  @override
  String get recallNoCustomers => 'Aucun client dans la liste.';

  @override
  String recallNewCustomers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count clients qui en ont reçu ne sont pas encore dans la liste.',
      one: 'Un client qui en a reçu n’est pas encore dans la liste.',
    );
    return '$_temp0';
  }

  @override
  String get recallLotUsable =>
      'Ce lot peut encore être expédié et utilisé. Bloquez-le pour l’empêcher.';

  @override
  String get recallRefresh => 'Rechercher à nouveau les clients';

  @override
  String get recallAddCustomer => 'Ajouter un client';

  @override
  String get recallByHand => 'Ajouté à la main';

  @override
  String get recallHandled => 'Traité';

  @override
  String get recallHandledHelp => 'Ne reçoit plus d’e-mail sur ce rappel.';

  @override
  String get recallNotHandled => 'Pas encore traité';

  @override
  String recallHandledBy(String name, String date) {
    return 'Traité par $name le $date';
  }

  @override
  String recallMailed(String date) {
    return 'E-mail du $date';
  }

  @override
  String get recallMail => 'Écrire aux clients';

  @override
  String get recallMailHelp =>
      'Ceci est envoyé à chaque client du rappel qui n’est pas encore traité, même s’il s’est désabonné des envois. N’écrivez que sur le rappel. Le champ goods énumère ce que chaque client a reçu.';

  @override
  String get recallNoDocument => 'Pas de PDF';

  @override
  String get recallClose => 'Clôturer le rappel';

  @override
  String get recallReopen => 'Rouvrir';

  @override
  String get lineDeliveryDate => 'Date de livraison';

  @override
  String get lineDeliveryAsOrder => 'Comme la commande';

  @override
  String lineDeliveryOn(String date) {
    return 'Livraison $date';
  }

  @override
  String get lineDeliveryClear => 'Utiliser la date de la commande';

  @override
  String get purchOrderDays => 'Jours de commande';

  @override
  String get purchOrderDaysHelp =>
      'La planification ne propose des dates de commande que ces jours-là et compte le délai de livraison dans ces jours.';

  @override
  String get purchOrderDaysRequired =>
      'Choisissez au moins un jour de commande.';

  @override
  String get purchClosuresHelp =>
      'Ces jours-là, le fournisseur ne prend pas de commandes et ne livre rien. La planification en tient compte.';
}
