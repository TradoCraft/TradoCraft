// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'app_localizations.dart';

// ignore_for_file: type=lint

/// The translations for Spanish Castilian (`es`).
class AppLocalizationsEs extends AppLocalizations {
  AppLocalizationsEs([String locale = 'es']) : super(locale);

  @override
  String get accepted => 'Aceptado';

  @override
  String get accessToken => 'Token de acceso';

  @override
  String get account => 'Cuenta';

  @override
  String get action => 'Acción';

  @override
  String get actionAddTag => 'Añadir etiqueta';

  @override
  String get actionSetCategory => 'Asignar categoría';

  @override
  String get actionSetInternal => 'Marcar como interno';

  @override
  String get actionSetOwner => 'Asignar responsable';

  @override
  String get actionSetPriority => 'Asignar prioridad';

  @override
  String get actionSetTeam => 'Asignar equipo';

  @override
  String get actions => 'Acciones';

  @override
  String get activate => 'Activar';

  @override
  String get active => 'Activo';

  @override
  String activeSince(String date) {
    return 'Activa desde el $date. Los cambios se hacen con una nueva revisión.';
  }

  @override
  String get add => 'Añadir';

  @override
  String get addAction => 'Añadir acción';

  @override
  String get addClosure => 'Añadir cierre';

  @override
  String get addComponent => 'Añadir componente';

  @override
  String get addComponentBySerial =>
      'Añadir componente por número de serie (en stock)';

  @override
  String get addEquipment => 'Añadir equipo';

  @override
  String get addMember => 'Añadir miembro';

  @override
  String get addNote => 'Añadir nota';

  @override
  String get addNoteHint => 'Añadir una nota interna';

  @override
  String get addPart => 'Añadir pieza';

  @override
  String get addPhone => 'Añadir teléfono';

  @override
  String get addPhoto => 'Añadir foto';

  @override
  String get addProduct => 'Añadir producto';

  @override
  String get addRebate => 'Añadir descuento';

  @override
  String get addTag => 'Añadir etiqueta';

  @override
  String get addTask => 'Añadir tarea';

  @override
  String addedBy(String date, String name) {
    return 'añadido el $date por $name';
  }

  @override
  String get addressForm => 'Forma de trato';

  @override
  String get addressFormal => 'Formal (usted)';

  @override
  String get addressInformal => 'Informal (tú)';

  @override
  String get addVisit => 'Añadir visita';

  @override
  String get agreed => 'Acordado';

  @override
  String get all => 'Todos';

  @override
  String get allCategories => 'Todas las categorías';

  @override
  String get allOwners => 'Todos los responsables';

  @override
  String get allProducts => 'Todos los productos';

  @override
  String get allStatuses => 'Todos los estados';

  @override
  String get allTags => 'Todas las etiquetas';

  @override
  String get allTeams => 'Todos los equipos';

  @override
  String get always => 'siempre';

  @override
  String andMore(int count) {
    return '… y $count más';
  }

  @override
  String get announceRepair => 'Anunciar una reparación';

  @override
  String get announcedNotReceived => 'Anunciada, aún no recibida';

  @override
  String answerFallback(String ticketLanguage, String usedLanguage) {
    return 'Aún no hay texto en $ticketLanguage: se ha usado el texto en $usedLanguage. Tradúzcalo antes de enviarlo.';
  }

  @override
  String get anyValue => 'Cualquiera';

  @override
  String get appLanguage => 'Idioma';

  @override
  String get appTitle => 'TradoCraft';

  @override
  String get apply => 'Aplicar';

  @override
  String get assignTo => 'Asignar a';

  @override
  String get attachFile => 'Adjuntar archivo';

  @override
  String get attachments => 'Archivos adjuntos';

  @override
  String get attachmentsHelp => 'Imágenes (JPEG, PNG, WebP) y PDF, hasta 12 MB';

  @override
  String get automatic => 'Automático';

  @override
  String get automationHelp =>
      'Las reglas se ejecutan en este orden cuando se crea o modifica un ticket o responde el cliente. Una regla se aplica si se cumplen todas sus condiciones. Las reglas pueden modificar tickets y enviar correo.';

  @override
  String get automationRules => 'Reglas de automatización';

  @override
  String get autoRenew => 'Renovar automáticamente';

  @override
  String get backIntoWork => 'Volver a trabajar';

  @override
  String get backToCurrentRevision => 'Volver a la revisión actual';

  @override
  String get backlogByOwner => 'Tickets abiertos por responsable';

  @override
  String get backlogByPriority => 'Tickets abiertos por prioridad';

  @override
  String get backlogByStatus => 'Tickets abiertos por estado';

  @override
  String get backlogByTeam => 'Tickets abiertos por equipo';

  @override
  String get basisBusiness => 'horario laboral';

  @override
  String get basisElapsed => 'tiempo transcurrido';

  @override
  String get billOfMaterials => 'Lista de materiales';

  @override
  String get billable => 'Facturable';

  @override
  String get bomActive => 'activa';

  @override
  String get bomObsolete => 'obsoleta';

  @override
  String get bomRev => 'Rev. LdM';

  @override
  String get bomRevision => 'Revisión de la LdM';

  @override
  String get breached => 'Incumplidos';

  @override
  String get breachesByTeam => 'Incumplimientos del SLA por equipo';

  @override
  String get builtInto => 'Montado en';

  @override
  String get bulkKeepsQuotes =>
      'Los presupuestos anteriores a esta fecha mantienen los precios actuales';

  @override
  String get bulkPriceChange => 'Cambio de precios en bloque';

  @override
  String get businessHours => 'Horario laboral';

  @override
  String get businessHoursEnabled => 'Contar solo el horario laboral';

  @override
  String get businessHoursHelp =>
      'Los plazos de servicio solo cuentan las horas indicadas, en días no festivos. Desactivado, corren las 24 horas.';

  @override
  String get businessHoursInvalidTime => 'Introduzca las horas como HH:MM.';

  @override
  String get businessHoursRecompute =>
      'Al guardar se recalculan los plazos de todos los tickets abiertos.';

  @override
  String get businessHoursSaved =>
      'Guardado. Se recalcularon los tickets abiertos.';

  @override
  String get byStage => 'según la fase';

  @override
  String get callIncoming => 'Llamada entrante';

  @override
  String get callLogged => 'Llamada registrada';

  @override
  String get callMinutes => 'Duración (minutos)';

  @override
  String get callOutgoing => 'Llamada saliente';

  @override
  String get callSummary => 'Qué se habló';

  @override
  String callWith(String name) {
    return 'Llamada con $name';
  }

  @override
  String get canStillKeep => 'Aún puede mantener los precios acordados.';

  @override
  String get cancel => 'Cancelar';

  @override
  String get cancelJob => 'Cancelar trabajo';

  @override
  String get cancelOrder => 'Cancelar pedido';

  @override
  String get cancelReasonLabel => 'Motivo de la cancelación';

  @override
  String get cancelRepair => 'Cancelar reparación';

  @override
  String get cancelled => 'cancelado';

  @override
  String cancelledReason(String reason) {
    return 'Cancelado: $reason';
  }

  @override
  String get cannotConfirmNewer =>
      'Se está preparando una revisión más reciente de este pedido. Podrá confirmarla cuando se le haya enviado.';

  @override
  String get cannotConfirmOther => 'Este pedido no se puede confirmar.';

  @override
  String get captureSignature => 'Capturar firma';

  @override
  String get category => 'Categoría';

  @override
  String get categoryComplaint => 'reclamación';

  @override
  String get categoryLead => 'prospecto (nueva solicitud)';

  @override
  String get categoryOrderConfirmation => 'confirmación de pedido';

  @override
  String get categoryOther => 'otro';

  @override
  String get categoryProductionQuestion => 'consulta de producción';

  @override
  String get categoryQuestion => 'consulta';

  @override
  String get categoryQuoteChange => 'cambio de presupuesto';

  @override
  String get categoryService => 'servicio / reparación';

  @override
  String get cc => 'CC';

  @override
  String get change => 'Cambio';

  @override
  String get changePriority => 'Cambiar prioridad';

  @override
  String get channel => 'Canal';

  @override
  String get channelEmail => 'Correo';

  @override
  String get channelInternal => 'Pregunta interna';

  @override
  String get channelManual => 'Introducido a mano';

  @override
  String get channelPhone => 'Teléfono';

  @override
  String get channelPortal => 'Portal';

  @override
  String get checklistOnePerLine =>
      'Lista de comprobación (una tarea por línea)';

  @override
  String get chooseCustomerAndLine =>
      'Elija un cliente y añada al menos una línea válida.';

  @override
  String get choosePhoto => 'Elegir de la galería';

  @override
  String get chooseRebateTarget =>
      'Elija un producto o familia e indique un porcentaje.';

  @override
  String get chooseZonePrice => 'Elija una zona e indique un precio.';

  @override
  String get city => 'Ciudad';

  @override
  String get clear => 'Borrar';

  @override
  String get close => 'Cerrar';

  @override
  String get closedLabel => 'cerrados';

  @override
  String get closes => 'Cierra';

  @override
  String get closureKindCollectiveLeave => 'Vacaciones colectivas';

  @override
  String get closureKindHoliday => 'Festivo';

  @override
  String get closureKindInventory => 'Inventario';

  @override
  String get closureKindLabel => 'Motivo';

  @override
  String get closureKindOther => 'Otro';

  @override
  String get closureKindWorks => 'Obras';

  @override
  String get closurePolicyBlock => 'No permitido';

  @override
  String get closurePolicyBlockHelp =>
      'No se puede planificar una entrega un día de cierre; elija otra fecha.';

  @override
  String get closurePolicyOverride =>
      'Requiere un motivo y el derecho a anular';

  @override
  String get closurePolicyOverrideHelp =>
      'Solo los usuarios con derecho a anular pueden planificar un día de cierre, con un motivo.';

  @override
  String get closurePolicyTitle =>
      'Cuando se planifica una entrega un día en que el cliente está cerrado';

  @override
  String get closurePolicyWarn => 'Solo avisar';

  @override
  String get closurePolicyWarnHelp =>
      'La fecha se guarda y el cierre se muestra como aviso.';

  @override
  String get closures => 'Días de cierre';

  @override
  String get closuresShowPast => 'Mostrar cierres pasados';

  @override
  String get code => 'Código';

  @override
  String get codeNameRequired => 'El código y el nombre son obligatorios.';

  @override
  String get incomingCallNoOpenTickets =>
      'No hay tickets abiertos para esta persona.';

  @override
  String get incomingCallNoneOfThese => 'Ninguno de ellos';

  @override
  String get incomingCallOpenTickets => 'Tickets abiertos';

  @override
  String get incomingCallShared =>
      'Varias personas comparten este número. ¿Quién llama?';

  @override
  String incomingCallStatusLine(String status, String date) {
    return '$status · actualizado el $date';
  }

  @override
  String get incomingCallSwitchAccount => 'Cambiar de cuenta';

  @override
  String get poLineVatInvalid => 'El tipo de IVA debe estar entre 0 y 100.';

  @override
  String get codeNameVatRequired =>
      'El código, el nombre y el tipo de IVA son obligatorios.';

  @override
  String get completeJob => 'Completar trabajo';

  @override
  String get completionNotes => 'Qué se hizo (y qué queda pendiente)';

  @override
  String get component => 'Componente';

  @override
  String get componentHistory => 'Historial de componentes';

  @override
  String componentSince(String product, String date) {
    return '$product · desde $date';
  }

  @override
  String get componentsAsBuilt => 'Componentes (según fabricación)';

  @override
  String get confirm => 'confirmar';

  @override
  String get confirmOnBehalf => 'Confirmar en nombre del cliente';

  @override
  String get confirmOnBehalfHelp =>
      'Registre que el cliente ha confirmado esta revisión, por ejemplo por teléfono o por correo electrónico.';

  @override
  String get confirmOrder => 'Confirmar pedido';

  @override
  String get confirmOrderHelp =>
      'Al confirmar, acepta este pedido tal como se muestra.';

  @override
  String get confirmation => 'Confirmación';

  @override
  String get confirmationDate => 'Confirmado el';

  @override
  String get confirmed => 'confirmado';

  @override
  String get confirmedRevision => 'Revisión confirmada';

  @override
  String get confirmedVia => 'Confirmado mediante';

  @override
  String get confirmedViaPortal => 'portal de clientes';

  @override
  String get confirmedViaStaff => 'empleado, en nombre del cliente';

  @override
  String conflictsOnDate(int count) {
    return '$count ya tienen un precio en esta fecha';
  }

  @override
  String get contactName => 'Nombre del contacto';

  @override
  String get contactPerson => 'Persona de contacto';

  @override
  String get contacts => 'Contactos';

  @override
  String get contractEnded => 'Finalizado';

  @override
  String get contractJobs => 'Intervenciones de este contrato';

  @override
  String contractLabel(String number) {
    return 'Contrato $number';
  }

  @override
  String contractOpenJobs(String count) {
    return '$count intervenciones abiertas';
  }

  @override
  String get contracts => 'Contratos';

  @override
  String get contractSuspended => 'Suspendido';

  @override
  String get convertHelp =>
      '¿El cliente quiere cambios? Cree primero una nueva revisión del presupuesto, vincúlela aquí y luego conviértala.';

  @override
  String get convertToOrder => 'Convertir en pedido';

  @override
  String get countAddLine => 'Añadir existencias no listadas';

  @override
  String get countCancel => 'Cancelar inventario';

  @override
  String get countCounted => 'Contado';

  @override
  String get countDifference => 'Diferencia';

  @override
  String get countExpected => 'Esperado';

  @override
  String get countInvalidQuantity => 'Una cantidad contada no es un número.';

  @override
  String countMovedDuring(int count) {
    return '$count línea(s) tuvieron movimientos durante el recuento.';
  }

  @override
  String get countNew => 'Nuevo inventario';

  @override
  String countOf(int count, int total) {
    return '$count de $total';
  }

  @override
  String get countOneProduct => 'Solo un producto (opcional)';

  @override
  String get countOverwriteWarning =>
      'Guarde lo que cuenta en una ubicación antes de que se muevan mercancías allí. Lo que se mueve después de guardar se conserva.';

  @override
  String get countPost => 'Contabilizar inventario';

  @override
  String get countPostConfirm =>
      'Las diferencias se contabilizan como ajustes de stock. Las líneas sin cantidad contada no se modifican.';

  @override
  String get countProgress => 'Contado';

  @override
  String get countStart => 'Iniciar inventario';

  @override
  String get countStatusCounting => 'En curso';

  @override
  String get countStatusPosted => 'Contabilizado';

  @override
  String countStockAtPost(String quantity) {
    return 'Stock al contabilizar: $quantity';
  }

  @override
  String get countWarehouseRequired => 'Elija un almacén.';

  @override
  String get countWholeWarehouse => 'Todo el almacén';

  @override
  String get countedBy => 'Iniciado por';

  @override
  String get country => 'País';

  @override
  String get create => 'Crear';

  @override
  String get createLead => 'Crear oportunidad';

  @override
  String get createRepair => 'Crear reparación';

  @override
  String get created => 'creados';

  @override
  String get csatAlready => 'Esta encuesta ya fue respondida.';

  @override
  String get csatAverage => 'Satisfacción del cliente';

  @override
  String get csatBad => 'No satisfecho';

  @override
  String get csatComment => 'Comentario (opcional)';

  @override
  String get csatEnabled =>
      'Enviar una encuesta de satisfacción al cerrar un ticket';

  @override
  String get csatExpired => 'Este enlace ha caducado.';

  @override
  String get csatGood => 'Satisfecho';

  @override
  String get csatNone => 'Aún sin valoración';

  @override
  String csatQuestion(String number) {
    return '¿Está satisfecho con la gestión del ticket $number?';
  }

  @override
  String csatResponses(int count) {
    return '$count respuestas';
  }

  @override
  String get csatThanks => '¡Gracias por sus comentarios!';

  @override
  String get csatTitle => 'Satisfacción del cliente';

  @override
  String get csvCopied => 'CSV copiado al portapapeles';

  @override
  String get current => 'Actual';

  @override
  String get customer => 'Cliente';

  @override
  String get customerDeclinedToSign => 'El cliente se negó a firmar';

  @override
  String get customerEquipment => 'Equipos del cliente';

  @override
  String get customerLanguage => 'Idioma del cliente';

  @override
  String customerMainNumber(String name) {
    return 'Número principal de $name';
  }

  @override
  String customerNamed(String name) {
    return 'Cliente: $name';
  }

  @override
  String get customerOptional => 'Cliente (opcional)';

  @override
  String get customerReference => 'Referencia del cliente';

  @override
  String get customers => 'Clientes';

  @override
  String get customerSignature => 'Firma del cliente';

  @override
  String get date => 'Fecha';

  @override
  String declinedToSignWithReason(String reason) {
    return 'Se negó a firmar: $reason';
  }

  @override
  String get defaultTeam => 'Equipo predeterminado para tickets nuevos';

  @override
  String get deleteRuleConfirm =>
      '¿Eliminar esta regla? Los tickets que modificó conservan sus cambios.';

  @override
  String get deliveries => 'Entregas';

  @override
  String get deliveryBlocked =>
      'No se permiten entregas en un día de cierre. Elija otra fecha.';

  @override
  String get deliveryCancel => 'Cancelar entrega';

  @override
  String get deliveryCancelReason => 'Motivo de la cancelación';

  @override
  String get deliveryChooseSerial => 'Elegir n.º de serie';

  @override
  String deliveryClosedWarning(String from, String to, String next) {
    return 'El cliente está cerrado del $from al $to. Próximo día abierto: $next.';
  }

  @override
  String get deliveryFailed => 'no enviado';

  @override
  String get deliveryLocation => 'Ubicación';

  @override
  String get deliveryLot => 'Lote';

  @override
  String get deliveryNew => 'Nueva entrega';

  @override
  String get deliveryNoDate => 'sin fecha';

  @override
  String get deliveryNoLines =>
      'Nada que entregar todavía: reserve primero existencias para el pedido.';

  @override
  String get deliveryOnClosure => 'en un cierre';

  @override
  String get deliveryOverrideNeedsRight =>
      'Entregar un día de cierre requiere un motivo y el derecho a anularlo.';

  @override
  String get deliveryOverrideReason => 'Motivo para entregar un día de cierre';

  @override
  String get deliveryPicking => 'Lista de preparación';

  @override
  String get deliveryPlannedDate => 'Fecha prevista';

  @override
  String get deliveryQueued => 'pendiente de envío';

  @override
  String get deliverySent => 'enviado';

  @override
  String get deliverySerial => 'N.º de serie';

  @override
  String get deliverySettingsTitle => 'Ajustes de entrega';

  @override
  String get deliveryShip => 'Enviar';

  @override
  String get deliveryShipTo => 'Dirección de entrega';

  @override
  String get deliveryShippedSnack => 'Entrega enviada';

  @override
  String get deliveryStatusPlanned => 'planificada';

  @override
  String get deliveryStatusShipped => 'enviada';

  @override
  String deliveryUseDay(String date) {
    return 'Usar $date';
  }

  @override
  String get department => 'Departamento';

  @override
  String get departmentCode => 'Código';

  @override
  String get departmentMembers => 'Compañeros de este departamento';

  @override
  String get departments => 'Departamentos';

  @override
  String get departmentsHelp =>
      'Las reparaciones se envían a estos departamentos. Solo los compañeros de un departamento pueden trabajar en sus reparaciones.';

  @override
  String get description => 'Descripción';

  @override
  String get devModeHelp => 'El servidor debe ejecutarse con AUTH_MODE=dev';

  @override
  String get developmentUser => 'Usuario de desarrollo';

  @override
  String get deviceLanguage => 'Idioma del dispositivo';

  @override
  String get difference => 'Diferencia';

  @override
  String get dismiss => 'Rechazar';

  @override
  String get dismissRequest => 'Rechazar solicitud';

  @override
  String get draftSaved => 'Borrador guardado';

  @override
  String get dryRun => 'Probar en un ticket';

  @override
  String get dryRunHelp =>
      'Muestra qué reglas se aplicarían a un ticket y qué cambiarían. No se modifica nada.';

  @override
  String get dryRunRun => 'Ejecutar prueba';

  @override
  String get drawSignatureFirst => 'Dibuje primero una firma';

  @override
  String dueOnDate(String date) {
    return 'Para el $date';
  }

  @override
  String get edit => 'Editar';

  @override
  String get editClosure => 'Editar cierre';

  @override
  String get editContact => 'Editar contacto';

  @override
  String get editDepartment => 'Editar departamento';

  @override
  String get editJob => 'Editar trabajo';

  @override
  String get email => 'Correo electrónico';

  @override
  String get emailAddresses =>
      'Direcciones de correo (la primera es la principal)';

  @override
  String get endContract => 'Finalizar contrato';

  @override
  String get endDate => 'Fecha de fin';

  @override
  String get enterChange => 'Indique el cambio, p. ej. 4,5 para +4,5 %.';

  @override
  String enterValidNumbersLine(int line) {
    return 'Línea $line: indique números válidos.';
  }

  @override
  String get equipment => 'Equipo';

  @override
  String get estimatedMinutes => 'Minutos estimados';

  @override
  String get expectedClose => 'Cierre previsto';

  @override
  String expectedCloseDate(String date) {
    return 'Cierre previsto el $date';
  }

  @override
  String get expectedValue => 'Valor esperado';

  @override
  String get expectedValueEur => 'Valor esperado (€)';

  @override
  String get expectedValueOptional => 'Valor esperado (opcional)';

  @override
  String get explode => 'Desglosar';

  @override
  String get exportCsv => 'Copiar como CSV';

  @override
  String get families => 'Familias';

  @override
  String get family => 'Familia';

  @override
  String familyNamed(String code) {
    return 'Familia $code';
  }

  @override
  String get faultDescription => 'Qué falla';

  @override
  String get firstDueDate => 'Primer vencimiento';

  @override
  String get firstName => 'Nombre';

  @override
  String get firstResponseMinutes => 'Primera respuesta (min)';

  @override
  String get firstResponseTime => 'Primera respuesta';

  @override
  String get from => 'Desde';

  @override
  String get fromYou => 'Usted';

  @override
  String generalRebateInfo(String percent) {
    return 'Descuento general en todos los productos: $percent % (los productos con precio neto nunca tienen descuento).';
  }

  @override
  String get generalRebatePercent => 'Descuento general %';

  @override
  String greetingPreview(String greeting) {
    return 'Saludo: $greeting';
  }

  @override
  String get helpdesk => 'Atención al cliente';

  @override
  String get helpdeskReports => 'Informes';

  @override
  String get helpdeskSettings => 'Ajustes del helpdesk';

  @override
  String get history => 'Historial';

  @override
  String get holidayDate => 'Fecha';

  @override
  String get holidayInvalid => 'Introduzca una fecha (AAAA-MM-DD) y un nombre.';

  @override
  String get holidays => 'Festivos';

  @override
  String get holidaysHelp => 'Días en los que el helpdesk está cerrado.';

  @override
  String get calendarFor => 'Calendario de';

  @override
  String get calendarCompanyWide => 'Toda la empresa';

  @override
  String get calendarInherited =>
      'Este equipo no tiene calendario propio y usa el de la empresa. Al guardar se crea uno para el equipo.';

  @override
  String get calendarHolidaysInherited =>
      'Los festivos de la empresa también se aplican a este equipo. Los festivos añadidos aquí son propios del equipo.';

  @override
  String get calendarUseCompany => 'Usar el calendario de la empresa';

  @override
  String get calendarRemoved =>
      'El equipo vuelve a usar el calendario de la empresa.';

  @override
  String get basisMixed =>
      'horario laboral o tiempo transcurrido, según el equipo';

  @override
  String get inactive => 'inactivo';

  @override
  String get inactiveContact => 'Ya no está activo (se ha ido)';

  @override
  String priceOnRequestLine(String description) {
    return '$description (precio bajo petición, por indicar)';
  }

  @override
  String priceOnRequestToEnter(int count) {
    return '$count línea(s) con precio bajo petición sin precio: indique el precio acordado en el campo precio de tarifa antes de enviar el presupuesto.';
  }

  @override
  String get insertPreparedAnswer => 'Insertar respuesta predefinida';

  @override
  String get instructions => 'Instrucciones';

  @override
  String get internalNote => 'Nota interna';

  @override
  String internalQuestionHelp(String language) {
    return 'Pregunta interna. Pregunte al cliente en $language con una respuesta y después anote la respuesta para su compañero como nota interna.';
  }

  @override
  String get internalTicket => 'Ticket interno';

  @override
  String get internalTicketHelp =>
      'Una pregunta entre compañeros; no se envía nada al cliente.';

  @override
  String get interval => 'Intervalo';

  @override
  String get jobCancelled => 'Cancelado';

  @override
  String get jobCompleted => 'Completado';

  @override
  String jobCount(String count) {
    return '$count intervenciones';
  }

  @override
  String jobCreatedOnDate(String date) {
    return 'intervención creada el $date';
  }

  @override
  String get jobInProgress => 'En curso';

  @override
  String get jobKindInspection => 'Inspección';

  @override
  String get jobKindInstallation => 'Instalación';

  @override
  String get jobKindMaintenance => 'Mantenimiento';

  @override
  String get jobKindOther => 'Otro';

  @override
  String get jobKindRepair => 'Reparación';

  @override
  String get jobName => 'Título';

  @override
  String get jobPlanned => 'Planificado';

  @override
  String get jobTitle => 'Cargo';

  @override
  String get jobs => 'Trabajos';

  @override
  String get keepAgreedPrices => 'Mantener precios acordados';

  @override
  String get language => 'Idioma';

  @override
  String languageSameAsCustomer(String language) {
    return 'Igual que la empresa ($language)';
  }

  @override
  String lastDays(int days) {
    return 'Últimos $days días';
  }

  @override
  String get lastName => 'Apellidos';

  @override
  String get leadCreated => 'Oportunidad creada';

  @override
  String get leadDays => 'Crear la intervención (días antes)';

  @override
  String get lineDiscount => 'Dto. adic. ±';

  @override
  String get listPrice => 'Precio de tarifa';

  @override
  String get loadMore => 'Cargar más';

  @override
  String get logCall => 'Registrar llamada';

  @override
  String get logTime => 'Registrar tiempo';

  @override
  String get logWork => 'Registrar trabajo';

  @override
  String get loginLinkInvalid =>
      'Este enlace ha caducado o ya se usó. Solicite uno nuevo.';

  @override
  String get loginLinkSent =>
      'Si esta dirección puede usar el portal, le hemos enviado un enlace de acceso. Revise su bandeja de entrada.';

  @override
  String get lookUp => 'Buscar';

  @override
  String get lost => 'Perdida';

  @override
  String get lostReason => 'Motivo de pérdida';

  @override
  String get markAsLost => 'Marcar como perdida';

  @override
  String get markAsSent => 'Marcar como enviado';

  @override
  String get markCompleted => 'Marcar como completada';

  @override
  String get markReceived => 'Marcar como recibida';

  @override
  String get markShipped => 'Marcar como enviada';

  @override
  String get markWaitingCustomer => 'Esperando al cliente';

  @override
  String get markWaitingParts => 'Esperando piezas';

  @override
  String get materialRequirements =>
      'Necesidades de material (revisión activa)';

  @override
  String get mergeAction => 'Combinar';

  @override
  String get mergeHelp =>
      'Todos los mensajes, archivos, etiquetas y registros de tiempo pasan al ticket elegido del mismo cliente. Este ticket se cierra. No se puede deshacer.';

  @override
  String get mergeNoCandidates => 'No hay otro ticket abierto de este cliente.';

  @override
  String get mergeTicket => 'Combinar con otro ticket…';

  @override
  String mergedInto(String number) {
    return 'Combinado con $number';
  }

  @override
  String get message => 'Mensaje';

  @override
  String get messageSent => 'Mensaje enviado';

  @override
  String get minutes => 'Minutos';

  @override
  String minutesShort(String minutes) {
    return '$minutes min';
  }

  @override
  String get moduleDelivery => 'Entrega';

  @override
  String get moduleProduction => 'Producción';

  @override
  String get moveDown => 'Bajar';

  @override
  String get moveUp => 'Subir';

  @override
  String get months => 'Meses';

  @override
  String get myJobs => 'Mis trabajos';

  @override
  String get myOrders => 'Mis pedidos';

  @override
  String get myProfile => 'Mis datos';

  @override
  String get myRepairs => 'Mis reparaciones';

  @override
  String get myTickets => 'Mis tickets';

  @override
  String get name => 'Nombre';

  @override
  String get navigate => 'Navegar';

  @override
  String get netPrice => 'Precio neto';

  @override
  String get newAnswer => 'Nueva respuesta';

  @override
  String get newContact => 'Nuevo contacto';

  @override
  String get newContract => 'Nuevo contrato';

  @override
  String get newCustomer => 'Nuevo cliente';

  @override
  String get newDepartment => 'Nuevo departamento';

  @override
  String get newFamily => 'Nueva familia';

  @override
  String get newItem => 'Nuevo';

  @override
  String get newJob => 'Nuevo trabajo';

  @override
  String get newLabel => 'Nuevo';

  @override
  String get newOpportunity => 'Nueva oportunidad';

  @override
  String get correctPrice => 'Corregir el precio previsto';

  @override
  String get newPrice => 'Nuevo precio';

  @override
  String newPricesValidFrom(String date) {
    return 'Nuevos precios válidos desde $date';
  }

  @override
  String get newPriority => 'Nueva prioridad';

  @override
  String get newProduct => 'Nuevo producto';

  @override
  String get newQuotation => 'Nuevo presupuesto';

  @override
  String get newRepair => 'Nueva reparación';

  @override
  String get newRevision => 'Nueva revisión';

  @override
  String newRevisionOf(String number) {
    return 'Nueva revisión de $number';
  }

  @override
  String get newRule => 'Nueva regla';

  @override
  String get newTeam => 'Nuevo equipo';

  @override
  String get newTicket => 'Nuevo ticket';

  @override
  String get no => 'No';

  @override
  String get noAccess =>
      'Su cuenta aún no tiene acceso a ninguna sección. Consulte a un administrador.';

  @override
  String get noActiveBom => 'No hay lista de materiales activa.';

  @override
  String get noBom => 'Aún no hay lista de materiales.';

  @override
  String get noClosures => 'No hay cierres registrados.';

  @override
  String get noContactLinked => 'Ninguna persona de contacto vinculada';

  @override
  String get noContacts => 'Aún no hay contactos.';

  @override
  String get noContracts => 'Sin contratos';

  @override
  String get noCustomerEquipment => 'Este cliente no tiene equipos instalados';

  @override
  String get noCustomerLinked => 'Ningún cliente vinculado';

  @override
  String get noEquipment => 'Ningún equipo vinculado';

  @override
  String get noExpectedClose => 'Sin fecha de cierre prevista';

  @override
  String get noJobsAssigned => 'No tiene trabajos asignados.';

  @override
  String get noLines => 'Aún no hay líneas.';

  @override
  String get noOrdersYet => 'Aún no tiene pedidos.';

  @override
  String get noParts => 'Ninguna pieza registrada';

  @override
  String get noPermission => 'No tiene permiso para cambiar estos ajustes.';

  @override
  String get noPhotos => 'Aún no hay fotos.';

  @override
  String get noPrices => 'Aún no hay precios.';

  @override
  String get noPriorityChanges => 'Aún no hay cambios de prioridad.';

  @override
  String get noPriorityRequests => 'Sin solicitudes.';

  @override
  String get noQuotations => 'Aún no hay presupuestos.';

  @override
  String get noRebates => 'Sin descuentos por producto o familia.';

  @override
  String get noRepairs => 'Sin reparaciones.';

  @override
  String get noRepairsYet => 'Aún no tiene reparaciones.';

  @override
  String get noRules => 'Aún no hay reglas.';

  @override
  String get noSerialComponents => 'Sin componentes con número de serie.';

  @override
  String get noSignature => 'Aún sin firmar';

  @override
  String get noTeam => 'Sin equipo';

  @override
  String get noTechnicians => 'Nadie asignado';

  @override
  String get noTicketsYet => 'Aún no tiene tickets.';

  @override
  String get noTimeEntries => 'Aún no hay tiempo registrado.';

  @override
  String get nobodyFound => 'No se encontró a nadie con este número.';

  @override
  String get nonBillable => 'No facturable';

  @override
  String get none => 'Ninguno';

  @override
  String get notClosed => 'No cerrados';

  @override
  String get notRouted => 'Aún sin enviar';

  @override
  String get notScheduled => 'Sin planificar';

  @override
  String get noteAdded => 'Nota añadida';

  @override
  String get noteOptional => 'Observación (opcional)';

  @override
  String get notes => 'Observaciones';

  @override
  String get noUpcomingVisits => 'Sin visitas previstas';

  @override
  String get number => 'Número';

  @override
  String get numberRequired => 'Número';

  @override
  String get obsoleteRevision => 'Revisión obsoleta (solo lectura).';

  @override
  String get oidcAccessToken => 'Token de acceso OIDC';

  @override
  String get ok => 'Aceptar';

  @override
  String get onSiteContact => 'Contacto en el lugar';

  @override
  String get openEnded => 'abierto';

  @override
  String get openJobsOnly => 'Solo activos';

  @override
  String get openOnly => 'Solo abiertas';

  @override
  String get openOpportunity => 'Abrir oportunidad';

  @override
  String openPriorityRequests(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count solicitudes de prioridad abiertas',
      one: '1 solicitud de prioridad abierta',
    );
    return '$_temp0';
  }

  @override
  String openRepairsCount(String count) {
    return '$count abiertas';
  }

  @override
  String get opens => 'Abre';

  @override
  String get opportunities => 'Oportunidades';

  @override
  String get opportunity => 'Oportunidad';

  @override
  String get opportunityOptional => 'Oportunidad (opcional)';

  @override
  String get order => 'Pedido';

  @override
  String orderAlreadyConfirmed(String date) {
    return 'Este pedido se confirmó el $date.';
  }

  @override
  String get orderAwaitingConfirmation => 'pendiente de su confirmación';

  @override
  String get orderConfirmationQueued =>
      'La confirmación de pedido está en cola para su envío.';

  @override
  String get orderConfirmedSnack => 'Pedido confirmado.';

  @override
  String get orderConfirmedThanks => 'Gracias, su pedido está confirmado.';

  @override
  String get orderCreated => 'Pedido creado';

  @override
  String get orderSaved => 'Pedido guardado.';

  @override
  String get orderStatusInPlanning => 'en planificación';

  @override
  String get orderStatusInProduction => 'en producción';

  @override
  String get orderStatusPartiallyShipped => 'enviada parcialmente';

  @override
  String get orderStatusPlanned => 'planificado';

  @override
  String get orderStatusReadyForShipping => 'listo para el envío';

  @override
  String get orderStatusShipped => 'enviada';

  @override
  String get orderStockRelease => 'Liberar';

  @override
  String get orderStockReserve => 'Reservar';

  @override
  String get orderStockReserveHint =>
      'El stock se puede reservar cuando el cliente confirme el pedido.';

  @override
  String orderStockThisLine(String quantity) {
    return '$quantity reservado para esta línea';
  }

  @override
  String get orderStockTitle => 'Disponibilidad de stock';

  @override
  String get orders => 'Pedidos';

  @override
  String get owner => 'Responsable';

  @override
  String get ownerEmpty => 'Nadie';

  @override
  String get ownerSet => 'Alguien';

  @override
  String get p90 => '90 % dentro de';

  @override
  String get partFreeTextHint => 'Elija un producto o escriba una descripción';

  @override
  String get partsUsed => 'Piezas utilizadas';

  @override
  String get paymentDays => 'Plazo de pago (días)';

  @override
  String get pdf => 'PDF';

  @override
  String get perDay => 'Por día';

  @override
  String get perWeek => 'Por semana';

  @override
  String get personTitle => 'Tratamiento';

  @override
  String get phone => 'Teléfono';

  @override
  String get phoneCall => 'Llamada telefónica';

  @override
  String get phoneDirect => 'Directo';

  @override
  String get phoneHint => 'Con prefijo, p. ej. +32 475 12 34 56';

  @override
  String get phoneMobile => 'Móvil';

  @override
  String get phoneNumber => 'Número de teléfono';

  @override
  String get phoneNumbers => 'Teléfonos';

  @override
  String get phoneOther => 'Otro';

  @override
  String get phoneWork => 'Trabajo';

  @override
  String photoBy(String name) {
    return 'por $name';
  }

  @override
  String get photos => 'Fotos';

  @override
  String get photosAdded => 'Fotos añadidas';

  @override
  String get placeholdersHelp =>
      'Marcadores (clic para insertar en el idioma actual):';

  @override
  String get portalAccess => 'Acceso al portal de clientes';

  @override
  String get portalScope => 'Ve en el portal';

  @override
  String get portalScopeCustomer => 'Todos los tickets de la empresa';

  @override
  String get portalScopeOwn => 'Solo sus tickets';

  @override
  String get portalSignInIntro =>
      'Introduzca su correo electrónico. Le enviaremos un enlace para acceder, sin contraseña.';

  @override
  String get portalTitle => 'Portal de clientes';

  @override
  String get postalCode => 'Código postal';

  @override
  String get preparedAnswers => 'Respuestas predefinidas';

  @override
  String get preparedAnswersHelp =>
      'Respuestas reutilizables a preguntas frecuentes, un texto por idioma. Los marcadores como «quotation.number» se rellenan para el ticket; el texto puede editarse antes de enviarlo.';

  @override
  String get answerKind => 'Tipo';

  @override
  String answerKindName(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'reply': 'Respuesta',
      'internal_note': 'Nota interna',
      'handover': 'Traspaso',
      'notice': 'Aviso',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get answerTeam => 'Equipo';

  @override
  String get answerAllTeams => 'Todos los equipos';

  @override
  String get answerKeywords => 'Palabras clave (separadas por comas)';

  @override
  String get answerKeywordsHelp =>
      'Los tickets cuyo asunto contenga una palabra clave recibirán esta respuesta sugerida primero.';

  @override
  String get answerShortcutHint => 'Escriba /code para insertar una respuesta';

  @override
  String ticketLanguageSource(String source) {
    String _temp0 = intl.Intl.selectLogic(source, {
      'record': 'Tomada del contacto o cliente',
      'detected': 'Detectada a partir del mensaje',
      'agent': 'Establecida por un agente',
      'other': '$source',
    });
    return '$_temp0';
  }

  @override
  String get ticketLanguage => 'Idioma del ticket';

  @override
  String get mailTemplate => 'Plantilla (opcional)';

  @override
  String get mailTemplateNone => 'Escribir el texto aquí';

  @override
  String get ticketLanguageCondition => 'Idioma del ticket';

  @override
  String get preview => 'Vista previa';

  @override
  String priceListOf(String date) {
    return 'Tarifa del $date';
  }

  @override
  String get priceListValidOn => 'Tarifa válida el';

  @override
  String get priceZone => 'Zona de precios';

  @override
  String pricedOnPriceListOf(String date) {
    return 'Valorado con la tarifa del $date';
  }

  @override
  String get prices => 'Precios';

  @override
  String pricesCreated(int count, String date) {
    return '$count precios creados, válidos desde $date';
  }

  @override
  String pricesWillChange(int count) {
    return 'Cambiarán $count precios';
  }

  @override
  String get pricing => 'Precios';

  @override
  String get pricingIndicative => 'orientativo';

  @override
  String get productIncludedInTurnover =>
      'Cuenta para la facturación que da derecho al descuento';

  @override
  String get productTurnoverUnclassified => 'Sin clasificar';

  @override
  String get pricingIndicativeHelp =>
      'Precio orientativo (se imprime como orientativo; se aplican descuentos)';

  @override
  String get pricingNet => 'neto';

  @override
  String get pricingNetHelp =>
      'Sin descuento (ni descuento de cliente ni de línea)';

  @override
  String get pricingOnRequestHelp =>
      'Precio bajo petición (indicar el precio en cada presupuesto)';

  @override
  String get pricingOnRequest => 'precio bajo petición';

  @override
  String get priority => 'Prioridad';

  @override
  String priorityChangeLine(String date, String from, String to, String name) {
    return '$date: $from → $to por $name';
  }

  @override
  String get priorityChangedSnack => 'Prioridad cambiada.';

  @override
  String get priorityExpedite => 'urgente';

  @override
  String get priorityHigh => 'alta';

  @override
  String get priorityHistory => 'Historial de prioridad';

  @override
  String get priorityLow => 'baja';

  @override
  String get priorityNormal => 'normal';

  @override
  String get priorityRequestHelp =>
      'Nuestro equipo decide si se cambia la prioridad y cómo.';

  @override
  String priorityRequestLine(String name, String priority) {
    return '$name solicita la prioridad: $priority';
  }

  @override
  String get priorityRequestSent => 'Su solicitud ha sido enviada.';

  @override
  String get priorityRequests => 'Solicitudes de prioridad del cliente';

  @override
  String get priorityUrgent => 'urgente';

  @override
  String get probability => 'Probabilidad';

  @override
  String get probabilityPercent => 'Probabilidad %';

  @override
  String get probabilityShort => 'Prob.';

  @override
  String get product => 'Producto';

  @override
  String productCount(int count) {
    return '$count productos';
  }

  @override
  String get productDescription => 'Producto';

  @override
  String get productFamilies => 'Familias de productos';

  @override
  String get productFamily => 'Familia de productos';

  @override
  String get productRebates => 'Descuentos por producto';

  @override
  String get productTypeConfigurable => 'configurable';

  @override
  String get productTypeManufactured => 'fabricado';

  @override
  String get productTypePurchased => 'comprado';

  @override
  String get productTypeService => 'servicio';

  @override
  String get production => 'Producción';

  @override
  String productionBomRevision(String revision) {
    return 'Revisión de lista de materiales $revision';
  }

  @override
  String get productionBuildComponent => 'Fabricar';

  @override
  String get productionBuildForStock => 'Fabricar para stock';

  @override
  String get productionCancel => 'Cancelar orden de producción';

  @override
  String get productionCancelReason => 'Motivo de la cancelación';

  @override
  String get productionChooseSerials => 'Elegir números de serie';

  @override
  String get productionComplete => 'Completar';

  @override
  String get productionCompleted => 'Orden de producción completada';

  @override
  String get productionComponents => 'Componentes';

  @override
  String get productionConsumed => 'Consumido';

  @override
  String get productionDivision => 'División';

  @override
  String get productionDivisionAdd => 'Añadir división';

  @override
  String get productionDivisionEdit => 'Editar división';

  @override
  String get productionDivisions => 'Divisiones';

  @override
  String get productionExpiry => 'Fecha de caducidad';

  @override
  String get productionExtraFrom => 'Existencias adicionales de';

  @override
  String get productionLocation => 'Almacenar en';

  @override
  String get productionLot => 'Número de lote';

  @override
  String get productionNoDivision => 'sin división';

  @override
  String get productionNothingToRelease =>
      'Nada que liberar: cada línea a fabricar está cubierta por órdenes de producción.';

  @override
  String get productionOrderCancelled =>
      'El pedido de venta fue cancelado. Cancele esta orden de producción para liberar sus componentes.';

  @override
  String get productionOrdersOfOrder => 'Órdenes de producción';

  @override
  String get productionOutput => 'Resultado';

  @override
  String get productionPlannedReady => 'Prevista lista';

  @override
  String get productionPromised => 'Prometido';

  @override
  String get productionQuantityBuilt => 'Cantidad fabricada';

  @override
  String get productionRelease => 'Liberar a producción';

  @override
  String get productionReleased => 'Liberado a producción';

  @override
  String get productionRequired => 'Necesario';

  @override
  String get productionReserveAgain => 'Reservar de nuevo';

  @override
  String get productionReserved => 'Reservado';

  @override
  String get productionScrap => 'Desecho';

  @override
  String get productionSerials => 'Números de serie, uno por línea';

  @override
  String productionSerialsNeeded(String count) {
    return 'Elija $count números de serie';
  }

  @override
  String get productionShort => 'falta de existencias';

  @override
  String get productionStart => 'Iniciar';

  @override
  String get productionStatusCompleted => 'completada';

  @override
  String get productionStatusInProgress => 'en curso';

  @override
  String get productionStatusReleased => 'liberada';

  @override
  String get productionToRelease => 'Por liberar';

  @override
  String get products => 'Productos';

  @override
  String get profileHelp =>
      'Elija el idioma y el trato que usamos en nuestros correos y en este portal.';

  @override
  String get quantity => 'Cantidad';

  @override
  String get question => 'Pregunta';

  @override
  String get questionToSales => 'Pregunta a ventas';

  @override
  String questionToSalesHelp(String salesperson) {
    return '$salesperson recibe esta pregunta y la plantea al cliente en su idioma.';
  }

  @override
  String get quotation => 'Presupuesto';

  @override
  String get quotations => 'Presupuestos';

  @override
  String raisedBy(String name) {
    return 'Creado por $name';
  }

  @override
  String get reason => 'Motivo';

  @override
  String get reasonRequired => 'El motivo es obligatorio.';

  @override
  String get rebate => 'Dto. estándar';

  @override
  String rebateFor(String target, String percent) {
    return '$target: $percent %';
  }

  @override
  String get rebatePercent => 'Descuento %';

  @override
  String get rebateSourceFamily => 'familia';

  @override
  String get rebateSourceGeneral => 'general';

  @override
  String get rebateSourceProduct => 'producto';

  @override
  String rebatesOf(String customer) {
    return 'Descuentos · $customer';
  }

  @override
  String get recurrenceMonthList => 'En los meses elegidos';

  @override
  String get recurrenceMonths => 'Cada N meses';

  @override
  String get recurrenceWeeks => 'Cada N semanas';

  @override
  String registerProduct(String product) {
    return 'Registrar $product';
  }

  @override
  String get registerUnit => 'Registrar unidad';

  @override
  String get registered => 'Registrado';

  @override
  String get rejected => 'Rechazado';

  @override
  String get remove => 'Eliminar';

  @override
  String get removeAndScrap => 'Quitar y desechar';

  @override
  String get removeBackToStock => 'Quitar, devolver al stock';

  @override
  String get removeLine => 'Eliminar línea';

  @override
  String removedBy(String date, String name) {
    return 'quitado el $date por $name';
  }

  @override
  String get reopenJob => 'Reabrir trabajo';

  @override
  String get repairAnnouncedByTicket =>
      'El cliente la anunció (el producto aún no ha llegado)';

  @override
  String get repairAnnouncedOk =>
      'Reparación anunciada. Escriba el número en el paquete y envíenos el producto.';

  @override
  String get repairPhotosHelp =>
      'Las fotos del producto y de la avería nos ayudan mucho.';

  @override
  String get repairPortalAnnounced => 'Anunciada, aún no recibida';

  @override
  String get repairPortalInRepair => 'En reparación';

  @override
  String get repairPortalReady => 'Reparada, lista para enviar';

  @override
  String get repairPortalWaitingCustomer => 'Esperando su respuesta';

  @override
  String get repairStatusAnnounced => 'Anunciada';

  @override
  String get repairStatusCancelled => 'Cancelada';

  @override
  String get repairStatusCompleted => 'Completada';

  @override
  String get repairStatusInProgress => 'En curso';

  @override
  String get repairStatusReceived => 'Recibida';

  @override
  String get repairStatusRouted => 'En cola del departamento';

  @override
  String get repairStatusShipped => 'Enviada de vuelta';

  @override
  String get repairStatusWaitingCustomer => 'Esperando al cliente';

  @override
  String get repairStatusWaitingParts => 'Esperando piezas';

  @override
  String get repairs => 'Reparaciones';

  @override
  String get replaceSignature => 'Sustituir firma';

  @override
  String get replyQueued => 'Respuesta en cola de envío';

  @override
  String get replyToCustomer => 'Responder al cliente';

  @override
  String get reportQueued => 'El informe se enviará';

  @override
  String get reportSend => 'Enviar informe por correo';

  @override
  String reportSentTo(String to, String date) {
    return 'Enviado a $to el $date';
  }

  @override
  String get reportView => 'Ver informe (PDF)';

  @override
  String repricingFailed(String error) {
    return 'No se han podido calcular los precios de hoy: $error';
  }

  @override
  String get requestDismissedSnack => 'Solicitud rechazada.';

  @override
  String get requestLessUrgent => 'Menos urgente';

  @override
  String get requestMoreUrgent => 'Más urgente (urgente)';

  @override
  String get requestPriorityChange => 'Solicitar cambio de prioridad';

  @override
  String get requestStatusApplied => 'aplicada';

  @override
  String get requestStatusDismissed => 'rechazada';

  @override
  String get requestStatusOpen => 'abierta';

  @override
  String get required => 'Obligatorio';

  @override
  String get resolutionHours => 'Resolución en (horas)';

  @override
  String get resolutionMinutes => 'Resolución (min)';

  @override
  String get resolutionTime => 'Resolución';

  @override
  String get responseTimes => 'Tiempos de respuesta y resolución';

  @override
  String get responseHours => 'Respuesta en (horas)';

  @override
  String get retry => 'Reintentar';

  @override
  String get revisionActivated => 'Revisión activada';

  @override
  String revisionItem(int revision, String status, int lines) {
    return 'Revisión $revision · $status · $lines líneas';
  }

  @override
  String get revisionNotes => 'Notas de la revisión';

  @override
  String revisionNumber(int revision) {
    return 'Revisión $revision';
  }

  @override
  String revisionPriceLists(String agreed, String current) {
    return 'Precios acordados: tarifa del $agreed. Precios actuales: tarifa del $current.';
  }

  @override
  String revisionViewNotice(int revision, int current) {
    return 'Está viendo la revisión $revision (solo lectura). La revisión actual es la $current.';
  }

  @override
  String get revisions => 'Revisiones';

  @override
  String get roleInvoicing => 'Facturación';

  @override
  String get roleManagement => 'Dirección';

  @override
  String get roleOther => 'Otro';

  @override
  String get rolePurchasing => 'Compras';

  @override
  String get roleQuality => 'Calidad';

  @override
  String get roleSalesContact => 'Contacto comercial';

  @override
  String get roleTechnical => 'Técnico';

  @override
  String get roles => 'Funciones';

  @override
  String get roundTo => 'Redondear a';

  @override
  String get routeNote => 'Nota para el departamento';

  @override
  String get routeRepair => 'Enviar a departamento';

  @override
  String get ruleActions => 'Acciones';

  @override
  String get ruleConditions => 'Condiciones (deben cumplirse todas)';

  @override
  String get ruleConditionsHelp =>
      'Elija los valores que quiera por línea; el ticket necesita uno. Las líneas vacías se ignoran.';

  @override
  String get ruleNameRequired => 'Una regla necesita un nombre.';

  @override
  String get ruleResultAfterStop => 'omitida (detenida)';

  @override
  String get ruleResultInactive => 'desactivada';

  @override
  String get ruleResultMatched => 'se aplica';

  @override
  String get ruleResultNoMatch => 'no coincide';

  @override
  String get ruleResultOtherTrigger => 'otro evento';

  @override
  String get ruleTrigger => 'Cuándo';

  @override
  String get ruleTriggerCreated => 'Se crea un ticket';

  @override
  String get ruleTriggerCustomerReplied => 'El cliente responde';

  @override
  String get ruleTriggerUpdated => 'El personal actualiza un ticket';

  @override
  String get ruleTriggerLinked => 'Se vincula un ticket';

  @override
  String get ruleLinkRelations => 'Relación de vínculo';

  @override
  String get ruleLinkChild => 'Tiene hijo en el lote';

  @override
  String get ruleLinkParent => 'Pertenece a un lote';

  @override
  String get ruleLinkRelated => 'Relacionado';

  @override
  String get ruleLinkDuplicateOf => 'Duplicado de';

  @override
  String get ruleLinkDuplicatedBy => 'Tiene duplicado';

  @override
  String get salesperson => 'Comercial';

  @override
  String get save => 'Guardar';

  @override
  String get saveChanges => 'Guardar cambios';

  @override
  String get saveDraft => 'Guardar borrador';

  @override
  String get saved => 'Guardado';

  @override
  String savedNumber(String number) {
    return '$number guardado';
  }

  @override
  String get scheduledEnd => 'Fin';

  @override
  String get scheduledStart => 'Inicio';

  @override
  String get scrapPercent => 'Merma %';

  @override
  String get search => 'Buscar';

  @override
  String get send => 'Enviar';

  @override
  String get sendBackToTriage => 'Devolver a triaje';

  @override
  String get sendLoginLink => 'Enviar enlace de acceso';

  @override
  String get sendOrderConfirmation => 'Enviar confirmación de pedido';

  @override
  String get sendOrderConfirmationHelp =>
      'La confirmación de pedido se envía al cliente por correo electrónico en PDF. Después ya no se podrá editar la revisión.';

  @override
  String get senderDomain => 'Dominio del remitente';

  @override
  String get serial => 'n.º de serie';

  @override
  String get serialBuiltIn => 'montado';

  @override
  String get serialDelivered => 'entregado';

  @override
  String get serialInStock => 'en stock';

  @override
  String get serialInstalled => 'instalado';

  @override
  String get serialNumber => 'Número de serie';

  @override
  String get serialNumbers => 'Números de serie';

  @override
  String get serialNumbersHelp =>
      'Cada unidad tiene su propio número de serie e historial';

  @override
  String get serialScrapped => 'desechado';

  @override
  String get server => 'Servidor';

  @override
  String get serviceReport => 'Informe de servicio';

  @override
  String get setWarranty => 'Definir garantía';

  @override
  String get showInactive => 'Mostrar inactivos';

  @override
  String signedByOn(String name, String date) {
    return 'Firmado por $name el $date';
  }

  @override
  String get signerName => 'Nombre del firmante';

  @override
  String get signHere => 'Firme aquí';

  @override
  String get signIn => 'Iniciar sesión';

  @override
  String get signOut => 'Cerrar sesión';

  @override
  String signedInAs(String name) {
    return 'Conectado como $name';
  }

  @override
  String get signingIn => 'Accediendo…';

  @override
  String get singleProduct => 'Producto concreto';

  @override
  String get siteAddress => 'Dónde ir';

  @override
  String get siteName => 'Nombre del lugar';

  @override
  String skippedWithoutPrice(int count) {
    return '$count combinaciones producto/zona no tienen precio y se omiten';
  }

  @override
  String get sla => 'SLA';

  @override
  String get slaAndSatisfaction => 'SLA y satisfacción';

  @override
  String get slaAtRisk => 'En riesgo';

  @override
  String get slaBreached => 'Incumplido';

  @override
  String get slaCompliance => 'Cumplimiento del SLA';

  @override
  String slaComplianceDetail(int breached, int total) {
    return '$breached de $total incumplidos';
  }

  @override
  String slaDue(String date) {
    return 'Vence $date';
  }

  @override
  String get slaFilterAny => 'Cualquier estado SLA';

  @override
  String get slaFirstResponse => 'Primera respuesta';

  @override
  String slaLeft(String time) {
    return 'quedan $time';
  }

  @override
  String get slaMet => 'Cumplido';

  @override
  String get slaNone => 'Sin SLA';

  @override
  String get slaOnTime => 'A tiempo';

  @override
  String slaOverdue(String time) {
    return '$time de retraso';
  }

  @override
  String get slaPaused => 'Reloj detenido: esperando al cliente';

  @override
  String get slaPolicies => 'Niveles de servicio (SLA)';

  @override
  String get slaPoliciesHelp =>
      'Tiempo transcurrido real; no se tienen en cuenta las horas laborables. El reloj se detiene mientras un ticket espera al cliente.';

  @override
  String get slaResolution => 'Resolución';

  @override
  String get splitAction => 'Dividir';

  @override
  String splitFiles(int count) {
    return '$count archivo(s)';
  }

  @override
  String get splitHelp =>
      'Elija los mensajes que pasan a un ticket nuevo del mismo cliente. Sus archivos los acompañan. No se puede deshacer (los tickets se pueden volver a fusionar).';

  @override
  String get splitKeepOne =>
      'Al menos un mensaje debe quedarse en este ticket.';

  @override
  String get splitSubjectOptional => 'Asunto del ticket nuevo (opcional)';

  @override
  String get splitTicket => 'Dividir ticket…';

  @override
  String get stage => 'Fase';

  @override
  String get stageLead => 'prospecto';

  @override
  String get stageLost => 'perdida';

  @override
  String get stageNegotiation => 'negociación';

  @override
  String get stageProposal => 'propuesta';

  @override
  String get stageQualified => 'cualificada';

  @override
  String get stageWon => 'ganada';

  @override
  String get startDate => 'Fecha de inicio';

  @override
  String get startJob => 'Empezar trabajo';

  @override
  String get startWork => 'Empezar el trabajo';

  @override
  String get status => 'Estado';

  @override
  String get statusAccepted => 'aceptado';

  @override
  String get statusAfterwards => 'Estado después';

  @override
  String get statusDraft => 'borrador';

  @override
  String get statusRejected => 'rechazado';

  @override
  String get statusSent => 'enviado';

  @override
  String get statusSuperseded => 'sustituido';

  @override
  String get stopOnMatch => 'Parar tras esta regla';

  @override
  String get stopOnMatchHelp =>
      'Si se cumple, se omiten las reglas siguientes.';

  @override
  String get stockAdjust => 'Ajustar';

  @override
  String get stockAdjustReason => '¿Por qué se corrige el stock?';

  @override
  String get stockAdjustRequired =>
      'Elija una ubicación, introduzca una cantidad y un motivo.';

  @override
  String get stockAllWarehouses => 'Todos los almacenes';

  @override
  String get stockAssignedTo => 'Asignado a';

  @override
  String get stockAvailable => 'Disponible';

  @override
  String get stockBarcode => 'Código de barras';

  @override
  String get stockBelowReorder => 'Bajo el punto de pedido';

  @override
  String get stockChangeBy => 'Cambiar en (+/−)';

  @override
  String get stockCounts => 'Inventarios';

  @override
  String stockQuarantinedQty(String quantity) {
    return '$quantity en cuarentena o bloqueado';
  }

  @override
  String stockExpiredQty(String quantity) {
    return '$quantity caducado(s)';
  }

  @override
  String get stockExpiry => 'Fecha de caducidad';

  @override
  String get stockFrom => 'Desde';

  @override
  String get stockInVans => 'En furgonetas';

  @override
  String get stockInvalidNumbers =>
      'El coste, los niveles de pedido y el plazo deben ser números.';

  @override
  String get stockIssue => 'Entregar';

  @override
  String get stockKindVan => 'Furgoneta de servicio';

  @override
  String get stockKindWarehouse => 'Almacén';

  @override
  String get stockLeadTime => 'Plazo de entrega (días)';

  @override
  String get stockLocation => 'Ubicación';

  @override
  String get stockLocations => 'Existencias por ubicación';

  @override
  String get stockLot => 'Lote';

  @override
  String get stockLotNumber => 'Número de lote';

  @override
  String get stockLotTrackingHelp => 'Lotes';

  @override
  String get stockMoves => 'Movimientos';

  @override
  String get stockNewLocation => 'Nueva ubicación';

  @override
  String get stockNewLot => 'Lote nuevo';

  @override
  String get stockNewQuantity => 'Nueva cantidad';

  @override
  String get stockNewVan => 'Nueva furgoneta de servicio';

  @override
  String get stockNewWarehouse => 'Nuevo almacén';

  @override
  String get stockNoMoves => 'Aún no hay movimientos';

  @override
  String get stockNoLocationsHint =>
      'Aún no hay ubicaciones. Un administrador crea un almacén y una ubicación en Existencias > Almacenes.';

  @override
  String get stockNoWarehouses =>
      'Aún no hay almacenes. Un administrador los crea aquí.';

  @override
  String get stockNote => 'Nota';

  @override
  String get stockNothingInStock => 'Sin existencias';

  @override
  String get stockOnHand => 'En stock';

  @override
  String get stockOnlyInStock => 'Solo con existencias';

  @override
  String get stockProductQuantityRequired =>
      'Elija un producto e introduzca una cantidad.';

  @override
  String get stockReasonConsumption => 'Consumo';

  @override
  String get stockReasonCorrection => 'Corrección';

  @override
  String get stockReasonCount => 'Inventario';

  @override
  String get stockReasonManualReceipt => 'Recepción manual';

  @override
  String get stockReasonProductionOutput => 'Salida de producción';

  @override
  String get stockReasonPurchaseReceipt => 'Recepción de compra';

  @override
  String get stockReasonRepairUse => 'Usado en reparación';

  @override
  String get stockReasonReturn => 'Devolución de cliente';

  @override
  String get stockReasonReversal => 'Reversión';

  @override
  String get stockReasonScrap => 'Desecho';

  @override
  String get stockReasonShipment => 'Envío';

  @override
  String get stockReasonVanReplenishment => 'Reposición de furgoneta';

  @override
  String get stockReceive => 'Recibir';

  @override
  String get stockReorderMax => 'Máximo de pedido';

  @override
  String get stockReorderMin => 'Mínimo de pedido';

  @override
  String get stockReservations => 'Reservado para pedidos';

  @override
  String get stockReserved => 'Reservado';

  @override
  String get stockReverse => 'Revertir';

  @override
  String get stockReverseAnyway => 'Revertir de todos modos';

  @override
  String get stockReverseTitle => 'Revertir este movimiento';

  @override
  String get stockReversed => 'revertido';

  @override
  String stockShortBy(String quantity) {
    return 'Faltan $quantity';
  }

  @override
  String get stockStandardCost => 'Coste estándar';

  @override
  String get stockStateAvailable => 'En stock';

  @override
  String get stockStateNotStocked => 'Sin gestión de stock';

  @override
  String get stockStatePartial => 'Parcialmente en stock';

  @override
  String get stockStateReserved => 'Reservado';

  @override
  String get stockStateShort => 'Sin stock';

  @override
  String get stockTitle => 'Existencias';

  @override
  String get stockTo => 'Hacia';

  @override
  String get stockTrackingLot => 'lote';

  @override
  String get stockTransfer => 'Traspasar';

  @override
  String get stockWarehouse => 'Almacén';

  @override
  String get stockWarehouses => 'Almacenes';

  @override
  String get street => 'Calle';

  @override
  String get streetAddress => 'Calle y número';

  @override
  String structureRevision(int revision) {
    return 'Estructura (revisión $revision)';
  }

  @override
  String get subassembly => 'subconjunto';

  @override
  String get subject => 'Asunto';

  @override
  String get subjectContains => 'El asunto contiene';

  @override
  String get subjectOptional => 'Asunto (opcional)';

  @override
  String suggested(String value) {
    return 'Sugerencia: $value';
  }

  @override
  String get tag => 'Etiqueta';

  @override
  String get suspendContract => 'Suspender';

  @override
  String get tags => 'Etiquetas';

  @override
  String get takePhoto => 'Hacer una foto';

  @override
  String get tasks => 'Tareas';

  @override
  String tasksProgress(String done, String total) {
    return '$done de $total hechas';
  }

  @override
  String get team => 'Equipo';

  @override
  String get teamLead => 'Responsable';

  @override
  String get teamMembers => 'Miembros';

  @override
  String get teamName => 'Nombre del equipo';

  @override
  String get teams => 'Equipos';

  @override
  String get technicians => 'Técnicos';

  @override
  String get text => 'Texto';

  @override
  String get ticket => 'Ticket';

  @override
  String get ticketClosed => 'Cerrado';

  @override
  String get ticketDetails => 'Detalles del ticket';

  @override
  String get ticketInProgress => 'En tramitación';

  @override
  String get ticketMerged => 'Tickets combinados';

  @override
  String get ticketOpened => 'Ticket creado';

  @override
  String ticketSplit(String number) {
    return 'Ticket $number creado';
  }

  @override
  String get ticketStatusClosed => 'cerrado';

  @override
  String get ticketStatusNew => 'nuevo';

  @override
  String get ticketStatusOpen => 'abierto';

  @override
  String get ticketStatusPendingCustomer => 'esperando al cliente';

  @override
  String get ticketStatusPendingInternal => 'esperando a un compañero';

  @override
  String get ticketVolume => 'Tickets creados y cerrados';

  @override
  String get ticketWaitingForYou => 'Esperando su respuesta';

  @override
  String get tickets => 'Tickets';

  @override
  String get timeLogged => 'Tiempo registrado';

  @override
  String get timeNote => 'Nota';

  @override
  String timeTotal(String total, String billable) {
    return 'Total $total, facturable $billable';
  }

  @override
  String timeTotals(String work, String travel) {
    return 'Trabajo $work · Desplazamiento $travel';
  }

  @override
  String get timeTracking => 'Registro de tiempo';

  @override
  String get timeZone => 'Zona horaria';

  @override
  String get title => 'Título';

  @override
  String get titleCustomerValueRequired =>
      'El título, el cliente y un valor válido son obligatorios.';

  @override
  String get titleMr => 'Sr.';

  @override
  String get titleMs => 'Sra.';

  @override
  String get titleNone => 'No especificado';

  @override
  String get to => 'Para';

  @override
  String get topCategories => 'Categorías principales';

  @override
  String get topTags => 'Etiquetas principales';

  @override
  String get total => 'Total';

  @override
  String productsTotalChange(String from, String to, String difference) {
    return 'Productos sin envío ni IVA: $from → $to ($difference)';
  }

  @override
  String get totalExclVat => 'Total sin IVA';

  @override
  String get totalInclVat => 'Total IVA incl.';

  @override
  String get totalsToBuyOrMake => 'Totales a comprar o fabricar';

  @override
  String get tracking => 'Trazabilidad';

  @override
  String get twoLetters => '2 letras';

  @override
  String get type => 'Tipo';

  @override
  String get unassigned => 'Sin asignar';

  @override
  String get unchanged => 'Sin cambios';

  @override
  String get unit => 'Unidad';

  @override
  String get unitPrice => 'Precio unitario';

  @override
  String get unitPriceExclVat => 'Precio unitario (sin IVA)';

  @override
  String get unknownCaller => 'Llamante desconocido';

  @override
  String get until => 'Hasta';

  @override
  String get upcomingVisits => 'Próximas visitas';

  @override
  String get updateToCurrentPrices => 'Actualizar a precios actuales';

  @override
  String get updated => 'Actualizado';

  @override
  String get uploadingFile => 'Subiendo…';

  @override
  String get uploadingPhotos => 'Subiendo…';

  @override
  String get useAnotherPriceListDate => 'Usar otra fecha de tarifa';

  @override
  String get validFrom => 'Válido desde';

  @override
  String validFromDate(String date) {
    return 'Válido desde $date';
  }

  @override
  String validUntil(String date) {
    return 'válido hasta $date';
  }

  @override
  String get value => 'Valor';

  @override
  String get vat => 'IVA';

  @override
  String get vatNumber => 'NIF-IVA';

  @override
  String vatOn(String rate, String base) {
    return 'IVA $rate % sobre $base';
  }

  @override
  String get vatPercent => 'IVA %';

  @override
  String get viaPortal => 'A través del portal de clientes';

  @override
  String get visitTemplates => 'Visitas';

  @override
  String get visitTitleRequired => 'Cada visita necesita un título';

  @override
  String get warranty => 'Garantía';

  @override
  String get warrantyExpired => 'Garantía vencida';

  @override
  String get warrantyIn => 'En garantía';

  @override
  String get warrantyOut => 'Fuera de garantía';

  @override
  String get warrantyUnknown => 'Desconocida';

  @override
  String get weekdayFriday => 'Viernes';

  @override
  String get weekdayMonday => 'Lunes';

  @override
  String get weekdaySaturday => 'Sábado';

  @override
  String get weekdaySunday => 'Domingo';

  @override
  String get weekdayThursday => 'Jueves';

  @override
  String get weekdayTuesday => 'Martes';

  @override
  String get weekdayWednesday => 'Miércoles';

  @override
  String warrantyUntilDate(String date) {
    return 'hasta $date';
  }

  @override
  String get warrantyUntilLabel => 'Garantía hasta';

  @override
  String weighted(String amount) {
    return 'ponderado $amount';
  }

  @override
  String get whatWasAsked => '¿Qué se ha preguntado?';

  @override
  String get whoIsCalling => '¿Quién llama?';

  @override
  String get won => 'Ganada';

  @override
  String get workFrom => 'Desde';

  @override
  String get workKindTravel => 'Desplazamiento';

  @override
  String get workKindWork => 'Trabajo';

  @override
  String get workLogs => 'Tiempo registrado';

  @override
  String get workUntil => 'Hasta';

  @override
  String writeIn(String language) {
    return 'Escribir en $language';
  }

  @override
  String get yes => 'Sí';

  @override
  String get yourMessage => 'Su mensaje';

  @override
  String get yourReference => 'Su referencia (RMA o pedido)';

  @override
  String get zone => 'Zona';

  @override
  String zoneAndRebate(String zone, String percent) {
    return 'Zona $zone · descuento general $percent %';
  }

  @override
  String get zonesNoneAll => 'Zonas (sin selección = todas)';

  @override
  String get kbTitle => 'Base de conocimiento';

  @override
  String get kbNewArticle => 'Nuevo artículo';

  @override
  String get kbSearchHint => 'Buscar artículos';

  @override
  String get kbAllCategories => 'Todas las categorías';

  @override
  String get kbAllStatuses => 'Todos los estados';

  @override
  String get kbAllAudiences => 'Todos los públicos';

  @override
  String get kbManageCategories => 'Categorías';

  @override
  String get kbStatusPublished => 'Publicado';

  @override
  String get kbStatusArchived => 'Archivado';

  @override
  String get kbAudience => 'Público';

  @override
  String get kbAudienceInternal => 'Interno (solo personal)';

  @override
  String get kbAudiencePortal => 'Portal de clientes';

  @override
  String get kbAudiencePublic => 'Público';

  @override
  String get kbArticleTitle => 'Título';

  @override
  String get kbSummary => 'Resumen';

  @override
  String get kbBody => 'Texto (Markdown)';

  @override
  String get kbPreview => 'Vista previa';

  @override
  String get kbWriteTab => 'Escribir';

  @override
  String get kbMarkdownHelp =>
      'Use # para títulos, **negrita**, *cursiva*, - para listas, [texto](https://…) para enlaces y ![descripción](image:ID) para imágenes.';

  @override
  String get kbTagsLabel => 'Etiquetas (separadas por comas)';

  @override
  String get kbRelated => 'Artículos relacionados';

  @override
  String get kbAddRelated => 'Añadir artículo relacionado';

  @override
  String get kbImages => 'Imágenes';

  @override
  String get kbUploadImage => 'Subir imagen';

  @override
  String get kbInsertImage => 'Insertar en el texto';

  @override
  String get kbPublish => 'Publicar';

  @override
  String get kbUnpublish => 'Despublicar';

  @override
  String get kbArchive => 'Archivar';

  @override
  String get kbHistory => 'Historial de versiones';

  @override
  String kbVersionLine(int version, String name, String date) {
    return 'Versión $version · $name · $date';
  }

  @override
  String get kbRestore => 'Restaurar esta versión';

  @override
  String kbRestoredFrom(int version) {
    return 'restaurada desde la versión $version';
  }

  @override
  String kbFeedback(int yes, int no) {
    return '$yes lo encontraron útil, $no no';
  }

  @override
  String kbViews(int count) {
    return '$count vistas';
  }

  @override
  String get kbNoArticles => 'No se encontraron artículos.';

  @override
  String kbAppLanguage(String language) {
    return '$language (idioma de la aplicación)';
  }

  @override
  String get kbNoCategory => 'Sin categoría';

  @override
  String get kbMainCategory => 'Categoría principal';

  @override
  String get kbSortOrder => 'Orden';

  @override
  String get kbNewCategory => 'Nueva categoría';

  @override
  String get kbCategoryNames => 'Nombre por idioma';

  @override
  String get kbDelete => 'Eliminar';

  @override
  String get kbSuggestedArticles => 'Artículos sugeridos';

  @override
  String get kbNoSuggestions => 'No hay artículos que coincidan.';

  @override
  String get kbInsertText => 'Insertar texto';

  @override
  String get kbInsertLink => 'Insertar enlace';

  @override
  String get kbInsertArticle => 'Insertar artículo';

  @override
  String get kbNoPortalLink =>
      'Este artículo es interno: solo se puede insertar su texto.';

  @override
  String get kbHelp => 'Ayuda';

  @override
  String get kbHelpHeading => '¿Cómo podemos ayudarle?';

  @override
  String get kbHelpSearch => 'Buscar en los artículos de ayuda';

  @override
  String get kbHelpEmpty =>
      'No se encontraron artículos. Puede abrir un ticket.';

  @override
  String get kbWasHelpful => '¿Le ha resultado útil este artículo?';

  @override
  String get kbYes => 'Sí';

  @override
  String get kbNo => 'No';

  @override
  String get kbThanks => 'Gracias por sus comentarios.';

  @override
  String get kbStillNeedHelp => '¿Necesita más ayuda? Abra un ticket.';

  @override
  String get kbRelatedReading => 'Artículos relacionados';

  @override
  String get kbDeflectionTitle =>
      'Estos artículos quizá ya respondan a su pregunta';

  @override
  String kbShownIn(String language) {
    return 'No disponible en su idioma; se muestra en $language.';
  }

  @override
  String kbUpdatedOn(String date) {
    return 'Actualizado el $date';
  }

  @override
  String offlineWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count cambios pendientes de sincronizar',
      one: '1 cambio pendiente de sincronizar',
    );
    return '$_temp0';
  }

  @override
  String offlineFailedCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count requieren su atención',
      one: '1 requiere su atención',
    );
    return '$_temp0';
  }

  @override
  String get offlineQueueTitle => 'Cambios pendientes de sincronizar';

  @override
  String get offlineSyncNow => 'Sincronizar ahora';

  @override
  String get offlineRetry => 'Reintentar';

  @override
  String get offlineDiscard => 'Descartar';

  @override
  String get offlineDiscardQuestion =>
      '¿Descartar este cambio? No se enviará al servidor.';

  @override
  String get offlineAllSynced => 'Todo está sincronizado.';

  @override
  String offlineAttempts(int count) {
    return 'Intentos: $count';
  }

  @override
  String offlineLastError(String message) {
    return 'Último error: $message';
  }

  @override
  String get offlineRejected =>
      'El servidor rechazó este cambio. Puede que el trabajo se haya reasignado, cancelado o modificado entretanto.';

  @override
  String offlineDataFrom(String time) {
    return 'Sin conexión: datos de $time';
  }

  @override
  String get offlinePendingSync => 'Pendiente de sincronizar';

  @override
  String get offlineQueuedMessage =>
      'Sin conexión: guardado en este dispositivo, se enviará cuando vuelva a estar en línea.';

  @override
  String offlinePhotosWaiting(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count fotos pendientes de subir',
      one: '1 foto pendiente de subir',
    );
    return '$_temp0';
  }

  @override
  String get offlineTooLarge =>
      'Demasiado grande para guardarlo sin conexión. Conéctese para enviarlo.';

  @override
  String get offlineReload => 'Recargar';

  @override
  String get offlineOpStart => 'Iniciar el trabajo';

  @override
  String get offlineOpTaskDone => 'Tarea marcada';

  @override
  String get offlineOpTaskUndone => 'Tarea desmarcada';

  @override
  String get offlineOpTaskAdd => 'Nueva tarea';

  @override
  String get offlineOpWorkLog => 'Registro de tiempo';

  @override
  String get offlineOpPart => 'Pieza utilizada';

  @override
  String get offlineOpComplete => 'Completar el trabajo';

  @override
  String get offlineOpDecline => 'El cliente se negó a firmar';

  @override
  String get offlineOpSignature => 'Firma del cliente';

  @override
  String get offlineOpPhoto => 'Foto';

  @override
  String get collabEscalate => 'Escalar';

  @override
  String get collabEscalateTitle => 'Escalar ticket';

  @override
  String get collabDelegate => 'Transferir';

  @override
  String get collabDelegateTitle => 'Transferir ticket';

  @override
  String get collabEscalateTo => 'Escalar a';

  @override
  String get collabNoTarget => 'Responsables del equipo del ticket';

  @override
  String get collabPerson => 'Compañero';

  @override
  String get collabTeam => 'Equipo';

  @override
  String get collabHandOverTo => 'Nuevo responsable';

  @override
  String get collabReasonRequired => 'Motivo (obligatorio)';

  @override
  String get collabRaisePriority => 'Subir la prioridad un nivel';

  @override
  String get collabCommentOptional =>
      'Comentario para el nuevo responsable (opcional)';

  @override
  String get collabInternalHint => 'Interno: nunca se envía al cliente.';

  @override
  String get collabEscalated => 'Ticket escalado';

  @override
  String get collabHandedOver => 'Ticket transferido';

  @override
  String get collabEscalatedBadge => 'Escalado';

  @override
  String collabEscalatedBy(String name) {
    return 'Escalado por $name';
  }

  @override
  String get collabWatch => 'Seguir';

  @override
  String get collabUnwatch => 'Dejar de seguir';

  @override
  String get collabWatchers => 'Seguidores';

  @override
  String get collabNoWatchers => 'Nadie sigue este ticket';

  @override
  String get collabAddWatcher => 'Añadir seguidor';

  @override
  String get collabActivity => 'Actividad';

  @override
  String get collabNoActivity => 'Aún no hay actividad';

  @override
  String collabSeenBy(String readers) {
    return 'Visto por $readers';
  }

  @override
  String get collabFilterUnread => 'No leídos';

  @override
  String get collabFilterWatching => 'Seguidos';

  @override
  String get collabFilterEscalated => 'Escalados';

  @override
  String get collabUnreadTooltip => 'No leído';

  @override
  String collabReplying(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names están respondiendo',
      one: '$names está respondiendo',
    );
    return '$_temp0 — coordínese antes de enviar';
  }

  @override
  String collabViewing(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names están viendo este ticket',
      one: '$names está viendo este ticket',
    );
    return '$_temp0';
  }

  @override
  String collabConfirmSend(int count, String names) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$names están respondiendo a este ticket ahora mismo.',
      one: '$names está respondiendo a este ticket ahora mismo.',
    );
    return '$_temp0 ¿Enviar de todos modos?';
  }

  @override
  String get collabSendAnyway => 'Enviar de todos modos';

  @override
  String get collabSystem => 'Sistema';

  @override
  String collabEventCreated(String actor) {
    return '$actor creó el ticket';
  }

  @override
  String collabEventAssignedOwner(String actor, String owner) {
    return '$actor asignó el ticket a $owner';
  }

  @override
  String collabEventOwnerCleared(String actor) {
    return '$actor quitó al responsable';
  }

  @override
  String collabEventTeam(String actor, String team) {
    return '$actor movió el ticket al equipo $team';
  }

  @override
  String collabEventTeamCleared(String actor) {
    return '$actor quitó el equipo';
  }

  @override
  String collabEventDelegated(String actor, String owner) {
    return '$actor transfirió el ticket a $owner';
  }

  @override
  String collabEventEscalated(String actor) {
    return '$actor escaló el ticket';
  }

  @override
  String collabEventStatus(String actor, String before, String after) {
    return '$actor cambió el estado de $before a $after';
  }

  @override
  String collabEventPriority(String actor, String before, String after) {
    return '$actor cambió la prioridad de $before a $after';
  }

  @override
  String collabEventMergedInto(String actor, String number) {
    return '$actor fusionó este ticket en $number';
  }

  @override
  String collabEventMergedFrom(String actor, String number) {
    return '$actor fusionó $number en este ticket';
  }

  @override
  String collabEventTagAdded(String actor, String tag) {
    return '$actor añadió la etiqueta $tag';
  }

  @override
  String collabEventTagRemoved(String actor, String tag) {
    return '$actor quitó la etiqueta $tag';
  }

  @override
  String collabMsgCustomer(String actor) {
    return '$actor (cliente) escribió';
  }

  @override
  String collabMsgReply(String actor) {
    return '$actor respondió al cliente';
  }

  @override
  String collabMsgNote(String actor) {
    return '$actor añadió una nota interna';
  }

  @override
  String collabMsgCall(String actor) {
    return '$actor registró una llamada';
  }

  @override
  String get planningTitle => 'Planificación';

  @override
  String get planningDay => 'Día';

  @override
  String get planningWeek => 'Semana';

  @override
  String get planningToday => 'Hoy';

  @override
  String get planningPrevious => 'Anterior';

  @override
  String get planningNext => 'Siguiente';

  @override
  String get planningBacklog => 'Por planificar';

  @override
  String get planningBacklogEmpty => 'Nada más que planificar.';

  @override
  String get planningSkillFilter => 'Habilidad';

  @override
  String get planningAllSkills => 'Todas las habilidades';

  @override
  String get planningNoTechnicians =>
      'No hay técnicos que mostrar. Asigne el rol de técnico a los usuarios.';

  @override
  String get planningPlan => 'Planificar';

  @override
  String planningScheduleJob(String number) {
    return 'Planificar $number';
  }

  @override
  String get planningSuggestions => 'Sugerencias';

  @override
  String get planningShowSuggestions => 'Mostrar sugerencias';

  @override
  String get planningNoSuggestions =>
      'No se encontró ningún hueco libre en las próximas dos semanas.';

  @override
  String planningMissingSkills(int count) {
    return 'Faltan $count habilidad(es)';
  }

  @override
  String get planningRequiredSkills => 'Habilidades requeridas';

  @override
  String get planningChecking => 'Comprobando…';

  @override
  String get planningNoConflicts => 'Sin conflictos.';

  @override
  String get planningConfirmTitle => '¿Planificar con conflictos?';

  @override
  String get planningConfirmBody => 'Esta planificación tiene errores:';

  @override
  String get planningScheduleAnyway => 'Planificar de todos modos';

  @override
  String get planningScheduled => 'Trabajo planificado.';

  @override
  String planningConflictDoubleBooked(String name) {
    return '$name tiene otro trabajo en ese momento (incluido el desplazamiento).';
  }

  @override
  String planningConflictOutsideHours(String name) {
    return '$name queda fuera del horario de trabajo.';
  }

  @override
  String planningConflictOnAbsence(String name) {
    return '$name está ausente.';
  }

  @override
  String planningConflictMissingSkill(String name, String skill) {
    return '$name no tiene la habilidad $skill.';
  }

  @override
  String get planningConflictCrossesDays =>
      'El trabajo se extiende pasada la medianoche.';

  @override
  String get planningAbsenceVacation => 'Vacaciones';

  @override
  String get planningAbsenceSick => 'Enfermedad';

  @override
  String get planningAbsenceTraining => 'Formación';

  @override
  String get planningAbsenceOther => 'Otra ausencia';

  @override
  String get planningAgendaEmpty => 'Nada planificado.';

  @override
  String get planningSettingsTitle => 'Ajustes de planificación';

  @override
  String get planningAbsences => 'Ausencias';

  @override
  String get planningHours => 'Horario de trabajo';

  @override
  String get planningSkills => 'Habilidades';

  @override
  String get planningGeneral => 'General';

  @override
  String get planningAddAbsence => 'Añadir ausencia';

  @override
  String get planningNoAbsences => 'No hay ausencias registradas.';

  @override
  String get planningTechnician => 'Técnico';

  @override
  String get planningKind => 'Tipo';

  @override
  String get planningDefaultHours => 'Predeterminado de la empresa';

  @override
  String get planningUsesDefault =>
      'Sin horario propio: se aplica el predeterminado de la empresa.';

  @override
  String get planningAddBlock => 'Añadir tramo';

  @override
  String get planningAddSkill => 'Añadir habilidad';

  @override
  String get planningTechnicianSkills => 'Habilidades por técnico';

  @override
  String planningSkillLevel(int n) {
    return 'Nivel $n';
  }

  @override
  String get planningTravelBuffer =>
      'Tiempo de desplazamiento entre trabajos (minutos)';

  @override
  String get planningTravelBufferHelp =>
      'Se reserva entre dos trabajos de un técnico el mismo día.';

  @override
  String get planningDefaultJobMinutes =>
      'Duración predeterminada de un trabajo (minutos)';

  @override
  String get planningTimezone => 'Zona horaria';

  @override
  String get adminTitle => 'Administración';

  @override
  String get adminUsers => 'Usuarios';

  @override
  String get adminModules => 'Módulos';

  @override
  String get newUser => 'Nuevo usuario';

  @override
  String get editUser => 'Editar usuario';

  @override
  String get userDisabledModules => 'Módulos desactivados';

  @override
  String get userNotSignedIn => 'Aún no ha iniciado sesión';

  @override
  String get userResendInvitation => 'Enviar la invitación de nuevo';

  @override
  String get userInvitationSent => 'Invitación enviada';

  @override
  String get userCreated => 'Usuario añadido';

  @override
  String get userFilterAll => 'Todos los miembros';

  @override
  String get userFilterActive => 'Miembros activos';

  @override
  String get userFilterInactive => 'Miembros desactivados';

  @override
  String get userActiveHelp =>
      'Un miembro desactivado ya no puede iniciar sesión en esta empresa.';

  @override
  String get userCannotDeactivateSelf => 'No puede desactivarse a sí mismo.';

  @override
  String get userCannotDropOwnAdmin =>
      'No puede quitarse su propio rol de administrador.';

  @override
  String userRolePermissions(int count) {
    return '$count permisos';
  }

  @override
  String get userModulesHelp =>
      'Desactive módulos para esta persona. Los módulos desactivados por la empresa no se pueden volver a activar aquí.';

  @override
  String get userModuleCompanyOff => 'Desactivado para toda la empresa';

  @override
  String moduleRequires(String modules) {
    return 'Requiere $modules';
  }

  @override
  String get modulesIntro =>
      'Desactive los módulos que esta empresa no usa. Dejan de verse y el servidor rechaza sus peticiones.';

  @override
  String get modulesSaved => 'Módulos guardados';

  @override
  String moduleAlsoRequires(String modules) {
    return 'También necesita $modules';
  }

  @override
  String moduleAlsoSwitchedOff(String modules) {
    return 'También desactiva: $modules';
  }

  @override
  String moduleAlsoSwitchedOn(String modules) {
    return 'También activa: $modules';
  }

  @override
  String moduleExpand(String module) {
    return 'Expandir $module';
  }

  @override
  String moduleCollapse(String module) {
    return 'Contraer $module';
  }

  @override
  String get moduleOn => 'Activado';

  @override
  String get moduleOff => 'Desactivado';

  @override
  String moduleLevel(int level) {
    return 'Nivel $level';
  }

  @override
  String get userRoleAdmin => 'Administrador';

  @override
  String get userRoleSalesManager => 'Responsable de ventas';

  @override
  String get userRoleSales => 'Ventas';

  @override
  String get userRoleSupport => 'Soporte';

  @override
  String get userRoleProduction => 'Producción';

  @override
  String get userRoleWarehouse => 'Almacén';

  @override
  String get userRoleProductManager => 'Gestor de productos';

  @override
  String get userRoleWorkshop => 'Taller';

  @override
  String get userRoleTechnician => 'Técnico';

  @override
  String get userRoleDispatcher => 'Planificador';

  @override
  String get userRoleLogistics => 'Logística';

  @override
  String get userRoleViewer => 'Lector';

  @override
  String get moduleCustomers => 'Clientes';

  @override
  String get moduleProducts => 'Productos';

  @override
  String get moduleSales => 'Ventas';

  @override
  String get moduleEngineering => 'Ingeniería';

  @override
  String get moduleInventory => 'Inventario';

  @override
  String get moduleHelpdesk => 'Helpdesk';

  @override
  String get moduleKb => 'Base de conocimiento';

  @override
  String get moduleRepairs => 'Reparaciones';

  @override
  String get moduleField => 'Servicio de campo';

  @override
  String get purpose => 'Finalidad';

  @override
  String get purposeInstallation => 'Instalación';

  @override
  String get purposeStock => 'Stock';

  @override
  String get deliveryCountry => 'País de entrega';

  @override
  String deliveryCountryDefault(String country) {
    return 'Por defecto: $country';
  }

  @override
  String get deliveryCountryInvalid =>
      'Introduzca un código de país de dos letras, por ejemplo BE.';

  @override
  String get shippingNotRequired => 'no necesario';

  @override
  String get shippingPending => 'pendiente';

  @override
  String get shippingQuoted => 'cotizado';

  @override
  String get shippingRequested => 'solicitado';

  @override
  String get shippingPendingBanner =>
      'A la espera de un presupuesto de envío de logística. La oferta no se puede enviar hasta que se introduzca el coste.';

  @override
  String get shippingQuotedBanner =>
      'El coste de envío está cotizado y figura en la oferta como línea de envío.';

  @override
  String get shippingLineNote => 'Añadido por logística';

  @override
  String get sendAnyway => 'Enviar de todos modos';

  @override
  String sendAnywayHelp(String message) {
    return '$message\n\nComo logística puede enviar la oferta sin el coste de envío. ¿Enviarla de todos modos?';
  }

  @override
  String get shippingRequests => 'Solicitudes de envío';

  @override
  String get shippingQueue => 'Abiertas y solicitadas';

  @override
  String get markAsRequested => 'Marcar como solicitado';

  @override
  String get enterQuote => 'Introducir precio';

  @override
  String get carrier => 'Transportista';

  @override
  String get amount => 'Importe';

  @override
  String get currency => 'Moneda';

  @override
  String get quotedAmount => 'Importe cotizado';

  @override
  String get requestedAt => 'Solicitado el';

  @override
  String get amountRequired => 'Introduzca un importe válido.';

  @override
  String get carrierRequired => 'Introduzca el transportista.';

  @override
  String get packagingCategory => 'Categoría de embalaje';

  @override
  String get packagingCategories => 'Categorías de embalaje';

  @override
  String get newPackagingCategory => 'Nueva categoría de embalaje';

  @override
  String get requiresShippingQuote => 'Requiere un presupuesto de envío';

  @override
  String get lengthMm => 'Largo (mm)';

  @override
  String get widthMm => 'Ancho (mm)';

  @override
  String get heightMm => 'Alto (mm)';

  @override
  String get weightG => 'Peso (g)';

  @override
  String get dimensions => 'Dimensiones';

  @override
  String dimensionsValue(int length, int width, int height) {
    return '$length x $width x $height mm';
  }

  @override
  String get weight => 'Peso';

  @override
  String weightValue(int grams) {
    return '$grams g';
  }

  @override
  String get positiveWholeNumbers =>
      'Las dimensiones y el peso deben ser números enteros positivos o estar vacíos.';

  @override
  String get powerTab => 'Alimentación';

  @override
  String get powerNotElectrical =>
      'No hay alimentaciones indicadas: no es un producto eléctrico y nunca se compara con una red eléctrica.';

  @override
  String get powerAddSupply => 'Añadir alimentación';

  @override
  String get currentType => 'Tipo de corriente';

  @override
  String get currentAc => 'CA';

  @override
  String get currentDc => 'CC';

  @override
  String get voltageV => 'Tensión (V)';

  @override
  String get phases => 'Fases';

  @override
  String get frequencyHz => 'Frecuencia (Hz)';

  @override
  String get frequencyBoth => '50 y 60 Hz';

  @override
  String get tolerancePct => 'Tolerancia (%)';

  @override
  String get powerVoltageInvalid =>
      'Introduzca la tensión como un número entero positivo.';

  @override
  String get powerToleranceInvalid =>
      'La tolerancia debe ser un número entero de 0 a 50.';

  @override
  String get powerSupplyDuplicate => 'La misma alimentación figura dos veces.';

  @override
  String get powerCheckTitle => 'Comprobación de compatibilidad con la red';

  @override
  String get powerCheckHelp =>
      'Compara las alimentaciones guardadas con las redes eléctricas de un país.';

  @override
  String get powerGrid => 'Red eléctrica';

  @override
  String get powerAnyGrid => 'Cualquier red de este país';

  @override
  String get powerCheck => 'Comprobar';

  @override
  String powerResultCompatible(String country) {
    return 'Compatible con la red eléctrica de $country.';
  }

  @override
  String powerResultIncompatible(
    String country,
    String supported,
    String available,
  ) {
    return 'No encaja en la red de $country. Admitido: $supported. Disponible allí: $available.';
  }

  @override
  String get powerResultExternal =>
      'Funciona solo con corriente continua y necesita una fuente externa; no se compara con la red.';

  @override
  String get powerResultNotApplicable =>
      'No es un producto eléctrico; no hay nada que comprobar.';

  @override
  String powerResultUnknown(String country) {
    return 'No hay datos de red para $country: no se puede comprobar la compatibilidad.';
  }

  @override
  String get powerStatusCompatible => 'Compatible';

  @override
  String get powerStatusIncompatible => 'Incompatible';

  @override
  String get powerStatusExternal => 'Necesita fuente externa';

  @override
  String get powerStatusNotApplicable => 'No aplicable';

  @override
  String get powerStatusUnknown => 'Red desconocida';

  @override
  String get relatedTab => 'Relacionados';

  @override
  String get relationRules => 'Reglas';

  @override
  String get relationSuggestions => 'Sugerencias';

  @override
  String get relationNoRules => 'No se aplica ninguna regla a este producto.';

  @override
  String get relationNoSuggestions => 'Aún no hay sugerencias.';

  @override
  String get relationKindCompatible => 'Compatible';

  @override
  String get relationKindIncompatible => 'Incompatible';

  @override
  String get relationKindSuggested => 'Sugerido';

  @override
  String get relationAddRule => 'Añadir regla';

  @override
  String get relationEdit => 'Editar relación';

  @override
  String get relationsTitle => 'Relaciones entre productos';

  @override
  String get newRelation => 'Nueva relación';

  @override
  String get relationKindLabel => 'Tipo';

  @override
  String get relationSideA => 'Primer lado';

  @override
  String get relationSideB => 'Segundo lado';

  @override
  String get relationBidirectional => 'Se aplica en ambos sentidos';

  @override
  String get relationStrength => 'Fuerza (1-100)';

  @override
  String get relationStrengthHelp => 'Solo la usan las reglas sugeridas.';

  @override
  String get relationNeedSides =>
      'Elija un producto o una familia en ambos lados.';

  @override
  String get relationStrengthInvalid =>
      'La fuerza debe ser un número entero de 1 a 100.';

  @override
  String get relationsEmpty => 'Sin relaciones.';

  @override
  String relationFamilyValue(String code) {
    return 'Familia $code';
  }

  @override
  String get suggestionReasonRule => 'Regla';

  @override
  String get suggestionReasonOften => 'Se compran juntos a menudo';

  @override
  String suggestionStrength(int n) {
    return 'Fuerza $n';
  }

  @override
  String suggestionConfidence(int pct) {
    return 'Confianza $pct %';
  }

  @override
  String suggestionBecause(String code) {
    return 'Por $code';
  }

  @override
  String get powerGridsTitle => 'Redes eléctricas';

  @override
  String get newPowerGrid => 'Nueva red eléctrica';

  @override
  String get powerGridInvalid =>
      'Introduzca un código de país de dos letras, una tensión, 1 o 3 fases y 50 o 60 Hz.';

  @override
  String get warningKindPowerGrid => 'Red eléctrica';

  @override
  String get warningKindIncompatible => 'Productos incompatibles';

  @override
  String hintsPowerIncompatible(String code) {
    return '$code no encaja en la red eléctrica del lugar de entrega.';
  }

  @override
  String hintsSupported(String value) {
    return 'Admitido: $value';
  }

  @override
  String hintsAvailable(String value) {
    return 'Disponible: $value';
  }

  @override
  String hintsPowerExternal(String code) {
    return '$code funciona con corriente continua y necesita una fuente externa.';
  }

  @override
  String hintsPowerUnknown(String country, String code) {
    return 'No hay datos de red para $country, así que no se pudo comprobar $code. Añada la red del país en Redes eléctricas, en la página Productos.';
  }

  @override
  String hintsIncompatibleProducts(String a, String b) {
    return '$a y $b no son compatibles.';
  }

  @override
  String get suggestionsTitle => 'Adiciones sugeridas';

  @override
  String get hintsTitle => 'Advertencias y sugerencias';

  @override
  String revisionShippingExisting(String amount) {
    return 'Gastos de envío existentes: $amount';
  }

  @override
  String get revisionShippingReset =>
      'Con los precios actuales, estos gastos de envío se restablecerán. Se necesita un nuevo presupuesto de envío de logística antes de poder enviar el presupuesto revisado.';

  @override
  String revisionShippingKept(String amount) {
    return 'Con los precios acordados, el envío presupuestado se mantiene en el presupuesto revisado (gastos actuales: $amount).';
  }

  @override
  String get packagesReceiving => 'Recepción de mercancías';

  @override
  String get packagesIntake => 'Recepción de reparaciones';

  @override
  String get registerParcel => 'Registrar paquete';

  @override
  String get registeredParcels => 'Paquetes registrados';

  @override
  String get noParcels => 'Ningún paquete.';

  @override
  String get sender => 'Remitente';

  @override
  String get trackingNumber => 'Número de seguimiento';

  @override
  String get parcelCount => 'Número de bultos';

  @override
  String get packageCondition => 'Estado de la caja';

  @override
  String get conditionIntact => 'Intacto';

  @override
  String get conditionDamaged => 'Dañado';

  @override
  String get conditionOpened => 'Abierto';

  @override
  String get conditionWet => 'Mojado';

  @override
  String get conditionNote => 'Nota sobre el estado';

  @override
  String get removePhoto => 'Quitar foto';

  @override
  String parcelRegistered(String number) {
    return 'Paquete $number registrado';
  }

  @override
  String get pkgStatusRegistered => 'Registrado';

  @override
  String get pkgStatusOpened => 'Abierto';

  @override
  String get pkgStatusLinked => 'Asociado a una reparación';

  @override
  String get pkgStatusClosed => 'Cerrado';

  @override
  String get packageKindRepair => 'Reparación';

  @override
  String get packageKindOther => 'Otro (sin reparación)';

  @override
  String get packageKindReturn => 'Devolver al remitente';

  @override
  String get toOpen => 'Por abrir';

  @override
  String get toProcess => 'Por procesar';

  @override
  String get toRoute => 'Por derivar';

  @override
  String get nothingHere => 'Nada que hacer aquí.';

  @override
  String get openParcel => 'Abrir paquete';

  @override
  String get parcelContents => '¿Qué contiene el paquete?';

  @override
  String get closeParcel => 'Cerrar paquete';

  @override
  String get noteRequired => 'La nota es obligatoria.';

  @override
  String get linkToRepair => 'Asociar a una reparación';

  @override
  String get repairSuggestions => 'Reparaciones sugeridas';

  @override
  String get noSuggestions => 'Ninguna reparación anunciada coincide.';

  @override
  String suggestedCustomer(String name) {
    return 'Cliente sugerido: $name';
  }

  @override
  String suggestionScore(String score) {
    return 'Puntuación $score';
  }

  @override
  String get reasonSerial => 'Mismo número de serie';

  @override
  String get reasonCustomer => 'Mismo cliente';

  @override
  String get reasonReference => 'Misma referencia';

  @override
  String get reasonTicket => 'Mismo ticket';

  @override
  String get reasonProduct => 'Producto similar';

  @override
  String get reasonRecent => 'Anunciado recientemente';

  @override
  String get confirmLinkTitle => 'Confirmar asociación';

  @override
  String confirmLinkBody(String parcel, String repair) {
    return 'El paquete $parcel contiene la reparación $repair. Una reparación anunciada se marcará como recibida.';
  }

  @override
  String get customerMismatchWarning =>
      'El cliente del paquete no es el de la reparación.';

  @override
  String get confirmCustomerMismatch =>
      'Sí, lo envió otra persona (por ejemplo un compañero)';

  @override
  String get confirmLink => 'Confirmar y asociar';

  @override
  String get linkConflict =>
      'La reparación ha cambiado mientras tanto. La lista se ha actualizado; compruébela e inténtelo de nuevo.';

  @override
  String get createNewRepair => 'Crear nueva reparación';

  @override
  String get parcelsSection => 'Paquetes';

  @override
  String get noParcelsLinked => 'Ningún paquete asociado.';

  @override
  String get unlinkParcel => 'Desvincular paquete';

  @override
  String get parcelsToLink => 'Paquetes en espera de esta reparación';

  @override
  String get linkParcel => 'Asociar paquete';

  @override
  String get parcelLinked => 'Paquete asociado';

  @override
  String get parcelUnlinked => 'Paquete desvinculado';

  @override
  String get customerUnknown => 'Cliente desconocido';

  @override
  String get findingsSection => 'Hallazgos';

  @override
  String get findingsLabel => 'Lo que se ha constatado';

  @override
  String get diagnosisLabel => 'Diagnóstico';

  @override
  String get saveFindings => 'Guardar hallazgos';

  @override
  String get warrantySection => 'Garantía';

  @override
  String get warrantyVoid => 'Anulada (mal uso)';

  @override
  String get warrantyAutomatic => 'Resultado automático';

  @override
  String warrantyComparedWith(String date) {
    return 'Comparado con la fecha de llegada $date';
  }

  @override
  String get warrantyProvisional =>
      'Aún no recibido: comparado con hoy, por tanto provisional.';

  @override
  String serialUnitLabel(String unit) {
    return 'Unidad con número de serie: $unit';
  }

  @override
  String get noSerialUnit => 'Ninguna unidad con número de serie vinculada';

  @override
  String get linkSerialUnit => 'Vincular unidad con número de serie';

  @override
  String get unlinkSerialUnit => 'Desvincular unidad con número de serie';

  @override
  String get serialUnitSeveral =>
      'Varias unidades coinciden. Elija la correcta.';

  @override
  String get serialUnitNoResults => 'No se encontraron unidades';

  @override
  String get recheckWarranty => 'Volver a comprobar la garantía';

  @override
  String get markWarrantyVoid => 'Anular la garantía (mal uso)';

  @override
  String get removeWarrantyOverride => 'Quitar la anulación';

  @override
  String get warrantyVoidTitle => 'Anular la garantía';

  @override
  String get warrantyRemoveTitle => 'Quitar la anulación';

  @override
  String get warrantyReasonLabel => 'Motivo (obligatorio)';

  @override
  String warrantyOverriddenBy(String name, String date, String reason) {
    return 'Anulada por $name el $date: $reason';
  }

  @override
  String get eventFindings => 'Hallazgos actualizados';

  @override
  String get eventSerialUnit => 'Unidad con número de serie';

  @override
  String get eventWarrantyAuto => 'Garantía automática';

  @override
  String get eventWarrantyManual => 'Garantía fijada a mano';

  @override
  String get eventWarrantyVoid => 'Garantía anulada';

  @override
  String get eventWarrantyVoidRemoved => 'Anulación de garantía quitada';

  @override
  String get csvMenu => 'Importar y exportar';

  @override
  String get csvImport => 'Importar desde archivo';

  @override
  String get csvImportWizard => 'Importar…';

  @override
  String get csvImportWizardHint =>
      'Cualquier archivo: usted asocia sus columnas a campos';

  @override
  String get csvReimport => 'Reimportar un archivo exportado…';

  @override
  String get csvReimportHint =>
      'Solo un archivo exportado desde aquí, con las columnas sin cambios';

  @override
  String get csvHeaderMismatch =>
      'Las columnas de este archivo no son las de un archivo exportado desde aquí.';

  @override
  String csvUnknownColumns(String columns) {
    return 'Columnas desconocidas: $columns.';
  }

  @override
  String get csvUseWizard =>
      'Para asociar sus propias columnas a campos, use la importación con asociación de columnas.';

  @override
  String get csvAskWizard =>
      'Para asociar sus propias columnas, pida a un administrador que use Administración → Importar.';

  @override
  String get csvOpenWizard => 'Abrir la importación con asociación de columnas';

  @override
  String csvExported(String name) {
    return '$name guardado';
  }

  @override
  String csvExportFailed(String error) {
    return 'Error al exportar: $error';
  }

  @override
  String csvImportTitle(String entity) {
    return 'Importar: $entity';
  }

  @override
  String get csvImportHelp =>
      'Elija un archivo CSV, Excel (XLSX) u OpenDocument (ODS). Las filas se emparejan por código: un código existente se actualiza y un código nuevo se crea. Las columnas que faltan en el archivo no se modifican y nunca se elimina nada. Todo o nada: si alguna fila tiene un error, no se importa nada. CSV: separado por punto y coma o coma, UTF-8. Hojas de cálculo: se lee la primera hoja; para elegir otra hoja o columnas con otros nombres use Administración, Importación.';

  @override
  String get csvChooseFile => 'Elegir archivo';

  @override
  String get csvChooseOther => 'Elegir otro archivo';

  @override
  String get csvChecking => 'Comprobando el archivo...';

  @override
  String get csvImporting => 'Importando...';

  @override
  String get csvPreview => 'Vista previa: todavía no se ha importado nada';

  @override
  String get csvDone => 'Importación completada';

  @override
  String get csvToCreate => 'Por crear';

  @override
  String get csvToUpdate => 'Por actualizar';

  @override
  String get csvUnchanged => 'Sin cambios';

  @override
  String get csvCreated => 'Creados';

  @override
  String get csvUpdated => 'Actualizados';

  @override
  String get csvImportAction => 'Importar';

  @override
  String get csvEmptyFile => 'El archivo está vacío.';

  @override
  String get csvReadFailed => 'No se pudo leer el archivo.';

  @override
  String csvErrorsFound(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemas encontrados',
      one: '1 problema encontrado',
    );
    return '$_temp0. No se ha importado nada.';
  }

  @override
  String csvErrorRow(int row) {
    return 'Fila $row';
  }

  @override
  String csvErrorRowColumn(int row, String column) {
    return 'Fila $row, columna $column';
  }

  @override
  String csvAndMore(int count) {
    return 'y $count más';
  }

  @override
  String profileTooltip(String name) {
    return 'Perfil: $name';
  }

  @override
  String get tabTicket => 'Ticket';

  @override
  String get tabQuotation => 'Presupuesto';

  @override
  String get tabNewQuotation => 'Nuevo presupuesto';

  @override
  String get tabOrder => 'Pedido';

  @override
  String get tabRepair => 'Reparación';

  @override
  String get tabJob => 'Intervención';

  @override
  String get tabProduct => 'Producto';

  @override
  String get tabOpportunity => 'Oportunidad';

  @override
  String get tabStock => 'Existencias';

  @override
  String get tabArticle => 'Artículo';

  @override
  String get tabContract => 'Contrato';

  @override
  String get tabCount => 'Inventario';

  @override
  String get workspaceOverview => 'Resumen';

  @override
  String get openTabs => 'Pestañas abiertas';

  @override
  String get closeTab => 'Cerrar pestaña';

  @override
  String get openInNewTab => 'Abrir en una pestaña nueva';

  @override
  String get unsavedChangesTitle => 'Cambios sin guardar';

  @override
  String get unsavedChangesBody =>
      'Esta pestaña tiene cambios sin guardar. ¿Cerrarla y descartarlos?';

  @override
  String get discardChanges => 'Descartar cambios';

  @override
  String get remarkProduction => 'Nota de producción';

  @override
  String get remarkProductionHelp => 'Interna, nunca se muestra al cliente';

  @override
  String get remarkCustomer => 'Nota para el cliente';

  @override
  String get remarkCustomerHelp =>
      'Se imprime en la oferta y en la confirmación de pedido';

  @override
  String get remarkHistory => 'Notas anteriores';

  @override
  String get remarkHistoryThisCustomer => 'Este cliente';

  @override
  String get remarkHistoryThisLanguage => 'Este idioma';

  @override
  String get remarkHistoryAll => 'Todas';

  @override
  String get remarkHistoryEmpty =>
      'No hay notas anteriores para este producto.';

  @override
  String remarkHistoryUsed(int count, String quotation) {
    return 'Usada $count veces, la última en $quotation';
  }

  @override
  String get defaultProductionRemark => 'Nota de producción por defecto';

  @override
  String get optionsTab => 'Opciones';

  @override
  String get optionsIntro =>
      'Productos que se ofrecen junto con este en una oferta. Una opción obligatoria se añade automáticamente.';

  @override
  String get optionsNone => 'Este producto no tiene opciones.';

  @override
  String get optionAdd => 'Añadir opción';

  @override
  String get optionRequired => 'Obligatoria';

  @override
  String get optionQuantity => 'Cantidad por unidad';

  @override
  String get optionRemove => 'Quitar opción';

  @override
  String get optionsSaved => 'Opciones guardadas.';

  @override
  String get optionsInvalidQuantity =>
      'Introduzca una cantidad mayor que 0 para cada opción.';

  @override
  String optionsChooseTitle(String product) {
    return 'Opciones para $product';
  }

  @override
  String get optionsChooseHelp =>
      'Las opciones obligatorias se añaden automáticamente. Marque las opcionales que desee añadir.';

  @override
  String get optionsAddSelected => 'Añadir';

  @override
  String get optionsSkip => 'Sin opciones opcionales';

  @override
  String get optionLine => 'Opción de la línea anterior';

  @override
  String get configurator => 'Configurador';

  @override
  String get configurators => 'Configuradores';

  @override
  String get configure => 'Configurar';

  @override
  String get newConfiguration => 'Nueva configuración';

  @override
  String get savedConfigurations => 'Configuraciones guardadas';

  @override
  String cfgAddRow(String item) {
    return 'Añadir $item';
  }

  @override
  String cfgAddRowToGroup(String group) {
    return 'Añadir una fila a $group';
  }

  @override
  String get cfgCalculated => 'Calculado';

  @override
  String get cfgChangeCustomer => 'Otro cliente';

  @override
  String get cfgCreateQuotation => 'Crear presupuesto';

  @override
  String get cfgUpdateQuotation => 'Actualizar presupuesto';

  @override
  String get cfgDeleteConfirm =>
      '¿Eliminar esta configuración? Los presupuestos creados a partir de ella se conservan.';

  @override
  String get cfgDeleteRow => 'Eliminar fila';

  @override
  String get cfgDuplicateRow => 'Duplicar fila';

  @override
  String get cfgDiscard => 'Descartar';

  @override
  String get cfgDiscardChanges => '¿Descartar los cambios no guardados?';

  @override
  String cfgEach(String value) {
    return 'Por cada uno: $value';
  }

  @override
  String get cfgErrors => 'Errores';

  @override
  String get cfgWarnings => 'Avisos';

  @override
  String get cfgInfo => 'Información';

  @override
  String cfgEvalFailed(String message) {
    return 'No se pudo recalcular: $message';
  }

  @override
  String get cfgInput => 'Entrada';

  @override
  String get cfgIssues => 'Avisos';

  @override
  String get cfgSolutions => 'Soluciones';

  @override
  String get cfgRecommended => 'recomendada';

  @override
  String get cfgSolutionNotApplicable => 'No se ajusta a estos datos.';

  @override
  String cfgSolutionErrors(int count) {
    return '$count error(es) en esta solución.';
  }

  @override
  String cfgSolutionLines(int count) {
    return '$count línea(s)';
  }

  @override
  String get cfgLines => 'Líneas';

  @override
  String get cfgWhy => '¿Por qué?';

  @override
  String get cfgInvalidNumber => 'Número no válido';

  @override
  String get cfgNewerRevision =>
      'Hay una revisión más reciente de este configurador.';

  @override
  String get cfgUpgrade => 'Actualizar';

  @override
  String get cfgNoConfigurations => 'Todavía no hay configuraciones guardadas.';

  @override
  String get cfgNoModels => 'Todavía no hay ningún configurador activo.';

  @override
  String get cfgNoCustomer => 'Sin cliente';

  @override
  String get cfgNoIssues => 'Sin avisos.';

  @override
  String get cfgNoLines => 'La configuración aún no genera líneas.';

  @override
  String get cfgNotInCatalogue => 'No está en el catálogo de productos';

  @override
  String get cfgPinned => 'Valor propio (fijado)';

  @override
  String get cfgPricesNeedCustomer => 'Elija un cliente para ver los precios.';

  @override
  String get cfgQuoteBlocked =>
      'Corrija los errores antes de crear un presupuesto.';

  @override
  String get cfgQuoteNeedsCustomer =>
      'Elija un cliente antes de crear un presupuesto.';

  @override
  String cfgQuoteCreated(String number) {
    return 'Presupuesto $number creado.';
  }

  @override
  String cfgQuoteUpdated(String number) {
    return 'Presupuesto $number actualizado.';
  }

  @override
  String cfgQuoteRevised(String number) {
    return 'Presupuesto $number: se ha creado una nueva revisión.';
  }

  @override
  String cfgResetToCalculated(String value) {
    return 'Volver al valor calculado ($value)';
  }

  @override
  String cfgStale(String value) {
    return 'El cálculo ahora da $value';
  }

  @override
  String cfgRevision(int revision) {
    return 'revisión $revision';
  }

  @override
  String cfgRule(String rule) {
    return 'Regla: $rule';
  }

  @override
  String get cfgSaved => 'Guardado.';

  @override
  String get cfgSelectLine => 'Seleccione una línea para ver de dónde viene.';

  @override
  String get cfgSetForAll => 'Definir para todas las filas…';

  @override
  String cfgSetForAllTitle(String column) {
    return '$column para todas las filas';
  }

  @override
  String get cfgStart => 'Empezar';

  @override
  String get cfgUnsaved => 'Cambios sin guardar';

  @override
  String cfgNewerRevisionAvailable(int revision) {
    return 'revisión $revision disponible';
  }

  @override
  String get cfgbActivate => 'Activar';

  @override
  String get cfgbActivateConfirm =>
      '¿Activar este borrador? Ventas lo usará para nuevas configuraciones; la revisión activa queda obsoleta.';

  @override
  String get cfgbActivated => 'Activado.';

  @override
  String cfgbActivatedOn(String date) {
    return 'activado el $date';
  }

  @override
  String get cfgbActivateModel => 'Poner a disposición';

  @override
  String cfgbActivateRefused(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemas',
      one: '1 problema',
    );
    return 'No activado: $_temp0 por resolver.';
  }

  @override
  String cfgbActiveRevision(int revision) {
    return 'activa: revisión $revision';
  }

  @override
  String get cfgbAddChild => 'Añadir línea de opción';

  @override
  String get cfgbAddColumn => 'Añadir columna';

  @override
  String get cfgbAddComputed => 'Añadir valor calculado';

  @override
  String get cfgbAddField => 'Añadir campo';

  @override
  String get cfgbAddItemTable => 'Añadir tabla de elementos';

  @override
  String get cfgbAddOption => 'Añadir opción';

  @override
  String get cfgbAddRow => 'Añadir fila';

  @override
  String get cfgbAddRule => 'Añadir regla de salida';

  @override
  String get cfgbSolutions => 'Soluciones alternativas';

  @override
  String get cfgbSolutionsHelp =>
      'Cada solución es una evaluación completa de los mismos datos. Las fórmulas las distinguen por el nombre solution, por ejemplo solution == \'premium\' en la condición de una regla de salida. Entre las soluciones aplicables van primero las que no tienen errores, luego la puntuación más alta y después las que no tienen puntuación; en caso de empate decide la primera de la lista. El usuario puede elegir otra.';

  @override
  String get cfgbSolutionId => 'Id';

  @override
  String get cfgbSolutionWhenHelp =>
      'Si la solución puede ofrecerse con estos datos. Vacío: siempre.';

  @override
  String get cfgbSolutionScore => 'Puntuación';

  @override
  String get cfgbSolutionScoreHelp =>
      'Un número; cuanto mayor, mejor. Vacío: se clasifica después de todas las soluciones con puntuación.';

  @override
  String get cfgbAddSolution => 'Añadir solución';

  @override
  String get cfgbAddSection => 'Añadir sección';

  @override
  String get cfgbAddTable => 'Añadir tabla';

  @override
  String get cfgbAddValidation => 'Añadir comprobación';

  @override
  String get cfgbApply => 'Aplicar';

  @override
  String cfgbChildRuleTitle(String id) {
    return 'Línea de opción $id';
  }

  @override
  String get cfgbCode => 'Código de producto (fórmula)';

  @override
  String get cfgbCodeExpr => 'Fórmula';

  @override
  String get cfgbCodeHelp => 'p. ej. \'BELT-M\' o motor_code';

  @override
  String get cfgbCodeTemplate => 'Código de producto (plantilla)';

  @override
  String get cfgbCodeTemplateHelp =>
      'Texto con fórmulas entre llaves, p. ej. DRV- y luego motor_size entre llaves';

  @override
  String get cfgbColumn => 'Columna';

  @override
  String get cfgbColumnName => 'Columna';

  @override
  String get cfgbCommentTemplate => 'Comentario (plantilla)';

  @override
  String cfgbComputedOf(String scope) {
    return 'Valores calculados: $scope';
  }

  @override
  String cfgbComputedTitle(String name) {
    return 'Valor calculado $name';
  }

  @override
  String get cfgbConditions => 'Condiciones';

  @override
  String get cfgbCreate => 'Crear';

  @override
  String get cfgbCsvExport => 'Exportar CSV';

  @override
  String get cfgbCsvImport => 'Importar CSV';

  @override
  String cfgbCsvImported(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count filas importadas.',
      one: '1 fila importada.',
    );
    return '$_temp0';
  }

  @override
  String get cfgbCsvProblems => 'El archivo CSV no se importó';

  @override
  String get cfgbDeactivateModel => 'Retirar';

  @override
  String get cfgbDefault => 'Valor predeterminado';

  @override
  String get cfgbDefaultExpr => 'Valor predeterminado (fórmula)';

  @override
  String get cfgbDefaultExprHelp => 'En lugar de un valor fijo';

  @override
  String get cfgbDescriptionTemplate => 'Descripción (plantilla)';

  @override
  String get cfgbDesignTitle => 'Diseñar configuradores';

  @override
  String get cfgbDimCurrent => 'Corriente';

  @override
  String get cfgbDimension => 'Magnitud';

  @override
  String get cfgbDimLength => 'Longitud';

  @override
  String get cfgbDimMass => 'Masa';

  @override
  String get cfgbDimPower => 'Potencia';

  @override
  String get cfgbDimSpeed => 'Velocidad';

  @override
  String get cfgbDimVoltage => 'Tensión';

  @override
  String get cfgbDiscard => 'Descartar';

  @override
  String get cfgbDisplayUnits => 'Unidades de visualización:';

  @override
  String cfgbDraftRevision(int revision) {
    return 'borrador: revisión $revision';
  }

  @override
  String get cfgbEditDraft => 'Editar borrador';

  @override
  String get cfgbEnabledIf => 'Activo si';

  @override
  String cfgbExported(String name) {
    return '$name guardado.';
  }

  @override
  String get cfgbExportJson => 'Exportar JSON';

  @override
  String get cfgbExpr => 'Fórmula';

  @override
  String get cfgbFamily => 'Familia de productos (código)';

  @override
  String cfgbFieldsOf(String scope) {
    return 'Campos: $scope';
  }

  @override
  String cfgbFieldTitle(String name) {
    return 'Campo $name';
  }

  @override
  String get cfgbForEach => 'Para cada';

  @override
  String get cfgbForEachHelp =>
      'Una lista: una línea por elemento, con each y each_index';

  @override
  String cfgbFormulaType(String type) {
    return 'Resultado: $type';
  }

  @override
  String get cfgbGroupField => 'Agrupar por campo';

  @override
  String get cfgbGroupHelp =>
      'Un grupo es una sección de filas (p. ej. una nave): uno por valor del campo de agrupación de una tabla de elementos. Un campo de grupo con el nombre de un campo del proyecto lo sustituye dentro del grupo.';

  @override
  String get cfgbGroupLabel => 'Nombre de un grupo';

  @override
  String get cfgbHelp => 'Texto de ayuda';

  @override
  String get cfgbId => 'Id';

  @override
  String get cfgbImported => 'Importado en el editor; guarde para conservarlo.';

  @override
  String cfgbImportFailed(String message) {
    return 'No importado: $message';
  }

  @override
  String get cfgbImportJson => 'Importar JSON';

  @override
  String get cfgbImportNotExport =>
      'Este archivo no es una exportación de configurador.';

  @override
  String cfgbImportReplace(String name) {
    return '¿Sustituir toda la definición de este borrador por $name?';
  }

  @override
  String get cfgbInactive => 'no disponible para ventas';

  @override
  String get cfgbItemLabel => 'Etiqueta de elemento (plantilla)';

  @override
  String get cfgbItemLabelHelp =>
      'Nombra una fila en comentarios y mensajes; fórmulas entre llaves, p. ej. group_name e index';

  @override
  String get cfgbItemTable => 'Tabla de elementos';

  @override
  String get cfgbKeys => 'Columnas clave:';

  @override
  String get cfgbKindExact => 'Exacta';

  @override
  String get cfgbKindRange => 'Rango';

  @override
  String get cfgbLabel => 'Etiqueta';

  @override
  String get cfgbLayout => 'Diseño';

  @override
  String get cfgbLayoutSections => 'Secciones del formulario';

  @override
  String get cfgbLayoutSectionsHelp =>
      'Los campos indican una sección en su diseño; el formulario los muestra bajo su título.';

  @override
  String get cfgbMax => 'Máximo';

  @override
  String get cfgbMaxLength => 'Longitud máxima';

  @override
  String get cfgbMaxRows => 'Filas máximas';

  @override
  String get cfgbMergeIdentical => 'Fusionar líneas idénticas';

  @override
  String get cfgbMergeIdenticalHelp =>
      'Las líneas con el mismo código se unen; el comentario enumera los elementos';

  @override
  String get cfgbMessage => 'Mensaje (plantilla)';

  @override
  String get cfgbMin => 'Mínimo';

  @override
  String get cfgbMinRows => 'Filas mínimas';

  @override
  String get cfgbMoveDown => 'Bajar';

  @override
  String get cfgbMoveUp => 'Subir';

  @override
  String get cfgbNewDraft => 'Nuevo borrador desde la revisión activa';

  @override
  String get cfgbNewDraftFromThis => 'Nuevo borrador desde esta revisión';

  @override
  String get cfgbNewModel => 'Nuevo configurador';

  @override
  String get cfgbNoProblems => 'Sin problemas';

  @override
  String get cfgbOnMissing => 'Si ninguna fila encaja';

  @override
  String get cfgbOnMissingClamp => 'Siguiente fila superior';

  @override
  String get cfgbOnMissingHelp =>
      'Siguiente fila superior: un valor por debajo o entre los rangos toma la fila del siguiente rango superior, un valor por encima de todos los rangos la última fila; un desplazamiento más allá de un extremo se detiene en la primera o la última fila.';

  @override
  String get cfgbOnMissingError => 'Error';

  @override
  String get cfgbOnMissingNull => 'Sin valor';

  @override
  String get cfgbOptionsFamily => 'Familia de productos';

  @override
  String get cfgbOptionsFrom => 'Alternativas permitidas (fórmula)';

  @override
  String get cfgbOptionsFromHelp =>
      'Una lista entre la que el usuario puede elegir en lugar del valor calculado';

  @override
  String get cfgbOptionsStatic => 'Lista fija';

  @override
  String get cfgbOptionsTable => 'Columna de tabla';

  @override
  String get cfgbOrder => 'Orden';

  @override
  String get cfgbOutputRules => 'Reglas de salida';

  @override
  String get cfgbOverridable => 'El usuario puede sustituirlo';

  @override
  String get cfgbOverridableHelp =>
      'Se muestra como calculado, fijado o fijado pero desactualizado';

  @override
  String get cfgbPattern => 'Patrón (expresión regular)';

  @override
  String get cfgbPercentBase => 'Porcentaje de';

  @override
  String get cfgbPercentBaseList => 'el precio de lista de la línea principal';

  @override
  String get cfgbPercentBaseNet => 'el precio neto de la línea principal';

  @override
  String get cfgbPercentOfParent => 'Porcentaje del padre (fórmula)';

  @override
  String get cfgbPercentOfParentHelp =>
      'Valora la línea como este porcentaje de la línea principal, p. ej. 20';

  @override
  String cfgbProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemas',
      one: '1 problema',
    );
    return '$_temp0';
  }

  @override
  String get cfgbProductFilter => 'Filtro de productos (fórmula sobre p)';

  @override
  String get cfgbProductFilterHelp => 'p. ej. p.attr(\'kw\') >= 1';

  @override
  String get cfgbQuantity => 'Cantidad (fórmula)';

  @override
  String get cfgbQuantityHelp => '1 por defecto; cero o menos omite la línea';

  @override
  String get cfgbRangeKey => 'Clave de rango';

  @override
  String get cfgbRangeKeyHelp => 'La clave de búsqueda con el valor';

  @override
  String get cfgbRangeMax => 'Columna máxima';

  @override
  String get cfgbRangeMin => 'Columna mínima';

  @override
  String get cfgbPurchasePrices => 'Leer precios de compra';

  @override
  String get cfgbPurchasePricesHelp =>
      'Las fórmulas pueden leer list_price, net_price y currency del registro de suministro (supply) de un producto. Quien use este configurador verá valores calculados a partir de precios de compra; guardar y activar requiere el permiso de lectura de compras.';

  @override
  String get cfgbRawJson => 'Definición en JSON';

  @override
  String get cfgbRemoveColumn => 'Quitar columna';

  @override
  String get cfgbRemoveItemTable => 'Quitar tabla de elementos';

  @override
  String get cfgbRemoveRow => 'Quitar fila';

  @override
  String get cfgbReplace => 'Sustituir';

  @override
  String get cfgbRequired => 'Obligatorio';

  @override
  String get cfgbRevisions => 'Revisiones';

  @override
  String cfgbRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count filas',
      one: '1 fila',
    );
    return '$_temp0';
  }

  @override
  String cfgbRuleTitle(String id) {
    return 'Regla de salida $id';
  }

  @override
  String get cfgbSavedValid => 'Guardado. El borrador se puede activar.';

  @override
  String cfgbSavedWithProblems(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count problemas',
      one: '1 problema',
    );
    return 'Guardado con $_temp0.';
  }

  @override
  String get cfgbScope => 'Ámbito';

  @override
  String get cfgbScopeGroup => 'Grupo';

  @override
  String get cfgbScopeItem => 'Elemento (fila)';

  @override
  String cfgbScopeItems(String table) {
    return 'Elementos: $table';
  }

  @override
  String get cfgbScopeProject => 'Proyecto';

  @override
  String get cfgbScopes => 'Ámbitos';

  @override
  String get cfgbSection => 'Sección';

  @override
  String get cfgbSectionTemplate => 'Sección (plantilla)';

  @override
  String get cfgbSectionTemplateHelp =>
      'Por defecto el nombre del grupo en reglas de grupo y elemento';

  @override
  String get cfgbSelectComputed => 'Elija un valor calculado o añada uno.';

  @override
  String get cfgbSelectField => 'Elija un campo o añada uno.';

  @override
  String get cfgbSelectRule => 'Elija una regla de salida o añada una.';

  @override
  String get cfgbSelectTable => 'Elija una tabla o añada una.';

  @override
  String get cfgbSelectValidation => 'Elija una comprobación o añada una.';

  @override
  String get cfgbSeverity => 'Gravedad';

  @override
  String get cfgbSeverityError => 'Error';

  @override
  String get cfgbSeverityInfo => 'Información';

  @override
  String get cfgbSeverityWarning => 'Aviso';

  @override
  String get cfgbShow => 'Visible para el usuario';

  @override
  String get cfgbShownAt => 'Mostrado en el campo';

  @override
  String get cfgbStatusActive => 'activa';

  @override
  String get cfgbStatusDraft => 'borrador';

  @override
  String get cfgbStatusObsolete => 'obsoleta';

  @override
  String get cfgbStep => 'Paso';

  @override
  String get cfgbTabComputed => 'Valores calculados';

  @override
  String get cfgbTabFields => 'Campos y diseño';

  @override
  String get cfgbTabGeneral => 'General';

  @override
  String get cfgbTable => 'Tabla';

  @override
  String get cfgbTableKind => 'Tipo';

  @override
  String get cfgbTables => 'Tablas de búsqueda';

  @override
  String cfgbTableTitle(String name) {
    return 'Tabla $name';
  }

  @override
  String get cfgbTabOutputs => 'Reglas de salida';

  @override
  String get cfgbTabTables => 'Tablas';

  @override
  String get cfgbTabTest => 'Probar';

  @override
  String get cfgbTabTransfer => 'Importar/exportar';

  @override
  String get cfgbTabValidations => 'Comprobaciones';

  @override
  String get cfgbTestHelp =>
      'Pruebe el borrador guardado tal como lo verá ventas. No se guarda nada; elija una línea para ver por qué está.';

  @override
  String get cfgbTestNeedsValid =>
      'El borrador guardado tiene problemas; la prueba puede fallar hasta resolverlos.';

  @override
  String get cfgbTestReset => 'Empezar de nuevo';

  @override
  String get cfgbTestUnsaved =>
      'La prueba usa el borrador guardado; guarde para incluir sus últimos cambios.';

  @override
  String get cfgbTranslations => 'Traducciones';

  @override
  String get cfgbTypeBoolean => 'Sí/no';

  @override
  String get cfgbTypeChoice => 'Elección';

  @override
  String get cfgbTypeInteger => 'Número entero';

  @override
  String get cfgbTypeNumber => 'Número';

  @override
  String get cfgbTypeProduct => 'Producto';

  @override
  String get cfgbTypeText => 'Texto';

  @override
  String get cfgbUnsavedText => 'El borrador tiene cambios sin guardar.';

  @override
  String get cfgbUnsavedTitle => 'Cambios sin guardar';

  @override
  String get cfgbValidations => 'Comprobaciones';

  @override
  String cfgbValidationTitle(String id) {
    return 'Comprobación $id';
  }

  @override
  String get cfgbValidationWhenHelp => 'Si es verdadero, se muestra el mensaje';

  @override
  String get cfgbValue => 'Valor';

  @override
  String get cfgbVisibleIf => 'Visible si';

  @override
  String get cfgbWhen => 'Cuando';

  @override
  String get cfgbWhenHelp => 'Las líneas solo se crean si esto es verdadero';

  @override
  String get cfgbWidth => 'Anchura';

  @override
  String get tabProductionOrder => 'Orden de producción';

  @override
  String get tabDeliveryNote => 'Albarán';

  @override
  String get vatRegime => 'Régimen de IVA';

  @override
  String get vatRegimeDomestic => 'Cliente UE, con IVA';

  @override
  String get vatRegimeIntraEu => 'Empresa UE, inversión del sujeto pasivo';

  @override
  String get vatRegimeOutsideEu => 'Fuera de la UE, sin IVA';

  @override
  String get addSubItem => 'Añadir subelemento';

  @override
  String subItemsOptions(String product) {
    return 'Opciones de $product';
  }

  @override
  String get subItemsNoOptions => 'Este producto no tiene opciones.';

  @override
  String get subItemsOtherProducts => 'Otros productos';

  @override
  String get crTitle => 'Informes';

  @override
  String get crNew => 'Nuevo informe';

  @override
  String get crEmpty =>
      'Aún no hay informes. Cree uno para agrupar y sumar sus datos.';

  @override
  String get crShared => 'Compartido';

  @override
  String get crPrivate => 'Privado';

  @override
  String get crShare => 'Compartir con toda la empresa';

  @override
  String crOwnedBy(String name) {
    return 'Por $name';
  }

  @override
  String get crObject => 'Informe sobre';

  @override
  String get crJoin => 'Añadir datos relacionados';

  @override
  String get crGroupBy => 'Agrupar por';

  @override
  String get crAddGrouping => 'Añadir agrupación';

  @override
  String get crColumns => 'Columnas';

  @override
  String get crAddColumn => 'Añadir columna';

  @override
  String get crField => 'Campo';

  @override
  String get crSummary => 'Resumen';

  @override
  String get crSummaryNone => 'Mostrar valor';

  @override
  String get crSumCount => 'Recuento';

  @override
  String get crSumSum => 'Suma';

  @override
  String get crSumAvg => 'Promedio';

  @override
  String get crSumMin => 'Mínimo';

  @override
  String get crSumMax => 'Máximo';

  @override
  String get crFilters => 'Filtros';

  @override
  String get crAddFilter => 'Añadir filtro';

  @override
  String get crMatchAll => 'Deben cumplirse todos los filtros';

  @override
  String get crMatchAny => 'Debe cumplirse al menos un filtro';

  @override
  String get crOpEq => 'es igual a';

  @override
  String get crOpNe => 'no es igual a';

  @override
  String get crOpGt => 'mayor que';

  @override
  String get crOpGte => 'al menos';

  @override
  String get crOpLt => 'menor que';

  @override
  String get crOpLte => 'como máximo';

  @override
  String get crOpContains => 'contiene';

  @override
  String get crOpStartsWith => 'empieza por';

  @override
  String get crOpIn => 'es uno de';

  @override
  String get crOpIsNull => 'está vacío';

  @override
  String get crOpNotNull => 'no está vacío';

  @override
  String get crValue => 'Valor';

  @override
  String get crValueListHint => 'Separe los valores con comas';

  @override
  String get crBucketNone => 'Valor exacto';

  @override
  String get crBucketDay => 'Por día';

  @override
  String get crBucketMonth => 'Por mes';

  @override
  String get crBucketYear => 'Por año';

  @override
  String get crSort => 'Ordenar';

  @override
  String get crAddSort => 'Añadir orden';

  @override
  String get crDescending => 'Descendente';

  @override
  String get crChart => 'Gráfico';

  @override
  String get crChartNone => 'Sin gráfico';

  @override
  String get crChartBar => 'Barras';

  @override
  String get crChartLine => 'Línea';

  @override
  String get crChartPie => 'Circular';

  @override
  String get crChartX => 'Categorías';

  @override
  String get crChartY => 'Valores';

  @override
  String crRows(int count) {
    return '$count filas';
  }

  @override
  String crRowsShown(int shown, int total) {
    return '$shown de $total filas mostradas';
  }

  @override
  String crChartShareShown(int count) {
    return 'Los porcentajes son de los $count grupos mostrados.';
  }

  @override
  String get crSaved => 'Informe guardado';

  @override
  String get crDeleted => 'Informe eliminado';

  @override
  String get crDelete => 'Eliminar';

  @override
  String get crDeleteConfirm => '¿Eliminar este informe?';

  @override
  String get crExportCsv => 'Exportar CSV';

  @override
  String get crExportPdf => 'Exportar PDF';

  @override
  String get crNeedName => 'Dé un nombre al informe.';

  @override
  String get crNeedColumn => 'Añada al menos una columna.';

  @override
  String get crLoadMore => 'Mostrar más filas';

  @override
  String get crNoRows => 'Ningún resultado para este informe.';

  @override
  String get crRun => 'Ejecutar';

  @override
  String get crDateMode => 'Fecha';

  @override
  String get crDateFixed => 'Fecha fija';

  @override
  String get crDateRelative => 'Relativa a hoy';

  @override
  String get crRelativePeriod => 'Periodo';

  @override
  String get crRelativeDays => 'Número de días';

  @override
  String get crRelativeDaysInvalid =>
      'Introduce un número entero de días entre 1 y 3660.';

  @override
  String get crRelToday => 'Hoy';

  @override
  String get crRelYesterday => 'Ayer';

  @override
  String get crRelThisWeek => 'Esta semana';

  @override
  String get crRelLastWeek => 'Semana pasada';

  @override
  String get crRelThisMonth => 'Este mes';

  @override
  String get crRelLastMonth => 'Mes pasado';

  @override
  String get crRelThisQuarter => 'Este trimestre';

  @override
  String get crRelLastQuarter => 'Trimestre pasado';

  @override
  String get crRelThisYear => 'Este año';

  @override
  String get crRelLastYear => 'Año pasado';

  @override
  String get crRelLastNDays => 'Últimos N días';

  @override
  String get crRelNextNDays => 'Próximos N días';

  @override
  String get envLive => 'Producción';

  @override
  String get envTest => 'Prueba';

  @override
  String get envTutorial => 'Tutorial';

  @override
  String envBannerSemantics(String name, String kind) {
    return 'Entorno $name, $kind';
  }

  @override
  String get envSwitcherTitle => 'Entornos';

  @override
  String envSwitchMenu(String name) {
    return 'Entorno: $name';
  }

  @override
  String get envSwitchTooltip => 'Cambiar de entorno';

  @override
  String get envActive => 'Activo';

  @override
  String get envAdd => 'Añadir entorno';

  @override
  String get envName => 'Nombre';

  @override
  String get envServerUrl => 'Dirección del servidor';

  @override
  String get envCheck => 'Comprobar servidor';

  @override
  String envDetected(String kind, String db) {
    return 'El servidor indica: entorno $kind, base de datos $db';
  }

  @override
  String get envInvalidUrl =>
      'Introduzca una dirección completa, por ejemplo https://erp.example.com';

  @override
  String get envAlreadyListed => 'Este servidor ya está en la lista.';

  @override
  String envUnreachable(String error) {
    return 'No se pudo leer el entorno de este servidor: $error';
  }

  @override
  String get envRemove => 'Quitar';

  @override
  String get envRemoveTitle => '¿Quitar el entorno?';

  @override
  String envRemoveBody(String name) {
    return '$name se quita de este dispositivo, con su inicio de sesión guardado. No cambia nada en el servidor.';
  }

  @override
  String get envCannotRemoveActive => 'Cambie primero a otro entorno';

  @override
  String envUnsavedBody(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count pestañas abiertas tienen cambios sin guardar',
      one: '1 pestaña abierta tiene cambios sin guardar',
    );
    return '$_temp0. Al cambiar de entorno se cierran todas las pestañas y se descartan esos cambios.';
  }

  @override
  String get envDiscardAndSwitch => 'Descartar y cambiar';

  @override
  String get adminPriceZones => 'Zonas de precio';

  @override
  String get newPriceZone => 'Nueva zona de precio';

  @override
  String get editPriceZone => 'Editar zona de precio';

  @override
  String get sortOrder => 'Orden';

  @override
  String get noPriceZones => 'Aún no hay zonas de precio.';

  @override
  String get priceZoneDeleted => 'Zona de precio eliminada';

  @override
  String get delete => 'Eliminar';

  @override
  String deletePriceZoneConfirm(String code) {
    return '¿Eliminar la zona de precio $code? Se rechaza si hay precios o clientes que la usan.';
  }

  @override
  String get sortOrderInvalid => 'El orden debe ser un número entero.';

  @override
  String get envNotSaved =>
      'Hecho, pero la lista de entornos no se pudo guardar en este dispositivo.';

  @override
  String get tutTitle => 'Tutorial';

  @override
  String get tutBack => 'Atrás';

  @override
  String get tutNext => 'Siguiente';

  @override
  String get tutAssist => 'Haz este paso por mí';

  @override
  String tutAssistFailed(String reason) {
    return 'No se pudo completar este paso: $reason. Inténtalo de nuevo.';
  }

  @override
  String get tutSkipStep => 'Omitir paso';

  @override
  String get tutPause => 'Pausar';

  @override
  String get tutResume => 'Reanudar';

  @override
  String get tutPaused => 'Tutorial en pausa';

  @override
  String tutMenuPath(String path) {
    return 'Ruta del menú · $path';
  }

  @override
  String tutShortcut(String path) {
    return 'Atajo del tutorial · $path';
  }

  @override
  String get tutAssistManual => 'Cómo realizar este paso';

  @override
  String get tutAssistConfirm =>
      'El tutorial aplicará estos cambios y comprobará el resultado.';

  @override
  String get tutAssistRun => 'Ejecutar este paso';

  @override
  String get tutAssistRunning => 'Ejecutando y comprobando el paso…';

  @override
  String get tutShowControl => 'Mostrar control';

  @override
  String get tutShowInstructions => 'Mostrar instrucciones';

  @override
  String get tutControlUnavailable =>
      'El control no está disponible en esta pantalla. Abre la sección correspondiente y vuelve a intentarlo.';

  @override
  String tutShortcutHelp(String keys) {
    return 'Pulsa $keys para ver los atajos de teclado disponibles en esta pantalla.';
  }

  @override
  String get tutTakeMe => 'Llévame allí';

  @override
  String tutStepOf(int current, int total) {
    return 'Paso $current de $total';
  }

  @override
  String get tutOfferTitle => 'Bienvenido a TradoCraft';

  @override
  String get tutOfferBody =>
      'Este es un entorno de tutorial. ¿Quieres un recorrido guiado que te enseñe la aplicación paso a paso, con datos de práctica?';

  @override
  String get tutOfferStart => 'Iniciar el tutorial';

  @override
  String get tutOfferLater => 'Ahora no';

  @override
  String get tutLiveTitle => 'El tutorial no se ejecuta con datos reales';

  @override
  String get tutLiveBody =>
      'El tutorial crea registros, así que solo se ejecuta en un entorno de prueba o de tutorial. Cambia a uno o añade uno.';

  @override
  String get tutSwitchEnv => 'Cambiar de entorno';

  @override
  String get tutAddEnv => 'Añadir un entorno';

  @override
  String get tutMapIntro =>
      'Recorre los capítulos en orden. Puedes pausar, repetir u omitir un capítulo en cualquier momento.';

  @override
  String get tutStatusDone => 'Hecho';

  @override
  String get tutStatusCurrent => 'Siguiente';

  @override
  String get tutStatusLocked => 'Bloqueado';

  @override
  String get tutStatusSkipped => 'Omitido';

  @override
  String get tutStatusPaused => 'En curso';

  @override
  String get tutStart => 'Iniciar';

  @override
  String get tutReplay => 'Repetir';

  @override
  String tutFinishedTitle(String name) {
    return 'Capítulo $name completado';
  }

  @override
  String tutFinishedNext(String name) {
    return 'Bien hecho. Lo siguiente: $name. Empiézalo ahora o elígelo más tarde en el mapa de capítulos.';
  }

  @override
  String get tutFinishedLast =>
      'Ese era el último capítulo. Bien hecho. Puedes repetir cualquier capítulo desde el mapa de capítulos.';

  @override
  String get tutStartNext => 'Empezar el siguiente capítulo';

  @override
  String get tutBackToMap => 'Volver al mapa de capítulos';

  @override
  String get tutSkipChapter => 'Omitir capítulo';

  @override
  String get tutWelcomeTitle => 'Bienvenida';

  @override
  String get tutWelcomeSummary =>
      'Orientación: la banda del entorno, las pestañas y los controles del tutorial.';

  @override
  String get tutWelcomeBannerTitle => 'La banda superior';

  @override
  String get tutWelcomeBannerBody =>
      'Esta banda muestra siempre en qué entorno estás: su nombre y su tipo. Amarillo es prueba y verde es tutorial. Un entorno de producción, con datos reales, no tiene banda; en la lista Entornos aparece en azul. El tutorial solo se ejecuta en entornos de prueba y de tutorial, así que nada de lo que hagas aquí toca datos reales.';

  @override
  String get tutWelcomeTabsTitle => 'Pestañas y secciones';

  @override
  String get tutWelcomeTabsBody =>
      'Usa Cambiar de aplicación para elegir una categoría. Sus módulos aparecen a la izquierda o en la barra inferior del teléfono. Al abrir un registro, como un producto o un presupuesto, se añade una pestaña al espacio de trabajo.';

  @override
  String get tutWelcomeControlsTitle => 'Esta tarjeta';

  @override
  String get tutWelcomeControlsBody =>
      'Soy tu narrador. «Siguiente» avanza cuando un paso es solo una explicación. Los pasos en los que debes hacer algo terminan solos en cuanto lo haces. «Atrás» y «Omitir paso» te dejan moverte, y «Pausar» me oculta hasta que pulses «Reanudar».';

  @override
  String get tutWelcomeMenuTitle => 'Dónde encontrarme';

  @override
  String get tutWelcomeMenuBody =>
      'Abre el menú de la cuenta para encontrar la entrada Tutorial. Abre el mapa de capítulos, donde puedes reanudar, repetir u omitir un capítulo en cualquier momento.';

  @override
  String get tutWelcomeProductsTitle => 'Empecemos';

  @override
  String get tutWelcomeProductsBody =>
      'Abre la sección Productos. El siguiente capítulo empieza allí.';

  @override
  String get purchasing => 'Compras';

  @override
  String get tabSupplier => 'Proveedor';

  @override
  String get purchSuppliers => 'Proveedores';

  @override
  String get purchNewSupplier => 'Nuevo proveedor';

  @override
  String get purchPaymentTerms => 'Condiciones de pago';

  @override
  String purchDays(int count) {
    return '$count días';
  }

  @override
  String get purchActiveOnly => 'Solo activos';

  @override
  String get purchNameRequired => 'El nombre es obligatorio.';

  @override
  String get purchCountryInvalid => 'El país debe ser un código de 2 letras.';

  @override
  String get purchCurrencyInvalid =>
      'La moneda debe ser un código de 3 letras.';

  @override
  String get purchTermsInvalid =>
      'Las condiciones de pago deben ser un número entero de días.';

  @override
  String get purchInactive => 'Inactivo';

  @override
  String get purchPriceList => 'Lista de precios';

  @override
  String get purchAddProduct => 'Añadir producto';

  @override
  String get purchEditPrice => 'Editar precio';

  @override
  String get purchNoPrices => 'Aún no hay productos en esta lista de precios.';

  @override
  String get purchPickProduct => 'Elija un producto.';

  @override
  String get purchPriceInvalid => 'Introduzca un precio unitario válido.';

  @override
  String get purchMoqInvalid =>
      'Introduzca una cantidad mínima de pedido válida.';

  @override
  String get purchLeadInvalid => 'El plazo debe ser un número entero de días.';

  @override
  String get purchSupplierArticleCode => 'Código de artículo del proveedor';

  @override
  String get purchSupplierArticleName => 'Nombre de artículo del proveedor';

  @override
  String get purchMoq => 'Cantidad mínima';

  @override
  String get purchLeadTimeDays => 'Plazo (días)';

  @override
  String get purchPreferred => 'Proveedor preferido';

  @override
  String get purchOrderMultiple => 'Múltiplo de pedido';

  @override
  String get purchSupplierLink => 'Enlace a la página del proveedor';

  @override
  String get purchLinkInvalid => 'El enlace debe empezar por https://';

  @override
  String get purchPriceOnRequest => 'Precio a consultar';

  @override
  String get purchPriceIndicative => 'Precio orientativo';

  @override
  String get purchNonDiscountable => 'El descuento del proveedor no se aplica';

  @override
  String get purchListPriceHint =>
      'Empieza hoy si cambia; vacío conserva los precios';

  @override
  String get purchPriceSets => 'Precios por fecha';

  @override
  String purchPriceSetsTitle(String code) {
    return 'Precios de $code';
  }

  @override
  String get purchPriceSetsHelp =>
      'Los precios que empiezan en una fecha sustituyen por completo a los anteriores. Los precios vigentes no se pueden cambiar; añada precios nuevos desde hoy o más tarde.';

  @override
  String get purchNoPriceSets => 'Aún no hay precios de lista.';

  @override
  String get zmOpen => 'Márgenes de proveedores';

  @override
  String zmTitle(String zone) {
    return 'Precios de catálogos de proveedores: $zone';
  }

  @override
  String get zmHelp =>
      'El porcentaje que se añade al precio neto del proveedor preferido de cada producto. Cuenta el margen más específico: familia de productos en un proveedor, familia de productos, proveedor y, por último, el margen para todos los proveedores. Los precios solo cambian cuando se guarda una propuesta.';

  @override
  String get zmDefault => 'Margen para todos los proveedores (%)';

  @override
  String get zmDefaultHelp => 'Vacío: solo se usan los proveedores de abajo.';

  @override
  String get zmMarkup => 'Margen (%)';

  @override
  String get zmAddSupplier => 'Añadir un proveedor';

  @override
  String get zmSave => 'Guardar márgenes';

  @override
  String get zmSaved =>
      'Márgenes guardados. Los precios no cambian hasta que se guarde una propuesta.';

  @override
  String get zmPickSupplier => 'Elija un proveedor para cada margen.';

  @override
  String get zmPercentInvalid =>
      'Un margen es un porcentaje superior a -100 y de 10000 como máximo.';

  @override
  String get zmDuplicateSupplier => 'Un proveedor solo puede tener un margen.';

  @override
  String get zmShowProposal => 'Mostrar propuesta';

  @override
  String zmProposalHeader(String date, String step) {
    return 'Desde $date, redondeado a $step';
  }

  @override
  String get zmNoLines =>
      'Ningún producto con proveedor preferido tiene margen en esta zona.';

  @override
  String get zmNetPrice => 'Precio neto';

  @override
  String get zmCurrent => 'Actual';

  @override
  String get zmProposed => 'Propuesto';

  @override
  String get zmIndicative => 'orientativo';

  @override
  String get zmIncludeIndicative =>
      'Usar también precios orientativos de proveedores';

  @override
  String zmStore(int count) {
    return 'Guardar $count precios de zona';
  }

  @override
  String zmStored(int written, String date, int skipped) {
    return '$written precios de zona guardados desde $date; $skipped sin cambios.';
  }

  @override
  String get zmStatusNew => 'Nuevo';

  @override
  String get zmStatusChange => 'Cambio';

  @override
  String get zmStatusUnchanged => 'Sin cambios';

  @override
  String get zmStatusFixed => 'Ya hay un precio que empieza en esta fecha';

  @override
  String get zmStatusPriceOnRequest => 'Precio a consultar';

  @override
  String get zmStatusNoPrice => 'Sin precio de proveedor';

  @override
  String get zmStatusCurrency => 'Otra moneda';

  @override
  String get zmFamily => 'Familia de productos';

  @override
  String get zmEverySupplier => 'Todos los proveedores';

  @override
  String get zmAddFamily => 'Añadir una familia de productos';

  @override
  String get zmPickFamily =>
      'Elija una familia de productos para cada margen de familia.';

  @override
  String get zmDuplicateFamily =>
      'Una familia de productos solo puede tener un margen por proveedor.';

  @override
  String purchPriceSetFrom(String date) {
    return 'Desde $date';
  }

  @override
  String get purchPriceInEffect => 'Vigente';

  @override
  String get purchPricePlanned => 'Previsto';

  @override
  String get purchPriceEarlier => 'Anterior';

  @override
  String get purchNewPriceSet => 'Precios nuevos desde una fecha';

  @override
  String get purchPricesStartOn => 'Los precios empiezan el';

  @override
  String get purchFromQuantity => 'Desde cantidad';

  @override
  String get purchAddBreak => 'Añadir un tramo de cantidad';

  @override
  String get purchPickStartDate =>
      'Elija la fecha en que empiezan los precios.';

  @override
  String get purchBreakInvalid =>
      'Introduzca en cada fila una cantidad mayor que cero y un precio.';

  @override
  String get purchBreakDuplicate => 'Una cantidad aparece dos veces.';

  @override
  String purchDeletePriceSetConfirm(String date) {
    return '¿Eliminar los precios previstos desde $date?';
  }

  @override
  String purchRemoveProductConfirm(String code) {
    return '¿Quitar $code de esta lista de precios?';
  }

  @override
  String purchMoqValue(String qty) {
    return 'CMP $qty';
  }

  @override
  String purchLeadValue(int days) {
    return 'plazo $days d';
  }

  @override
  String get purchNoSuppliers => 'No se encontraron proveedores.';

  @override
  String get purchOrders => 'Pedidos de compra';

  @override
  String get purchNewOrder => 'Nuevo pedido de compra';

  @override
  String get purchNoOrders => 'No se encontraron pedidos de compra.';

  @override
  String get purchOrderNumber => 'Número';

  @override
  String get purchSupplier => 'Proveedor';

  @override
  String get purchAllSuppliers => 'Todos los proveedores';

  @override
  String get purchOrderDate => 'Fecha del pedido';

  @override
  String get purchExpectedDate => 'Entrega prevista';

  @override
  String get purchStatusDraft => 'borrador';

  @override
  String get purchStatusApproved => 'aprobado';

  @override
  String get purchStatusSent => 'enviado';

  @override
  String get purchStatusPartial => 'recibido parcialmente';

  @override
  String get purchStatusReceived => 'recibido';

  @override
  String get purchStatusCancelled => 'cancelado';

  @override
  String get purchLines => 'Líneas';

  @override
  String get purchAddLine => 'Añadir línea';

  @override
  String get purchGoodsPickSupplier =>
      'Elija un proveedor para ver sus artículos.';

  @override
  String get purchGoodsEmpty =>
      'Este proveedor aún no tiene productos en su lista de precios. Use \"Otros productos\" más abajo para añadir productos a este pedido, o añádalos a la lista de precios más tarde.';

  @override
  String get purchGoodsNoMatch => 'Ningún artículo coincide con el filtro.';

  @override
  String get purchGoodsFilter => 'Filtrar artículos';

  @override
  String get purchGoodsHeader =>
      'Artículos de este proveedor: marque lo que quiera pedir';

  @override
  String purchGoodsBelowMoq(String qty) {
    return 'Por debajo de la cantidad mínima de pedido ($qty)';
  }

  @override
  String get purchGoodsCleared =>
      'Se borraron los artículos elegidos porque cambió el proveedor.';

  @override
  String get purchGoodsOther =>
      'Otros productos (fuera de la lista de precios)';

  @override
  String purchGoodsSummary(int count, String total) {
    return '$count líneas, total $total';
  }

  @override
  String get purchGoodsLoadFailed =>
      'No se pudieron cargar los artículos del proveedor. Aún puede añadir productos en \"Otros productos\", o reintentar.';

  @override
  String purchGoodsMixedCurrencies(int count, String currencies) {
    return '$count líneas en monedas distintas ($currencies): sin total único';
  }

  @override
  String get purchPickSupplier => 'Elija un proveedor.';

  @override
  String get purchLineQtyInvalid =>
      'La cantidad debe ser mayor que cero, con un máximo de 4 decimales.';

  @override
  String get purchLinePriceInvalid =>
      'El precio unitario debe ser cero o más, con un máximo de 4 decimales.';

  @override
  String get purchNeedLine => 'Añada al menos una línea.';

  @override
  String get purchApprove => 'Aprobar';

  @override
  String get purchCancelOrder => 'Cancelar pedido';

  @override
  String purchCancelOrderConfirm(String number) {
    return '¿Cancelar el pedido de compra $number? No se puede deshacer.';
  }

  @override
  String get purchKeepOrder => 'Mantener pedido';

  @override
  String get purchQtyReceived => 'Recibido';

  @override
  String get purchLineTotal => 'Total de la línea';

  @override
  String get purchSubtotal => 'Subtotal';

  @override
  String get purchTax => 'IVA';

  @override
  String get tabPurchaseOrder => 'Pedido de compra';

  @override
  String get purchReceiveGoods => 'Recibir mercancía';

  @override
  String purchReceiveTitle(String number) {
    return 'Recibir mercancía de $number';
  }

  @override
  String get purchReceiveDestination => 'Ubicación de destino';

  @override
  String get purchReceiveQty => 'Cantidad a recibir';

  @override
  String purchReceiveRemaining(String qty) {
    return 'Pendiente: $qty';
  }

  @override
  String get purchReceiveSerialsHelp => 'Un número de serie por línea';

  @override
  String get purchDeliveryNote => 'Albarán del proveedor';

  @override
  String purchReceiveQtyInvalid(String product, String max) {
    return '$product: introduzca una cantidad entre 0 y $max.';
  }

  @override
  String purchReceiveLotNeeded(String product) {
    return '$product: introduzca un número de lote.';
  }

  @override
  String purchReceiveSerialWhole(String product) {
    return '$product: la cantidad debe ser un número entero.';
  }

  @override
  String purchReceiveSerialCount(String product, int count) {
    return '$product: introduzca exactamente $count números de serie distintos.';
  }

  @override
  String get purchReceiveNothing =>
      'Introduzca una cantidad en al menos una línea.';

  @override
  String get purchReceiveLocationNeeded => 'Elija una ubicación de destino.';

  @override
  String get purchReceiveUnsettled =>
      'Es posible que la recepción ya se haya registrado. Vuelva a registrar para enviar la misma recepción; no se registra dos veces.';

  @override
  String purchReceiptBooked(String number) {
    return 'Recepción $number registrada.';
  }

  @override
  String purchReceiptBookedAsFirstSent(String number) {
    return 'La recepción $number se registró tal como se envió primero; los cambios posteriores no se registraron.';
  }

  @override
  String get purchOpenReceipt => 'Abrir recepción';

  @override
  String get purchReceipts => 'Recepciones de mercancía';

  @override
  String get purchReceivedDate => 'Recibido';

  @override
  String get purchOpenOrder => 'Pedido de compra';

  @override
  String get tabGoodsReceipt => 'Recepción';

  @override
  String get setupTitle => 'Configurar una nueva empresa';

  @override
  String get setupOffer => 'Configurar una nueva empresa';

  @override
  String get setupOfferHint => 'Este servidor aún no tiene ninguna empresa.';

  @override
  String setupServer(String url) {
    return 'Servidor: $url';
  }

  @override
  String setupStepOf(int n, int total) {
    return 'Paso $n de $total';
  }

  @override
  String get setupStepCompany => 'Empresa';

  @override
  String get setupStepRegion => 'País, moneda e idioma';

  @override
  String get setupStepAdmin => 'Administrador';

  @override
  String get setupStepToken => 'Token de configuración';

  @override
  String get setupStepReview => 'Revisión';

  @override
  String get setupCompanyName => 'Nombre de la empresa';

  @override
  String get setupLegalName => 'Razón social (opcional)';

  @override
  String get setupVatNumber => 'Número de IVA (opcional)';

  @override
  String get setupCountry => 'Código de país (2 letras, p. ej. BE)';

  @override
  String get setupCurrency => 'Moneda (3 letras, p. ej. EUR)';

  @override
  String get setupLanguage => 'Idioma predeterminado';

  @override
  String get setupAdminEmail => 'Correo del administrador';

  @override
  String get setupAdminName => 'Nombre del administrador';

  @override
  String get setupToken => 'Token de configuración';

  @override
  String get setupTokenHelp => 'El valor de BOOTSTRAP_TOKEN en el servidor.';

  @override
  String get setupErrName => 'Introduzca el nombre de la empresa.';

  @override
  String get setupErrVat =>
      'Un número de IVA tiene de 4 a 20 letras y dígitos.';

  @override
  String get setupErrCountry => 'Introduzca un código de país de dos letras.';

  @override
  String get setupErrCurrency =>
      'Introduzca un código de moneda de tres letras.';

  @override
  String get setupErrEmail => 'Introduzca un correo electrónico válido.';

  @override
  String get setupErrAdminName => 'Introduzca el nombre del administrador.';

  @override
  String get setupErrToken => 'Introduzca el token de configuración.';

  @override
  String get setupNext => 'Siguiente';

  @override
  String get setupBack => 'Atrás';

  @override
  String get setupCreate => 'Crear empresa';

  @override
  String get setupReviewHint =>
      'Compruebe los datos. Solo se puede crear una empresa una vez en este servidor.';

  @override
  String get setupErr403 => 'El token de configuración falta o es incorrecto.';

  @override
  String get setupErr404 =>
      'La configuración está desactivada en este servidor. Defina BOOTSTRAP_TOKEN en el servidor y reinícielo.';

  @override
  String get setupErr409 => 'Este servidor ya tiene una empresa.';

  @override
  String setupDone(String name) {
    return 'Empresa $name creada.';
  }

  @override
  String setupDoneDev(String email) {
    return 'Iniciando sesión como $email.';
  }

  @override
  String setupDoneOidc(String email) {
    return 'Inicie sesión con su proveedor de identidad con $email: esa cuenta es la del administrador.';
  }

  @override
  String get setupToLogin => 'Ir al inicio de sesión';

  @override
  String get setupAddOfferTitle => '¿Configurar este servidor?';

  @override
  String get setupAddOfferBody =>
      'Este servidor aún no tiene empresa. ¿Configurar una ahora?';

  @override
  String get setupLater => 'Más tarde';

  @override
  String get finMatchColumn => 'Conciliación';

  @override
  String get finance => 'Finanzas';

  @override
  String get finSupplierInvoices => 'Facturas de proveedor';

  @override
  String get finSettings => 'Ajustes';

  @override
  String get tabSupplierInvoice => 'Factura de proveedor';

  @override
  String get finNewInvoice => 'Nueva factura de proveedor';

  @override
  String get finNoInvoices => 'No se encontraron facturas de proveedor.';

  @override
  String get finInvoiceNumber => 'Número de factura';

  @override
  String get finInternalNumber => 'Número interno';

  @override
  String get finInvoiceDate => 'Fecha de factura';

  @override
  String get finDueDate => 'Fecha de vencimiento';

  @override
  String get finStatusDraft => 'borrador';

  @override
  String get finStatusMatched => 'conciliada';

  @override
  String get finStatusDisputed => 'en disputa';

  @override
  String get finStatusApproved => 'aprobada';

  @override
  String get finPaymentPaid => 'pagada';

  @override
  String get finMatchOk => 'correcto';

  @override
  String get finMatchNotReceived => 'no recibido';

  @override
  String get finMatchOverInvoiced => 'sobrefacturado';

  @override
  String get finMatchPriceVariance => 'diferencia de precio';

  @override
  String get finMatchNoPoLine => 'sin línea de pedido';

  @override
  String get finOrderOptional => 'Pedido de compra (opcional)';

  @override
  String get finNoOrder => 'Sin pedido de compra';

  @override
  String get finOrderPrefillHint =>
      'Las líneas se rellenan con la mercancía recibida y aún no facturada.';

  @override
  String get finNumberRequired =>
      'El número de factura es obligatorio (máximo 64 caracteres).';

  @override
  String get finLineDescriptionRequired =>
      'Una línea de texto libre necesita una descripción.';

  @override
  String get finVatInvalid =>
      'El tipo de IVA debe estar entre 0 y 100, con 2 decimales como máximo.';

  @override
  String get finOrdered => 'Pedido';

  @override
  String get finInvoiced => 'Facturado';

  @override
  String get finOrderPrice => 'Precio de pedido';

  @override
  String get finInvoicePrice => 'Precio facturado';

  @override
  String get finVariance => 'Diferencia';

  @override
  String get finMatches =>
      'La factura coincide con el pedido y las recepciones.';

  @override
  String get finNotMatches =>
      'La factura no coincide con el pedido y las recepciones.';

  @override
  String finTolerances(String qty, String price) {
    return 'Tolerancias: cantidad $qty %, precio $price %';
  }

  @override
  String get finSubmitMatch => 'Comprobar conciliación';

  @override
  String get finApprove => 'Aprobar';

  @override
  String get finOverrideTitle => 'Aprobar pese a la diferencia';

  @override
  String get finOverrideHelp =>
      'La factura no coincide. Indique el motivo para aprobarla igualmente; se guarda con la aprobación.';

  @override
  String get finOverrideReason => 'Motivo de la excepción';

  @override
  String get finReasonRequired => 'El motivo es obligatorio.';

  @override
  String get finDispute => 'Disputar';

  @override
  String get finDisputeReason => 'Motivo de la disputa';

  @override
  String get finReopen => 'Reabrir';

  @override
  String get finPaymentNotPaid => 'no pagada';

  @override
  String get finPaymentPartial => 'pagada en parte';

  @override
  String get finDeleteDraft => 'Eliminar borrador';

  @override
  String finDeleteConfirm(String number) {
    return '¿Eliminar la factura $number? No se puede deshacer.';
  }

  @override
  String get finNetTotal => 'Neto';

  @override
  String get finGrossTotal => 'Total con IVA';

  @override
  String get finDisputeReasonShown => 'Motivo de la disputa';

  @override
  String get finOverrideShown => 'Motivo de la excepción';

  @override
  String get finAmountDue => 'Importe pendiente';

  @override
  String get finPurchaseOrder => 'Pedido de compra';

  @override
  String get finQuantityTolerance => 'Tolerancia de cantidad (%)';

  @override
  String get finPriceTolerance => 'Tolerancia de precio (%)';

  @override
  String get finToleranceInvalid => 'Introduzca un porcentaje entre 0 y 100.';

  @override
  String get finSettingsSaved => 'Ajustes guardados.';

  @override
  String get finSettingsHelp =>
      'Diferencia máxima aceptada entre el pedido y la factura antes de que una línea cuente como diferencia.';

  @override
  String get custPeppolId => 'Dirección Peppol';

  @override
  String get custPeppolHelp =>
      'Por ejemplo 0208:0403170701. Déjelo vacío para una empresa belga: se deduce del número de IVA.';

  @override
  String get custPeppolInvalid =>
      'Cuatro cifras, dos puntos y un número, como 0208:0403170701.';

  @override
  String get custInvoiceReference => 'Referencia en las facturas electrónicas';

  @override
  String get eiTitle => 'Factura electrónica';

  @override
  String get eiSettings => 'Facturación electrónica';

  @override
  String eiReady(String recipient) {
    return 'Completa. Destinatario en Peppol: $recipient.';
  }

  @override
  String get eiNotApplicable =>
      'No hace falta: un cliente particular o sin dirección Peppol.';

  @override
  String get eiFixFirst => 'Corríjalo antes de contabilizar:';

  @override
  String get eiIncomplete =>
      'Todavía no se puede crear la factura electrónica:';

  @override
  String get eiRefresh =>
      'Tomar los datos actuales del cliente y de la empresa';

  @override
  String get eiOpenCustomer => 'Abrir cliente';

  @override
  String get eiOpenSettings => 'Abrir ajustes de facturación electrónica';

  @override
  String get eiRequiredToPost =>
      'Rechazar la contabilización de una factura que no puede ser electrónica';

  @override
  String get eiRequiredHelp =>
      'Para facturas y abonos entre dos empresas belgas.';

  @override
  String get eiIban => 'Cuenta en la que pagan los clientes (IBAN)';

  @override
  String get eiIbanHelp =>
      'Se imprime en las facturas y figura en las electrónicas. Las facturas contabilizadas conservan su cuenta.';

  @override
  String get cbPaymentReference => 'Referencia de pago';

  @override
  String get cbPayTo => 'Pagar al IBAN';

  @override
  String get cbPostedWithoutIban =>
      'Esta factura se contabilizó sin IBAN: no indica dónde pagar.';

  @override
  String get cbNoIban =>
      'La empresa no tiene un IBAN válido: la factura no indica dónde pagar.';

  @override
  String get eiOwnAddress => 'Dirección Peppol de la empresa';

  @override
  String eiAddressInUse(String address) {
    return 'En uso: $address';
  }

  @override
  String get eiAddressNone =>
      'Todavía ninguna. Se deduce de un número de IVA belga, o escríbala aquí.';

  @override
  String get eiZeroVat => 'Líneas nacionales al 0 % de IVA';

  @override
  String get eiZeroUndecided => 'Sin decidir';

  @override
  String get eiZeroRated => 'Gravadas a tipo cero';

  @override
  String get eiZeroExempt => 'Exentas de IVA';

  @override
  String get eiZeroReason =>
      'Motivo de la exención, tal como lo lee el cliente';

  @override
  String get eiUnits => 'Códigos de unidad';

  @override
  String get eiUnitsHelp =>
      'Cada unidad de una factura electrónica necesita su código UN/ECE, por ejemplo H87 (pieza), KGM (kilogramo), MTR (metro), HUR (hora) o XBX (caja). Compartidos por todas las empresas.';

  @override
  String eiProblemUnit(String value) {
    return 'La unidad \"$value\" no tiene código UN/ECE.';
  }

  @override
  String get eiProblemZeroVat =>
      'Los ajustes no indican si las líneas nacionales al 0 % van a tipo cero o están exentas.';

  @override
  String get eiProblemExemption => 'Falta el motivo de la exención de IVA.';

  @override
  String eiProblemRate(String value) {
    return 'No hay tipo de cambio para $value en la fecha de la factura.';
  }

  @override
  String get eiProblemSellerVat =>
      'El número de IVA de la empresa falta o no es válido.';

  @override
  String get eiProblemSellerAddress =>
      'La dirección Peppol de la empresa falta o no es válida.';

  @override
  String eiProblemIban(String value) {
    return 'La cuenta bancaria \"$value\" de la empresa no es un IBAN válido.';
  }

  @override
  String get eiProblemBuyerVat =>
      'El número de IVA del cliente falta en este documento o no es válido.';

  @override
  String get eiProblemBuyerAddress =>
      'La dirección Peppol del cliente falta o no es válida.';

  @override
  String get eiProblemCountry =>
      'El país del cliente o de la empresa no es válido.';

  @override
  String get eiProblemDelivery =>
      'Falta la fecha o la dirección de entrega, necesaria para una entrega a otro país de la UE.';

  @override
  String get eiAttention => 'Requiere atención';

  @override
  String get eiStatusNotSent => 'No enviada';

  @override
  String get eiStatusQueued => 'Pendiente de envío';

  @override
  String get eiStatusSending => 'Enviándose';

  @override
  String get eiStatusAccepted => 'En camino';

  @override
  String get eiStatusDelivered => 'Entregada';

  @override
  String get eiStatusRejected => 'No llegó';

  @override
  String get eiStatusFailed => 'Error de envío';

  @override
  String get eiStatusUnknown => 'No se sabe si se envió';

  @override
  String get eiStatusOther => 'Entregada de otra manera';

  @override
  String get eiStatusWithdrawn => 'No enviada, retirada';

  @override
  String get eiSend => 'Enviar por Peppol';

  @override
  String get eiSendAgain => 'Enviar de nuevo';

  @override
  String get eiRetry => 'Comprobar ahora';

  @override
  String get eiWithdraw => 'No enviar';

  @override
  String get eiArrived => 'Llegó';

  @override
  String get eiNotArrived => 'No se envió';

  @override
  String get eiUnknownHelp =>
      'El punto de acceso no dio una respuesta clara. TradoCraft busca la factura por sí mismo durante un día. Después, búsquela en el proveedor o pregunte al cliente. Elija «Llegó» solo si el proveedor la muestra como entregada o el cliente la tiene. Si el proveedor la tiene pero aún no la ha entregado, haga clic en «Comprobar ahora». Si indica que no se envió cuando sí se envió, el cliente puede recibirla dos veces.';

  @override
  String get eiNotOnPeppol =>
      'El cliente no puede recibirla por Peppol. Compruebe la dirección Peppol, o entregue la factura de otra manera y regístrelo.';

  @override
  String get eiNotConnected =>
      'No hay conexión con un punto de acceso Peppol, así que no se envía nada.';

  @override
  String eiNextTry(String time) {
    return 'Próximo intento: $time';
  }

  @override
  String get eiHistory => 'Historial';

  @override
  String get eiRecordOther => 'Registrar otra entrega';

  @override
  String get eiMethodEmail => 'Por correo electrónico';

  @override
  String get eiMethodPost => 'Por correo postal';

  @override
  String get eiMethodPortal => 'En el portal del cliente';

  @override
  String get eiMethodOther => 'De otra manera';

  @override
  String get eiMethod => 'Cómo';

  @override
  String get eiDeliveredOn => 'Fecha';

  @override
  String get eiNote => 'Nota';

  @override
  String get eiConnection => 'Conexión con Peppol';

  @override
  String get eiConnectionHelp =>
      'Las facturas pasan por Recommand. La clave no se introduce aquí: un administrador del servidor se la da al worker.';

  @override
  String get eiProviderCompany => 'Id de la empresa en Recommand';

  @override
  String get eiSecretRef => 'Nombre de la clave en el worker';

  @override
  String eiSecretHelp(String ref) {
    return 'El worker necesita EINVOICE_SECRET_$ref y EINVOICE_BIND_$ref.';
  }

  @override
  String get eiConnectionActive => 'La conexión está activada';

  @override
  String get eiTestAccount => 'Es una cuenta de prueba';

  @override
  String get eiTestOnly =>
      'Este entorno solo envía a una cuenta de prueba del proveedor.';

  @override
  String get eiAutoSend => 'Enviar una factura en cuanto se contabiliza';

  @override
  String get eiAutoSendHelp =>
      'Primero deje de enviar estas facturas desde su programa de contabilidad; si no, los clientes las recibirán dos veces.';

  @override
  String get eiChecking => 'El worker todavía no ha comprobado esta cuenta.';

  @override
  String eiWorks(String time) {
    return 'La cuenta funciona. Última comprobación: $time';
  }

  @override
  String get eiConnectionSave => 'Guardar conexión';

  @override
  String get finCreateInvoice => 'Crear factura de proveedor';

  @override
  String get userRoleFinance => 'Finanzas';

  @override
  String get userRoleAccountant => 'Contable';

  @override
  String get userRoleDeployer => 'Despliegue';

  @override
  String get moduleFinance => 'Finanzas';

  @override
  String get productionDivisionMembers => 'Miembros';

  @override
  String get productionDivisionNoMembers => 'Sin miembros';

  @override
  String get productionScopeMine => 'Mis divisiones';

  @override
  String get productionScopeAll => 'Todas las divisiones';

  @override
  String get productionScopeEmpty =>
      'No hay órdenes en sus divisiones. Se incluyen las órdenes sin división.';

  @override
  String get productionShowAllDivisions => 'Mostrar todas las divisiones';

  @override
  String get productionYourDivisions => 'Sus divisiones';

  @override
  String get setupErrInsecure =>
      'El token de configuración no se envía por una conexión sin cifrar a otro equipo. Use una dirección https:// (http simple solo se permite para localhost).';

  @override
  String get setupUnavailable =>
      'La configuración no está disponible en este servidor: ya tiene una empresa o la configuración está desactivada.';

  @override
  String get setupErrRedirect =>
      'El servidor redirigió la solicitud, por lo que el token de configuración no se reenvió. Compruebe la dirección del servidor (use la dirección https:// definitiva).';

  @override
  String get tutSuppliersTitle => 'Proveedores';

  @override
  String get tutSuppliersSummary =>
      'Sombrero: comprador. Cree dos proveedores y dé a cada uno una lista de precios para sus componentes.';

  @override
  String get tutSuppliersNeedsTitle =>
      'Primero el Capítulo 1 (Cintas transportadoras y motores)';

  @override
  String get tutSuppliersNeedsBody =>
      'Este capítulo necesita los cuatro productos principales del Capítulo 1 (Cintas transportadoras y motores: MOT-3P-055, VFD-3P-055, CONV-BELT-1M) y del Capítulo 2 (PLCs, licencias paralelas y red: PLC-BASE), y no pudo encontrarlos. Vuelva al mapa y complete esos capítulos primero.';

  @override
  String get tutSuppliersOpenTitle => 'Póngase el sombrero de comprador';

  @override
  String get tutSuppliersOpenBody =>
      'Sus componentes tienen que venir de algún sitio. Abra Compras en el menú: la lista de proveedores es el primer segmento.';

  @override
  String get tutSuppliersSupplierATitle => 'El primer proveedor';

  @override
  String get tutSuppliersSupplierABody =>
      'Cree un proveedor con código TUT-SUP-A y nombre Voltaic Drives Ltd. Código y nombre son los únicos campos obligatorios; las condiciones de pago, el NIF y los contactos pueden venir después.';

  @override
  String get tutSuppliersSupplierBTitle => 'Un segundo proveedor';

  @override
  String get tutSuppliersSupplierBBody =>
      'A un comprador le gusta comparar. Cree un segundo proveedor con código TUT-SUP-B y nombre Ironbridge Frames.';

  @override
  String get tutSuppliersOpenATitle => 'Abra el primer proveedor';

  @override
  String get tutSuppliersOpenABody =>
      'Abra Voltaic Drives Ltd desde la lista. Su lista de precios está al final de la pantalla del proveedor.';

  @override
  String get tutSuppliersPriceMotorTitle => 'Un precio para el motor';

  @override
  String get tutSuppliersPriceMotorBody =>
      'Añada MOT-3P-055 a la lista de precios: precio unitario 120, plazo 14 días, cantidad mínima de pedido 5. Los pedidos de compra la usan para rellenar sus líneas.';

  @override
  String get tutSuppliersPriceMotorHint =>
      'Elija el producto con el cuadro de búsqueda del diálogo; escriba MOT-3P-055.';

  @override
  String get tutSuppliersPriceFrameTitle => 'Un precio para el VFD';

  @override
  String get tutSuppliersPriceFrameBody =>
      'Lo mismo para VFD-3P-055: precio unitario 45, plazo 10 días, cantidad mínima 5.';

  @override
  String get tutSuppliersPriceControllerTitle =>
      'Un precio para el controlador';

  @override
  String get tutSuppliersPriceControllerBody =>
      'Y PLC-BASE: precio unitario 30, plazo 7 días, cantidad mínima 5. Este proveedor ya cubre los tres componentes.';

  @override
  String get tutSuppliersOpenBTitle => 'Abra el segundo proveedor';

  @override
  String get tutSuppliersOpenBBody =>
      'Vuelva a la lista y abra Ironbridge Frames.';

  @override
  String get tutSuppliersPriceMotorBTitle => 'Un precio competidor';

  @override
  String get tutSuppliersPriceMotorBBody =>
      'Dé también a este proveedor un precio para MOT-3P-055: precio unitario 135, plazo 5 días, cantidad mínima 1. Más caro pero más rápido: una lista de precios ayuda a elegir así.';

  @override
  String get tutSuppliersDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutSuppliersDoneBody =>
      'Un proveedor es una ficha con condiciones de pago y contactos; su lista de precios lo une a productos con precio, plazo y cantidad mínima. Siguiente: pedir la mercancía.';

  @override
  String get tutBuyingTitle => 'Comprar y recibir';

  @override
  String get tutBuyingSummary =>
      'Sombreros: comprador y recepción. Pida los componentes, envíe el pedido y reciba la mercancía en dos entregas.';

  @override
  String get tutBuyingNeedsTitle => 'Primero los capítulos 1 y 5';

  @override
  String get tutBuyingNeedsBody =>
      'Este capítulo necesita los productos del Capítulo 1 (Cintas transportadoras y motores) y el proveedor Voltaic Drives Ltd con su lista de precios del capítulo 5, y no ha encontrado los productos. Termine antes esos capítulos.';

  @override
  String get tutBuyingOpenTitle => 'La lista de pedidos';

  @override
  String get tutBuyingOpenBody =>
      'Abra Compras. Junto a Proveedores hay un segmento de pedidos de compra; ábralo.';

  @override
  String get tutBuyingOrderTitle => 'Pida los componentes';

  @override
  String get tutBuyingOrderBody =>
      'Cree un pedido de compra a Voltaic Drives Ltd. Al elegir el proveedor se listan sus artículos: marque MOT-3P-055, VFD-3P-055 y PLC-BASE, ponga la cantidad 30 en cada uno y guarde. Los precios salen de la lista de precios.';

  @override
  String get tutBuyingOrderHint =>
      'Elija primero el proveedor. Al marcar una casilla se rellena la cantidad mínima de pedido (o 1); escriba 30 en el campo de cantidad. Use el filtro para encontrar un producto rápido.';

  @override
  String get tutBuyingOpenOrderTitle => 'La pantalla del pedido';

  @override
  String get tutBuyingOpenOrderBody =>
      'Abra el pedido que acaba de crear. Un pedido de compra empieza como borrador; los botones de arriba siguen su vida: aprobar, enviar, recibir.';

  @override
  String get tutBuyingApproveTitle => 'Apruebe el pedido';

  @override
  String get tutBuyingApproveBody =>
      'Aprobar es un permiso aparte: un comprador prepara pedidos que un responsable libera. Como admin lleva ambos sombreros: pulse Aprobar.';

  @override
  String get tutBuyingSendTitle => 'Envíelo al proveedor';

  @override
  String get tutBuyingSendBody =>
      'Pulse Enviar. El pedido se marca como enviado y el proveedor lo recibe. En entornos de prueba y tutorial el correo saliente solo se escribe en archivos del servidor: nada sale del edificio.';

  @override
  String get tutBuyingOpenWarehousesTitle => '¿Adónde va la mercancía?';

  @override
  String get tutBuyingOpenWarehousesBody =>
      'La mercancía necesita un lugar antes de poder recibirse. Abra Stock y pulse Almacenes: aquí se guardan los almacenes y sus ubicaciones.';

  @override
  String get tutBuyingWarehouseTitle => 'Cree el almacén';

  @override
  String get tutBuyingWarehouseBody =>
      'Pulse Nuevo almacén, póngale el código MAIN y el nombre Almacén principal, y guarde. Un almacén nuevo trae su ubicación MAIN, que es donde recibirá la mercancía a continuación. Si se rechaza al guardar porque el código MAIN ya existe, lo tiene un almacén inactivo: vuelva a activarlo (y su ubicación) en Stock > Almacenes, o cámbiele el código con su botón de editar, y pulse después Siguiente.';

  @override
  String get tutBuyingWarehouseHint =>
      'El código y el nombre son obligatorios. Si ya existe un almacén con una ubicación, este paso se omite.';

  @override
  String get tutBuyingReceivePartTitle => 'Llega la primera entrega';

  @override
  String get tutBuyingReceivePartBody =>
      'Póngase el sombrero de recepción. Pulse Recibir mercancía, elija la ubicación MAIN del almacén y registre 10 unidades de cada componente, menos de lo pedido. El pedido pasa a recibido parcialmente.';

  @override
  String get tutBuyingReceivePartHint =>
      'Cambie la cantidad de cada línea en el diálogo; la cantidad restante aparece al lado. El número de albarán es opcional.';

  @override
  String get tutBuyingReceiveRestTitle => 'Llega el resto';

  @override
  String get tutBuyingReceiveRestBody =>
      'Reciba del mismo modo las 20 unidades restantes de cada componente. Cuando todo ha llegado, el pedido queda recibido por completo; cada entrega conserva su propio albarán de recepción.';

  @override
  String get tutBuyingStockTitle => 'Mire el stock';

  @override
  String get tutBuyingStockBody =>
      'Abra Stock. Los 30 motores, VFDs y PLCs están en el almacén MAIN. Cada recepción creó un movimiento de stock, así que la cantidad siempre se puede rastrear.';

  @override
  String get tutBuyingDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutBuyingDoneBody =>
      'Un pedido de compra pasa de borrador a aprobado, enviado, recibido. La mercancía puede llegar en varias entregas y cada una aumenta el stock. Sigue la factura del proveedor.';

  @override
  String get tutInvoicesTitle => 'Revisar las facturas';

  @override
  String get tutInvoicesSummary =>
      'Sombrero: contable. Registre facturas de proveedor, lea la conciliación a tres bandas, apruebe y dispute.';

  @override
  String get tutInvoicesNeedsTitle => 'Primero el capítulo 6';

  @override
  String get tutInvoicesNeedsBody =>
      'Este capítulo necesita el pedido de compra del capítulo 6, recibido por completo, y (todavía) no lo está. Termine antes el capítulo 6.';

  @override
  String get tutInvoicesOpenOrderTitle => 'De vuelta al pedido';

  @override
  String get tutInvoicesOpenOrderBody =>
      'Llega la factura del proveedor. Abra de nuevo el pedido del capítulo 6: en cuanto hay mercancía recibida ofrece un atajo para registrar la factura.';

  @override
  String get tutInvoicesCreateTitle => 'Registre la factura';

  @override
  String get tutInvoicesCreateBody =>
      'Pulse Crear factura de proveedor. Escriba el número de factura del proveedor, por ejemplo TUT-INV-001, y guarde. Las líneas se rellenan según lo pedido y recibido.';

  @override
  String get tutInvoicesCreateHint =>
      'La fecha de factura y el vencimiento son por defecto hoy y las condiciones de pago del proveedor.';

  @override
  String get tutInvoicesMatchTitle => 'La conciliación a tres bandas';

  @override
  String get tutInvoicesMatchBody =>
      'El banner compara tres documentos: lo pedido, lo recibido y lo facturado, línea por línea. Verde significa que coinciden dentro de las tolerancias, que se muestran en el banner. Pulse Siguiente cuando lo haya mirado.';

  @override
  String get tutInvoicesApproveTitle => 'Apruebe la factura';

  @override
  String get tutInvoicesApproveBody =>
      'La conciliación está en verde, así que pulse Aprobar. Una factura aprobada queda lista para pagar.';

  @override
  String get tutInvoicesSecondTitle => 'Una factura sospechosa';

  @override
  String get tutInvoicesSecondBody =>
      'Llega una segunda factura de Voltaic Drives Ltd, esta vez sin pedido de compra: en Finanzas cree una factura de proveedor para ese proveedor, número TUT-INV-002, deje el pedido vacío y añada una línea con descripción Motores, cantidad 10, precio unitario 150.';

  @override
  String get tutInvoicesSecondHint =>
      'El precio real del motor es 120 y esta línea no tiene línea de pedido con la que comparar. La app no permite cambiar precios de una factura con pedido, así que una factura de texto libre sirve aquí para ver una discrepancia.';

  @override
  String get tutInvoicesMismatchTitle => 'La conciliación falla';

  @override
  String get tutInvoicesMismatchBody =>
      'El banner está en naranja: una línea de texto libre no tiene nada con qué conciliarse, así que no se puede comprobar con un pedido ni con una recepción. La línea muestra el motivo. Pulse Siguiente cuando lo haya mirado.';

  @override
  String get tutInvoicesDisputeTitle => 'Dispute la factura';

  @override
  String get tutInvoicesDisputeBody =>
      'Pulse Disputar e indique un motivo, por ejemplo el precio no coincide con el acuerdo. Una factura disputada no se puede pagar hasta reabrirla. (Un aprobador también puede aprobar una conciliación fallida con un motivo de excepción, que queda en la factura.)';

  @override
  String get tutInvoicesTolerancesTitle => 'Las tolerancias';

  @override
  String get tutInvoicesTolerancesBody =>
      'Cuánto puede diferir una factura es un ajuste: abra el segmento Ajustes de Finanzas para ver las tolerancias de cantidad y precio en porcentaje. Mire y pulse Siguiente; cambiarlas queda a su criterio.';

  @override
  String get tutInvoicesDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutInvoicesDoneBody =>
      'La conciliación a tres bandas compara pedido, recepción y factura antes de mover dinero. Las facturas correctas se aprueban y quedan pagadas cuando los pagos conciliados con ellas en Contabilidad las cubren por completo; las dudosas se disputan. Siguiente: fabricar los cintas transportadoras.';

  @override
  String get tutManufacturingTitle => 'Fabricación';

  @override
  String get tutManufacturingSummary =>
      'Sombreros: jefe de producción y operario. Configure una división y fabrique cinco cintas transportadoras con los componentes.';

  @override
  String get tutManufacturingNeedsTitle => 'Primero los capítulos 1 a 6';

  @override
  String get tutManufacturingNeedsBody =>
      'Este capítulo necesita la cinta transportadora con su lista de materiales (Capítulo 1 (Cintas transportadoras y motores)) y componentes en stock (capítulo 6), y no ha encontrado los productos. Termine antes esos capítulos.';

  @override
  String get tutManufacturingOpenDivisionsTitle => 'Divisiones';

  @override
  String get tutManufacturingOpenDivisionsBody =>
      'El trabajo de producción se organiza en divisiones, por ejemplo una línea de montaje. Solo un administrador las define. Abra Producción y use el botón de engranaje de arriba a la derecha para llegar a las divisiones.';

  @override
  String get tutManufacturingDivisionTitle => 'Cree una división';

  @override
  String get tutManufacturingDivisionBody =>
      'Añada una división con código TUT-ASM y nombre Tutorial assembly, y márquese en la lista de miembros: los miembros son los operarios de la división.';

  @override
  String get tutManufacturingDivisionHint =>
      'El diálogo lista los usuarios de la empresa; marque la etiqueta con su nombre.';

  @override
  String get tutManufacturingQueueTitle => 'La cola de producción';

  @override
  String get tutManufacturingQueueBody =>
      'Vuelva a Producción. En la cabecera de la cola elija Mis divisiones: muestra las órdenes de sus divisiones más las que no tienen división, así no se oculta nada sin asignar. Es miembro de una división, así que es la opción por defecto; elija Todas las divisiones para verlo todo.';

  @override
  String get tutManufacturingReleaseTitle => 'Libere una orden de producción';

  @override
  String get tutManufacturingReleaseBody =>
      'Pulse Fabricar para stock, elija CONV-BELT-1M con cantidad 5 y libere. La lista de materiales se congela y los componentes se reservan. Normalmente la producción parte de una línea de pedido de venta; lo verá en el capítulo 12.';

  @override
  String get tutManufacturingReleaseHint =>
      'Solo los productos fabricados con lista de materiales activa se pueden liberar.';

  @override
  String get tutManufacturingAssignTitle => 'Asígnelo a la división';

  @override
  String get tutManufacturingAssignBody =>
      'La nueva orden está abierta. Elija la división Tutorial assembly en el campo División y pulse Guardar, para que aparezca en la cola de esa división.';

  @override
  String get tutManufacturingStartTitle => 'Empiece el trabajo';

  @override
  String get tutManufacturingStartBody =>
      'Póngase el sombrero de operario y pulse Iniciar. La orden pasa de liberada a en curso.';

  @override
  String get tutManufacturingWarehouseTitle => 'Un lugar para las cintas';

  @override
  String get tutManufacturingWarehouseBody =>
      'Los cintas transportadoras terminados necesitan una ubicación donde ir, y todavía no hay ningún almacén (el capítulo 6 lo crea). Abra Stock, pulse Almacenes y cree el almacén MAIN con el nombre Almacén principal; después vuelva a la orden de producción. Si se rechaza al guardar porque el código MAIN ya existe, lo tiene un almacén inactivo: vuelva a activarlo (y su ubicación) en Stock > Almacenes, o cámbiele el código con su botón de editar, y pulse después Siguiente.';

  @override
  String get tutManufacturingWarehouseHint =>
      'La ubicación MAIN se crea junto con el almacén. Si ya existe un almacén con una ubicación, este paso se omite.';

  @override
  String get tutManufacturingCompleteTitle => 'Complete la orden';

  @override
  String get tutManufacturingCompleteBody =>
      'Pulse Completar. El diálogo muestra la cantidad producida (5) y los componentes consumidos. Elija la ubicación MAIN del almacén en Almacenar en, para que los cintas transportadoras terminados tengan dónde ir, y confirme: los componentes salen del stock y entran cinco cintas transportadoras terminados.';

  @override
  String get tutManufacturingCompleteHint =>
      'Deje los valores previstos; el diálogo permite registrar desechos o consumo extra si la realidad difiere.';

  @override
  String get tutManufacturingStockTitle => 'Compruebe el stock';

  @override
  String get tutManufacturingStockBody =>
      'Abra Stock: CONV-BELT-1M ahora tiene 5 unidades en stock, sus componentes de lista de materiales (MOT-3P-055 y VFD-3P-055) bajaron en 5 (quedan 25 de cada uno) y PLC-BASE se mantiene en 30. La producción conecta las compras con las ventas.';

  @override
  String get tutManufacturingDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutManufacturingDoneBody =>
      'Las divisiones agrupan operarios; una orden de producción congela la lista de materiales, reserva componentes, se inicia y completa, y convierte componentes en producto terminado. Siguiente: los precios.';

  @override
  String get tutPricesTitle => 'Precios y zonas';

  @override
  String get tutPricesSummary =>
      'Sombrero: jefe de ventas. Cree una zona de precios y dé al cinta transportadora un precio en dos zonas.';

  @override
  String get tutPricesNeedsTitle =>
      'Primero el Capítulo 1 (Cintas transportadoras y motores)';

  @override
  String get tutPricesNeedsBody =>
      'Este capítulo necesita la cinta transportadora del Capítulo 1 (Cintas transportadoras y motores) y no lo ha encontrado. Termine antes el Capítulo 1 (Cintas transportadoras y motores).';

  @override
  String get tutPricesOpenAdminTitle => 'Abra la administración';

  @override
  String get tutPricesOpenAdminBody =>
      'Un precio depende de la zona del cliente: un país o mercado con su propia lista. Las zonas se gestionan en Administración. Abra Administración y elija el segmento Zonas de precios; la empresa ya tiene algunas zonas, empezando por Z1.';

  @override
  String get tutPricesZoneTitle => 'Cree una zona';

  @override
  String get tutPricesZoneBody =>
      'Añada una zona de precios con código TUT-EXPORT y nombre Zona export. Los clientes reciben una zona después, al crearlos.';

  @override
  String get tutPricesZoneHint =>
      'Elija primero el segmento Zonas de precios en la parte superior de la página de Administración.';

  @override
  String get tutPricesOpenCartTitle => 'Abrir la cinta transportadora';

  @override
  String get tutPricesOpenCartBody =>
      'Abra el producto CONV-BELT-1M desde la lista de productos. Su primera pestaña, Precios, contiene los precios por zona.';

  @override
  String get tutPricesPriceExportTitle => 'Un precio en la nueva zona';

  @override
  String get tutPricesPriceExportBody =>
      'Pulse Nuevo precio, elija la zona TUT-EXPORT, introduzca el precio unitario 1450 (sin IVA) y guarde.';

  @override
  String get tutPricesPriceExportHint =>
      'La fecha de inicio es hoy por defecto; una fecha posterior programa un cambio de precio.';

  @override
  String get tutPricesPriceHomeTitle => 'Un precio en otra zona';

  @override
  String get tutPricesPriceHomeBody =>
      'Añada un segundo precio para la cinta transportadora en una de las zonas existentes, por ejemplo Z1 a 1200. El mismo producto puede costar distinto según la zona del cliente.';

  @override
  String get tutPricesDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutPricesDoneBody =>
      'Una zona de precios agrupa clientes con la misma lista y un producto tiene un precio por zona y fecha. Los presupuestos toman el precio de la zona del cliente. Siguiente: escribe un cliente nuevo.';

  @override
  String get tutCustomerTitle => 'Escribe un cliente nuevo';

  @override
  String get tutCustomerSummary =>
      'Sombreros: ventas y helpdesk. Un correo de cliente se convierte en ticket; el remitente es nuevo, así que pide los datos de la empresa y crea el cliente.';

  @override
  String get tutCustomerNeedsTitle => 'Primero el capítulo 9';

  @override
  String get tutCustomerNeedsBody =>
      'Este capítulo necesita la zona de precios TUT-EXPORT del capítulo 9 (el cliente nuevo la recibe) y no la ha encontrado. Termine antes los capítulos anteriores.';

  @override
  String get tutCustomerMail1Title => 'Llega un correo';

  @override
  String get tutCustomerMail1Body =>
      'Alguien que no conoce pide un presupuesto para su cinta transportadora. Un buzón real entregaría el mensaje solo; aquí el botón de abajo hace de cliente y entrega al helpdesk un correo ya preparado (de Maya Okafor, example.test), igual que el importador de correo.';

  @override
  String get tutCustomerMail1Action => 'Simular correo del cliente';

  @override
  String get tutCustomerOpenHelpdeskTitle => 'El ticket';

  @override
  String get tutCustomerOpenHelpdeskBody =>
      'Cada mensaje entrante se convierte en ticket. Abra Helpdesk: el ticket de Maya Okafor está en la lista.';

  @override
  String get tutCustomerOpenTicketTitle => 'Abra el ticket';

  @override
  String get tutCustomerOpenTicketBody =>
      'Abra el ticket. La conversación está a la izquierda y las propiedades a la derecha. Aún no hay cliente vinculado, porque nadie con esta dirección existe en el sistema.';

  @override
  String get tutCustomerReplyTitle => 'Pida los datos de la empresa';

  @override
  String get tutCustomerReplyBody =>
      'Responda a Maya: agradézcale y pida razón social, NIF-IVA y dirección, y pulse Enviar. La respuesta queda en la cola del worker de correo. En entornos de prueba y tutorial el correo saliente solo se escribe en archivos del servidor, así que Maya no recibe nada.';

  @override
  String get tutCustomerReplyHint =>
      'Compruebe que sobre el cuadro de mensaje esté seleccionada la pestaña Respuesta (no Nota interna).';

  @override
  String get tutCustomerMail2Title => 'El cliente responde';

  @override
  String get tutCustomerMail2Body =>
      'Use el botón para reproducir la respuesta de Maya. Es una respuesta a su primer mensaje, así que llega al mismo ticket como mensaje nuevo, con razón social, NIF-IVA y dirección.';

  @override
  String get tutCustomerMail2Action => 'Simular correo del cliente';

  @override
  String get tutCustomerReadDetailsTitle => 'Lea los datos';

  @override
  String get tutCustomerReadDetailsBody =>
      'Vuelva al ticket (ábralo de nuevo si aún no muestra el mensaje) y lea la respuesta de Maya: empresa Brightwheel Logistics BV, NIF-IVA BE0123456749, Voorbeeldlaan 12, 9000 Gante, Bélgica. Pulse Siguiente cuando los tenga.';

  @override
  String get tutCustomerCreateCustomerTitle => 'Cree el cliente';

  @override
  String get tutCustomerCreateCustomerBody =>
      'En las propiedades del ticket pulse Nuevo cliente. Rellene el nombre Brightwheel Logistics BV, un código como TUT-CUST, el NIF-IVA, la dirección, y elija la zona de precios TUT-EXPORT. El ticket se vincula al nuevo cliente al guardar.';

  @override
  String get tutCustomerCreateCustomerHint =>
      'Calle Voorbeeldlaan 12, código postal 9000, ciudad Gante, país BE. El idioma y las condiciones de pago pueden quedar como están.';

  @override
  String get tutCustomerLinkedTitle => 'Vincule al cliente';

  @override
  String get tutCustomerLinkedBody =>
      'El ticket debería vincular al cliente nuevo automáticamente. Si no es así, seleccione Brightwheel Logistics BV en el campo Cliente y guarde los cambios. El tutorial continúa cuando se guarda el vínculo.';

  @override
  String get tutCustomerDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutCustomerDoneBody =>
      'El correo entrante se convierte en tickets, una respuesta pide al cliente lo que falta, y desde el ticket se puede crear un cliente para que todo quede vinculado. Siguiente: el presupuesto.';

  @override
  String get tutQuotationTitle => 'El presupuesto';

  @override
  String get tutQuotationSummary =>
      'Sombrero: comercial. Presupueste 8 cintas transportadoras al cliente nuevo, pida a producción el plazo y envíelo.';

  @override
  String get tutQuotationNeedsTitle => 'Primero el capítulo 10';

  @override
  String get tutQuotationNeedsBody =>
      'Este capítulo necesita al cliente Brightwheel Logistics BV del capítulo 10 y no lo ha encontrado. Termine antes el capítulo 10.';

  @override
  String get tutQuotationOpenQuotationsTitle => 'Presupuestos';

  @override
  String get tutQuotationOpenQuotationsBody =>
      'Abra Presupuestos en el menú. Esta lista contiene cada presupuesto con su número, cliente y estado.';

  @override
  String get tutQuotationCreateTitle => 'Redacte el presupuesto';

  @override
  String get tutQuotationCreateBody =>
      'Pulse Nuevo presupuesto, elija Brightwheel Logistics BV, añada CONV-BELT-1M con cantidad 8 y guarde el borrador. El precio unitario sale de la zona de precios del cliente, TUT-EXPORT: son los 1450 del capítulo 9.';

  @override
  String get tutQuotationCreateHint =>
      'Use la búsqueda de producto en las líneas; escriba CONV-BELT-1M. Si el cliente no está preseleccionado, busque Brightwheel.';

  @override
  String get tutQuotationLeadTitle => '¿Cuánto tardará?';

  @override
  String get tutQuotationLeadBody =>
      'El cliente pidió un plazo de entrega. Siendo honestos: la app aún no calcula plazos automáticamente y un presupuesto no tiene campo de fecha de entrega. Pregunte entonces a producción (póngase ese sombrero, mire la cola de producción y los componentes en stock) y escriba la respuesta en las notas del presupuesto, por ejemplo: entrega unas 3 semanas tras el pedido. Guarde el borrador.';

  @override
  String get tutQuotationLeadHint =>
      'En un pedido puede enviar una pregunta a producción como ticket (se ve en el capítulo 12); los presupuestos aún no tienen ese botón.';

  @override
  String get tutQuotationSendTitle => 'Envíe el presupuesto';

  @override
  String get tutQuotationSendBody =>
      'Pulse Marcar como enviado. Desde ahora el presupuesto queda congelado: solo puede aceptarse, rechazarse o revisarse. (Este botón no envía correo; usted envía el PDF o responde en el ticket.)';

  @override
  String get tutQuotationPdfTitle => 'El PDF';

  @override
  String get tutQuotationPdfBody =>
      'El botón PDF muestra el presupuesto como lo vería el cliente. Se genera en el servidor con una herramienta de composición; sin ella verá un mensaje de error que no afecta a nada más. Mírelo si quiere y pulse Siguiente.';

  @override
  String get tutQuotationPdfHint =>
      'No se rompe nada si el PDF falla: el presupuesto ya está enviado.';

  @override
  String get tutQuotationDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutQuotationDoneBody =>
      'Un presupuesto toma el precio de la zona del cliente, lleva notas y se congela al enviarse. Los plazos siguen siendo su criterio, junto con producción. Siguiente: el cliente quiere un cambio.';

  @override
  String get tutChangeTitle => 'Cambio, pedido, producción';

  @override
  String get tutChangeSummary =>
      'Sombreros: ventas y producción. Revise el presupuesto, conviértalo en pedido, fabrique los cintas transportadoras y algunos más para stock.';

  @override
  String get tutChangeNeedsTitle => 'Primero el capítulo 11';

  @override
  String get tutChangeNeedsBody =>
      'Este capítulo necesita el presupuesto enviado del capítulo 11 y no lo ha encontrado. Termine antes el capítulo 11.';

  @override
  String get tutChangeMail3Title => 'El cliente responde otra vez';

  @override
  String get tutChangeMail3Body =>
      'Maya está contenta con el presupuesto pero quiere 10 cintas transportadoras en lugar de 8. Use el botón para reproducir su correo; llega al mismo ticket.';

  @override
  String get tutChangeMail3Action => 'Simular correo del cliente';

  @override
  String get tutChangeOpenQuoteTitle => 'Abra el presupuesto enviado';

  @override
  String get tutChangeOpenQuoteBody =>
      'Un presupuesto enviado está congelado, así que un cambio significa una nueva revisión. Abra el presupuesto del capítulo 11.';

  @override
  String get tutChangeReviseTitle => 'Cree una revisión';

  @override
  String get tutChangeReviseBody =>
      'Pulse Nueva revisión y elija Mantener precios acordados. La revisión anterior queda sustituida y se abre un nuevo borrador con el mismo número.';

  @override
  String get tutChangeReviseHint =>
      'Actualizar a precios actuales recalcularía con la lista de hoy; aquí el cliente conserva el precio acordado.';

  @override
  String get tutChangeEditTitle => 'Cambie la cantidad';

  @override
  String get tutChangeEditBody =>
      'Ponga la cantidad de CONV-BELT-1M en 10 y guarde el borrador.';

  @override
  String get tutChangeEditHint =>
      'Las notas de la primera revisión se copiaron; ajústelas si cambia el plazo.';

  @override
  String get tutChangeSendTitle => 'Envíe la revisión';

  @override
  String get tutChangeSendBody =>
      'Marque la nueva revisión como enviada, como antes.';

  @override
  String get tutChangeAcceptTitle => 'El cliente acepta';

  @override
  String get tutChangeAcceptBody =>
      'Maya está de acuerdo con la nueva revisión: pulse Aceptado para registrarlo.';

  @override
  String get tutChangeConvertTitle => 'Conviértalo en pedido de venta';

  @override
  String get tutChangeConvertBody =>
      'Pulse Convertir en pedido. Se crea un pedido de venta en borrador a partir de la revisión aceptada y se abre.';

  @override
  String get tutChangeConvertHint =>
      'El diálogo pide la referencia propia del cliente; escriba por ejemplo TUT-PO-1 o déjela vacía.';

  @override
  String get tutChangeOpenOrderTitle => 'El pedido de venta';

  @override
  String get tutChangeOpenOrderBody =>
      'Si el pedido no se abrió solo, ábralo desde Pedidos. Tiene los 10 cintas transportadoras, el precio y la referencia del cliente. Los pedidos pasan de borrador a enviado y a confirmado.';

  @override
  String get tutChangeSendOrderTitle => 'Envíe la confirmación del pedido';

  @override
  String get tutChangeSendOrderBody =>
      'Pulse Enviar confirmación de pedido. El pedido pasa a enviado: el cliente ya puede confirmarlo.';

  @override
  String get tutChangeSendOrderHint =>
      'Generar el documento de confirmación requiere la herramienta de composición del servidor; si falta, el servidor rechaza este paso y hace falta un servidor que la tenga para continuar.';

  @override
  String get tutChangeConfirmTitle => 'Confirme en nombre del cliente';

  @override
  String get tutChangeConfirmBody =>
      'Maya ya dijo que sí por correo: pulse Confirmar en nombre del cliente y añada una nota como confirmado por correo. El pedido queda confirmado y puede ir a producción.';

  @override
  String get tutChangeReleaseTitle => 'Por liberar';

  @override
  String get tutChangeReleaseBody =>
      'Póngase el sombrero de producción. Abra Producción > Por liberar: la línea de pedido confirmada con 10 cintas transportadoras espera. Pulse Liberar a producción para crear la orden de producción de esa línea.';

  @override
  String get tutChangeStartTitle => 'Inicie la producción';

  @override
  String get tutChangeStartBody =>
      'Pulse Iniciar en la nueva orden de producción.';

  @override
  String get tutChangeWarehouseTitle => 'Un lugar para las cintas';

  @override
  String get tutChangeWarehouseBody =>
      'Los cintas transportadoras terminados necesitan una ubicación donde ir, y todavía no hay ningún almacén (el capítulo 6 lo crea). Abra Stock, pulse Almacenes y cree el almacén MAIN con el nombre Almacén principal; después vuelva a la orden de producción. Si se rechaza al guardar porque el código MAIN ya existe, lo tiene un almacén inactivo: vuelva a activarlo (y su ubicación) en Stock > Almacenes, o cámbiele el código con su botón de editar, y pulse después Siguiente.';

  @override
  String get tutChangeWarehouseHint =>
      'La ubicación MAIN se crea junto con el almacén. Si ya existe un almacén con una ubicación, este paso se omite.';

  @override
  String get tutChangeCompleteTitle => 'Complete la producción';

  @override
  String get tutChangeCompleteBody =>
      'Pulse Completar, elija la ubicación MAIN del almacén en Almacenar en y confirme los 10 cintas transportadoras. Se consumen los componentes y los cintas transportadoras van al pedido.';

  @override
  String get tutChangeReadyTitle => 'Listo para enviar';

  @override
  String get tutChangeReadyBody =>
      'Abra el pedido de nuevo: con todas sus líneas producidas está listo para enviar. La entrega y la factura al cliente siguen en el capítulo 15. Pulse Siguiente.';

  @override
  String get tutChangeStockTitle => 'Algunos más para stock';

  @override
  String get tutChangeStockBody =>
      'La producción suele adelantarse a los pedidos. Abra Producción, pulse Fabricar para stock y libere 4 cintas transportadoras más de CONV-BELT-1M. Sin pedido, simplemente entran en stock al completarse.';

  @override
  String get tutChangeStockHint =>
      'Puede iniciar y completar esa orden como en el capítulo 8, o dejarla liberada.';

  @override
  String get tutChangeDoneTitle => 'Bien hecho: toda la historia';

  @override
  String get tutChangeDoneBody =>
      'Ha pasado de proveedores a compras, facturas, producción, precios, un ticket, un cliente nuevo, un presupuesto revisado, un pedido y la producción para el pedido y para stock. Y ahora: el capítulo 15 entrega y factura este pedido; reparaciones, servicio de campo e informes tienen cada uno su entrada de menú. Cualquier capítulo se puede repetir desde el mapa de capítulos; los pasos ya hechos se omiten.';

  @override
  String get tutHelpdeskTitle => 'Trabajar un ticket';

  @override
  String get tutHelpdeskSummary =>
      'Sombrero: agente del helpdesk. En el ticket del capítulo 10: una nota interna, una etiqueta, el tiempo dedicado y una escalada.';

  @override
  String get tutHelpdeskNeedsTitle => 'Primero el capítulo 10';

  @override
  String get tutHelpdeskNeedsBody =>
      'Este capítulo trabaja con el ticket que creó el correo de Maya en el capítulo 10 y no lo encontró. Termine primero el capítulo 10.';

  @override
  String get tutHelpdeskNoteTitle => 'Dejar una nota interna';

  @override
  String get tutHelpdeskNoteBody =>
      'Abra el ticket, cambie a Nota interna y escriba lo que un compañero necesita saber, por ejemplo que el cliente quiere un presupuesto para 8 cintas transportadoras. Pulse Añadir nota. El cliente nunca ve una nota.';

  @override
  String get tutHelpdeskNoteHint =>
      'Elija Nota interna sobre el cuadro de mensaje; con Respuesta el texto iría al cliente.';

  @override
  String get tutHelpdeskTagTitle => 'Añadir una etiqueta';

  @override
  String get tutHelpdeskTagBody =>
      'Las etiquetas agrupan tickets para listas e informes. Añada la etiqueta «presupuesto» a este ticket en el panel de detalles.';

  @override
  String get tutHelpdeskTimeTitle => 'Registrar el tiempo dedicado';

  @override
  String get tutHelpdeskTimeBody =>
      'Añada una entrada de tiempo de 15 minutos con una nota breve. Márquela como facturable si se cobrara al cliente.';

  @override
  String get tutHelpdeskEscalateTitle => 'Escalar el ticket';

  @override
  String get tutHelpdeskEscalateBody =>
      'Algunos tickets necesitan más atención de la que puede dar. Escale este: indique un motivo, elija una persona o un equipo y, si quiere, suba la prioridad un nivel. Se les avisa de inmediato.';

  @override
  String get tutHelpdeskEscalateHint =>
      'En los detalles del ticket, desplázate hasta Acciones y elige Escalar. En una pantalla estrecha, abre primero los detalles del ticket. El motivo es obligatorio.';

  @override
  String get tutHelpdeskTourTitle => 'Respuestas preparadas';

  @override
  String get tutHelpdeskTourBody =>
      'Aquí guarda el equipo las respuestas preparadas: respuestas reutilizables por equipo e idioma que el ticket sugiere mientras escribe. Los informes, las reglas de automatización y los ajustes (horario laboral, SLA, buzones) están al lado. Mire a su alrededor y pulse Siguiente.';

  @override
  String get tutHelpdeskDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutHelpdeskDoneBody =>
      'Las notas internas se quedan dentro, las etiquetas y los tiempos hacen visible el trabajo en listas e informes, y una escalada pone el ticket ante la persona adecuada.';

  @override
  String get tutInvoicesOpenSecondTitle => 'Abra la factura sospechosa';

  @override
  String get tutInvoicesOpenSecondBody =>
      'Abra la factura TUT-INV-002, la que acaba de registrar, desde la lista de Finanzas.';

  @override
  String get adminIdentityProviders => 'Proveedores de identidad';

  @override
  String get idpIntro =>
      'Los proveedores de identidad deciden quién puede iniciar sesión en TradoCraft. Las personas se siguen creando en el ERP; el proveedor solo demuestra quién es cada una.';

  @override
  String idpPrimaryCompany(String name) {
    return 'Empresa principal: $name';
  }

  @override
  String get idpPrimaryNote =>
      'Solo los administradores de la empresa principal de la instalación pueden cambiar estos ajustes.';

  @override
  String get idpReadOnlyNotice =>
      'No eres administrador de la empresa principal de la instalación, así que estos ajustes no están disponibles para ti. Pídeselo a un administrador de esa empresa.';

  @override
  String get idpAdd => 'Añadir proveedor';

  @override
  String get idpNone => 'Aún no hay proveedores de identidad configurados.';

  @override
  String get idpEnabled => 'Activado';

  @override
  String get idpDisabled => 'Desactivado';

  @override
  String get idpSourceEnv => 'Entorno del servidor';

  @override
  String get idpSourceDatabase => 'Guardado en la app';

  @override
  String get idpEnvExplain =>
      'Definido por OIDC_ISSUER / OIDC_AUDIENCE del servidor. No se puede cambiar aquí; sigue disponible como solución de emergencia.';

  @override
  String idpRuleVerified(String claim) {
    return 'Vincula por correo cuando la declaración $claim es verdadera';
  }

  @override
  String get idpRuleTrust =>
      'Vincula por correo y confía en la dirección del proveedor';

  @override
  String get idpRuleSubject =>
      'Solo sujetos existentes: sin vincular por correo';

  @override
  String idpRuleDomains(String domains) {
    return 'solo para $domains';
  }

  @override
  String get idpAddTitle => 'Añadir proveedor de identidad';

  @override
  String get idpEditTitle => 'Editar proveedor de identidad';

  @override
  String get idpPreset => 'Empezar desde';

  @override
  String get idpPresetEntra => 'Microsoft Entra ID';

  @override
  String get idpPresetGoogle => 'Google';

  @override
  String get idpPresetGeneric => 'OpenID Connect genérico';

  @override
  String get idpTenantId => 'Id del inquilino (directorio)';

  @override
  String get idpAudienceEntraHint =>
      'El id de aplicación (cliente) de tu registro de app de Entra';

  @override
  String get idpFieldName => 'Nombre';

  @override
  String get idpFieldIssuer => 'URL del emisor';

  @override
  String get idpFieldAudience => 'Audiencia';

  @override
  String get idpFieldClientId => 'Id de cliente (cliente público, sin secreto)';

  @override
  String get idpFieldScopes => 'Scopes';

  @override
  String get idpFieldTokenUse =>
      'Token que se envía (aún no se usa para iniciar sesión)';

  @override
  String get idpTokenUseIdTitle => 'Token de ID';

  @override
  String get idpTokenUseIdBody =>
      'Predeterminado. Funciona con Keycloak y la mayoría de los proveedores OpenID Connect: la audiencia es el id de cliente.';

  @override
  String get idpTokenUseAccessTitle => 'Token de acceso';

  @override
  String get idpTokenUseAccessBody =>
      'Para Microsoft Entra ID: el token de acceso de la propia API (scope api://<client-id>/access_as_user).';

  @override
  String get idpFieldEmailClaim => 'Declaración del correo';

  @override
  String get idpFieldVerifiedClaim => 'Declaración de verificación';

  @override
  String get idpFieldDomains => 'Dominios de correo permitidos';

  @override
  String get idpDomainsHint =>
      'Escribe un dominio y pulsa Intro, por ejemplo example.com';

  @override
  String get idpAdvanced => 'Avanzado';

  @override
  String get idpAlgorithms => 'Algoritmos de firma aceptados';

  @override
  String get idpEmailRuleTitle =>
      '¿Cómo puede usarse una dirección de correo para vincular a una persona?';

  @override
  String get idpRuleVerifiedTitle =>
      'Exigir una declaración verificada (recomendado)';

  @override
  String get idpRuleVerifiedBody =>
      'El primer inicio de sesión solo se vincula al usuario del ERP con el mismo correo si el token incluye una declaración, como email_verified, que indique que el proveedor comprobó esa dirección. Riesgo: si el proveedor no comprueba realmente las direcciones, la declaración no vale nada y un extraño podría apropiarse de un usuario.';

  @override
  String get idpRuleTrustTitle =>
      'Confiar en la dirección de correo del proveedor';

  @override
  String get idpRuleTrustBody =>
      'La dirección del token se acepta sin declaración de verificación. Úsalo solo en un directorio donde tu empresa controle todas las direcciones, como un único inquilino de Entra, y añade dominios permitidos. Riesgo: si las personas pueden fijar su propia dirección en el proveedor, pueden entrar como cualquier usuario.';

  @override
  String get idpRuleSubjectTitle => 'Solo sujetos existentes';

  @override
  String get idpRuleSubjectBody =>
      'Nadie se vincula por correo. Un administrador vincula cada usuario con una identidad del proveedor (Usuarios, Vincular identidad). Lo más seguro, pero más trabajo.';

  @override
  String get idpEntraAdvice =>
      'Entra ID: o bien confiar en el correo del proveedor y listar tus dominios permitidos (un inquilino solo contiene a tu gente), o bien exigir la declaración xms_edov, que Entra solo envía si la añades como declaración opcional en el registro de la app.';

  @override
  String get idpErrName => 'El nombre es obligatorio.';

  @override
  String get idpErrIssuer => 'El emisor debe ser una URL https://.';

  @override
  String get idpErrAudience => 'La audiencia es obligatoria.';

  @override
  String idpErrDomain(String domain) {
    return '$domain no parece un dominio.';
  }

  @override
  String get idpErrAlgorithms => 'Selecciona al menos un algoritmo.';

  @override
  String idpSaveRefused(String reason) {
    return 'El servidor rechazó estos ajustes: $reason';
  }

  @override
  String get idpSaved => 'Proveedor de identidad guardado';

  @override
  String get idpDeleted => 'Proveedor de identidad eliminado';

  @override
  String idpDeleteConfirm(String name) {
    return '¿Eliminar el proveedor de identidad $name? Quienes inician sesión con él ya no podrán hacerlo.';
  }

  @override
  String get idpLockoutTitle => 'Esto puede dejar a personas fuera';

  @override
  String get idpLockoutLast =>
      'Este es el último proveedor de identidad activado y el servidor no tiene alternativa OIDC_ISSUER. Si continúas, nadie podrá iniciar sesión hasta que se arregle la configuración del servidor.';

  @override
  String get idpLockoutOwn =>
      'Has iniciado sesión con este proveedor. Si continúas, se cerrará tu sesión y no podrás volver a entrar salvo que otro proveedor te acepte.';

  @override
  String get idpLockoutContinue => 'Continuar de todos modos';

  @override
  String get idpTest => 'Probar';

  @override
  String get idpTestSampleToken => 'Token de ejemplo (opcional)';

  @override
  String get idpTestSampleHint =>
      'Pega un token de acceso de una persona de este proveedor para ver cómo se trataría.';

  @override
  String get idpTestNothing =>
      'La prueba solo lee el proveedor y comprueba el token. No se vincula ni se guarda nada.';

  @override
  String idpTestFailed(String error) {
    return 'No se pudo leer el proveedor: $error';
  }

  @override
  String get idpTestDiscovery => 'Documento de descubrimiento accesible';

  @override
  String get idpTestIssuerMatch =>
      'El emisor coincide con el documento de descubrimiento';

  @override
  String idpTestKeys(int count, String algorithms) {
    return '$count claves de firma, algoritmos: $algorithms';
  }

  @override
  String idpTestClaims(String claims) {
    return 'Declaraciones que el proveedor dice admitir: $claims';
  }

  @override
  String get idpTestToken => 'Token de ejemplo';

  @override
  String get idpTestSignature => 'Firma';

  @override
  String get idpTestAudience => 'Audiencia';

  @override
  String get idpTestExpiry => 'No caducado';

  @override
  String get idpTestOk => 'OK';

  @override
  String get idpTestNotOk => 'Fallo';

  @override
  String idpTestEmail(String email) {
    return 'Correo encontrado: $email';
  }

  @override
  String get idpTestNoEmail =>
      'No se encontró ninguna dirección de correo en el token';

  @override
  String get idpTestVerified =>
      'El proveedor marca la dirección como verificada';

  @override
  String get idpTestNotVerified =>
      'La dirección no está marcada como verificada';

  @override
  String idpBindWould(String email) {
    return 'Iniciaría sesión como $email';
  }

  @override
  String idpBindExisting(String email) {
    return 'Ya vinculado a $email';
  }

  @override
  String idpBindRefused(String reason) {
    return 'Sería rechazado: $reason';
  }

  @override
  String get idpLinkIdentity => 'Vincular identidad';

  @override
  String idpLinkTitle(String name) {
    return 'Vincular la identidad de $name';
  }

  @override
  String get idpLinkExplain =>
      'Solo necesario para proveedores con la regla «Solo sujetos existentes». Elige el proveedor e introduce el sujeto (la declaración sub) de esta persona allí. Déjalo vacío para quitar el vínculo.';

  @override
  String get idpLinkProvider => 'Proveedor';

  @override
  String get idpLinkSubject => 'Sujeto (sub)';

  @override
  String get idpLinkNoProviders =>
      'Aún no hay proveedores de identidad guardados en la app.';

  @override
  String get idpLinkSaved => 'Vínculo de identidad guardado';

  @override
  String get idpLinkCleared => 'Vínculo de identidad eliminado';

  @override
  String tutActionFailed(String reason) {
    return 'No se pudo enviar el correo simulado: $reason. Inténtelo de nuevo.';
  }

  @override
  String get tutActionForbidden =>
      'No tiene permiso para importar correo al helpdesk (hace falta el permiso de escritura del helpdesk). Pídalo a un administrador o inicie sesión como tal e inténtelo de nuevo.';

  @override
  String workerDownBanner(String since) {
    return 'El procesamiento en segundo plano no funciona desde $since: no se envían ni reciben correos y no se escalan los incumplimientos de SLA.';
  }

  @override
  String get workerNeverSeenBanner =>
      'Todavía no ha funcionado ningún procesamiento en segundo plano: no se envían ni reciben correos y no se escalan los incumplimientos de SLA.';

  @override
  String get workerBannerSemantics => 'Procesamiento en segundo plano';

  @override
  String get vatLookup => 'Buscar en VIES';

  @override
  String get vatValid =>
      'El formato y los dígitos de control son correctos. Eso no demuestra que el número esté registrado.';

  @override
  String get vatFormatOk =>
      'El formato es correcto. Los dígitos de control de este país no se verifican aquí.';

  @override
  String get vatBadFormat =>
      'Esto no tiene la forma de un NIF-IVA de este país.';

  @override
  String get vatBadChecksum =>
      'Los dígitos de control no coinciden: revise si hay un error de escritura.';

  @override
  String get vatNotChecked =>
      'No es un NIF-IVA de la UE, por lo que no se comprueba.';

  @override
  String vatDuplicates(String records) {
    return 'También lo usa: $records';
  }

  @override
  String vatInactive(String record) {
    return '$record (inactivo)';
  }

  @override
  String get viesValid => 'Registrado y activo en VIES.';

  @override
  String get viesInvalid => 'VIES no conoce este número.';

  @override
  String viesUnavailable(String reason) {
    return 'VIES no pudo responder ($reason). Introduzca los datos a mano.';
  }

  @override
  String get viesDisabled =>
      'La consulta VIES está desactivada en este servidor.';

  @override
  String get viesFilled => 'Campos vacíos rellenados desde VIES.';

  @override
  String get viesNoDetails =>
      'El Estado miembro no divulga nombre ni dirección.';

  @override
  String get adminAuditTrail => 'Registro de auditoría';

  @override
  String get auditRecordType => 'Tipo de registro';

  @override
  String get auditAllRecords => 'Todos';

  @override
  String get auditAction => 'Acción';

  @override
  String get auditFrom => 'Desde';

  @override
  String get auditTo => 'Hasta';

  @override
  String get auditClearDates => 'Quitar las fechas';

  @override
  String get auditSystem => 'Sistema';

  @override
  String get auditNoEvents => 'No se encontraron eventos.';

  @override
  String get auditLoadMore => 'Cargar eventos anteriores';

  @override
  String get auditHistory => 'Historial';

  @override
  String auditHistoryTitle(String name) {
    return 'Historial de $name';
  }

  @override
  String get auditNoDetails => 'No se registraron detalles.';

  @override
  String get mailboxes => 'Buzones';

  @override
  String get newMailbox => 'Nuevo buzón';

  @override
  String get mailboxesEmpty =>
      'Todavía no hay buzones. El correo se recibe y se envía con la configuración del proceso en segundo plano.';

  @override
  String get mailboxRefresh => 'Actualizar el estado';

  @override
  String get mailboxAddress => 'Dirección de correo';

  @override
  String get mailboxKind => 'Conexión';

  @override
  String get mailboxKindGraph => 'Microsoft 365 (Exchange Online)';

  @override
  String get mailboxKindImap => 'IMAP y SMTP';

  @override
  String get mailboxTenantId => 'ID del inquilino (tenant)';

  @override
  String get mailboxClientId => 'ID de aplicación (cliente)';

  @override
  String get mailboxUsername => 'Nombre de usuario';

  @override
  String get mailboxImapHost => 'Servidor IMAP';

  @override
  String get mailboxImapPort => 'Puerto IMAP';

  @override
  String get mailboxImapFolder => 'Carpeta';

  @override
  String get mailboxImapTls => 'Conexión IMAP cifrada (TLS)';

  @override
  String get mailboxSmtpHost => 'Servidor SMTP';

  @override
  String get mailboxSmtpPort => 'Puerto SMTP';

  @override
  String get mailboxSmtpSecurity => 'Cifrado SMTP';

  @override
  String get mailboxSmtpNone => 'Ninguno';

  @override
  String get mailboxSecretRef => 'Nombre del secreto';

  @override
  String mailboxSecretHelp(String variable) {
    return 'La contraseña o el secreto de cliente no se guarda aquí. Defínalo en el servidor en la variable $variable del proceso en segundo plano.';
  }

  @override
  String get mailboxTeam => 'Equipo para tickets nuevos';

  @override
  String get mailboxTeamDefault => 'El equipo predeterminado';

  @override
  String get mailboxInbound => 'Recibir el correo entrante';

  @override
  String get mailboxDefault =>
      'Buzón predeterminado: para el correo del sistema y los tickets sin buzón';

  @override
  String get mailboxDefaultBadge => 'predeterminado';

  @override
  String get mailboxSendOnly => 'Solo envía';

  @override
  String get mailboxNeverPolled => 'Todavía no se ha recibido correo';

  @override
  String mailboxLastOk(String when) {
    return 'Correo recibido por última vez el $when';
  }

  @override
  String mailboxError(String error) {
    return 'Problema al recibir el correo: $error';
  }

  @override
  String mailboxDeleteConfirm(String name) {
    return '¿Eliminar el buzón $name? Sus tickets se conservan. Las respuestas salen entonces por el buzón predeterminado.';
  }

  @override
  String get productionWorkCentres => 'Puestos de trabajo';

  @override
  String get productionWorkCentreAdd => 'Añadir puesto de trabajo';

  @override
  String get productionWorkCentreEdit => 'Editar puesto de trabajo';

  @override
  String get productionWorkCentreCapacity =>
      'Capacidad (unidades trabajando a la vez)';

  @override
  String get productionWorkCentreCost => 'Coste por hora';

  @override
  String productionWorkCentreOpenOps(String count) {
    return '$count operaciones abiertas';
  }

  @override
  String get productionWorkCentreEmpty =>
      'Aún no hay puestos de trabajo. Añada las máquinas y bancos en los que se ejecutan sus operaciones.';

  @override
  String get productionWorkingHours => 'Horario de trabajo';

  @override
  String get productionHoursDefault =>
      'Sin horario propio: de lunes a viernes 08:00–12:00 y 13:00–17:00.';

  @override
  String get productionHoursAddBlock => 'Añadir tramo';

  @override
  String get productionClosures => 'Cierres';

  @override
  String get productionClosureAdd => 'Añadir cierre';

  @override
  String get productionClosureWholePlant => 'Toda la planta';

  @override
  String get productionClosureKind => 'Tipo';

  @override
  String get productionClosureMaintenance => 'Mantenimiento';

  @override
  String get productionClosureHoliday => 'Festivo';

  @override
  String get productionClosureOther => 'Otro';

  @override
  String get productionClosureEmpty => 'Sin cierres.';

  @override
  String get productionCapacity => 'Capacidad';

  @override
  String get productionCapacityLegend =>
      'Carga de las operaciones abiertas frente a lo que cada puesto puede trabajar. Rojo: sobrecargado.';

  @override
  String get productionCapacityOverloaded => 'Sobrecargado';

  @override
  String get productionCapacityEmpty =>
      'No hay puestos de trabajo que mostrar.';

  @override
  String get mrpTitle => 'Propuestas de planificación';

  @override
  String get mrpRun => 'Ejecutar la planificación';

  @override
  String mrpRunDone(String count) {
    return 'Planificación terminada: $count propuestas.';
  }

  @override
  String mrpHorizon(String days) {
    return '$days días';
  }

  @override
  String get mrpEmpty => 'Nada que comprar ni fabricar.';

  @override
  String get mrpKindPurchase => 'Comprar';

  @override
  String get mrpKindProduction => 'Fabricar';

  @override
  String get mrpReasonDemand => 'Necesario';

  @override
  String get mrpReasonSafety => 'Stock de seguridad';

  @override
  String mrpOrderBy(String date) {
    return 'Pedir antes del $date';
  }

  @override
  String mrpNeededOn(String date) {
    return 'Necesario el $date';
  }

  @override
  String get mrpLate => 'Con retraso';

  @override
  String get mrpConvert => 'Crear el pedido';

  @override
  String get mrpReschedule => 'Reprogramar';

  @override
  String get mrpDismiss => 'Descartar';

  @override
  String mrpConverted(String number) {
    return 'Pedido $number creado.';
  }

  @override
  String mrpRescheduled(String number) {
    return 'Pedido $number reprogramado.';
  }

  @override
  String get mrpDismissed => 'Propuesta descartada.';

  @override
  String get mrpChooseSupplier => 'Elija un proveedor';

  @override
  String get mrpNoSupplier => 'Este producto no tiene un proveedor preferido.';

  @override
  String get mrpStatusOpen => 'Abiertas';

  @override
  String get mrpStatusConverted => 'Convertidas';

  @override
  String get mrpStatusDismissed => 'Descartadas';

  @override
  String get mrpStatusAll => 'Todas';

  @override
  String get mrpStatusSuperseded => 'Reemplazada';

  @override
  String get mrpLoadMore => 'Mostrar más';

  @override
  String mrpPegSales(String number) {
    return 'Pedido $number';
  }

  @override
  String mrpPegProduction(String number) {
    return 'Orden de producción $number';
  }

  @override
  String mrpPegPlanned(String number) {
    return 'Para fabricar $number';
  }

  @override
  String mrpPegPurchase(String number) {
    return 'Pedido de compra $number';
  }

  @override
  String get productSafetyStock => 'Stock de seguridad';

  @override
  String get productOrderMultiple => 'Múltiplo de pedido';

  @override
  String mrpLastRun(String number) {
    return 'Última ejecución: $number';
  }

  @override
  String get mrpForecasts => 'Previsiones de venta';

  @override
  String get mrpForecastsHelp =>
      'Cuánto espera vender de un producto en un período. Se descuentan los pedidos confirmados para ese período; la planificación cuenta con el resto, necesario el primer día del período. Los componentes siguen solos.';

  @override
  String get mrpForecastNew => 'Nueva previsión';

  @override
  String get mrpForecastEmpty => 'Aún no hay previsiones.';

  @override
  String get mrpForecastPast => 'También los períodos pasados';

  @override
  String get mrpForecastMonths => 'Por mes';

  @override
  String get mrpForecastWeeks => 'Por semana';

  @override
  String get mrpForecastFirst => 'Primer período';

  @override
  String get mrpForecastCount => 'Número de períodos';

  @override
  String get mrpForecastQuantity => 'Previsto por período';

  @override
  String mrpForecastSold(String quantity) {
    return 'Pedido: $quantity';
  }

  @override
  String mrpForecastRemaining(String quantity) {
    return 'Aún previsto: $quantity';
  }

  @override
  String mrpForecastInvalid(int max) {
    return 'Elija un producto, una cantidad superior a 0 y de 1 a $max períodos.';
  }

  @override
  String get mrpForecastInvalidQuantity =>
      'Introduzca una cantidad superior a 0.';

  @override
  String mrpPegForecast(String period) {
    return 'Previsión $period';
  }

  @override
  String get mrpAutomatic => 'Planificación automática';

  @override
  String get mrpAutomaticHelp =>
      'La planificación se ejecuta entonces por sí sola a estas horas. Se sustituyen las propuestas abiertas de los productos en los que algo ha cambiado; la primera ejecución del día las sustituye todas. No se pide nada.';

  @override
  String get mrpAutomaticActive => 'Planificar automáticamente';

  @override
  String get mrpAutomaticDays => 'Días';

  @override
  String mrpAutomaticTimes(String zone) {
    return 'Horas ($zone)';
  }

  @override
  String get mrpAutomaticAddTime => 'Añadir una hora';

  @override
  String get mrpAutomaticAhead => 'Con cuánta antelación';

  @override
  String get mrpAutomaticInvalid => 'Elija al menos un día y una hora.';

  @override
  String mrpAutomaticNext(String when) {
    return 'Próxima ejecución automática: $when';
  }

  @override
  String mrpAutomaticFailed(String when, String error) {
    return 'La ejecución automática del $when ha fallado: $error';
  }

  @override
  String mrpLastRunAutomatic(String number, String when) {
    return 'Última ejecución: $number (automática, $when)';
  }

  @override
  String get mrpNoRun => 'La planificación aún no se ha ejecutado.';

  @override
  String get productionBoardTitle => 'Planificación de centros de trabajo';

  @override
  String get productionBoardLate => 'Operaciones atrasadas';

  @override
  String get productionBoardNoLate => 'Nada está atrasado.';

  @override
  String productionBoardUtilisation(String percent) {
    return '$percent% de carga';
  }

  @override
  String get productionBoardMoved => 'Operación movida.';

  @override
  String get productionBoardConfirmTitle => '¿Mover a pesar de los conflictos?';

  @override
  String get productionBoardConfirmBody => 'Este movimiento tiene errores:';

  @override
  String get productionBoardMoveAnyway => 'Mover de todos modos';

  @override
  String get productionBoardRefusedTitle => 'Esta operación no se puede mover';

  @override
  String get productionSlotFind => 'Buscar un hueco libre';

  @override
  String productionSlotNotBefore(String day) {
    return 'No antes del $day';
  }

  @override
  String get productionSlotHelp =>
      'Los primeros días libres en los centros de trabajo de la misma división, alrededor del trabajo planificado allí.';

  @override
  String get productionSlotMove => 'Mover aquí';

  @override
  String get productionSlotCurrent => 'Planificada aquí ahora';

  @override
  String get productionSlotNone =>
      'No se ha encontrado ningún hueco en estos centros de trabajo en dos años.';

  @override
  String get productionQueue => 'Orden del trabajo';

  @override
  String get productionQueueHelp =>
      'Arrastre el trabajo que empieza este día al orden en que debe hacerse.';

  @override
  String get productionQueueEmpty =>
      'Aquí no hay nada planificado esta semana.';

  @override
  String productionQueueSince(String day) {
    return 'desde el $day';
  }

  @override
  String get productionConflictInactiveWorkCentre =>
      'El centro de trabajo no está activo.';

  @override
  String get productionConflictOperationStarted =>
      'La operación ha comenzado y no se puede mover.';

  @override
  String productionConflictOnClosure(String day) {
    return 'El centro de trabajo no trabaja el $day.';
  }

  @override
  String productionConflictOverload(String day) {
    return 'El $day quedaría sobrecargado.';
  }

  @override
  String productionConflictBeforePredecessor(String day) {
    return 'Empezaría antes de que termine la operación anterior ($day).';
  }

  @override
  String productionConflictAfterSuccessor(String day) {
    return 'Terminaría después de que empiece la operación siguiente ($day).';
  }

  @override
  String productionConflictLaterThanReady(String day) {
    return 'Terminaría después de la fecha de finalización prevista ($day).';
  }

  @override
  String get productionCapacityEarlier => 'Antes';

  @override
  String get productionCapacityLater => 'Después';

  @override
  String get productionCapacityToday => 'Hoy';

  @override
  String productionWorkCentreUnits(String count) {
    return '$count unidades';
  }

  @override
  String get productionOperations => 'Operaciones';

  @override
  String get productionOperationPending => 'Sin empezar';

  @override
  String get productionOperationDone => 'Hecha';

  @override
  String get productionOperationSkipped => 'Omitida';

  @override
  String get productionOperationStart => 'Iniciar operación';

  @override
  String get productionOperationFinish => 'Terminar operación';

  @override
  String get productionOperationReopen => 'Reabrir operación';

  @override
  String get productionOperationMove => 'Mover operación';

  @override
  String get productionOperationMinutes => 'Minutos trabajados';

  @override
  String get productionOperationPlanned => 'Previsto';

  @override
  String get productionOperationWorked => 'Trabajado';

  @override
  String productionOperationBy(String name) {
    return 'por $name';
  }

  @override
  String get productionScheduleAgain => 'Replanificar';

  @override
  String get productionStartFrom => 'Empezar desde';

  @override
  String productionBehindSchedule(String date) {
    return 'Con retraso: la última operación está prevista para el $date, después de la fecha de finalización prevista.';
  }

  @override
  String get productionBehindScheduleShort => 'Con retraso';

  @override
  String productionUseScheduledEnd(String date) {
    return 'Usar $date como fecha de finalización prevista';
  }

  @override
  String get productionRemark => 'Observación para producción (interna)';

  @override
  String get productionSubOrders => 'Órdenes de subconjuntos';

  @override
  String productionSubassemblyOf(String number) {
    return 'Subconjunto de $number';
  }

  @override
  String get productionCost => 'Coste';

  @override
  String get productionCostPlanned => 'Previsto';

  @override
  String get productionCostActual => 'Real';

  @override
  String get productionCostMaterial => 'Material';

  @override
  String get productionCostLabour => 'Mano de obra';

  @override
  String get productionCostIncomplete =>
      'Faltan algunos costes y se han omitido.';

  @override
  String productionOperationsOpenWarning(String count) {
    return '$count operaciones siguen abiertas. Indique los minutos trabajados para terminarlas; deje el campo vacío para omitir una.';
  }

  @override
  String get productionAutoRelease =>
      'Lanzar también los subconjuntos que el stock no cubre';

  @override
  String get productionRouting => 'Ruta de fabricación';

  @override
  String get productionRoutingNone =>
      'Sin ruta: las órdenes de producción de este producto no tienen operaciones.';

  @override
  String get productionRoutingAddOperation => 'Añadir operación';

  @override
  String get productionRoutingOperation => 'Operación';

  @override
  String get productionRoutingSetup => 'Preparación (min)';

  @override
  String get productionRoutingRun => 'Duración por unidad (min)';

  @override
  String get productionRoutingNoWorkCentres =>
      'Añada primero puestos de trabajo (Producción, puestos de trabajo).';

  @override
  String get productionCostRollup => 'Cálculo de costes';

  @override
  String get productionCostRollupHint =>
      'Material al coste estándar y mano de obra al coste por hora de los puestos de trabajo, en todos los niveles.';

  @override
  String get productionCostPerUnit => 'Coste por unidad';

  @override
  String productionCostGapProduct(String code) {
    return 'Sin coste estándar: $code';
  }

  @override
  String productionCostGapWorkCentre(String code) {
    return 'Sin coste por hora: $code';
  }

  @override
  String get productionCostCalculate => 'Calcular';

  @override
  String get productionOperationMinutesInvalid =>
      'Indique los minutos como número entero.';

  @override
  String get productionRoutingLoadFailed =>
      'No se pudo cargar la ruta, así que no se puede modificar ahora.';

  @override
  String get productionRoutingChangedWhileSaving =>
      'La ruta cambió mientras se guardaba. Guarde de nuevo para incluir los últimos cambios.';

  @override
  String get shortcutBack => 'Atrás';

  @override
  String get shortcutCreate => 'Crear';

  @override
  String get shortcutHome => 'Inicio';

  @override
  String get shortcutDiscard => 'Descartar cambios';

  @override
  String get shortcutSave => 'Guardar';

  @override
  String get shortcutNextPage => 'Cargar más';

  @override
  String get shortcutSearch => 'Buscar';

  @override
  String get shortcutNewTodo => 'Nueva tarea';

  @override
  String get shortcutKbSearch => 'Buscar artículos';

  @override
  String get shortcutKbShare => 'Compartir artículo';

  @override
  String get shortcutPalette => 'Paleta de comandos';

  @override
  String get shortcutHelp => 'Atajos de teclado';

  @override
  String shortcutMenuItem(int n) {
    return 'Elemento de menú $n';
  }

  @override
  String shortcutHint(String keys) {
    return 'Atajo: $keys';
  }

  @override
  String get shortcutConfirm => 'Confirmar';

  @override
  String get shortcutCancel => 'Cancelar o salir';

  @override
  String get shortcutFind => 'Buscar';

  @override
  String get shortcutAddLine => 'Añadir línea';

  @override
  String get shortcutHelpStandard => 'Teclas estándar';

  @override
  String get shortcutHelpNavigation => 'Navegación';

  @override
  String shortcutHelpAltKeys(String modifier) {
    return 'Mantén $modifier para ver una tecla en cada botón; púlsala para usar el botón.';
  }

  @override
  String get shortcutHelpEnter =>
      'Intro pasa al campo siguiente. Arriba y Abajo cambian de fila, Ctrl con una flecha salta al extremo.';

  @override
  String get moduleTodo => 'Tareas';

  @override
  String get todoTitle => 'Tareas';

  @override
  String get todoAdd => 'Añadir tarea';

  @override
  String get todoAddSub => 'Añadir subtarea';

  @override
  String get todoWhat => '¿Qué hay que hacer?';

  @override
  String get todoNotes => 'Notas';

  @override
  String get todoDueDate => 'Fecha límite';

  @override
  String get todoSetDue => 'Fijar fecha límite';

  @override
  String get todoClearDue => 'Quitar fecha límite';

  @override
  String todoDue(String date) {
    return 'Vence $date';
  }

  @override
  String get todoOverdue => 'Vencida';

  @override
  String get todoFilterOpen => 'Abiertas';

  @override
  String get todoFilterDone => 'Hechas';

  @override
  String get todoFilterAll => 'Todas';

  @override
  String get todoEmpty => 'Nada pendiente. Añada su primera tarea.';

  @override
  String get todoEmptyDone => 'No hay tareas hechas.';

  @override
  String get todoComplete => 'Marcar como hecha';

  @override
  String get todoReopen => 'Reabrir';

  @override
  String todoDeleteConfirm(String title) {
    return '¿Eliminar «$title»? Sus subtareas también se eliminan.';
  }

  @override
  String get todoCompleteAllTitle => '¿Completar también las subtareas?';

  @override
  String todoCompleteAllBody(String title) {
    return '«$title» aún tiene subtareas abiertas. Al completarla, también se completan.';
  }

  @override
  String get todoCompleteAll => 'Completar todas';

  @override
  String get todoLinkedItem => 'Elemento vinculado';

  @override
  String todoFromOwner(String name) {
    return 'De $name';
  }

  @override
  String todoSubProgress(int done, int total) {
    return '$done de $total subtareas hechas';
  }

  @override
  String get todoReorder => 'Arrastrar para reordenar';

  @override
  String get changeProduct => 'Cambiar producto';

  @override
  String changeProductOf(String product) {
    return 'Nuevo producto principal para $product';
  }

  @override
  String get changeProductNew => 'Nuevo producto';

  @override
  String changeProductNetNote(String product) {
    return '$product tiene precio neto: se ha borrado el descuento de la línea.';
  }

  @override
  String changeProductOnRequestNote(String product) {
    return '$product tiene precio bajo petición: indique el precio antes de enviar.';
  }

  @override
  String optionsNotApplicable(int count, String product) {
    return '$count opción(es) no se aplican a $product: elimínelas.';
  }

  @override
  String removeNamedLine(String code) {
    return 'Eliminar $code';
  }

  @override
  String optionNotOffered(String product) {
    return 'No se ofrece con $product';
  }

  @override
  String sentWithNotApplicable(int count) {
    return 'Enviado con $count opción(es) que no se aplican a su producto principal.';
  }

  @override
  String get tabCustomer => 'Cliente';

  @override
  String get todoAdded => 'Tarea añadida';

  @override
  String get todoLinkToScreen => 'Vincular a la pantalla actual';

  @override
  String get todoLinkNotAvailable =>
      'Esta pantalla no tiene ningún registro al que vincular.';

  @override
  String get todoOpenLink => 'Abrir el registro vinculado';

  @override
  String get todoRemoveLink => 'Quitar el enlace de mis tareas';

  @override
  String get recordNotFound =>
      'No se encontró este registro. Puede que se haya eliminado o que no tengas acceso a él.';

  @override
  String get todoForObject => 'Tareas de este registro';

  @override
  String todoForObjectCount(int count) {
    return 'Tareas de este registro ($count abiertas)';
  }

  @override
  String get todoForObjectEmpty => 'No hay tareas abiertas para este registro.';

  @override
  String get todoEmailReminders => 'Recordatorios por correo';

  @override
  String get csvExportCsv => 'Exportar como CSV';

  @override
  String get csvExportXlsx => 'Exportar como Excel (XLSX)';

  @override
  String get csvExportOds => 'Exportar como OpenDocument (ODS)';

  @override
  String get adminImport => 'Importación';

  @override
  String get impNew => 'Nueva importación';

  @override
  String get impHistory => 'Historial';

  @override
  String get impStepFile => 'Archivo';

  @override
  String get impStepWhat => 'Qué y dónde';

  @override
  String get impStepColumns => 'Columnas';

  @override
  String get impStepCheck => 'Comprobación';

  @override
  String get impStepApply => 'Importar';

  @override
  String get impFileHelp =>
      'Archivo CSV, Excel (XLSX) u OpenDocument (ODS), de 50 MiB como máximo. El archivo se conserva una semana.';

  @override
  String get impChooseFile => 'Elegir archivo';

  @override
  String get impChooseOther => 'Elegir otro archivo';

  @override
  String get impUploading => 'Subiendo...';

  @override
  String get impFileTooLarge => 'El archivo supera el límite de 50 MiB.';

  @override
  String impFileFormatSize(String format, String size) {
    return 'Formato: $format, tamaño: $size';
  }

  @override
  String get impEntity => '¿Qué desea importar?';

  @override
  String get impNoEntities =>
      'Para importar aquí necesita el permiso de escritura de una entidad, por ejemplo clientes o productos.';

  @override
  String get impSheet => 'Hoja';

  @override
  String get impPreview => 'Vista previa';

  @override
  String impRowCount(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count filas de datos',
      one: '1 fila de datos',
    );
    return '$_temp0';
  }

  @override
  String impFirstRows(int count) {
    return 'Se muestran las primeras $count filas.';
  }

  @override
  String get impNoHeader => 'El archivo no tiene fila de encabezado.';

  @override
  String get impColFile => 'Columna del archivo';

  @override
  String get impColSample => 'Ejemplo';

  @override
  String get impColField => 'Campo';

  @override
  String get impIgnore => 'Ignorar';

  @override
  String get impRequiredNew => 'Obligatorio para registros nuevos';

  @override
  String get impKeyBadge => 'Clave';

  @override
  String impKeyMissing(String field) {
    return 'Campo clave sin columna ni valor fijo: $field. Las filas se emparejan por él: elija una columna del archivo o añada un valor fijo abajo.';
  }

  @override
  String impDuplicateField(String field) {
    return 'El campo $field está elegido para más de una columna.';
  }

  @override
  String impUnmapped(String fields) {
    return 'Campos sin columna: $fields';
  }

  @override
  String impUnmappedRequired(String fields) {
    return 'Necesarios para crear registros nuevos: $fields';
  }

  @override
  String get impAllMapped => 'Cada campo tiene una columna.';

  @override
  String get impFixedValues => 'Valores fijos';

  @override
  String get impFixedHelp =>
      'Un valor fijo rellena un campo en cada fila y se lee como una celda del archivo (una fecha como 2027-01-01).';

  @override
  String get impAddFixed => 'Añadir valor fijo';

  @override
  String get impFixedValue => 'Valor';

  @override
  String impRemoveFixed(String field) {
    return 'Quitar el valor fijo de $field';
  }

  @override
  String impWaitStep(int step) {
    return 'Termine primero el paso $step.';
  }

  @override
  String impWaitKeys(String fields) {
    return 'Falta para la clave: $fields (elija una columna o añada un valor fijo).';
  }

  @override
  String get impWaitCheck => 'Ejecute primero la comprobación del paso 4.';

  @override
  String get impFixedDateHint => 'AAAA-MM-DD, o elija una fecha';

  @override
  String get impFixedDateInvalid =>
      'Introduzca una fecha con el formato AAAA-MM-DD.';

  @override
  String get impPickDate => 'Elegir una fecha';

  @override
  String get impSkipRows => 'Omitir filas';

  @override
  String get impSkipHelp =>
      'Las filas en las que se cumple alguna condición quedan fuera de la comprobación y de la importación.';

  @override
  String get impAddCondition => 'Añadir condición';

  @override
  String get impConditionColumn => 'Columna del archivo';

  @override
  String get impConditionOp => 'Condición';

  @override
  String get impOpEquals => 'es';

  @override
  String get impOpNotEquals => 'no es';

  @override
  String get impOpEmpty => 'está vacía';

  @override
  String get impOpNotEmpty => 'no está vacía';

  @override
  String impRemoveCondition(String column) {
    return 'Quitar la condición sobre $column';
  }

  @override
  String impConditionColumnMissing(String column) {
    return 'El archivo no tiene aquí la columna $column: quite esta condición antes de la comprobación.';
  }

  @override
  String get impDuplicateKeys => 'Claves duplicadas';

  @override
  String get impDuplicateKeysHelp =>
      'Qué hacer cuando varias filas tienen la misma clave.';

  @override
  String get impDupError => 'Notificar como error';

  @override
  String get impDupFirst => 'Usar la primera fila';

  @override
  String get impDupLast => 'Usar la última fila';

  @override
  String get impSkippedRows => 'Filas omitidas';

  @override
  String impNeedOneOf(String fields) {
    return 'Necesario para crear registros: uno de $fields (una columna o un valor fijo)';
  }

  @override
  String get impZonesTruncated =>
      'El archivo tiene más de 500 códigos de zona distintos: solo se compararon los 500 primeros, y la comprobación indica los demás que no existen.';

  @override
  String get impEntityZonePrices => 'Precios por zona';

  @override
  String get impEntityPriceListItems =>
      'Líneas de lista de precios (posiciones y títulos de grupo)';

  @override
  String get impEntityStockOpeningBalances => 'Saldos iniciales de inventario';

  @override
  String get impEntityLotOpeningBalances => 'Saldos iniciales por lote';

  @override
  String get impEntityOpenHelpdeskTickets => 'Tickets de soporte abiertos';

  @override
  String get impEntityOpenQuotations => 'Presupuestos abiertos';

  @override
  String get impEntityOpenSalesOrders => 'Pedidos de venta abiertos';

  @override
  String get impEntitySerialOpeningBalances =>
      'Saldos iniciales por número de serie';

  @override
  String get impEntityExchangeRates => 'Tipos de cambio';

  @override
  String get impExtRefsHint =>
      'Este tipo de registro guarda los identificadores de otro sistema: asigne el identificador antiguo a external_id y dé a external_source un valor fijo que nombre el sistema (por ejemplo legacy). Las importaciones posteriores solo encuentran los registros por estos identificadores si Emparejar filas por está en Identificador externo.';

  @override
  String get impExtSourceMissing =>
      'external_id necesita external_source: asígnele una columna o dele un valor fijo.';

  @override
  String get impMatchOn => 'Emparejar filas por';

  @override
  String get impMatchOnKey => 'Clave';

  @override
  String get impMatchOnExternalId => 'Identificador externo';

  @override
  String get impMatchOnHelp =>
      'Una fila cuyo identificador externo ya se conoce actualiza ese registro, aunque su código en el archivo sea distinto (el registro conserva su propio código). Las demás filas se emparejan por la clave y reciben el identificador.';

  @override
  String get extRefsTitle => 'Referencias externas';

  @override
  String extRefsDelete(String id) {
    return 'Quitar la referencia $id';
  }

  @override
  String extRefsDeleteConfirm(String id, String source) {
    return '¿Quitar la referencia $id ($source)? Las importaciones ya no encontrarán este registro por ella.';
  }

  @override
  String get extRefsDeleted => 'Referencia quitada';

  @override
  String get impQueuedNote =>
      'Esperando al proceso en segundo plano: los archivos de más de 5 MB o 20 000 filas se comprueban e importan allí, los más pequeños de inmediato.';

  @override
  String get impNoWorker =>
      'No hay ningún proceso en segundo plano en marcha, así que esta tarea no empezará hasta que lo haya.';

  @override
  String impZonesMissing(String codes) {
    return 'Zonas de precio del archivo que aún no existen: $codes. Las filas con ellas fallan en la comprobación.';
  }

  @override
  String get impZonesCreate => 'Crear zonas de precio…';

  @override
  String get impZonesNoPermission =>
      'Alguien con permiso para cambiar precios puede crearlas en Administración → Zonas de precio.';

  @override
  String get impZonesDialogTitle => 'Crear zonas de precio';

  @override
  String get impZonesNameColumn => 'Nombres de la columna';

  @override
  String get impZonesNoNameColumn => 'Ninguna: escribir los nombres';

  @override
  String impZonesCreated(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count zonas de precio creadas',
      one: '1 zona de precio creada',
    );
    return '$_temp0';
  }

  @override
  String get impMappingsMenu => 'Asignaciones guardadas';

  @override
  String get impNoMappings =>
      'Todavía no hay asignaciones guardadas para esta entidad.';

  @override
  String get impSaveMapping => 'Guardar asignación';

  @override
  String get impMappingName => 'Nombre de la asignación';

  @override
  String get impOverwriteTitle => '¿Reemplazar la asignación?';

  @override
  String impOverwriteBody(String name) {
    return 'Ya existe una asignación llamada $name. ¿Reemplazarla por la actual?';
  }

  @override
  String get impOverwriteAction => 'Reemplazar';

  @override
  String impMappingSaved(String name) {
    return 'Asignación $name guardada';
  }

  @override
  String impDeleteMapping(String name) {
    return 'Eliminar la asignación $name';
  }

  @override
  String impDeleteMappingConfirm(String name) {
    return '¿Eliminar la asignación guardada $name?';
  }

  @override
  String impMappingDeleted(String name) {
    return 'Asignación $name eliminada';
  }

  @override
  String impProposalSaved(String name) {
    return 'Columnas tomadas de la asignación guardada $name.';
  }

  @override
  String get impProposalByName =>
      'Columnas emparejadas con los campos del mismo nombre. Compruébelas antes de continuar.';

  @override
  String get impRunCheck => 'Comprobar el archivo';

  @override
  String get impChecking => 'Comprobando el archivo...';

  @override
  String get impBackgroundNote =>
      'Los archivos grandes se procesan en segundo plano. Puede salir de esta página: la tarea aparece en el historial.';

  @override
  String get impOutdated =>
      'El archivo, la entidad, la hoja o las columnas han cambiado después de esta comprobación. Vuelva a comprobar.';

  @override
  String get impCheckClean =>
      'No se han encontrado problemas. Todavía no se ha importado nada.';

  @override
  String get impStatusQueued => 'En cola';

  @override
  String get impStatusRunning => 'En curso';

  @override
  String get impStatusDone => 'Terminado';

  @override
  String impStatusDoneErrors(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Terminado con $count errores',
      one: 'Terminado con 1 error',
    );
    return '$_temp0';
  }

  @override
  String get impStatusFailed => 'Fallido';

  @override
  String get impStatusCancelled => 'Cancelado';

  @override
  String get impPhaseReading => 'Leyendo el archivo';

  @override
  String get impPhaseValidating => 'Validando las filas';

  @override
  String get impPhaseWriting => 'Escribiendo los registros';

  @override
  String impProgress(int done, int total) {
    return '$done de $total filas';
  }

  @override
  String get impCancelJob => 'Cancelar la tarea';

  @override
  String get impDownloadErrors => 'Descargar el informe de errores';

  @override
  String impErrorsTotal(int shown, int total) {
    return 'Se muestran los primeros $shown de $total problemas. El informe de errores lista los mismos problemas. En un archivo con muchísimos problemas solo se listan los primeros: corríjalos y vuelva a comprobar.';
  }

  @override
  String get impApplyHint =>
      'La importación es posible tras una comprobación sin problemas.';

  @override
  String get impApplyAction => 'Importar ahora';

  @override
  String impApplyConfirmTitle(String entity) {
    return '¿Importar $entity?';
  }

  @override
  String impApplyConfirmBody(int created, int updated) {
    return 'Se crearán $created y se actualizarán $updated. Esto modifica datos.';
  }

  @override
  String get impImportAnother => 'Importar otro archivo';

  @override
  String get impHistoryEmpty => 'Todavía no hay importaciones.';

  @override
  String get impDryRun => 'Solo comprobación';

  @override
  String get impApplied => 'Importado';

  @override
  String impCountsPlanned(int created, int updated, int unchanged) {
    return '$created por crear, $updated por actualizar, $unchanged sin cambios';
  }

  @override
  String impCountsDone(int created, int updated, int unchanged) {
    return '$created creados, $updated actualizados, $unchanged sin cambios';
  }

  @override
  String impJobBy(String name) {
    return 'Por $name';
  }

  @override
  String get impJobDetails => 'Detalles de la importación';

  @override
  String get impJobMessage => 'Mensaje';

  @override
  String impJobSheet(String sheet) {
    return 'Hoja $sheet';
  }

  @override
  String get impRefresh => 'Actualizar';

  @override
  String get actionSendEmail => 'Enviar correo';

  @override
  String get mailRecipient => 'Destinatario';

  @override
  String get mailRecipientCustomer => 'El cliente';

  @override
  String get mailRecipientAssignee => 'El responsable';

  @override
  String get mailRecipientTeam => 'Un equipo';

  @override
  String get mailRecipientAddress => 'Una dirección fija';

  @override
  String get mailAddress => 'Dirección de correo';

  @override
  String get mailBody => 'Mensaje';

  @override
  String get mailPeriodHours => 'Como máximo un correo por ticket en (horas)';

  @override
  String get mailPeriodInvalid =>
      'El periodo debe ser un número entero de horas.';

  @override
  String mailPlaceholdersHint(String placeholders) {
    return 'Marcadores: $placeholders';
  }

  @override
  String actionSendEmailSummary(String recipient, String subject) {
    return '$recipient: $subject';
  }

  @override
  String get slaNotices => 'Avisos al cliente';

  @override
  String get slaNoticesHelp =>
      'Enviar al cliente un acuse de recibo con el número de ticket y el plazo de respuesta previsto cuando llega una solicitud por correo o por el portal, y opcionalmente un aviso cuando vence el plazo de primera respuesta (solo en horario de atención). Gana la regla más específica: equipo y prioridad, luego equipo, luego prioridad, luego todo. Sin regla no se envía nada. Los correos van en el idioma del cliente.';

  @override
  String get slaNoticesNone => 'No se envían avisos a los clientes.';

  @override
  String get slaNoticesAllTeams => 'Todos los equipos';

  @override
  String get slaNoticesAllPriorities => 'Todas las prioridades';

  @override
  String get slaNoticeAck => 'Acuse de recibo';

  @override
  String get slaNoticeBreach => 'Aviso de retraso';

  @override
  String get slaNoticesAdd => 'Añadir una regla';

  @override
  String get rsTitle => 'Informes enviados por correo';

  @override
  String get rsOpen => 'Envíos programados';

  @override
  String get rsHelp =>
      'Enviar por correo un informe guardado, un informe del helpdesk o un informe financiero según un calendario, como archivo, a compañeros y otras direcciones. Cada envío se genera con los permisos del propietario del calendario en ese momento.';

  @override
  String get rsNew => 'Nuevo calendario';

  @override
  String get rsEdit => 'Calendario';

  @override
  String get rsEmpty => 'No hay informes programados.';

  @override
  String get rsSource => 'Tipo de informe';

  @override
  String get rsSourceCustom => 'Informe guardado';

  @override
  String get rsSourceHelpdesk => 'Informe del helpdesk';

  @override
  String get rsReport => 'Informe';

  @override
  String get rsTable => 'Tabla';

  @override
  String get rsPeriod => 'Período';

  @override
  String get rsPeriodYesterday => 'Ayer';

  @override
  String get rsPeriodLast7 => 'Los últimos 7 días';

  @override
  String get rsPeriodLastWeek => 'La semana pasada (lunes a domingo)';

  @override
  String get rsPeriodLast30 => 'Los últimos 30 días';

  @override
  String get rsPeriodLastMonth => 'El mes natural anterior';

  @override
  String get rsFrequency => 'Frecuencia';

  @override
  String get rsDaily => 'Cada día';

  @override
  String get rsWeekly => 'Cada semana';

  @override
  String get rsMonthly => 'Cada mes';

  @override
  String get rsWeekday => 'Día de la semana';

  @override
  String get rsDayOfMonth => 'Día del mes (1-28)';

  @override
  String get rsTime => 'Hora (HH:MM)';

  @override
  String get rsFormat => 'Formato';

  @override
  String get rsColleagues => 'Compañeros';

  @override
  String get rsAddresses => 'Otras direcciones de correo (separadas por comas)';

  @override
  String get rsMon => 'Lunes';

  @override
  String get rsTue => 'Martes';

  @override
  String get rsWed => 'Miércoles';

  @override
  String get rsThu => 'Jueves';

  @override
  String get rsFri => 'Viernes';

  @override
  String get rsSat => 'Sábado';

  @override
  String get rsSun => 'Domingo';

  @override
  String rsSummary(String when, String format, int recipients) {
    return '$when · $format · $recipients destinatarios';
  }

  @override
  String rsNextRun(String when) {
    return 'Próximo envío: $when';
  }

  @override
  String rsLastSent(String when) {
    return 'Última puesta en cola: $when';
  }

  @override
  String rsLastFailed(String when, String reason) {
    return 'Último envío fallido ($when): $reason';
  }

  @override
  String get rsSendNow => 'Enviar ahora';

  @override
  String rsQueued(int count) {
    return '$count correos en cola.';
  }

  @override
  String get rsPaused => 'En pausa';

  @override
  String get rsNeedsRecipient => 'Elija al menos un destinatario.';

  @override
  String get powerVoltageMin => 'Tensión mín. (V)';

  @override
  String get powerVoltageMax => 'Tensión máx. (V)';

  @override
  String get powerBoundsHint =>
      'Rango de tensión opcional. Deje ambos vacíos para usar la tensión nominal ± tolerancia.';

  @override
  String get powerBoundsIncomplete =>
      'Introduzca la tensión mínima y la máxima, o ninguna de las dos.';

  @override
  String get powerBoundsInvalid =>
      'Los límites de tensión deben ser números enteros de 1 a 100000.';

  @override
  String get powerBoundsOrder => 'La tensión mínima no debe superar la máxima.';

  @override
  String get powerBoundsNominal =>
      'La tensión nominal debe estar entre el mínimo y el máximo.';

  @override
  String get suitabilityTab => 'Idoneidad';

  @override
  String get suitabilityHelp =>
      'Para qué es adecuado este producto. Los campos vacíos no se guardan.';

  @override
  String get suitabilityEmpty =>
      'Aún no hay atributos de producto definidos. Un administrador puede añadirlos en Administración, Atributos.';

  @override
  String get attrMin => 'Mín.';

  @override
  String get attrMax => 'Máx.';

  @override
  String get attrEnterNumber => 'Introduzca un número.';

  @override
  String get attrRangeIncomplete =>
      'Introduzca el mínimo y el máximo, o ninguno de los dos.';

  @override
  String get attrRangeOrder => 'El mínimo no debe superar el máximo.';

  @override
  String get attrNotInOptions => 'Elija una de las opciones de la lista.';

  @override
  String get adminAttributes => 'Atributos';

  @override
  String get attrDefsTitle => 'Definiciones de atributos';

  @override
  String get attrDefsEmpty => 'Aún no hay definiciones de atributos.';

  @override
  String get newAttrDef => 'Nuevo atributo';

  @override
  String get editAttrDef => 'Editar atributo';

  @override
  String get attrKey => 'Clave';

  @override
  String get attrLabel => 'Etiqueta';

  @override
  String get attrScope => 'Ámbito';

  @override
  String get attrKindNumber => 'Número';

  @override
  String get attrKindRange => 'Rango';

  @override
  String get attrKindSelect => 'Selección';

  @override
  String get attrKindText => 'Texto';

  @override
  String get attrKindBoolean => 'Sí/No';

  @override
  String get attrOptions => 'Opciones';

  @override
  String get attrOptionValue => 'Valor';

  @override
  String get attrOptionLabel => 'Etiqueta de la opción';

  @override
  String get attrAddOption => 'Añadir opción';

  @override
  String get attrKeyInvalid =>
      'La clave debe tener minúsculas, dígitos y guiones bajos, empezar por una letra y tener como máximo 64 caracteres.';

  @override
  String get attrLabelRequired => 'La etiqueta es obligatoria.';

  @override
  String get attrSelectNeedsOptions =>
      'Una selección necesita al menos una opción.';

  @override
  String get attrOptionBlank => 'Cada opción necesita un valor y una etiqueta.';

  @override
  String get attrOptionDuplicate => 'Los valores de opción deben ser únicos.';

  @override
  String attrDefDeleteConfirm(String key) {
    return '¿Eliminar el atributo $key? Si está en uso, desactívelo en su lugar.';
  }

  @override
  String get attrDefDeleted => 'Atributo eliminado.';

  @override
  String get baselineTitle => 'Situación existente en el emplazamiento';

  @override
  String get baselineEmpty =>
      'Aún no hay nada registrado. Añada las esferas y campanas del emplazamiento para encontrar productos adecuados.';

  @override
  String get baselineAdd => 'Añadir elemento';

  @override
  String get baselineNewItem => 'Nuevo elemento';

  @override
  String get baselineEditItem => 'Editar elemento';

  @override
  String get baselineParent => 'Ubicado bajo';

  @override
  String get baselineTopLevel => 'Nivel superior';

  @override
  String get baselineNoTypes =>
      'No hay tipos de elemento disponibles. Un administrador puede añadirlos en Administración, Tipos de situación existente.';

  @override
  String get baselineNoFields => 'Este tipo no tiene atributos definidos.';

  @override
  String get baselineTypeRequired => 'Elija un tipo de elemento.';

  @override
  String get baselineParentRequired =>
      'Elija el elemento bajo el que colocarlo.';

  @override
  String get baselineQuantityInvalid =>
      'La cantidad debe ser un número entero de al menos 1.';

  @override
  String baselineQty(int count) {
    return 'Cant. $count';
  }

  @override
  String baselineDeleteConfirm(String name) {
    return '¿Eliminar $name?';
  }

  @override
  String get baselineDeleted => 'Elemento eliminado.';

  @override
  String get adminBaselineTypes => 'Tipos de situación existente';

  @override
  String get baselineTypesTitle =>
      'Tipos de elemento de la situación existente';

  @override
  String get baselineTypesEmpty => 'Aún no hay tipos de elemento.';

  @override
  String get newBaselineType => 'Nuevo tipo de elemento';

  @override
  String get editBaselineType => 'Editar tipo de elemento';

  @override
  String get baselineTypeParents => 'Tipos superiores permitidos';

  @override
  String get baselineTypeTopLevel => 'Puede estar en el nivel superior';

  @override
  String get baselineTypeCodeInvalid =>
      'El código debe tener minúsculas, dígitos y guiones bajos, empezar por una letra y tener como máximo 64 caracteres.';

  @override
  String get baselineTypeCodeReserved =>
      'El código product está reservado para los atributos de producto; elija otro código.';

  @override
  String get baselineTypeNameRequired => 'Se requiere un nombre.';

  @override
  String get baselineTypePlacement =>
      'Elija al menos un tipo superior o permita el nivel superior; de lo contrario no se podrían colocar elementos de este tipo.';

  @override
  String baselineTypeDeleteConfirm(String code) {
    return '¿Eliminar el tipo $code? Si está en uso, desactívelo en su lugar.';
  }

  @override
  String get baselineTypeDeleted => 'Tipo de elemento eliminado.';

  @override
  String get attrScopeProduct => 'Producto';

  @override
  String get matchesTitle => 'Productos adecuados';

  @override
  String get matchesEmpty => 'No hay productos que mostrar.';

  @override
  String matchesShowing(int shown, int total) {
    return 'Mostrando $shown de $total productos';
  }

  @override
  String get matchesSuggest => 'Sugerir productos';

  @override
  String matchesForItem(String name) {
    return 'Productos para $name';
  }

  @override
  String get matchesSuitable => 'Adecuado';

  @override
  String get matchesUnknown => 'Desconocido';

  @override
  String get matchesUnsuitable => 'No adecuado';

  @override
  String get matchesNoReason => 'No se pudo evaluar.';

  @override
  String baselineUnknownSet(String label) {
    return '$label: desconocido — completar';
  }

  @override
  String get baselineImportTower => 'Importar desde el configurador de torre';

  @override
  String get baselineImportTitle => 'Vista previa de la importación';

  @override
  String baselineImportCreates(int groups, int bells, int dials) {
    return 'Crea $groups grupo(s) de campanas, $bells campana(s) y $dials esfera(s) de reloj.';
  }

  @override
  String baselineImportReplaces(int count) {
    return 'Esto sustituye $count elemento(s) de una importación anterior de la misma fuente; los elementos introducidos a mano se conservan.';
  }

  @override
  String get baselineImportFresh =>
      'No hay una importación anterior que sustituir.';

  @override
  String get baselineImportWarnings => 'Avisos';

  @override
  String baselineImportWarning(String bell, String field, String message) {
    return '$bell, $field: $message';
  }

  @override
  String get baselineImportUnmapped =>
      'Campos sin asignar (se guardan con el elemento importado)';

  @override
  String baselineImportUnmappedRow(String field, int count) {
    return '$field ($count)';
  }

  @override
  String get baselineImportConfirm => 'Importar';

  @override
  String get baselineImportDone => 'Situación existente importada.';

  @override
  String get baselineImportBadFile => 'Este archivo no es un JSON válido.';

  @override
  String get baselineImportReadFailed => 'No se pudo leer el archivo.';

  @override
  String get baselineImported => 'importado';

  @override
  String get plTitle => 'Listas de precios';

  @override
  String get plNew => 'Nueva lista de precios';

  @override
  String get plEdit => 'Editar lista de precios';

  @override
  String get plNone => 'Aún no hay listas de precios.';

  @override
  String plDeleteConfirm(String code) {
    return '¿Eliminar la lista de precios $code con sus grupos y líneas? Los productos y precios no se modifican.';
  }

  @override
  String get plDeleted => 'Lista de precios eliminada';

  @override
  String get plShowLogo => 'Imprimir el logotipo de la empresa';

  @override
  String get plImportSettings => 'Importación';

  @override
  String get plImportSettingsHelp =>
      'Cómo una importación de artículos de la lista lee las posiciones y los títulos de grupo.';

  @override
  String get plImportLevels => 'Niveles de grupo en una posición';

  @override
  String get plImportTitles => 'Si las filas dan títulos distintos a un grupo';

  @override
  String get plImportTitlesLowest => 'Gana la fila con la posición más baja';

  @override
  String get plImportTitlesFirst => 'Gana la primera fila del archivo';

  @override
  String get plImportTitlesError => 'Informar de un error';

  @override
  String get plImportShort => 'Una posición con menos niveles de grupo';

  @override
  String get plImportShortShallower => 'Poner el artículo en el grupo indicado';

  @override
  String get plImportShortError => 'Informar de un error';

  @override
  String plProductCount(int count) {
    return '$count productos';
  }

  @override
  String get plOpen => 'Editar diseño';

  @override
  String get plBack => 'Listas de precios';

  @override
  String get plGroups => 'Grupos';

  @override
  String get plAddGroup => 'Añadir grupo';

  @override
  String get plAddSubgroup => 'Añadir subgrupo';

  @override
  String get plGroupTitle => 'Título del grupo';

  @override
  String get plGroupTitleRequired =>
      'Introduzca un título en al menos un idioma.';

  @override
  String get plPageBreak => 'Salto de página antes';

  @override
  String get plShowTitle => 'Imprimir el título';

  @override
  String get plGapMm => 'Espacio (mm)';

  @override
  String get plGapInvalid => 'El espacio debe ser un número de 0 a 50.';

  @override
  String get plIndent => 'Convertir en subgrupo del grupo anterior';

  @override
  String get plOutdent => 'Subir un nivel';

  @override
  String get plDepthMax => 'Los grupos admiten como máximo cuatro niveles.';

  @override
  String plDeleteGroupConfirm(String title) {
    return '¿Eliminar el grupo «$title»? Solo se pueden eliminar grupos vacíos.';
  }

  @override
  String get plNoGroups => 'Añada primero un grupo y después productos.';

  @override
  String get plTitleHidden => 'título no impreso';

  @override
  String get plItems => 'Productos';

  @override
  String get plAddProduct => 'Añadir producto';

  @override
  String get plSortKey => 'Clave de orden';

  @override
  String get plSortKeyInvalid =>
      'Use letras y dígitos separados por puntos, por ejemplo 2.10.3.';

  @override
  String get plGroup => 'Grupo';

  @override
  String get plPriceOnRequest => 'Precio bajo petición';

  @override
  String get plNet => 'Neto';

  @override
  String get plIndicative => 'Indicativo';

  @override
  String get plHidden => 'Oculto';

  @override
  String get plDescriptionOverride =>
      'Descripción (sustituye el nombre del producto)';

  @override
  String get plNoItems => 'Aún no hay productos en esta lista.';

  @override
  String get plNotPrintedNote =>
      'Los productos ocultos y los que no tienen precio de zona y no son «bajo petición» no se imprimen.';

  @override
  String get plNotPrinted => 'no impreso';

  @override
  String get plGenerate => 'Generar';

  @override
  String get plGeneratePdf => 'PDF';

  @override
  String get plGenerateXlsx => 'Excel';

  @override
  String get adminCompany => 'Empresa';

  @override
  String get logoTitle => 'Logotipo de la empresa';

  @override
  String get logoHint =>
      'PNG, JPEG o SVG, máximo 512 KB. Se imprime en la cabecera de las listas de precios.';

  @override
  String get logoNone => 'No hay logotipo cargado.';

  @override
  String get logoChoose => 'Elegir archivo';

  @override
  String get logoRemove => 'Quitar logotipo';

  @override
  String get logoRemoveConfirm => '¿Quitar el logotipo de la empresa?';

  @override
  String get logoTooBig => 'El archivo supera los 512 KB.';

  @override
  String get logoBadType => 'Solo se aceptan archivos PNG, JPEG o SVG.';

  @override
  String get logoSaved => 'Logotipo guardado';

  @override
  String get logoRemoved => 'Logotipo quitado';

  @override
  String get open => 'Abrir';

  @override
  String fileSavedTo(String path) {
    return 'Guardado en $path';
  }

  @override
  String get plZones => 'Zonas e idiomas';

  @override
  String get plZonesHint =>
      'La lista se publica para estas zonas, en este orden, cada una en sus idiomas. El primer idioma de una zona es el predeterminado.';

  @override
  String get plNoZones =>
      'Aún no hay zonas. Añada una zona para poder generar archivos.';

  @override
  String get plAddZone => 'Añadir zona';

  @override
  String get plExports => 'Perfiles de exportación';

  @override
  String get plExportsHint =>
      'Cada perfil genera un archivo por zona e idioma, con los capítulos elegidos. La lista completa se genera siempre también.';

  @override
  String get plNoExports => 'Aún no hay perfiles de exportación.';

  @override
  String get plAddExport => 'Añadir perfil';

  @override
  String get plEditExport => 'Editar perfil de exportación';

  @override
  String get plPerChapter => 'Un perfil por capítulo';

  @override
  String get plPerLevelTitle => 'Un perfil por nivel';

  @override
  String get plPerLevelHint =>
      'Elija el nivel de los grupos que reciben un perfil cada uno (nivel 1 = primer nivel). Los grupos que ya tienen su propio perfil se omiten.';

  @override
  String plLevelN(int n) {
    return 'Nivel $n';
  }

  @override
  String get plWholeList => 'Lista completa';

  @override
  String plExportDeleteConfirm(String name) {
    return '¿Eliminar el perfil de exportación «$name»?';
  }

  @override
  String get plExportCodeLength =>
      'El código puede tener como máximo 32 caracteres.';

  @override
  String get plChapters => 'Capítulos';

  @override
  String get plChaptersHint =>
      'Marque los grupos de este archivo, de cualquier nivel. Todo lo que está debajo de un grupo marcado se incluye automáticamente. Sin ninguno marcado significa la lista completa.';

  @override
  String get plFileName => 'Plantilla del nombre de archivo (opcional)';

  @override
  String plFileNameHint(String placeholders) {
    return 'Marcadores: $placeholders. Sin plantilla se usa el nombre del perfil.';
  }

  @override
  String get plGroupInUseTitle => 'El grupo está en uso';

  @override
  String plGenSummary(int written, int total) {
    return '$written de $total archivos guardados';
  }

  @override
  String plGenTargetFolder(String folder) {
    return 'Carpeta: $folder';
  }

  @override
  String get plGenSentToBrowser =>
      'Los archivos se han entregado al navegador o al menú de compartir.';

  @override
  String get plGenDownloads => 'Carpeta: Descargas';

  @override
  String get plGenChooseFolder => 'Elegir carpeta';

  @override
  String get plGenNothing =>
      'Nada que generar: añada primero zonas y capítulos.';

  @override
  String plGenProgress(int current, int total, String file) {
    return 'Archivo $current de $total: $file';
  }

  @override
  String get plGenOpenFolder => 'Abrir carpeta';

  @override
  String get plGenBack => 'Volver al plan';

  @override
  String get vatRegimeDomesticReverseCharge =>
      'Inversión del sujeto pasivo (obra inmobiliaria)';

  @override
  String get vatRegimeOverride => 'Anular régimen de IVA';

  @override
  String get vatRegimeAuto => 'Automático (por defecto)';

  @override
  String get domesticReverseChargeNotice =>
      'Inversión del sujeto pasivo (ejecuciones de obra inmobiliaria)';

  @override
  String get buildingConstructionYear => 'Año de construcción del edificio';

  @override
  String get buildingConstructionYearHint =>
      'Opcional (800–2200) para IVA de reforma';

  @override
  String get buildingConstructionYearError =>
      'Introduzca un año entre 800 y 2200';

  @override
  String get vatCategory => 'Categoría de IVA';

  @override
  String get vatCategoryStandard => 'General';

  @override
  String get vatCategoryIntermediate => 'Intermedio';

  @override
  String get vatCategoryReduced => 'Reducido';

  @override
  String get vatCategoryZero => 'Tipo cero';

  @override
  String get vatCategoryConstruction => 'Construcción (reforma)';

  @override
  String get vatRateOverride => 'Tipo de IVA personalizado (%)';

  @override
  String get vatRateOverrideHint =>
      'Déjelo vacío para usar el tipo del país de la empresa';

  @override
  String get adminVatRates => 'Tipos de IVA';

  @override
  String get vatRatesTitle => 'Tipos de IVA por país';

  @override
  String get vatRateAdd => 'Añadir tipo de IVA';

  @override
  String get vatRateEdit => 'Editar tipo de IVA';

  @override
  String get vatRateCountry => 'Código de país';

  @override
  String get vatRateCategory => 'Categoría';

  @override
  String get vatRatePercent => 'Tipo (%)';

  @override
  String get vatRateMinBuildingAge => 'Antigüedad mín. (años)';

  @override
  String get vatRateStartDate => 'Fecha inicio (AAAA-MM-DD)';

  @override
  String get vatRateEndDate => 'Fecha fin (opcional)';

  @override
  String get vatRateNotes => 'Notas';

  @override
  String get vatRateClosePrevious =>
      'Cerrar automáticamente la regla abierta anterior';

  @override
  String get vatRateOverlapError =>
      'Las fechas se solapan con una regla existente para este país y categoría';

  @override
  String vatRateDeleteConfirm(String country, String category) {
    return '¿Eliminar la regla de IVA para $country ($category)?';
  }

  @override
  String get vatRateOngoing => 'Vigente';

  @override
  String get reloadRecord => 'Recargar';

  @override
  String recordUpdatedBy(String name) {
    return 'Actualizado por $name. Recargue para ver los últimos cambios.';
  }

  @override
  String get recordConflictMessage =>
      'Otra persona guardó cambios en este registro. Recargue para ver sus cambios antes de volver a guardar.';

  @override
  String ticketLiveChange(String kind, String name) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'note': '$name añadió un mensaje.',
      'escalated': '$name escaló este ticket.',
      'delegated': '$name traspasó este ticket.',
      'tag': '$name cambió las etiquetas.',
      'timeEntry': '$name registró tiempo.',
      'merge': '$name fusionó tickets.',
      'split': '$name dividió este ticket.',
      'attachment': '$name añadió un adjunto.',
      'checklist': '$name cambió la lista de comprobación.',
      'links': '$name cambió los tickets vinculados.',
      'other': '$name cambió este ticket.',
    });
    return '$_temp0';
  }

  @override
  String ticketLiveUnsaved(String name) {
    return '$name cambió este ticket mientras usted tiene cambios sin guardar. Compare antes de guardar.';
  }

  @override
  String ticketLiveMerged(String name) {
    return '$name cambió este ticket. Sus cambios se han combinado con su formulario.';
  }

  @override
  String get ticketMergeSomeone => 'Alguien';

  @override
  String get linksTitle => 'Tickets vinculados';

  @override
  String get linksNone => 'No hay tickets vinculados.';

  @override
  String get linksAdd => 'Añadir vínculo…';

  @override
  String get linksAddAction => 'Vincular';

  @override
  String get linksParent => 'Parte del lote de';

  @override
  String get linksChildren => 'Lote';

  @override
  String linksBundleProgress(int open, int total) {
    return '$open de $total siguen abiertos';
  }

  @override
  String get linksRelated => 'Relacionados';

  @override
  String get linksDuplicateOf => 'Duplicado de';

  @override
  String get linksDuplicates => 'Duplicados';

  @override
  String get linksMerged => 'Fusionado';

  @override
  String get linksRemove => 'Quitar vínculo';

  @override
  String get linksSearch => 'Buscar tickets';

  @override
  String get linksNoMatches => 'No se encontraron tickets.';

  @override
  String get linksRelationChild => 'Añadir el otro ticket a este lote';

  @override
  String get linksRelationParent => 'Unirse al lote del otro ticket';

  @override
  String get linksRelationRelated => 'Relacionado con el otro ticket';

  @override
  String get linksRelationDuplicateOf => 'Este ticket es un duplicado del otro';

  @override
  String get linksRelationDuplicatedBy =>
      'El otro ticket es un duplicado de este';

  @override
  String get bundleFilter => 'Tickets agrupados';

  @override
  String get bundleCloseTitle => 'Cerrar el ticket principal';

  @override
  String get bundleCloseHelp =>
      'Cierra solo el ticket principal o consulta qué tickets secundarios también pueden cerrarse.';

  @override
  String get bundleCloseParentOnly => 'Cerrar solo el ticket principal';

  @override
  String get bundleCloseSelected => 'Cerrar el principal y los seleccionados';

  @override
  String get bundleParentClosed => 'Se cerró el ticket principal.';

  @override
  String get bundleUpdate => 'Actualizar el lote…';

  @override
  String get bundleUpdateTitle => 'Actualizar el lote';

  @override
  String get bundleUpdateHelp =>
      'Envíe la misma respuesta, nota o estado a cada ticket del lote. Primero ve lo que pasaría; no cambia nada hasta que aplique.';

  @override
  String get bundleActionReply => 'Responder a los clientes';

  @override
  String get bundleActionNote => 'Nota interna';

  @override
  String get bundleActionStatus => 'Cambiar estado';

  @override
  String get bundleStatusAfter => 'Estado después';

  @override
  String get bundleStatusUnchanged => 'Sin cambios';

  @override
  String get bundlePreview => 'Vista previa';

  @override
  String get bundleEdit => 'Editar';

  @override
  String bundleApply(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Aplicar a $count tickets',
      one: 'Aplicar a 1 ticket',
    );
    return '$_temp0';
  }

  @override
  String bundleDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tickets actualizados.',
      one: '1 ticket actualizado.',
    );
    return '$_temp0';
  }

  @override
  String get bundleOutcomeWouldApply => 'Se actualizará';

  @override
  String get bundleOutcomeApplied => 'Actualizado';

  @override
  String get bundleOutcomeSkipped => 'Omitido';

  @override
  String get bundleOutcomeFailed => 'Rechazado';

  @override
  String bundleRecipient(String email) {
    return 'a $email';
  }

  @override
  String get ticketMergeCompare => 'Comparar';

  @override
  String get ticketMergeTitle => 'Sus cambios y los de la otra persona';

  @override
  String ticketMergeIntro(String name) {
    return '$name guardó cambios en campos que usted también editó. Elija qué valor conservar en cada uno.';
  }

  @override
  String get ticketMergeMine => 'El mío';

  @override
  String ticketMergeTheirs(String name) {
    return 'El de $name';
  }

  @override
  String get ticketMergeApply => 'Aplicar';

  @override
  String get ticketMergeEmpty => '(vacío)';

  @override
  String ticketMergeTakenOver(String fields) {
    return 'También tomado de su cambio: $fields';
  }

  @override
  String get checklistTitle => 'Lista de comprobación';

  @override
  String checklistProgress(int done, int total) {
    return '$done/$total';
  }

  @override
  String get checklistAddItem => 'Añadir elemento';

  @override
  String get checklistApplyTemplate => 'Aplicar plantilla';

  @override
  String get checklistNoTemplates => 'No hay plantillas disponibles';

  @override
  String get checklistEmpty => 'Aún no hay elementos';

  @override
  String get checklistTemplatesTitle => 'Plantillas de lista';

  @override
  String get checklistTemplateNew => 'Nueva plantilla de lista';

  @override
  String get checklistTemplateName => 'Nombre de la plantilla';

  @override
  String get checklistTemplateItemsHint => 'Elementos (uno por línea)';

  @override
  String get teamRequireChecklistDone =>
      'Exigir lista completada antes de cerrar';

  @override
  String get ticketCloseBlockedChecklist =>
      'Complete todos los elementos de la lista antes de cerrar este ticket';

  @override
  String get automationActionApplyChecklist => 'Aplicar lista';

  @override
  String get automationTemplateLabel => 'Plantilla de lista';

  @override
  String get answerUnavailable => 'No disponible';

  @override
  String get themeMenu => 'Tema';

  @override
  String get themeSystem => 'Sistema';

  @override
  String get themeLight => 'Claro';

  @override
  String get themeDark => 'Oscuro';

  @override
  String get appSwitcherTitle => 'Aplicaciones';

  @override
  String get appSwitcherTooltip => 'Cambiar de aplicación';

  @override
  String get breadcrumbLabel => 'Ruta de navegación';

  @override
  String get appGroupSales => 'Ventas';

  @override
  String get appGroupService => 'Servicio';

  @override
  String get appGroupOperations => 'Operaciones';

  @override
  String get appGroupMasterData => 'Datos maestros';

  @override
  String get appGroupBackOffice => 'Administración';

  @override
  String get appGroupInsight => 'Análisis';

  @override
  String globalSearchTooltip(String shortcut) {
    return 'Buscar ($shortcut)';
  }

  @override
  String get globalSearchHint => 'Buscar registros y secciones';

  @override
  String get globalSearchGoTo => 'Ir a';

  @override
  String get globalSearchStart =>
      'Escriba para buscar clientes, pedidos, tickets y más.';

  @override
  String globalSearchEmpty(String query) {
    return 'Sin resultados para \"$query\"';
  }

  @override
  String globalSearchFailed(String entity) {
    return 'No se pudo buscar en $entity';
  }

  @override
  String get globalSearchSuppliers => 'Proveedores';

  @override
  String get globalSearchSupplierInvoices => 'Facturas de proveedores';

  @override
  String get notificationsTooltip => 'Notificaciones';

  @override
  String get notificationsEmpty => 'Nada requiere su atención';

  @override
  String notificationsOverdueTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tareas vencidas',
      one: '1 tarea vencida',
    );
    return '$_temp0';
  }

  @override
  String notificationsOpenTodos(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count tareas abiertas',
      one: '1 tarea abierta',
    );
    return '$_temp0';
  }

  @override
  String notificationsTodosDueToday(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count vencen hoy',
      one: '1 vence hoy',
    );
    return '$_temp0';
  }

  @override
  String get notificationsWorkerDown =>
      'El servicio en segundo plano está caído';

  @override
  String get notificationsWorkerNeverSeen =>
      'El servicio en segundo plano nunca ha informado';

  @override
  String get notificationsWorkerSubtitle =>
      'El correo no se envía ni se recibe';

  @override
  String get listColumns => 'Columnas';

  @override
  String get listResetLayout => 'Restablecer diseño';

  @override
  String listSortBy(String column) {
    return 'Ordenar por $column';
  }

  @override
  String get listSortedAscending => 'orden ascendente';

  @override
  String get listSortedDescending => 'orden descendente';

  @override
  String get listNotSorted => 'sin ordenar';

  @override
  String listResizeColumn(String column) {
    return 'Cambiar el ancho de la columna $column';
  }

  @override
  String get listSelectAll => 'Seleccionar todas las filas cargadas';

  @override
  String listSelectRow(String name) {
    return 'Seleccionar $name';
  }

  @override
  String listSelectedCount(int count) {
    return '$count seleccionados';
  }

  @override
  String get listClearSelection => 'Borrar selección';

  @override
  String get listConfirm => 'Confirmar';

  @override
  String get listFilters => 'Filtros';

  @override
  String get listClearFilters => 'Quitar filtros';

  @override
  String get listOr => 'o';

  @override
  String listRemoveFilter(String filter) {
    return 'Quitar el filtro $filter';
  }

  @override
  String listFiltersActive(int count) {
    return '$count activos';
  }

  @override
  String get listFavourites => 'Favoritos';

  @override
  String get listSaveFavourite => 'Guardar la vista actual como favorito';

  @override
  String get listFavouriteName => 'Nombre del favorito';

  @override
  String get listNoFavourites => 'Aún no hay favoritos';

  @override
  String listDeleteFavourite(String name) {
    return 'Eliminar el favorito $name';
  }

  @override
  String listApplyFavourite(String name) {
    return 'Aplicar el favorito $name';
  }

  @override
  String get formChooseFromList => 'Elija una entrada de la lista';

  @override
  String get formClearValue => 'Borrar';

  @override
  String formOpenRecord(String name) {
    return 'Abrir $name';
  }

  @override
  String formStatusCurrent(String status) {
    return 'Estado: $status';
  }

  @override
  String get formUnsavedChanges => 'Cambios sin guardar';

  @override
  String get chatterTitle => 'Chatter';

  @override
  String get chatterNoteHint => 'Escribe una nota…';

  @override
  String get chatterPost => 'Publicar';

  @override
  String get chatterEmpty => 'Aún no hay mensajes.';

  @override
  String get chatterEdited => 'editado';

  @override
  String get chatterEditNote => 'Editar';

  @override
  String get chatterDeleteNote => 'Eliminar';

  @override
  String get chatterSaveNote => 'Guardar';

  @override
  String get chatterLoadOlder => 'Mostrar anteriores';

  @override
  String get chatterFollow => 'Seguir';

  @override
  String get chatterFollowing => 'Siguiendo';

  @override
  String chatterFollowers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count seguidores',
      one: '1 seguidor',
      zero: 'Sin seguidores',
    );
    return '$_temp0';
  }

  @override
  String get chatterActivities => 'Actividades';

  @override
  String get chatterSchedule => 'Programar actividad';

  @override
  String get chatterKindTodo => 'Tarea';

  @override
  String get chatterKindCall => 'Llamada';

  @override
  String get chatterKindEmail => 'Correo electrónico';

  @override
  String get chatterKindMeeting => 'Reunión';

  @override
  String get chatterSummary => 'Resumen';

  @override
  String get chatterAssignee => 'Asignado a';

  @override
  String get chatterDueDate => 'Vence';

  @override
  String get chatterNote => 'Nota';

  @override
  String get chatterMarkDone => 'Marcar como hecha';

  @override
  String get chatterDoneNote => '¿En qué quedó? (opcional)';

  @override
  String get chatterOverdue => 'Vencida';

  @override
  String chatterDueOn(String date) {
    return 'Vence el $date';
  }

  @override
  String get chatterSystemActor => 'Sistema';

  @override
  String chatterChanged(String who, String field, String from, String to) {
    return '$who cambió $field: $from → $to';
  }

  @override
  String chatterActivityDone(String who, String kind, String summary) {
    return '$who completó $kind: $summary';
  }

  @override
  String get chatterFieldName => 'Nombre';

  @override
  String get chatterFieldVatNumber => 'NIF-IVA';

  @override
  String get chatterFieldVatRegime => 'Régimen de IVA';

  @override
  String get chatterFieldEmail => 'Correo electrónico';

  @override
  String get chatterFieldPhone => 'Teléfono';

  @override
  String get chatterFieldLanguage => 'Idioma';

  @override
  String get chatterFieldActive => 'Activo';

  @override
  String get chatterFieldDiscount => 'Descuento %';

  @override
  String get chatterFieldStatus => 'Estado';

  @override
  String get chatterFieldStage => 'Etapa';

  @override
  String get chatterFieldRevision => 'Revisión';

  @override
  String get chatterFieldOrderSent => 'Pedido enviado';

  @override
  String get chatterFieldOrderConfirmed => 'Pedido confirmado';

  @override
  String get chatterLoadFailed => 'No se pudieron cargar los mensajes.';

  @override
  String get chatterRetry => 'Reintentar';

  @override
  String notificationsChatterUnread(int count, String label) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count mensajes nuevos en $label',
      one: '1 mensaje nuevo en $label',
    );
    return '$_temp0';
  }

  @override
  String notificationsActivityDue(String kind, String summary) {
    return '$kind: $summary';
  }

  @override
  String get kanbanMoveTo => 'Mover a…';

  @override
  String kanbanMoveToColumn(String column) {
    return 'Mover a $column';
  }

  @override
  String get kanbanEmpty => 'Nada aquí';

  @override
  String kanbanMore(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Mostrar $count más',
      one: 'Mostrar 1 más',
    );
    return '$_temp0';
  }

  @override
  String get kanbanColumnFailed => 'No se pudo cargar esta columna.';

  @override
  String kanbanAdd(String column) {
    return 'Añadir a $column';
  }

  @override
  String get kanbanViewList => 'Lista';

  @override
  String get kanbanViewBoard => 'Tablero';

  @override
  String get kanbanLostCancelled =>
      'Devuelta: se necesita un motivo para marcar una oportunidad como perdida.';

  @override
  String get ticketsBoardCloseTitle => '¿Cerrar este ticket?';

  @override
  String ticketsBoardCloseBody(String number) {
    return 'Al cerrar $number se puede enviar al cliente una encuesta de satisfacción, lo que no se puede deshacer.';
  }

  @override
  String get ticketsBoardClose => 'Cerrar ticket';

  @override
  String get documentLibrary => 'Documentos';

  @override
  String get documentNew => 'Nuevo documento';

  @override
  String get documentTitle => 'Título del documento';

  @override
  String get documentMemo => 'Nota técnica';

  @override
  String get documentPresentation => 'Presentación de producto';

  @override
  String get documentKeywords => 'Palabras clave (separadas por comas)';

  @override
  String get documentProductCodes =>
      'Códigos de producto (separados por comas)';

  @override
  String get documentUpload => 'Subir PDF';

  @override
  String get documentPublish => 'Publicar revisión';

  @override
  String get documentShareInHelpdesk => 'Permitir en las respuestas a clientes';

  @override
  String documentRevision(int revision) {
    return 'Revisión $revision';
  }

  @override
  String get documentDraft => 'Borrador';

  @override
  String get documentDownload => 'Descargar PDF';

  @override
  String get documentPreview => 'Vista previa del PDF';

  @override
  String get attachFromDocuments => 'Adjuntar desde Documentos';

  @override
  String get noLibraryPdfs => 'No se encontraron PDF publicados.';

  @override
  String get libraryLanguageUnavailable =>
      'No hay PDF en el idioma del ticket. Elija un idioma disponible.';

  @override
  String get mailMerge => 'Combinación de correo';

  @override
  String get mergeRevision => 'Revisión publicada';

  @override
  String get mergeSavePreview => 'Guardar y previsualizar';

  @override
  String get mergePreviewStale => 'Guarde para actualizar la vista previa.';

  @override
  String get mergeAudience => 'Vista previa de destinatarios';

  @override
  String get mergeSelectContact => 'Seleccionar un contacto';

  @override
  String get mergeMissingAddress => 'Falta la dirección de correo';

  @override
  String get mergeMissingTranslation =>
      'Falta la traducción del asunto o mensaje';

  @override
  String get mergeMissingPdf => 'Falta el PDF en este idioma';

  @override
  String get mergeDuplicateAddress => 'Dirección de correo duplicada';

  @override
  String get mergeConfirm => 'Confirmar el envío';

  @override
  String mergeConfirmBody(int count) {
    return '¿Poner en cola un correo para cada uno de los $count destinatarios aptos de esta vista previa?';
  }

  @override
  String get mergeQueue => 'Poner en cola';

  @override
  String get mergeHistory => 'Historial de envíos';

  @override
  String get mergeRefresh => 'Actualizar estado';

  @override
  String get mergeQueued => 'En cola';

  @override
  String get mergeSent => 'Enviado';

  @override
  String get mergeFailed => 'Fallido';

  @override
  String get mergeOptedOut => 'Dado de baja de los envíos';

  @override
  String get mergeOptOuts => 'Direcciones dadas de baja';

  @override
  String get mergeOptOutsHelp =>
      'Estas direcciones no reciben envíos de esta empresa. Añada una dirección cuando alguien pida no recibir más envíos; elimínela solo si esa persona pide volver a recibirlos.';

  @override
  String get mergeOptOutsEmpty => 'No hay direcciones dadas de baja.';

  @override
  String get mergeOptOutViaLink => 'Mediante el enlace de baja';

  @override
  String mergeOptOutViaStaff(String name) {
    return 'Añadida por $name';
  }

  @override
  String get mergeUnsubscribeFooter =>
      'Cada correo termina con un enlace de baja en el idioma del destinatario.';

  @override
  String get unsubscribeTitle => 'Darse de baja de los envíos';

  @override
  String unsubscribeQuestion(String company, String email) {
    return '¿Dejar de recibir los envíos de $company en $email?';
  }

  @override
  String get unsubscribeAction => 'Darse de baja';

  @override
  String get unsubscribeDone =>
      'Se ha dado de baja. Ya no recibirá estos envíos.';

  @override
  String get unsubscribeAlready => 'Esta dirección ya está dada de baja.';

  @override
  String get unsubscribeInvalid => 'Este enlace de baja no es válido.';

  @override
  String get productMedia => 'Fotos y vídeos';

  @override
  String get addPictureOrVideo => 'Añadir fotos o vídeos';

  @override
  String get noMedia => 'Aún no hay fotos ni vídeos.';

  @override
  String get makeDefault => 'Establecer como predeterminada';

  @override
  String get defaultMedia => 'Predeterminada';

  @override
  String get tutAttributesTitle => 'Propiedades de producto personalizadas';

  @override
  String get tutAttributesSummary =>
      'Defina atributos de producto específicos de su empresa en Administración y complételos en un producto.';

  @override
  String get tutAttributesNeedsTitle =>
      'Se requiere el controlador del tutorial';

  @override
  String get tutAttributesNeedsBody =>
      'Este capítulo registra propiedades técnicas en PLC-BASE (PLC estándar). Cree PLC-BASE en el Capítulo 2 (PLCs, licencias paralelas y red) o use Asistencia para crearlo ahora.';

  @override
  String get tutAttributesIntroTitle => 'Por qué usar propiedades genéricas';

  @override
  String get tutAttributesIntroBody =>
      'Cada empresa tiene propiedades propias de sus líneas de producto—como número de relés, FETs, entradas digitales o salida polarizada de 24V por 2 hilos—irrelevantes para otras empresas. El administrador las define una vez en Administración → Atributos y aparecen de inmediato en cada producto.';

  @override
  String get tutAttributesOpenAdminTitle => 'Abrir Administración → Atributos';

  @override
  String get tutAttributesOpenAdminBody =>
      'Abra Administración desde la barra de navegación y seleccione la pestaña Atributos.';

  @override
  String get tutAttributesRelaysTitle => 'Definir la propiedad de relés';

  @override
  String get tutAttributesRelaysBody =>
      'Pulse Nuevo atributo y cree una propiedad Número con clave relay_count, etiqueta Relays, tipo Número y ámbito Producto.';

  @override
  String get tutAttributesRelaysHint =>
      'Las claves usan snake_case (minúsculas, dígitos y guiones bajos) para que configuradores y reglas puedan referenciarlas.';

  @override
  String get tutAttributesFetsTitle => 'Definir la propiedad de FETs';

  @override
  String get tutAttributesFetsBody =>
      'Pulse Nuevo atributo y cree una propiedad Número con clave fet_count, etiqueta FETs, tipo Número y ámbito Producto.';

  @override
  String get tutAttributesDigitalInputsTitle => 'Definir entradas digitales';

  @override
  String get tutAttributesDigitalInputsBody =>
      'Pulse Nuevo atributo y cree una propiedad Número con clave digital_inputs, etiqueta Digital inputs, tipo Número y ámbito Producto.';

  @override
  String get tutAttributesOpenControllerTitle => 'Abrir el producto Controller';

  @override
  String get tutAttributesOpenControllerBody =>
      'Abra Productos y seleccione PLC-BASE (Controller).';

  @override
  String get tutAttributesSuitabilityTabTitle => 'Abrir la pestaña Idoneidad';

  @override
  String get tutAttributesSuitabilityTabBody =>
      'Cambie a la pestaña Idoneidad. Todos los atributos activos de ámbito Producto aparecen aquí como campos tipados.';

  @override
  String get tutAttributesFillPropertiesTitle =>
      'Registrar las propiedades del controlador';

  @override
  String get tutAttributesFillPropertiesBody =>
      'Complete los campos para las claves relay_count = 4, fet_count = 6, digital_inputs = 8 y analog_4_20ma_inputs = 2, rs485_ports = 2, i2c_bus = Sí, licensed_outputs_tier = 10 (si una etiqueta mostrada difiere, use el campo existente con esa clave), luego pulse Guardar.';

  @override
  String get tutAttributesFillPropertiesHint =>
      'Deje vacío cualquier campo que no aplique a un producto; solo se guardan los valores rellenados.';

  @override
  String get tutAttributesDoneTitle => 'Propiedades específicas guardadas';

  @override
  String get tutAttributesDoneBody =>
      'PLC-BASE ahora guarda propiedades tipadas y validadas propias de su gama. Las fórmulas del configurador y las reglas CRM pueden usarlas sin cambiar el esquema de la base de datos.';

  @override
  String get tutDeliveringTitle => 'Entregar y facturar';

  @override
  String get tutDeliveringSummary =>
      'Sombreros: almacén y contabilidad. Reserve las cintas transportadoras, envíelas a Brightwheel y facture lo enviado.';

  @override
  String get tutDeliveringNeedsTitle => 'Primero el capítulo 12';

  @override
  String get tutDeliveringNeedsBody =>
      'Este capítulo necesita el pedido de Brightwheel del capítulo 12, con la referencia de cliente TUT-PO-1 y totalmente producido, y no lo ha encontrado. Termine antes el capítulo 12.';

  @override
  String get tutDeliveringOpenOrderTitle =>
      'De vuelta al pedido de Brightwheel';

  @override
  String get tutDeliveringOpenOrderBody =>
      'Diez cintas transportadoras están fabricadas y esperan en el almacén. Abra el pedido: su estado indica que está listo para enviar.';

  @override
  String get tutDeliveringReserveTitle => 'Reserve el stock';

  @override
  String get tutDeliveringReserveBody =>
      'En Disponibilidad de stock ve lo que hay y lo que todavía está libre. Pulse Reservar: a partir de ahora estas diez cintas transportadoras se guardan para Brightwheel y nadie puede prometérselas a otro cliente.';

  @override
  String get tutDeliveringReserveHint =>
      'Una entrega propone lo que está reservado para el pedido. Sin reserva, su lista de preparación está vacía.';

  @override
  String get tutDeliveringPlanTitle => 'Planifique la entrega';

  @override
  String get tutDeliveringPlanBody =>
      'En Entregas, pulse Nueva entrega. Se abre un albarán con la dirección del cliente y una lista de preparación: qué coger, cuánto y de qué ubicación.';

  @override
  String get tutDeliveringShipTitle => 'Envíela';

  @override
  String get tutDeliveringShipBody =>
      'Compruebe la lista de preparación y pulse Enviar. Las cintas transportadoras salen del stock, la reserva se consume y el pedido pasa a enviado.';

  @override
  String get tutDeliveringShipHint =>
      'El transportista y el número de seguimiento son opcionales. Un error en la cantidad se corrige aquí, antes de enviar.';

  @override
  String get tutDeliveringTurnoverTitle =>
      'Una pregunta antes de la primera factura';

  @override
  String get tutDeliveringTurnoverBody =>
      'Los clientes pueden recibir un descuento por lo que compran en un año. Por eso cada producto debe indicar si cuenta. Abra CONV-BELT-1M, pulse Editar, ponga Cuenta para la facturación que da derecho al descuento en Sí y guarde.';

  @override
  String get tutDeliveringTurnoverHint =>
      'Se configura una vez por producto. Una factura con un producto sin este dato no se puede contabilizar.';

  @override
  String get tutDeliveringDraftTitle => 'Prepare la factura';

  @override
  String get tutDeliveringDraftBody =>
      'En Finanzas, elija Facturas de clientes y pulse Nueva factura de cliente. Elija la entrega expedida de Brightwheel y pulse Guardar borrador. Las líneas y los precios vienen de la entrega y del pedido.';

  @override
  String get tutDeliveringDraftHint =>
      'Escriba Brightwheel en el campo Entrega expedida para encontrarla. Se factura lo enviado, no lo pedido.';

  @override
  String get tutDeliveringPostTitle => 'Contabilice la factura';

  @override
  String get tutDeliveringPostBody =>
      'Abra el borrador en la lista, compruébelo y pulse Contabilizar documento. La factura recibe su número y una referencia de pago: el cliente la pone en el pago, y la necesitará en el capítulo 17.';

  @override
  String get tutDeliveringPostHint =>
      'Una factura contabilizada ya no se puede cambiar. Un error se corrige con un abono.';

  @override
  String get tutDeliveringDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutDeliveringDoneBody =>
      'La reserva guarda la mercancía para un cliente, la entrega la saca del stock y la factura sigue a lo enviado. Siguiente: poner en marcha la contabilidad.';

  @override
  String get tutBooksTitle => 'Poner en marcha la contabilidad';

  @override
  String get tutBooksSummary =>
      'Sombrero: contabilidad. Prepare un plan de cuentas, deje que los documentos se contabilicen solos y lea el asiento de su factura.';

  @override
  String get tutBooksNeedsTitle => 'Primero el capítulo 15';

  @override
  String get tutBooksNeedsBody =>
      'Este capítulo necesita la factura contabilizada a Brightwheel del capítulo 15 y no la ha encontrado. Termine antes el capítulo 15.';

  @override
  String get tutBooksOpenTitle => 'Abra Contabilidad';

  @override
  String get tutBooksOpenBody =>
      'Ha comprado, producido, enviado y facturado. El libro mayor lo recoge todo en euros. Todavía está vacío: abra Contabilidad, en Administración.';

  @override
  String get tutBooksSetupTitle => 'Prepare las cuentas';

  @override
  String get tutBooksSetupBody =>
      'Elija Contabilización y pulse Configurar la contabilidad. Obtiene un plan de cuentas, los diarios y, para cada tipo de operación, la cuenta a la que va.';

  @override
  String get tutBooksSetupHint =>
      'Es un punto de partida genérico. En su empresa, pida a su contable que revise las cuentas antes de usarlas.';

  @override
  String get tutBooksAutomaticTitle =>
      'Deje que los documentos se contabilicen solos';

  @override
  String get tutBooksAutomaticBody =>
      'Active Contabilización automática. A partir de ahora una factura, una recepción o una entrega crea su propio asiento, y nadie tiene que volver a escribirlo.';

  @override
  String get tutBooksEarlierTitle => 'Contabilice lo anterior';

  @override
  String get tutBooksEarlierBody =>
      'Los documentos de los capítulos anteriores aún no están en los libros. En Contabilizar documentos anteriores, pulse Contabilizar. Primero ve lo que se contabilizaría; pulse Contabilizar otra vez para hacerlo.';

  @override
  String get tutBooksEarlierHint =>
      'Cada documento se contabiliza en su propia fecha. Un borrador o una factura en disputa queda fuera.';

  @override
  String get tutBooksEntryTitle => 'Abra el asiento de su factura';

  @override
  String get tutBooksEntryBody =>
      'Elija Asientos. Ahí están: las recepciones, la factura de proveedor, la entrega y su factura de cliente. Abra el del diario de ventas, cuyo número empieza por SAL.';

  @override
  String get tutBooksEntryHint =>
      'Las primeras letras son el diario: PUR para compras, SAL para ventas, STK para stock.';

  @override
  String get tutBooksReadTitle => 'Lea el asiento';

  @override
  String get tutBooksReadBody =>
      'Cada asiento tiene dos lados iguales. Aquí, el debe dice que Brightwheel le debe el dinero, y el haber que lo ha ganado con una venta. Con una diferencia no se podría contabilizar. Pulse Siguiente.';

  @override
  String get tutBooksDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutBooksDoneBody =>
      'La configuración le da las cuentas, la contabilización automática mantiene los libros al día mientras los demás trabajan, y cada asiento lleva a su documento. Siguiente: cobrar.';

  @override
  String get tutBankTitle => 'Cobrar';

  @override
  String get tutBankSummary =>
      'Sombrero: contabilidad. Añada su cuenta bancaria, reciba un extracto y asocie el pago a la factura.';

  @override
  String get tutBankNeedsTitle => 'Primero el capítulo 16';

  @override
  String get tutBankNeedsBody =>
      'Este capítulo necesita la factura a Brightwheel en los libros, y (todavía) no está. Termine antes el capítulo 16.';

  @override
  String get tutBankAccountTitle => 'Añada su cuenta bancaria';

  @override
  String get tutBankAccountBody =>
      'En Contabilidad, elija Banco y pulse Cuentas bancarias, luego Nueva cuenta bancaria. Escriba el IBAN BE68 5390 0754 7034 y guarde. El diario de banco ya está rellenado.';

  @override
  String get tutBankAccountHint =>
      'Es un número de ejemplo. Un extracto de una cuenta que no ha añadido se rechaza.';

  @override
  String get tutBankStatementTitle => 'El banco envía un extracto';

  @override
  String get tutBankStatementBody =>
      'Cierre la ventana de las cuentas. Normalmente descarga un extracto de su banco (CODA o CAMT.053) y pulsa Importar extracto. Aquí lo hace por usted el botón de abajo: Brightwheel ha pagado.';

  @override
  String get tutBankStatementAction => 'Simular extracto bancario';

  @override
  String get tutBankConfirmTitle => 'Confirme la coincidencia';

  @override
  String get tutBankConfirmBody =>
      'Abra el extracto en Banco. El pago lleva la referencia de su factura y su importe exacto, así que TradoCraft está seguro de para qué es. Pulse Confirmar 1 seguros.';

  @override
  String get tutBankConfirmHint =>
      'No se contabiliza nada hasta que una persona lo confirma. Si falta la referencia, asigna usted mismo el pago.';

  @override
  String get tutBankPaidTitle => 'La factura está pagada';

  @override
  String get tutBankPaidBody =>
      'En Finanzas, mire de nuevo Facturas de clientes. La factura de Brightwheel dice ahora pagada. Nadie lo marcó a mano: se deduce del pago. Pulse Siguiente.';

  @override
  String get tutBankDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutBankDoneBody =>
      'La referencia de pago de la factura vuelve en el extracto, y así se encuentran los dos. Desde el primer correo de Maya hasta el dinero en el banco, ha seguido un pedido de principio a fin. A continuación: pagar a los proveedores.';

  @override
  String get tutPayingTitle => 'Pagar a los proveedores';

  @override
  String get tutPayingSummary =>
      'Sombrero: contabilidad. Registre la cuenta bancaria de su proveedor, haga que la comprueben y prepare una remesa de pago con las facturas que vencen.';

  @override
  String get tutPayingNeedsTitle => 'Primero los capítulos 7 y 16';

  @override
  String get tutPayingNeedsBody =>
      'Este capítulo necesita la factura aprobada TUT-INV-001 de Voltaic Drives en los libros, y (todavía) no está. Termine antes los capítulos 7 y 16.';

  @override
  String get tutPayingAccountTitle => '¿Adónde va el dinero?';

  @override
  String get tutPayingAccountBody =>
      'Todavía tiene que pagar las piezas a Voltaic Drives. En Finanzas, elija Cuentas bancarias de proveedores y pulse Añadir una cuenta bancaria. Busque Voltaic, escriba el IBAN DE89 3704 0044 0532 0130 00 y guarde.';

  @override
  String get tutPayingAccountHint =>
      'Es un número de ejemplo. No copie nunca un número de cuenta nuevo de un correo sin comprobarlo: así funcionan exactamente las facturas falsas.';

  @override
  String get tutPayingAloneTitle => 'Dos personas, o una';

  @override
  String get tutPayingAloneBody =>
      'La cuenta espera ahora una confirmación. Normalmente la hace otra persona: quien introduce una cuenta no puede confirmarla. Aquí solo está usted, así que elija Ajustes en Finanzas, active Una sola persona puede pagar y guarde.';

  @override
  String get tutPayingAloneHint =>
      'Es solo para una empresa con una única persona en finanzas. Si son dos, déjelo desactivado: protege a la empresa, y a ambas personas.';

  @override
  String get tutPayingCheckTitle => 'Confirme la cuenta';

  @override
  String get tutPayingCheckBody =>
      'Vuelva a Cuentas bancarias de proveedores y pulse Confirmar en Voltaic Drives. En su empresa, compare antes el número con otra fuente, por ejemplo llamando a un teléfono que ya tenía.';

  @override
  String get tutPayingPrepareTitle => 'Prepare la remesa de pago';

  @override
  String get tutPayingPrepareBody =>
      'Elija Remesas de pago y pulse Nueva remesa de pago. La factura de Voltaic vence 30 días después de su fecha, así que ponga en Facturas vencidas hasta un día dentro de más de un mes. Después pulse Preparar.';

  @override
  String get tutPayingPrepareHint =>
      'Se recoge cada factura aprobada que vence hasta ese día, menos los abonos, con una transferencia por proveedor. La factura en disputa TUT-INV-002 queda fuera. ¿No tiene cuenta desde la que pagar? Añádala antes en el capítulo 17.';

  @override
  String get tutPayingApproveTitle => 'Apruebe la remesa';

  @override
  String get tutPayingApproveBody =>
      'Mire el proveedor, la cuenta y el importe, y pulse Aprobar. También esto es normalmente tarea de una segunda persona.';

  @override
  String get tutPayingFileTitle => 'El fichero para el banco';

  @override
  String get tutPayingFileBody =>
      'En su empresa pulsaría ahora Crear el fichero y lo subiría a su banco. Un solo fichero paga a todos los proveedores a la vez. Este es un entorno de prácticas, donde TradoCraft se niega a crearlo, para que ningún ejercicio llegue nunca a un banco. Pulse Siguiente.';

  @override
  String get tutPayingFileHint =>
      'Cuando el banco ha pagado, la remesa aparece en su extracto como un solo importe. Confírmelo, y todas sus facturas quedan pagadas.';

  @override
  String get tutPayingStateTitle => 'La factura está en pago';

  @override
  String get tutPayingStateBody =>
      'Elija Facturas de proveedor. TUT-INV-001 dice ahora En pago, así que una segunda remesa no puede pagarla otra vez. Dirá pagada en cuanto usted confirme el pago en el extracto bancario. Pulse Siguiente.';

  @override
  String get tutPayingDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutPayingDoneBody =>
      'Una persona introduce una cuenta y otra la confirma. Una persona prepara una remesa y otra la aprueba. Así se pagan muchas facturas a la vez, y solo las correctas. A continuación: leer las cifras.';

  @override
  String get tutFiguresTitle => 'Leer las cifras';

  @override
  String get tutFiguresSummary =>
      'Sombrero: dirección. Vea lo que ha ganado, qué hay detrás de un importe, lo que tiene y lo que debe, y adónde fue el dinero.';

  @override
  String get tutFiguresNeedsTitle => 'Primero el capítulo 16';

  @override
  String get tutFiguresNeedsBody =>
      'Este capítulo lee los libros, y (todavía) no hay en ellos ninguna factura de cliente. Termine antes el capítulo 16.';

  @override
  String get tutFiguresProfitTitle => '¿Hemos ganado algo?';

  @override
  String get tutFiguresProfitBody =>
      'En Contabilidad, elija Informes financieros. Pérdidas y ganancias es el primero que ve.';

  @override
  String get tutFiguresMarginTitle => 'Léalo de arriba abajo';

  @override
  String get tutFiguresMarginBody =>
      'Los ingresos por ventas son lo que ha facturado a Brightwheel. Debajo están los costes de las cintas transportadoras que salieron del almacén. Lo que queda es su margen bruto. Pulse Siguiente.';

  @override
  String get tutFiguresMarginHint =>
      'Los salarios, el alquiler y la electricidad aún no están en estos libros. Por eso el resultado parece tan bueno.';

  @override
  String get tutFiguresBehindTitle => '¿Qué hay detrás de un importe?';

  @override
  String get tutFiguresBehindBody =>
      'Haga clic en el importe de la cuenta 5000, Cost of goods sold (el coste de lo vendido). Verá los asientos que lo componen.';

  @override
  String get tutFiguresBehindHint =>
      'Funciona con cada importe de una cuenta. Cada asiento lleva a su documento, así que una pregunta sobre una cifra siempre tiene respuesta.';

  @override
  String get tutFiguresBalanceTitle => '¿Qué tenemos y qué debemos?';

  @override
  String get tutFiguresBalanceBody =>
      'Vuelva a Informes financieros y elija Balance de situación.';

  @override
  String get tutFiguresSidesTitle => 'Dos lados, un total';

  @override
  String get tutFiguresSidesBody =>
      'Arriba está lo que tiene la empresa, como las existencias y el dinero en el banco. Debajo, de dónde salió: el beneficio obtenido y lo que aún debe a Voltaic. Los dos lados tienen el mismo total. Pulse Siguiente.';

  @override
  String get tutFiguresSidesHint =>
      'Voltaic sigue ahí aunque la factura esté en pago. Desaparece cuando el banco ha pagado de verdad.';

  @override
  String get tutFiguresCashTitle => '¿Adónde fue el dinero?';

  @override
  String get tutFiguresCashBody =>
      'Un beneficio no es lo mismo que dinero en el banco. Elija Flujo de efectivo para ver la diferencia.';

  @override
  String get tutFiguresMovedTitle => 'Del beneficio al dinero';

  @override
  String get tutFiguresMovedBody =>
      'Empieza por su resultado y termina en su cuenta bancaria. Las existencias compradas cuestan dinero. Una factura que aún no ha pagado le deja más. Así, una empresa puede tener beneficios y quedarse sin dinero. Pulse Siguiente.';

  @override
  String get tutFiguresAgedTitle => '¿Qué debemos pagar, y cuándo?';

  @override
  String get tutFiguresAgedBody =>
      'Elija Saldos por antigüedad y después Proveedores. Voltaic Drives está en No vencido. Si espera demasiado, el importe pasa a las columnas de la derecha.';

  @override
  String get tutFiguresAgedHint =>
      'La misma lista para Clientes muestra quién le debe dinero todavía. Seleccione allí un cliente para enviarle un estado de cuenta.';

  @override
  String get tutFiguresDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutFiguresDoneBody =>
      'Pérdidas y ganancias muestra lo que ha ganado, el balance dónde está y el flujo de efectivo adónde fue el dinero. Con PDF o Excel obtiene el mismo informe como fichero, por ejemplo para su asesoría. Desde el primer correo de Maya hasta las cifras de la empresa: esta es la historia completa. A continuación: el trabajo diario, empezando por el escáner en el almacén.';

  @override
  String get tutScanningTitle => 'Códigos de barras e inventario';

  @override
  String get tutScanningSummary =>
      'Sombrero: almacén. Dé un código de barras a la cinta transportadora y cuéntela con un escáner.';

  @override
  String get tutScanningNeedsTitle => 'Primero los capítulos 1 a 15';

  @override
  String get tutScanningNeedsBody =>
      'Este capítulo cuenta CONV-BELT-1M y no encontró ese producto. Termine primero los capítulos 1 a 15.';

  @override
  String get tutScanningBarcodeTitle => 'Dé un código de barras a la cinta';

  @override
  String get tutScanningBarcodeBody =>
      'Abra CONV-BELT-1M y pulse Editar. En Códigos de barras, escriba 2000000000015 en Añadir un código de barras y pulse Intro. Después, guarde.';

  @override
  String get tutScanningBarcodeHint =>
      '¿No tiene un escáner a mano? No lo necesita: un escáner escribe el código y pulsa Intro, y usted puede hacer lo mismo. Este número está pensado para usarse dentro de una empresa. En sus propios productos escanee el código que está en la caja.';

  @override
  String get tutScanningCountTitle => 'Inicie un inventario';

  @override
  String get tutScanningCountBody =>
      '¿Lo que dice la pantalla está también en la estantería? Abra Existencias, elija Inventarios y pulse Nuevo inventario. Elija el almacén MAIN y, en Solo un producto, CONV-BELT-1M. Después pulse Iniciar inventario.';

  @override
  String get tutScanningCountHint =>
      'Sin producto cuenta todo el almacén, o una sola ubicación.';

  @override
  String get tutScanningScanTitle => 'Cuente con el escáner';

  @override
  String get tutScanningScanBody =>
      'Vaya a la estantería: hay una cinta menos de lo que dice la pantalla. Escanee cada cinta que vea: escriba 2000000000015 en el campo Escanear y pulse Intro, una vez por cinta. Cuando Contado sea uno menos que Esperado, pulse Contabilizar inventario y confirme.';

  @override
  String get tutScanningScanHint =>
      '¿Prefiere no escanear? Escriba el número en Contado. ¿No hay nada en la estantería? Entonces escriba 0. No mueva mercancía mientras cuenta: una vez contabilizado el inventario, lo contado pasa a ser la existencia.';

  @override
  String get tutScanningDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutScanningDoneBody =>
      'Un código de barras encuentra el producto y un inventario corrige las existencias. Escanear es más rápido que teclear, y sin errores de tecleo. A continuación: con el escáner a las estanterías, para dos pedidos a la vez.';

  @override
  String get tutPickingTitle => 'Preparar, embalar y enviar';

  @override
  String get tutPickingSummary =>
      'Sombrero: almacén. Recoja los artículos de dos pedidos en un solo recorrido, embálelos y envíelos.';

  @override
  String get tutPickingOrdersTitle => 'Dos pedidos a la vez';

  @override
  String get tutPickingOrdersBody =>
      'En el capítulo 15 envió un pedido directamente. En un almacén con mucho trabajo se recogen los artículos de varios pedidos en un solo recorrido. El botón de abajo prepara dos pedidos de recambios: rodillos para Alpha Installaties, y rodamientos y correas para Bêta Industrie.';

  @override
  String get tutPickingOrdersHint =>
      'El botón crea el almacén TUT con tres ubicaciones, coloca allí las piezas y las reserva para dos pedidos confirmados. Cada pedido recibe una entrega con el transportista Demo Express.';

  @override
  String get tutPickingOrdersAction => 'Preparar dos pedidos';

  @override
  String get tutPickingPlanTitle => 'Planifique el recorrido';

  @override
  String get tutPickingPlanBody =>
      'Abra Entregas, pulse Listas de picking y después Planificar picking. Seleccione las dos entregas de Demo Express, pulse Crear listas de picking y púlselo otra vez en la ventana. Deje Una lista por zona desactivado.';

  @override
  String get tutPickingPlanHint =>
      'Necesita una sola lista con las dos entregas. ¿Ha creado otra? Ábrala, pulse Cerrar la lista y planifique de nuevo.';

  @override
  String get tutPickingOpenTitle => 'Abra la lista de picking';

  @override
  String get tutPickingOpenBody =>
      'Abra la nueva lista. Muestra una recogida cada vez, en el orden del recorrido: primero A-01, luego A-02 y luego B-01. En un teléfono o un terminal de mano verá la misma pantalla.';

  @override
  String get tutPickingPlaceTitle => 'Escanee la ubicación';

  @override
  String get tutPickingPlaceBody =>
      'Está delante de A-01. Escanee su etiqueta, para que TradoCraft sepa que está en el lugar correcto. ¿No tiene escáner? Escriba TUT-A-01 en el campo de escaneo y pulse Intro.';

  @override
  String get tutPickingPlaceHint =>
      'Un escáner hace exactamente lo mismo: escribe el código y pulsa Intro. Si escanea otra ubicación, la pantalla lo indica.';

  @override
  String get tutPickingGoodsTitle => 'Escanee los artículos';

  @override
  String get tutPickingGoodsBody =>
      'Tome dos rodillos y escanee los dos: escriba TUT-ROLLER y pulse Intro, dos veces. Tras el segundo, la recogida queda confirmada y aparece la siguiente.';

  @override
  String get tutPickingGoodsHint =>
      'Cada escaneo cuenta una pieza. Un producto equivocado se rechaza, así que nunca acaba en la caja.';

  @override
  String get tutPickingButtonTitle => 'O use el botón';

  @override
  String get tutPickingButtonBody =>
      'La etiqueta de los rodamientos en A-02 está dañada. Eso pasa. Cuente cuatro rodamientos y pulse el botón grande que los da por preparados.';

  @override
  String get tutPickingButtonHint =>
      'Todo se puede hacer sin escanear. Un escaneo es más seguro, porque comprueba la ubicación y el producto.';

  @override
  String get tutPickingShortTitle => 'Falta una correa';

  @override
  String get tutPickingShortBody =>
      'En B-01 debe tomar tres correas, pero solo hay dos. Pulse Hay menos, indique 2, deje No hay suficiente y Entregar más tarde, y pulse Confirmar.';

  @override
  String get tutPickingShortHint =>
      'Con Buscar en otro sitio, TradoCraft busca la correa que falta en otra ubicación y la añade a su recorrido. Estas correas están en una sola ubicación.';

  @override
  String get tutPickingPackTitle => 'Embale la primera entrega';

  @override
  String get tutPickingPackBody =>
      'Todos los artículos están en su carro. Pulse Embalar en la entrega de Alpha Installaties, la de los rodillos. Escanee TUT-ROLLER, o pulse El resto en el bulto 1, hasta que los dos rodillos estén embalados.';

  @override
  String get tutPickingPackHint =>
      'El primer escaneo crea el bulto 1. Para una segunda caja, pulse Nuevo bulto. Llévame allí abre la entrega correcta.';

  @override
  String get tutPickingWeightTitle => 'Pese el bulto';

  @override
  String get tutPickingWeightBody =>
      'Pulse Editar en el bulto 1, indique el peso, por ejemplo 3,5 kg, y guarde.';

  @override
  String get tutPickingWeightHint =>
      'El transportista pide a menudo el peso y las medidas. El SSCC es un número que identifica un bulto en todo el mundo. Puede dejarlo vacío.';

  @override
  String get tutPickingPapersTitle => 'Los papeles';

  @override
  String get tutPickingPapersBody =>
      'Arriba a la derecha crea las listas de empaque y las etiquetas de bultos en PDF. La lista va dentro de la caja y la etiqueta encima. Échele un vistazo si quiere y pulse Siguiente.';

  @override
  String get tutPickingShipTitle => 'Envíela';

  @override
  String get tutPickingShipBody =>
      'Todo está embalado. Pulse Enviar, indique el número de seguimiento del transportista, por ejemplo DEMO-0001, y pulse Enviar otra vez. Ahora los rodillos salen del stock.';

  @override
  String get tutPickingShipHint =>
      'Enviar sigue desactivado mientras quede algo sin embalar o haya un bulto vacío.';

  @override
  String get tutPickingSecondTitle => 'Ahora usted';

  @override
  String get tutPickingSecondBody =>
      'Haga lo mismo para Bêta Industrie: embale los cuatro rodamientos y las dos correas, y envíe la entrega. Llévame allí la abre.';

  @override
  String get tutPickingSecondHint =>
      'Escanee TUT-BEARING y TUT-BELT, o use el botón que pone el resto en el bulto 1. Los dos productos pueden ir en un mismo bulto.';

  @override
  String get tutPickingRestTitle => 'La tercera correa';

  @override
  String get tutPickingRestBody =>
      'Abra el pedido de Bêta Industrie. Está enviado en parte: aún falta una correa. Cuando la tenga, Nueva entrega planifica el resto. No hay que volver a escribir nada. Pulse Siguiente.';

  @override
  String get tutPickingRestHint =>
      'El stock todavía cuenta la correa que falta en B-01, porque una recogida incompleta no corrige el stock. Cuente la ubicación para rectificarlo.';

  @override
  String get tutPickingDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutPickingDoneBody =>
      'Un recorrido para varios pedidos, un control en cada escaneo, un motivo cuando falta algo y una entrega con lo que de verdad había en la caja. El resto queda en el pedido hasta que lo entregue. A continuación: una reunión con Maya.';

  @override
  String get tutCalendarTitle => 'El calendario';

  @override
  String get tutCalendarSummary =>
      'Sombrero: atención al cliente. Planifique una reunión desde el ticket de Maya, a una hora que convenga a todos, y reserve una sala.';

  @override
  String get tutCalendarNeedsTitle => 'Primero el capítulo 10';

  @override
  String get tutCalendarNeedsBody =>
      'Este capítulo planifica una reunión desde el ticket del correo de Maya y no encontró ese ticket. Termine primero el capítulo 10.';

  @override
  String get tutCalendarOpenTitle => '¿Quién hace qué, y cuándo?';

  @override
  String get tutCalendarOpenBody =>
      'Maya quiere hablar de la instalación de sus cintas transportadoras. Abra el Calendario en el menú.';

  @override
  String get tutCalendarRoomTitle => 'Una sala para reunirse';

  @override
  String get tutCalendarRoomBody =>
      'Pulse el engranaje, Ajustes del calendario. En Salas y recursos, escriba el nombre Sala de reuniones y 8 plazas, y pulse Añadir. Después guarde los ajustes.';

  @override
  String get tutCalendarRoomHint =>
      'Esto se hace una sola vez. Una furgoneta o un proyector funciona igual: lo que está en la lista solo puede reservarlo una reunión a la vez.';

  @override
  String get tutCalendarPlanTitle => 'Planifique la reunión desde el ticket';

  @override
  String get tutCalendarPlanBody =>
      'Abra el ticket de Maya y pulse el botón de calendario de arriba. Escriba un título, por ejemplo Instalación en Brightwheel. Pulse Añadir compañero y elija a alguien. Marque la Sala de reuniones u otra sala. Después pulse Buscar un hueco, elija una de las horas y guarde.';

  @override
  String get tutCalendarPlanHint =>
      'Buscar un hueco encuentra momentos en los que usted, sus compañeros y la sala están libres, dentro del horario de trabajo. ¿No hay compañeros en este entorno? Añada una dirección de correo.';

  @override
  String get tutCalendarLookTitle => 'Ahí está';

  @override
  String get tutCalendarLookBody =>
      'Vuelva al Calendario. La reunión está en su día. Haga clic en ella para ver quién está invitado y de qué ticket trata. Pulse Siguiente.';

  @override
  String get tutCalendarLookHint =>
      '¿No está en pantalla? Pulse la flecha para ver la semana siguiente, o elija Mes. En el uso real, cada persona invitada recibe un mensaje, salvo que lo haya desactivado, y puede responder.';

  @override
  String get tutCalendarMoveTitle => 'Llama Maya: ¿puede ser más tarde?';

  @override
  String get tutCalendarMoveBody =>
      'Abra la reunión, pulse Cambiar, elija otra hora con Buscar un hueco y guarde. En el uso real, las personas invitadas reciben el aviso automáticamente, salvo que lo hayan desactivado.';

  @override
  String get tutCalendarMoveHint =>
      'También puede arrastrar una reunión a otra hora: manténgala pulsada y muévala.';

  @override
  String get tutCalendarPeopleTitle => '¿Está libre su compañero?';

  @override
  String get tutCalendarPeopleBody =>
      'Pulse Solo yo y marque a la persona que ha invitado. Pulse Mostrar: ahora ve los dos calendarios en uno. Pulse Siguiente.';

  @override
  String get tutCalendarPeopleHint =>
      '¿Solo ha invitado una dirección de correo? Entonces pulse simplemente Siguiente. Ve que alguien está ocupado con una reunión privada, pero no con qué. En Ajustes del calendario también puede suscribirse a este calendario en su teléfono.';

  @override
  String get tutCalendarDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutCalendarDoneBody =>
      'Ha planificado una reunión desde un ticket, así que todo el que lea el ticket lo sabe. TradoCraft encontró la hora y mantuvo libre la sala. A continuación: comprar al precio correcto.';

  @override
  String get tutOffersTitle => 'Comprar al precio correcto';

  @override
  String get tutOffersSummary =>
      'Sombrero: compras. Registre lo que pide un proveedor por cantidad y desde qué fecha, y compre al precio vigente.';

  @override
  String get tutOffersNeedsTitle => 'Primero el capítulo 5';

  @override
  String get tutOffersNeedsBody =>
      'Este capítulo compra al proveedor Ironbridge Frames, TUT-SUP-B, y no lo encontró. Termine primero el capítulo 5.';

  @override
  String get tutOffersProductTitle => 'Una segunda oferta para los variadores';

  @override
  String get tutOffersProductBody =>
      'Compra sus variadores a Voltaic por 45 euros. Ahora también los ofrece Ironbridge. Abra Ironbridge Frames y pulse Añadir producto. Elija VFD-3P-055, deje vacío el precio unitario y escriba 5 días de plazo y 1 como cantidad mínima. Después, guarde.';

  @override
  String get tutOffersProductHint =>
      'El precio queda vacío porque Ironbridge tiene dos, según cuántos compre. Los introduce en el paso siguiente.';

  @override
  String get tutOffersBreaksTitle => 'Cuantos más compra, más baratos';

  @override
  String get tutOffersBreaksBody =>
      'En VFD-3P-055, pulse el botón de calendario, Precios por fecha, y después Precios nuevos desde una fecha. Elija hoy. Introduzca 46 desde la cantidad 1, pulse Añadir un tramo de cantidad e introduzca 41 desde la cantidad 25. Después, guarde.';

  @override
  String get tutOffersBreaksHint =>
      '¿Los precios dicen Previsto? Entonces empiezan más tarde. Añada los mismos precios con la fecha de hoy.';

  @override
  String get tutOffersLaterTitle => 'Los precios del mes que viene';

  @override
  String get tutOffersLaterBody =>
      'Ironbridge ha anunciado precios nuevos. Pulse otra vez Precios nuevos desde una fecha y elija un día del mes que viene. Introduzca 48 desde la cantidad 1 y 43 desde la cantidad 25, y guarde.';

  @override
  String get tutOffersLaterHint =>
      'Estos precios están Previstos: empiezan solos en su día. Hasta entonces todavía puede cambiarlos. Los precios antiguos siguen en la lista, así siempre ve lo que pagó.';

  @override
  String get tutOffersOrderTitle => 'Compre al precio correcto';

  @override
  String get tutOffersOrderBody =>
      'Cierre la ventana, abra Pedidos de compra y pulse Nuevo pedido de compra. Elija Ironbridge, marque VFD-3P-055 y escriba 25 como cantidad. El precio pasa de 46 a 41. Después, guarde.';

  @override
  String get tutOffersOrderHint =>
      'Por 24 variadores paga 1.104 euros, por 25 solo 1.025. Ese variador de más le ahorra dinero. ¿Ya han entrado en vigor los precios del mes que viene? Entonces verá 48 y 43.';

  @override
  String get tutOffersReadTitle => 'Mire el pedido';

  @override
  String get tutOffersReadBody =>
      'El pedido tiene 25 variadores al precio a partir de 25 unidades. TradoCraft ha tomado el precio de hoy para esta cantidad, y usted no ha tenido que buscarlo. Pulse Siguiente.';

  @override
  String get tutOffersReadHint =>
      'A partir de aquí sigue como en el capítulo 6: aprobar, enviar, recibir.';

  @override
  String get tutOffersDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutOffersDoneBody =>
      'Los precios cambian en su propio día, y un pedido toma el que está vigente. A continuación: una máquina propia.';

  @override
  String get tutAssetsTitle => 'Una máquina propia';

  @override
  String get tutAssetsSummary =>
      'Sombrero: contabilidad. Compre una máquina, conviértala en inmovilizado y reparta su precio entre los años que la usa.';

  @override
  String get tutAssetsNeedsTitle => 'Primero el capítulo 16';

  @override
  String get tutAssetsNeedsBody =>
      'Este capítulo necesita la contabilidad del capítulo 16, con la contabilización automática activada. Termine antes el capítulo 16.';

  @override
  String get tutAssetsCategoryTitle => '¿Qué tipo de bien es?';

  @override
  String get tutAssetsCategoryBody =>
      'Una máquina se usa durante años, así que no es un gasto de un solo mes. En Contabilidad, elija Inmovilizado, pulse Categorías de activos y después Nueva categoría. Llámela Máquinas. Elija 1500 como Cuenta de activo, 1510 como Cuenta de amortización acumulada y 6100 como Cuenta de gastos. Deje 60 meses y guarde.';

  @override
  String get tutAssetsCategoryHint =>
      '60 meses son cinco años. En su empresa, su contable sabe cuánto tiempo se cuenta para una máquina, un coche o un ordenador. Las dos cuentas de beneficio y pérdida son para el día en que venda algo.';

  @override
  String get tutAssetsInvoiceTitle => 'La factura de la máquina';

  @override
  String get tutAssetsInvoiceBody =>
      'Ironbridge Frames ha entregado una máquina de montaje. En Finanzas, cree una factura de proveedor para Ironbridge, número TUT-INV-003, deje el pedido vacío y añada una línea: descripción Máquina de montaje, cantidad 1, precio unitario 12000, y Bienes de inversión como Tipo de compra. Después guarde.';

  @override
  String get tutAssetsInvoiceHint =>
      '¿Por qué sin pedido de compra? Lo que se pide entra en el almacén, y esta máquina no está a la venta. El tipo de compra pone la máquina en el lugar correcto de la declaración de IVA.';

  @override
  String get tutAssetsApproveTitle => 'Apruébela con un motivo';

  @override
  String get tutAssetsApproveBody =>
      'Como en el capítulo 7, la conciliación falla, porque no hay pedido con el que comparar. Esta vez sabe que la factura es correcta: pulse Aprobar e indique un motivo, por ejemplo máquina acordada con Ironbridge.';

  @override
  String get tutAssetsApproveHint =>
      'El motivo queda con la factura, así que todos pueden ver después quién la aprobó y por qué.';

  @override
  String get tutAssetsCreateTitle => 'Conviértala en inmovilizado';

  @override
  String get tutAssetsCreateBody =>
      'Los 12.000 enteros son ahora un gasto de este mes. No es justo: la máquina trabaja cinco años. Pulse Crear activo en la línea, elija Máquinas como categoría y pulse Crear activo.';

  @override
  String get tutAssetsCreateHint =>
      'El botón aparece cuando la factura está aprobada y contabilizada.';

  @override
  String get tutAssetsActivateTitle => 'Actívelo';

  @override
  String get tutAssetsActivateBody =>
      'El activo es un borrador, así que aún puede revisarlo. ¿Está todo bien? Pulse Activar y confirme. Los 12.000 pasan de sus gastos a lo que la empresa posee.';

  @override
  String get tutAssetsPlanTitle => 'Cada mes una parte';

  @override
  String get tutAssetsPlanBody =>
      'Abajo ve el plan: 200 al mes durante 60 meses. El valor contable es lo que la máquina aún vale en sus libros. Pulse Siguiente.';

  @override
  String get tutAssetsPlanHint =>
      '12.000 entre 60 son 200. El mes en que empieza cuenta entero.';

  @override
  String get tutAssetsMonthTitle => 'Contabilice el primer mes';

  @override
  String get tutAssetsMonthBody =>
      'Vuelva a Inmovilizado y pulse Amortización. Propone el último mes que ha terminado, pero la máquina es nueva. Pulse la fecha, elija un día de este mes y después pulse Contabilizar.';

  @override
  String get tutAssetsMonthHint =>
      'Con Contabilizar cada mes automáticamente, TradoCraft lo hace solo cuando termina un mes.';

  @override
  String get tutAssetsProfitTitle => '¿Qué efecto tiene en el beneficio?';

  @override
  String get tutAssetsProfitBody =>
      'Cierre la ventana. Elija Informes financieros y mire Pérdidas y ganancias.';

  @override
  String get tutAssetsReadTitle => '200 en vez de 12.000';

  @override
  String get tutAssetsReadBody =>
      'Busque la cuenta 6100, Depreciation: 200. Los otros 11.800 están en el balance, porque la máquina sigue siendo suya. Pulse Siguiente.';

  @override
  String get tutAssetsReadHint =>
      'El mes que viene siguen otros 200, y así hasta que la máquina no valga nada en los libros.';

  @override
  String get tutAssetsDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutAssetsDoneBody =>
      'Lo que usa durante años lo paga una vez y lo cuenta por partes. Si un día vende la máquina, o se estropea, pulse Vender o dar de baja en el activo. A continuación: un plan para el dinero.';

  @override
  String get tutBudgetsTitle => 'Un plan para el dinero';

  @override
  String get tutBudgetsSummary =>
      'Sombrero: contabilidad. Haga un presupuesto para el año, vea cómo un pedido lo supera y cambie el plan.';

  @override
  String get tutBudgetsNeedsTitle => 'Primero el capítulo 16';

  @override
  String get tutBudgetsNeedsBody =>
      'Este capítulo necesita la contabilidad del capítulo 16, con la contabilización automática activada. Termine antes el capítulo 16.';

  @override
  String get tutBudgetsCentreTitle => '¿Quién gasta el dinero?';

  @override
  String get tutBudgetsCentreBody =>
      'El taller recibe su propio presupuesto, así que TradoCraft debe conocer el taller. En Contabilidad, elija Centros de coste y pulse Nuevo centro de coste o proyecto. Elija Cost centre como tipo, WORK como código y Taller como nombre. Después, guarde.';

  @override
  String get tutBudgetsCentreHint =>
      'Un centro de coste es una parte de la empresa que gasta dinero. Un proyecto funciona igual, pero un día termina.';

  @override
  String get tutBudgetsBudgetTitle => 'Haga un presupuesto';

  @override
  String get tutBudgetsBudgetBody =>
      'Elija Presupuestos y pulse Nuevo presupuesto. Llámelo Plan, deje este año y guarde.';

  @override
  String get tutBudgetsBudgetHint =>
      'Un presupuesto es lo que espera ganar y gastar en un año.';

  @override
  String get tutBudgetsYearTitle => 'Lo que ya sabe';

  @override
  String get tutBudgetsYearBody =>
      'La máquina cuesta 200 al mes: 2.400 en un año entero. Pulse Añadir una línea, elija la cuenta 6100 y escriba 2400 como importe del ejercicio. Después, guarde.';

  @override
  String get tutBudgetsYearHint =>
      'TradoCraft reparte el importe entre los doce meses. Con Por periodo rellena cada mes usted mismo. ¿No ha hecho el capítulo 24? La línea también funciona sin la máquina.';

  @override
  String get tutBudgetsWorkshopTitle => 'Dinero para el taller';

  @override
  String get tutBudgetsWorkshopBody =>
      'Pulse otra vez Añadir una línea. Elija la cuenta 6000, elija el centro de coste Taller y escriba 500 como importe del ejercicio. Después, guarde.';

  @override
  String get tutBudgetsApproveTitle => 'Apruebe el presupuesto';

  @override
  String get tutBudgetsApproveBody =>
      '¿Está bien el plan? Pulse Aprobar y confirme. A partir de ahora, los informes comparan con este presupuesto.';

  @override
  String get tutBudgetsApproveHint =>
      'Un presupuesto aprobado ya no puede cambiar, así que todos miran el mismo plan.';

  @override
  String get tutBudgetsCompareTitle => 'El plan y la realidad';

  @override
  String get tutBudgetsCompareBody =>
      'Vuelva a Contabilidad, elija Informes financieros y después Presupuesto y real.';

  @override
  String get tutBudgetsReadTitle => '200 de 2.400';

  @override
  String get tutBudgetsReadBody =>
      'Busque la cuenta 6100: previsto 2.400, contabilizado 200. La diferencia es lo que aún falta este año. Pulse Siguiente.';

  @override
  String get tutBudgetsReadHint =>
      'Las cuentas sin plan también están en la lista, con el presupuesto vacío.';

  @override
  String get tutBudgetsOrderTitle => 'El taller quiere variadores de repuesto';

  @override
  String get tutBudgetsOrderBody =>
      'En Compras, abra Pedidos de compra y pulse Nuevo pedido de compra. Elija Ironbridge, elija el centro de coste Taller, marque VFD-3P-055 y escriba 15 como cantidad. Después, guarde.';

  @override
  String get tutBudgetsOrderHint =>
      'El centro de coste dice para quién es el pedido. Sin él, TradoCraft no puede comparar el pedido con el presupuesto del taller.';

  @override
  String get tutBudgetsWarningTitle => 'Demasiado para el plan';

  @override
  String get tutBudgetsWarningBody =>
      'El pedido dice en rojo que el taller supera su presupuesto: hay 500 previstos, y el pedido es mayor. Lo ve antes de comprar, no cuando llega la factura. Pulse Siguiente.';

  @override
  String get tutBudgetsWarningHint =>
      '15 variadores a 46 son 690, es decir, 190 de más. ¿Ya ha empezado el próximo precio del capítulo 23? Entonces son 220.';

  @override
  String get tutBudgetsCopyTitle => 'Un segundo plan';

  @override
  String get tutBudgetsCopyBody =>
      'Los variadores hacen falta de verdad, así que el plan debe cambiar. Abra el presupuesto Plan y pulse Copiar. Llame a la copia Plan 2, deje el porcentaje vacío y guarde.';

  @override
  String get tutBudgetsCopyHint =>
      'Con un porcentaje, todos los importes suben de una vez. Es práctico para el presupuesto del año que viene.';

  @override
  String get tutBudgetsRaiseTitle => 'Más para el taller';

  @override
  String get tutBudgetsRaiseBody =>
      'Haga clic en la línea del taller. Elija Por ejercicio, escriba 1000 y guarde.';

  @override
  String get tutBudgetsRaiseHint =>
      'La línea se abre con un importe por mes. Por ejercicio le da otra vez un solo importe.';

  @override
  String get tutBudgetsAgainTitle => 'Apruebe el segundo plan';

  @override
  String get tutBudgetsAgainBody =>
      'Pulse Aprobar y confirme. Cuenta el presupuesto que se aprobó el último.';

  @override
  String get tutBudgetsAgainHint =>
      'El primer plan se queda, así que siempre puede ver lo que esperaba antes.';

  @override
  String get tutBudgetsBuyTitle => 'Ahora sí cabe';

  @override
  String get tutBudgetsBuyBody =>
      'Vuelva al pedido y pulse Aprobar. TradoCraft mira otra vez el presupuesto y esta vez no pregunta nada.';

  @override
  String get tutBudgetsDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutBudgetsDoneBody =>
      'Usted hace un plan, ve a tiempo cuándo algo no cabe y entonces decide. La advertencia es un consejo: con una buena razón, puede aprobar un pedido demasiado caro. A continuación: ¿qué necesitamos para un pedido muy grande?';

  @override
  String get tutPlanningTitle => '¿Qué necesitamos?';

  @override
  String get tutPlanningSummary =>
      'Sombrero: planificación. Llega un pedido grande. Deje que TradoCraft calcule qué hay que fabricar, qué hay que comprar y qué debe llegar antes.';

  @override
  String get tutPlanningOrderTitle => 'Un pedido muy grande';

  @override
  String get tutPlanningOrderBody =>
      'Brightwheel abre un segundo almacén y pide 32 cintas transportadoras de una vez. ¿Hay suficientes? ¿Y hay suficientes motores? El botón de abajo pone el pedido en TradoCraft.';

  @override
  String get tutPlanningOrderHint =>
      'El botón hace un presupuesto, lo convierte en pedido y lo confirma. Usted mismo lo hizo en los capítulos 11 y 12.';

  @override
  String get tutPlanningOrderAction => 'Aceptar el pedido grande';

  @override
  String get tutPlanningRunTitle => 'Deje que TradoCraft calcule';

  @override
  String get tutPlanningRunBody =>
      'Abra Producción y pulse arriba el botón Propuestas de planificación, el de la lista. Después, pulse Ejecutar la planificación.';

  @override
  String get tutPlanningRunHint =>
      'El botón también está en la lista de pedidos de compra. 90 días significa: mirar todo lo que hace falta en los próximos 90 días.';

  @override
  String get tutPlanningReadTitle => 'Tres propuestas';

  @override
  String get tutPlanningReadBody =>
      'Fabricar 24 cintas transportadoras: hay 32 pedidas, y 8 están en stock o en fabricación. Comprar 13 motores: TradoCraft mira en la lista de materiales y cuenta también las piezas. Y 15 variadores están en camino, pero llegan demasiado tarde. Pulse Siguiente.';

  @override
  String get tutPlanningReadHint =>
      '¿Ve otros números? Entonces ha fabricado, comprado o usado más que en la historia. No pasa nada. Una propuesta es solo un consejo: con la cruz la deja a un lado.';

  @override
  String get tutPlanningBuildTitle => 'Fabricar las cintas';

  @override
  String get tutPlanningBuildBody =>
      'Busque la línea CONV-BELT-1M y pulse Crear el pedido. El taller recibe una orden de producción para 24 cintas transportadoras.';

  @override
  String get tutPlanningBuildHint =>
      'La orden de producción se libera enseguida y se queda con las piezas. La encuentra en Producción.';

  @override
  String get tutPlanningBuyTitle => 'Comprar los motores';

  @override
  String get tutPlanningBuyBody =>
      'Busque la línea MOT-3P-055 y pulse Crear el pedido. TradoCraft pregunta a quién se lo compra. Elija Voltaic Drives Ltd y pulse otra vez Crear el pedido.';

  @override
  String get tutPlanningBuyHint =>
      'Dé a un producto un proveedor preferido y TradoCraft ya no pregunta. El precio viene de la lista de precios de ese proveedor.';

  @override
  String get tutPlanningApproveTitle => 'Mirar antes de comprar';

  @override
  String get tutPlanningApproveBody =>
      'La planificación hizo un borrador de pedido de compra: 13 motores a Voltaic. Revíselo y pulse Aprobar.';

  @override
  String get tutPlanningApproveHint =>
      'Un borrador todavía no cuenta. Si ejecuta otra vez la planificación antes de aprobarlo, vuelve a pedir los mismos motores.';

  @override
  String get tutPlanningSoonerTitle => 'Los variadores deben llegar antes';

  @override
  String get tutPlanningSoonerBody =>
      'Vuelva a las propuestas de planificación. La línea VFD-3P-055 muestra un pedido que llega demasiado tarde. Pulse Reprogramar.';

  @override
  String get tutPlanningSoonerHint =>
      'Esto cambia la fecha prevista del pedido en TradoCraft. En la vida real, también llama al proveedor. Son los variadores del capítulo 25.';

  @override
  String get tutPlanningAgainTitle => '¿Está todo arreglado?';

  @override
  String get tutPlanningAgainBody =>
      'Pulse otra vez Ejecutar la planificación. Nada que comprar ni fabricar: todas las cintas del pedido grande están previstas.';

  @override
  String get tutPlanningAgainHint =>
      '¿Queda alguna línea? Entonces todavía falta algo. Cree el pedido, o deje la línea a un lado con la cruz.';

  @override
  String get tutPlanningDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutPlanningDoneBody =>
      'TradoCraft calcula y usted decide. Ejecute la planificación cada día o cada semana y nunca descubrirá demasiado tarde que falta una pieza. A continuación: una cinta vuelve.';

  @override
  String get tutRepairsTitle => 'Una cinta vuelve';

  @override
  String get tutRepairsSummary =>
      'Sombrero: reparaciones. Una cinta transportadora ya no funciona. Reciba el paquete, envíelo al taller y devuélvalo reparado.';

  @override
  String get tutRepairsAnnounceTitle => 'Llama Maya';

  @override
  String get tutRepairsAnnounceBody =>
      'Una cinta transportadora de Brightwheel se para después de diez minutos. Maya se la devuelve. El botón de abajo anuncia la reparación en TradoCraft.';

  @override
  String get tutRepairsAnnounceHint =>
      'Una reparación anunciada espera su producto. La ve en Reparaciones, en la aplicación Servicio.';

  @override
  String get tutRepairsAnnounceAction => 'Anunciar la reparación';

  @override
  String get tutRepairsRegisterTitle => 'Llega el paquete';

  @override
  String get tutRepairsRegisterBody =>
      'Unos días después, el paquete está en la puerta. Cambie a Servicio y abra Recepción de mercancías. Elija Brightwheel como cliente, elija un transportista y pulse Registrar paquete.';

  @override
  String get tutRepairsRegisterHint =>
      'En la puerta solo anota lo que ve en la caja. Con un lector, escanea el número de seguimiento. ¿La caja está dañada? Dígalo aquí, con una foto.';

  @override
  String get tutRepairsOpenTitle => '¿Qué hay en la caja?';

  @override
  String get tutRepairsOpenBody =>
      'Ahora usted recibe las reparaciones. Abra Recepción de reparaciones y pulse Abrir paquete. Es una reparación, así que pulse otra vez Abrir paquete.';

  @override
  String get tutRepairsOpenHint =>
      '¿Es otra cosa? Entonces elíjalo y escriba una nota, y el paquete queda terminado enseguida.';

  @override
  String get tutRepairsMatchTitle => 'Buscar la reparación';

  @override
  String get tutRepairsMatchBody =>
      'Elija la pestaña Por procesar y pulse Asociar a una reparación. TradoCraft propone la reparación que anunció Maya. Pulse allí Asociar a una reparación y, después, Confirmar y asociar.';

  @override
  String get tutRepairsMatchHint =>
      'La puntuación dice si encaja bien: el cliente, el número de serie, el producto. ¿No hay nada anunciado? Entonces cree una reparación nueva a partir del paquete.';

  @override
  String get tutRepairsRouteTitle => 'A las personas adecuadas';

  @override
  String get tutRepairsRouteBody =>
      'Elija la pestaña Por derivar y pulse Enviar a departamento. Elija Mechanical workshop y pulse otra vez Enviar a departamento.';

  @override
  String get tutRepairsRouteHint =>
      'También puede elegir a un compañero y escribir una nota. Solo las personas de un departamento pueden trabajar en sus reparaciones. Un administrador crea los departamentos.';

  @override
  String get tutRepairsStartTitle => 'A trabajar';

  @override
  String get tutRepairsStartBody =>
      'Ahora está usted en el taller. Abra la reparación y pulse Empezar el trabajo.';

  @override
  String get tutRepairsStartHint =>
      'También la encuentra en Reparaciones. El historial de abajo dice quién hizo qué, y cuándo.';

  @override
  String get tutRepairsFindingsTitle => '¿Qué fallaba?';

  @override
  String get tutRepairsFindingsBody =>
      'En Hallazgos, escriba lo que ha encontrado, por ejemplo: la cinta está gastada. En Diagnóstico, escriba lo que ha hecho. Después, pulse Guardar hallazgos.';

  @override
  String get tutRepairsFindingsHint =>
      'Si esta cinta vuelve otro día, todos pueden leer lo que pasó.';

  @override
  String get tutRepairsReadyTitle => 'Funciona de nuevo';

  @override
  String get tutRepairsReadyBody =>
      'Pulse Marcar como completada. Puede escribir una nota. Después, pulse OK.';

  @override
  String get tutRepairsReadyHint =>
      '¿Necesita una pieza o una respuesta del cliente? Entonces deje la reparación en espera y siga más tarde.';

  @override
  String get tutRepairsShipTitle => 'De vuelta a Brightwheel';

  @override
  String get tutRepairsShipBody =>
      'Ponga la cinta en una caja y pulse Marcar como enviada.';

  @override
  String get tutRepairsDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutRepairsDoneBody =>
      'Cada reparación tiene un solo lugar, desde la primera llamada hasta el camino de vuelta. En Garantía ve si el cliente tiene que pagar, cuando el producto tiene número de serie. A continuación: Tom vuelve a colocar la cinta.';

  @override
  String get tutServiceTitle => 'Tom va a Brightwheel';

  @override
  String get tutServiceSummary =>
      'Sombrero: servicio técnico. Planifique un trabajo en casa del cliente, hágalo y pida la firma del cliente.';

  @override
  String get tutServicePlanTitle => 'Planificar el trabajo';

  @override
  String get tutServicePlanBody =>
      'La cinta reparada está de vuelta en Brightwheel. Alguien tiene que colocarla. Cambie a Servicio, abra Trabajos y pulse Nuevo trabajo. Escriba un título, elija Brightwheel como cliente y pulse Tom Technician. En Tareas, escriba dos líneas: Colocar la cinta, y Probarla. Después, pulse Guardar.';

  @override
  String get tutServicePlanHint =>
      'Cada línea en Tareas es una tarea que se marca más tarde. También puede elegir un inicio y un final. Si no, pone Sin planificar, y puede planificarlo más tarde en el tablero de planificación.';

  @override
  String get tutServiceStartTitle => 'Tom ya está allí';

  @override
  String get tutServiceStartBody =>
      'Ahora usted es Tom. Tom ha llegado a Brightwheel. Pulse Empezar trabajo.';

  @override
  String get tutServiceStartHint =>
      'Tom solo ve sus propios trabajos. También funciona en un teléfono, incluso sin conexión: TradoCraft lo envía todo más tarde.';

  @override
  String get tutServiceTasksTitle => 'Hacer el trabajo';

  @override
  String get tutServiceTasksBody =>
      'Coloque la cinta y pruébela. Marque las dos tareas en Tareas.';

  @override
  String get tutServiceTimeTitle => '¿Cuánto tiempo ha sido?';

  @override
  String get tutServiceTimeBody =>
      'Pulse Registrar trabajo. TradoCraft rellena la última hora. Pulse Guardar.';

  @override
  String get tutServiceTimeHint =>
      'Elija Desplazamiento para el tiempo en la furgoneta. La página suma el trabajo y el desplazamiento por usted.';

  @override
  String get tutServicePartTitle => '¿Qué ha usado?';

  @override
  String get tutServicePartBody =>
      'En Piezas utilizadas, pulse Añadir pieza. Escriba pernos de suelo como descripción y 4 como cantidad, y pulse Guardar.';

  @override
  String get tutServicePartHint =>
      'También puede elegir uno de sus productos. Esta lista es solo para el informe: no sale nada de sus existencias.';

  @override
  String get tutServiceSignTitle => 'El cliente firma';

  @override
  String get tutServiceSignBody =>
      'En Firma del cliente, pulse Capturar firma. Escriba el nombre Maya Okafor, dibuje una firma con el ratón o con un dedo y pulse Guardar.';

  @override
  String get tutServiceSignHint =>
      '¿El cliente no quiere firmar? Entonces elíjalo y anote por qué. Eso también cuenta.';

  @override
  String get tutServiceCompleteTitle => 'El trabajo está hecho';

  @override
  String get tutServiceCompleteBody =>
      'Arriba, pulse Completar trabajo. Escriba lo que ha hecho, por ejemplo: cinta colocada, funciona bien. Después, pulse otra vez Completar trabajo.';

  @override
  String get tutServiceCompleteHint =>
      '¿Queda una tarea abierta? Puede completar el trabajo, pero TradoCraft lo muestra, así que anote por qué.';

  @override
  String get tutServiceReportTitle => 'El informe';

  @override
  String get tutServiceReportBody =>
      'En Informe de servicio, pulse Ver informe. Recibe un PDF con las tareas, el tiempo, las piezas y la firma.';

  @override
  String get tutServiceReportHint =>
      'Enviar informe por correo lo envía al cliente. Después, nadie puede cambiar la firma.';

  @override
  String get tutServiceDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutServiceDoneBody =>
      'Un trabajo lo contiene todo: quién fue, qué se hizo, cuánto duró y quién firmó. A continuación: 200 euros de vuelta por un día perdido.';

  @override
  String get tutCreditTitle => 'Pedir perdón con una nota de crédito';

  @override
  String get tutCreditSummary =>
      'Sombrero: finanzas. Brightwheel perdió un día por la cinta averiada. Devuelva 200 euros, con los papeles en regla.';

  @override
  String get tutCreditOpenTitle => 'Buscar la factura';

  @override
  String get tutCreditOpenBody =>
      'Brightwheel no pudo trabajar durante un día, y usted quiere devolver 200 euros. Cambie a Administración, abra Finanzas y elija Facturas de clientes. Abra la factura pagada de Brightwheel.';

  @override
  String get tutCreditOpenHint =>
      'Una factura contabilizada no se puede cambiar ni borrar, tampoco usted puede. Para eso existe la nota de crédito: un segundo documento que retira una parte.';

  @override
  String get tutCreditDraftTitle => 'Crear la nota de crédito';

  @override
  String get tutCreditDraftBody =>
      'Pulse Nueva nota de crédito. Escriba un motivo: un día sin la cinta. Cambie la cantidad de 10 a 1 y escriba 200 en Sin IVA. Después, pulse Guardar borrador.';

  @override
  String get tutCreditDraftHint =>
      '¿Deja vacío Sin IVA? Entonces abona el precio completo de esa cantidad. Nunca puede abonar más de lo que había en la factura.';

  @override
  String get tutCreditPostTitle => 'Contabilizarla';

  @override
  String get tutCreditPostBody =>
      'Cierre la factura. El borrador está arriba en la lista. Ábralo, compruébelo y pulse Contabilizar documento.';

  @override
  String get tutCreditPostHint =>
      'Solo ahora recibe un número y un asiento en el libro mayor. ¿Hay un error? Pulse Eliminar borrador y haga uno nuevo.';

  @override
  String get tutCreditOwedTitle => '¿Quién debe a quién?';

  @override
  String get tutCreditOwedBody =>
      'Abra Contabilidad y elija Saldos por antigüedad y después Clientes. Brightwheel tiene menos 200 euros: esta vez es usted quien debe dinero al cliente.';

  @override
  String get tutCreditOwedHint =>
      'Un menos en la lista de clientes es dinero que el cliente todavía tiene que recibir. Haga clic en el cliente para ver los documentos correspondientes.';

  @override
  String get tutCreditSettleTitle => 'Saldarlo';

  @override
  String get tutCreditSettleBody =>
      'Hay dos maneras. Brightwheel paga 200 euros menos en la próxima factura, o usted devuelve el dinero por el banco. Mire la lista y pulse Siguiente.';

  @override
  String get tutCreditSettleHint =>
      'Con la próxima factura, elija Partidas abiertas y case la factura con la nota de crédito. Hasta entonces, el importe se queda en esta lista y nadie lo olvida.';

  @override
  String get tutCreditDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutCreditDoneBody =>
      'La factura sigue igual, la nota de crédito dice por qué, y las cuentas cuadran. A continuación: la declaración de IVA.';

  @override
  String get tutVatTitle => '¿Qué le debemos a Hacienda?';

  @override
  String get tutVatSummary =>
      'Sombrero: finanzas. Todo lo que ha comprado y vendido, en una página para la administración del IVA.';

  @override
  String get tutVatNeedsTitle => 'Solo para Bélgica';

  @override
  String get tutVatNeedsBody =>
      'Este informe existe para empresas en Bélgica con facturas contabilizadas. Termine antes el capítulo 16. ¿Su empresa está en otro país? Entonces omita este capítulo.';

  @override
  String get tutVatOpenTitle => 'Abrir la declaración de IVA';

  @override
  String get tutVatOpenBody =>
      'En Contabilidad, elija Informes financieros y después Declaración de IVA (Bélgica).';

  @override
  String get tutVatOpenHint =>
      'No ha escrito nada para este informe. TradoCraft guardó el IVA de cada factura que contabilizó.';

  @override
  String get tutVatMonthTitle => 'Elegir el mes';

  @override
  String get tutVatMonthBody =>
      'Hay un aviso arriba: una declaración es de un mes o de un trimestre. Elija el mes de la factura a Brightwheel, primero en Desde el período y después en Hasta el período.';

  @override
  String get tutVatMonthHint =>
      '¿Sus facturas están en dos meses del mismo trimestre? Entonces elija su primer mes y su último mes. ¿La factura es del año pasado? Entonces elija antes ese Ejercicio.';

  @override
  String get tutVatSalesTitle => 'Lo que ha vendido';

  @override
  String get tutVatSalesBody =>
      'La casilla 45 es la factura de Brightwheel: 14.500 euros. La casilla 49 es su nota de crédito. Mírelas y pulse Siguiente.';

  @override
  String get tutVatSalesHint =>
      'No llevan IVA. Usted trabajó para una empresa en Bélgica, y entonces el cliente declara el IVA. Esto se llama inversión del sujeto pasivo. ¿No hay casilla 49? Entonces hizo la nota de crédito en otro mes.';

  @override
  String get tutVatBehindTitle => '¿Qué hay detrás?';

  @override
  String get tutVatBehindBody =>
      'La casilla 59 es el IVA que puede deducir. Haga clic en esa fila para ver de dónde viene.';

  @override
  String get tutVatBehindHint =>
      'Verá las facturas de Voltaic Drives y de Ironbridge Frames. ¿No hay casilla 59, o solo una factura? Entonces las otras compras están en otro mes.';

  @override
  String get tutVatResultTitle => 'El resultado';

  @override
  String get tutVatResultBody =>
      'Cierre la ventana. La última fila es la casilla 72: este IVA se lo devuelven. ¡Hacienda le debe dinero a usted! Pulse Siguiente.';

  @override
  String get tutVatResultHint =>
      '¿Es la casilla 71? Entonces tiene que pagar. TradoCraft no envía la declaración: «Archivo para Intervat» crea el fichero que usted sube allí. Pida a su contable que revise la primera.';

  @override
  String get tutVatClientsTitle => 'El listado de clientes';

  @override
  String get tutVatClientsBody =>
      'Una vez al año, la administración del IVA también quiere conocer a sus clientes en Bélgica. Elija Listado de clientes (Bélgica) y, en Año natural, el año de la factura a Brightwheel.';

  @override
  String get tutVatClientsHint =>
      'Se abre en el año pasado, porque es el que normalmente se presenta. Un cliente aparece con más de 250 euros en un año.';

  @override
  String get tutVatListingTitle => 'Brightwheel aparece';

  @override
  String get tutVatListingBody =>
      'Hay una línea: Brightwheel, con 14.300 euros. Es la factura de 14.500 menos la nota de crédito de 200. Pulse Siguiente.';

  @override
  String get tutVatListingHint =>
      '¿Hay un aviso arriba? Entonces el año aún no ha terminado. El listado se presenta a más tardar el 31 de marzo del año siguiente. ¿Aparecen 14.500? Entonces hizo la nota de crédito en el año siguiente.';

  @override
  String get tutVatDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutVatDoneBody =>
      'No ha escrito ni un importe de IVA para esto: lo hicieron las facturas. A continuación: el cierre del ejercicio.';

  @override
  String get tutYearEndTitle => '¿Cómo fue el año?';

  @override
  String get tutYearEndSummary =>
      'Sombrero: finanzas. Prepare el cierre del ejercicio y vea el beneficio.';

  @override
  String get tutYearEndNeedsTitle => 'Primero el capítulo 16';

  @override
  String get tutYearEndNeedsBody =>
      'Este capítulo lee los libros, y (todavía) no hay en ellos ninguna factura de cliente. Termine antes el capítulo 16.';

  @override
  String get tutYearEndOpenTitle => 'Abrir los ejercicios';

  @override
  String get tutYearEndOpenBody =>
      'En Contabilidad, elija Ejercicios. Un ejercicio es el año de su contabilidad.';

  @override
  String get tutYearEndOpenHint =>
      'A menudo va de enero a diciembre, pero puede empezar en otro mes.';

  @override
  String get tutYearEndNextTitle => 'Añadir el año siguiente';

  @override
  String get tutYearEndNextBody =>
      'Pulse Nuevo ejercicio. TradoCraft propone el primer día después del último ejercicio. Pulse ACEPTAR.';

  @override
  String get tutYearEndNextHint =>
      'Sin un ejercicio siguiente, no puede contabilizar facturas después del último día de este.';

  @override
  String get tutYearEndOfficialTitle => 'Su contabilidad oficial';

  @override
  String get tutYearEndOfficialBody =>
      'Active TradoCraft es nuestra contabilidad oficial y pulse Guardar.';

  @override
  String get tutYearEndOfficialHint =>
      'En su propia empresa, pregunte antes a su contable. Si otro programa lleva su contabilidad oficial, el ejercicio se cierra allí.';

  @override
  String get tutYearEndCloseTitle => 'Cerrar el ejercicio';

  @override
  String get tutYearEndCloseBody =>
      'Haga clic en el ejercicio de sus facturas para abrirlo y pulse Cerrar el ejercicio. Todavía no pasa nada: primero ve lo que hará.';

  @override
  String get tutYearEndCloseHint =>
      '¿No sabe cuál es? El otro no tiene ingresos.';

  @override
  String get tutYearEndResultTitle => 'El beneficio';

  @override
  String get tutYearEndResultBody =>
      'Ve lo que entró, lo que costó y el beneficio que queda: más de 12.000 euros. Va a Retained earnings, el beneficio que se queda en la empresa. Pulse Cancelar y después Siguiente.';

  @override
  String get tutYearEndResultHint =>
      '¿El ejercicio todavía no ha terminado? Entonces no puede cerrarlo ahora, y es correcto. Después del último día, pulse el mismo botón: sus meses se cierran y nadie los cambia por error.';

  @override
  String get tutYearEndDoneTitle => 'Lo que ha aprendido';

  @override
  String get tutYearEndDoneBody =>
      'Un botón, y el ejercicio está listo para su contable. A continuación: lo que cuesta de verdad su mercancía.';

  @override
  String get tutLandedTitle => '¿Cuánto costó de verdad?';

  @override
  String get tutLandedSummary =>
      'Sombrero: comprador. Haga que la factura del transporte forme parte de lo que cuesta su mercancía, y vea cuánto vale su stock.';

  @override
  String get tutLandedNeedsTitle => 'Primero el capítulo 6';

  @override
  String get tutLandedNeedsBody =>
      'Este capítulo necesita la mercancía del capítulo 6 en su almacén, y (todavía) no está. Termine antes el capítulo 6.';

  @override
  String get tutLandedInvoiceTitle => 'Una factura por el transporte';

  @override
  String get tutLandedInvoiceBody =>
      'Voltaic Drives envía una factura por el transporte de su pedido. En Finanzas, cree una factura de proveedor para Voltaic, número TUT-INV-004, deje el pedido vacío y añada una línea: descripción Transporte, cantidad 1, precio unitario 180. Después guarde.';

  @override
  String get tutLandedInvoiceHint =>
      '¿Le envía una factura el transportista, o la aduana? Funciona igual: la factura puede venir de cualquier proveedor.';

  @override
  String get tutLandedApproveTitle => 'Apruébela con un motivo';

  @override
  String get tutLandedApproveBody =>
      'Aquí tampoco hay un pedido con el que comparar. Pulse Aprobar e indique un motivo, por ejemplo transporte de nuestro pedido.';

  @override
  String get tutLandedChooseTitle => '¿Qué mercancía trajo?';

  @override
  String get tutLandedChooseBody =>
      'En la línea de la factura, pulse Repartir entre recepciones. Marque las dos entregas, elija Cantidad y pulse Mostrar el reparto.';

  @override
  String get tutLandedChooseHint =>
      'Valor da más a la mercancía cara, y Peso a la mercancía pesada. Para Peso, cada producto necesita un peso. ¿Ya lo repartió de otra manera? Pulse primero Deshacer en la factura.';

  @override
  String get tutLandedBookTitle => 'Dos euros por pieza';

  @override
  String get tutLandedBookBody =>
      '180 euros para 90 piezas: cada pieza lleva 2 euros. Mire las columnas y pulse Repartir entre recepciones.';

  @override
  String get tutLandedBookHint =>
      '¿No son 2 euros por pieza? Pulse Atrás, marque las dos entregas y elija Cantidad. ¿Ya está contabilizado? Pulse Deshacer en la factura y repártalo de nuevo.';

  @override
  String get tutLandedResultTitle => '¿Todavía en stock, o ya salió?';

  @override
  String get tutLandedResultBody =>
      'La mercancía que sigue en su almacén vale ahora más. Para la mercancía que ya salió, el importe es una diferencia de precio: un gasto, porque su stock ya no está. Pulse Siguiente.';

  @override
  String get tutLandedResultHint =>
      '¿Entregas equivocadas? Pulse Deshacer. El importe vuelve a ser un gasto, y puede repartirlo de otra manera.';

  @override
  String get tutLandedValueTitle => '¿Cuánto vale su stock?';

  @override
  String get tutLandedValueBody =>
      'Vaya a Existencias y pulse Valor del stock. Esta página muestra lo que ha costado la mercancía de su almacén, por producto y en total.';

  @override
  String get tutLandedValueHint =>
      '¿No ve ese botón? Entonces no tiene permiso para ver los precios de coste. Un administrador puede cambiarlo.';

  @override
  String get tutLandedMotorTitle => 'Un motor cuesta 122 euros';

  @override
  String get tutLandedMotorBody =>
      'Arriba está el valor total de su stock. Busque debajo el 3-Phase AC Motor: su coste medio es ahora de 122 euros, y no los 120 del pedido. Púlselo para ver por qué.';

  @override
  String get tutLandedMotorHint =>
      '¿Su contable le pide el valor del stock a final de año? Pulse la fecha de arriba y elija el último día del año pasado. Después elija hoy otra vez: el motor todavía no estaba.';

  @override
  String get tutLandedWhyTitle => '¿Qué cambió el coste?';

  @override
  String get tutLandedWhyBody =>
      'En Precio de coste ve todo lo que lo ha cambiado, lo más reciente primero. Los costes adicionales, de su factura TUT-INV-004, llevaron el coste medio de 120 a 122 euros. Pulse Siguiente.';

  @override
  String get tutLandedDoneTitle => 'El precio completo';

  @override
  String get tutLandedDoneBody =>
      'El precio del pedido no es todo el precio, y ahora sabe dónde ver el resto. Ahora le toca al almacén: los motores que pidió en el capítulo 26 están en camino.';

  @override
  String get tutPutAwayTitle => '¿Adónde va la mercancía?';

  @override
  String get tutPutAwaySummary =>
      'Sombrero: almacén. Reciba los motores en la puerta y deje que una regla diga a qué estantería van.';

  @override
  String get tutPutAwayNeedsTitle => 'Primero el capítulo 26';

  @override
  String get tutPutAwayNeedsBody =>
      'Este capítulo necesita los motores que pidió en el capítulo 26, y (todavía) no hay un pedido aprobado para ellos. Termine antes el capítulo 26.';

  @override
  String get tutPutAwayPlacesTitle => 'Una puerta y una estantería';

  @override
  String get tutPutAwayPlacesBody =>
      'Hasta ahora todo estaba en un solo lugar grande: MAIN. Vaya a Existencias y pulse Almacenes. En el almacén MAIN, pulse el icono Nueva ubicación y cree la ubicación IN. Hágalo otra vez para M-01, la estantería de los motores.';

  @override
  String get tutPutAwayPlacesHint =>
      'El código tiene que ser exactamente IN y M-01: los pasos siguientes los usan. Cada ubicación recibe su propio código de barras, que puede imprimir como etiqueta.';

  @override
  String get tutPutAwayReceivingTitle => 'Aquí llega la mercancía';

  @override
  String get tutPutAwayReceivingBody =>
      'Pulse la ubicación IN. Elija Recepción como Tipo y guarde. TradoCraft sabe ahora que allí llega mercancía que todavía hay que ubicar.';

  @override
  String get tutPutAwayReceivingHint =>
      'M-01 sigue siendo Almacenaje: allí se guarda la mercancía. ¿También convirtió M-01 en ubicación de recepción? Púlsela, elija Almacenaje y guarde.';

  @override
  String get tutPutAwayRuleTitle => 'Los motores van a M-01';

  @override
  String get tutPutAwayRuleBody =>
      'Vuelva a Existencias, pulse Ubicar y luego Reglas de ubicación. Pulse Nueva regla. Elija Producto en Para, busque MOT-3P-055, elija M-01 en Hacia y guarde.';

  @override
  String get tutPutAwayRuleHint =>
      'Una regla también puede ser para toda una familia de productos, o para todo. La regla del producto va primero. ¿Ve otro almacén? Elija MAIN arriba.';

  @override
  String get tutPutAwayReceiveTitle => 'Ya están los motores';

  @override
  String get tutPutAwayReceiveBody =>
      'El camión está en la puerta con los 13 motores del capítulo 26. Abra el pedido de compra, pulse Recibir mercancía y mire el destino: TradoCraft ya eligió IN. Pulse otra vez Recibir mercancía.';

  @override
  String get tutPutAwayReceiveHint =>
      'Si el destino está vacío, elija MAIN/IN. TradoCraft solo lo elige cuando hay una única ubicación de recepción.';

  @override
  String get tutPutAwayListTitle => '¿Qué falta por ubicar?';

  @override
  String get tutPutAwayListBody =>
      'Vaya a Existencias y pulse Ubicar. Ahí están los motores: están en IN, y la regla dice que van a M-01.';

  @override
  String get tutPutAwayListHint =>
      '¿No hay nada? Entonces los motores se recibieron en otra ubicación. Páselos a IN con Traspasar en la página de existencias del motor, y abra Ubicar de nuevo.';

  @override
  String get tutPutAwayGoodsTitle => 'Escanee los motores';

  @override
  String get tutPutAwayGoodsBody =>
      'Tome los motores y escanee uno: escriba MOT-3P-055 en el campo de escaneo y pulse Intro. TradoCraft le dice adónde ir.';

  @override
  String get tutPutAwayGoodsHint =>
      'También puede pulsar los motores en la lista. Si ubica menos, cambie la cantidad.';

  @override
  String get tutPutAwayRackTitle => 'Escanee la estantería';

  @override
  String get tutPutAwayRackBody =>
      'Está delante de M-01. Escanee su etiqueta: escriba MAIN-M-01 y pulse Intro. Con eso el movimiento queda registrado y no tiene que pulsar nada más.';

  @override
  String get tutPutAwayRackHint =>
      '¿Está llena la estantería? Escanee otra. TradoCraft la muestra primero, y registra cuando la escanea por segunda vez.';

  @override
  String get tutPutAwayStockTitle => 'Todos los encuentran';

  @override
  String get tutPutAwayStockBody =>
      'Esta es la página de existencias del motor. En Existencias por ubicación ve qué motores están en M-01 y cuáles siguen en MAIN. Pulse Siguiente.';

  @override
  String get tutPutAwayDoneTitle => 'Cada cosa en su sitio';

  @override
  String get tutPutAwayDoneBody =>
      'Nadie tiene que recordar adónde van los motores: la regla lo sabe. Pero la estantería está lejos de la producción, y eso cuesta muchos pasos. El próximo capítulo le pone remedio.';

  @override
  String get tutReplenishTitle => 'El estante está casi vacío';

  @override
  String get tutReplenishSummary =>
      'Sombrero: almacén. Cree un estante con motores cerca de la producción y rellénelo desde la estantería antes de que se vacíe.';

  @override
  String get tutReplenishNeedsTitle => 'Primero el capítulo 33';

  @override
  String get tutReplenishNeedsBody =>
      'Este capítulo necesita motores libres en una ubicación de almacenaje del almacén MAIN, y (todavía) no los hay. Termine antes el capítulo 33.';

  @override
  String get tutReplenishShelfTitle => 'Un estante cercano';

  @override
  String get tutReplenishShelfBody =>
      'La estantería M-01 está lejos, y la producción necesita motores todo el día. Un pequeño estante cercano ahorra muchos pasos. Vaya a Existencias y pulse Almacenes. En el almacén MAIN, pulse el icono Nueva ubicación y cree la ubicación P-01.';

  @override
  String get tutReplenishShelfHint =>
      'El código tiene que ser exactamente P-01: los pasos siguientes lo usan.';

  @override
  String get tutReplenishPickingTitle => 'Un sitio de donde recoger';

  @override
  String get tutReplenishPickingBody =>
      'Pulse la ubicación P-01. Elija Picking como Tipo y guarde. Los pedidos toman ahora su mercancía primero de este estante.';

  @override
  String get tutReplenishPickingHint =>
      'Al menos con mercancía de la misma fecha de caducidad: lo que caduca antes sigue saliendo antes.';

  @override
  String get tutReplenishLevelTitle => 'Al menos 4, como mucho 10';

  @override
  String get tutReplenishLevelBody =>
      'Vuelva a Existencias, pulse Reponer ubicaciones de picking y luego Mínimo y máximo. Pulse Añadir producto. Busque MOT-3P-055, elija P-01 como ubicación de picking, 4 como mínimo y 10 como máximo, y guarde.';

  @override
  String get tutReplenishLevelHint =>
      'Por debajo del mínimo, TradoCraft propone llenar el estante hasta el máximo. Así nadie camina por un solo motor. ¿Ve otro almacén? Elija MAIN arriba.';

  @override
  String get tutReplenishListTitle => '¿Qué hay que rellenar?';

  @override
  String get tutReplenishListBody =>
      'Vaya a Existencias y pulse Reponer ubicaciones de picking. El estante está vacío, así que está en la lista: 10 motores, de M-01 a P-01.';

  @override
  String get tutReplenishListHint =>
      '¿Dice que no hay suficiente libre en almacenaje? Entonces los motores están reservados para pedidos, o todavía hay que ubicarlos.';

  @override
  String get tutReplenishGoodsTitle => 'Tome los motores';

  @override
  String get tutReplenishGoodsBody =>
      'Vaya a la estantería y escanee un motor: escriba MOT-3P-055 en el campo de escaneo y pulse Intro. TradoCraft le dice de dónde tomarlo y adónde llevarlo.';

  @override
  String get tutReplenishGoodsHint =>
      '¿Está ante una estantería y no sabe qué tomar allí? Escanéela: TradoCraft lo muestra. También puede pulsar los motores en la lista.';

  @override
  String get tutReplenishFillTitle => 'Llene el estante';

  @override
  String get tutReplenishFillBody =>
      'Llévelos al estante y escanee su etiqueta: escriba MAIN-P-01 y pulse Intro. Con eso el movimiento queda registrado.';

  @override
  String get tutReplenishFillHint =>
      '¿Toma más o menos? Cambie la cantidad antes de escanear el estante. Mientras haya menos de 4, sigue en la lista.';

  @override
  String get tutReplenishStockTitle => 'Al alcance de la mano';

  @override
  String get tutReplenishStockBody =>
      'Esta es la página de existencias del motor. En Existencias por ubicación ve los motores en P-01. El total no ha cambiado: solo se han trasladado. Pulse Siguiente.';

  @override
  String get tutReplenishDoneTitle => 'Nunca un estante vacío';

  @override
  String get tutReplenishDoneBody =>
      'Mire una vez al día la lista Reponer ubicaciones de picking, y el estante estará lleno antes de que alguien vaya para nada. Pero no solo aquí hacen falta motores: el otro almacén también los pide. Ese es el próximo capítulo.';

  @override
  String get tutTransferTitle => 'En camino';

  @override
  String get tutTransferSummary =>
      'Sombrero: almacén. Envíe motores al otro almacén y recíbalos allí en dos partes.';

  @override
  String get tutTransferNeedsTitle => 'Motores y dos almacenes';

  @override
  String get tutTransferNeedsBody =>
      'Este capítulo necesita seis motores libres en un mismo sitio del almacén MAIN, y el almacén de repuestos TUT del capítulo 21. Uno de los dos (todavía) no está. Termine antes los capítulos 21 y 33.';

  @override
  String get tutTransferCreateTitle => 'De MAIN a TUT';

  @override
  String get tutTransferCreateBody =>
      'El almacén de repuestos, TUT, pide seis motores. Vaya a Existencias, pulse Traslados entre almacenes y luego Nuevo traslado. Elija MAIN en Desde y TUT en Hacia, y pulse Nuevo traslado.';

  @override
  String get tutTransferCreateHint =>
      'Un traslado es una lista de mercancía que viaja junta. Previsto el no es obligatorio, pero con una fecha TradoCraft muestra qué mercancía llega tarde.';

  @override
  String get tutTransferGoodsTitle => 'Seis motores';

  @override
  String get tutTransferGoodsBody =>
      'Pulse Añadir mercancía y busque MOT-3P-055. En Se toma de, elija una ubicación con al menos 6, escriba 6 y pulse Añadir mercancía.';

  @override
  String get tutTransferGoodsHint =>
      'También puede escanear: primero la ubicación, luego cada motor. ¿Es otro número que 6? Quite la línea con la papelera y añada los motores de nuevo.';

  @override
  String get tutTransferSendTitle => 'Sale la furgoneta';

  @override
  String get tutTransferSendBody =>
      'Pulse Enviar, y otra vez Enviar. Los motores salen ahora del almacén.';

  @override
  String get tutTransferSendHint =>
      'Mientras no lo envíe, puede cambiarlo todo o anular el traslado.';

  @override
  String get tutTransferUnderwayTitle => 'Ni aquí ni allí';

  @override
  String get tutTransferUnderwayBody =>
      'Esta es la página de existencias del motor. Los motores enviados ya no están en MAIN, y todavía no en TUT. Arriba, en En camino, los ve. Así no se pierde nada entre dos edificios. Pulse Siguiente.';

  @override
  String get tutTransferPartTitle => 'Solo cinco en la caja';

  @override
  String get tutTransferPartBody =>
      'Llega la furgoneta, y usted cuenta cinco motores. Abra el traslado, escriba 5 en los motores, elija MAIN en Se recibe en, y pulse Recibir.';

  @override
  String get tutTransferPartHint =>
      'MAIN es también el nombre de una ubicación del almacén TUT. También puede escanear cada motor: TradoCraft cuenta con usted.';

  @override
  String get tutTransferRestTitle => 'El último';

  @override
  String get tutTransferRestBody =>
      'El sexto motor sigue en camino: TradoCraft lo recuerda. Un día después llega. Pulse Ha llegado todo y luego Recibir.';

  @override
  String get tutTransferRestHint =>
      '¿Algo no llega nunca? Entonces lo da por perdido, con el motivo. Y con Devolver vuelve al sitio de donde salió.';

  @override
  String get tutTransferStockTitle => 'Han llegado bien';

  @override
  String get tutTransferStockBody =>
      'En la página de existencias ve ahora en TUT/MAIN los motores que llegaron, y ya no hay nada en camino. Pulse Siguiente.';

  @override
  String get tutTransferDoneTitle => 'Nada se pierde en el camino';

  @override
  String get tutTransferDoneBody =>
      'Entre la salida y la llegada, la mercancía también tiene un sitio: en camino. Quien la busca, la encuentra. Pero ¿está de verdad en la estantería lo que dice el sistema? Lo verá en el próximo capítulo.';

  @override
  String get tutCycleTitle => 'Contar un poco cada día';

  @override
  String get tutCycleSummary =>
      'Deje que TradoCraft planifique los recuentos, cuente dos veces un número equivocado y vea si el stock es exacto.';

  @override
  String get tutCycleNeedsTitle => 'Primero: motores en MAIN';

  @override
  String get tutCycleNeedsBody =>
      'Este capítulo necesita motores en el almacén MAIN. (Todavía) no están. Termine primero el capítulo 33.';

  @override
  String get tutCyclePlanTitle => 'Se acabó el día de inventario';

  @override
  String get tutCyclePlanBody =>
      'Contar todo el almacén una vez al año detiene todo el trabajo. Un poco cada día es mejor. Vaya a Existencias y pulse Inventarios, luego Recuentos planificados y Ajustes. Compruebe que el interruptor de arriba está activado y que pone 5 en % del stock, y guarde.';

  @override
  String get tutCyclePlanHint =>
      '¿Ve otro almacén? Elija primero MAIN arriba. Los ajustes dicen cada cuánto se cuenta cada clase, y a partir de qué diferencia se vuelve a contar.';

  @override
  String get tutCycleClassesTitle => 'A, B y C';

  @override
  String get tutCycleClassesBody =>
      'TradoCraft ha hecho tres clases, según el valor de lo que se consumió. En la clase A están los motores y las cintas transportadoras: la mayor parte del dinero, así que se cuentan cada 30 días. Los variadores son B. El PLC es C: una vez al año basta. Pulse Siguiente.';

  @override
  String get tutCycleClassesHint =>
      'También puede elegir usted la clase de un producto, en la lista de esta página.';

  @override
  String get tutCycleNowTitle => 'El recuento de hoy';

  @override
  String get tutCycleNowBody =>
      'A partir de ahora, TradoCraft mira cada día laborable qué hay que contar y crea un recuento con ello. No tiene que esperar: pulse Crear un recuento ahora.';

  @override
  String get tutCycleNowHint =>
      'En la lista hay algo de cada clase a la que le toca. El siguiente recuento planificado solo llega cuando este está contabilizado.';

  @override
  String get tutCycleFirstTitle => '¿Dos motores?';

  @override
  String get tutCycleFirstBody =>
      'En la estantería solo ve 2 motores. Escriba 2 en los motores. En los demás productos, escriba el número que aparece en Esperado. Luego pulse Comprobar.';

  @override
  String get tutCycleFirstHint =>
      '¿2 motores no difieren de lo esperado? Entonces escriba un número claramente demasiado bajo. Los compañeros que no administran el stock no ven lo que se espera, así que tienen que contar de verdad.';

  @override
  String get tutCycleSecondTitle => 'Volver a contar';

  @override
  String get tutCycleSecondBody =>
      'La diferencia es demasiado grande, así que TradoCraft pide un segundo recuento. Mira detrás de la caja, y allí está el tercer motor. Escriba en los motores el número esperado, pulse Contabilizar inventario y confirme.';

  @override
  String get tutCycleSecondHint =>
      'Vale el segundo recuento. ¿Sigue habiendo una diferencia? Entonces la contabilización corrige el stock.';

  @override
  String get tutCycleAccuracyTitle => '¿Es exacto el stock?';

  @override
  String get tutCycleAccuracyBody =>
      'Vuelva a Inventarios y pulse Exactitud del stock. Aquí ve cuántas de las líneas contadas eran correctas. Los motores cuentan como correctos, gracias al segundo recuento. Abajo está la cinta transportadora que faltaba en el capítulo 20. Pulse Siguiente.';

  @override
  String get tutCycleDoneTitle => 'Un stock en el que confiar';

  @override
  String get tutCycleDoneBody =>
      'Contar un poco cada día, y más a menudo donde está el dinero: así el stock sigue siendo correcto todo el año. En el próximo capítulo, un proveedor llama con malas noticias sobre mercancías que usted ya vendió.';

  @override
  String get tutRecallTitle => 'Retirar un lote malo';

  @override
  String get tutRecallSummary =>
      'Un lote resulta ser malo: bloquéelo, vea qué clientes lo tienen y contacte con todos.';

  @override
  String get tutRecallGoodsTitle => 'Malas noticias sobre un lote';

  @override
  String get tutRecallGoodsBody =>
      'Llama Voltaic. Los sensores de luz del lote LS-2024-07 fallan cuando se calientan. Una parte ya se vendió. El botón de abajo pone esos sensores en TradoCraft: entraron 20, 6 fueron a Brightwheel y 4 a Alpha Installaties.';

  @override
  String get tutRecallGoodsHint =>
      'El botón crea el producto TUT-SENSOR, que se lleva por lotes, y pone un lote en el almacén TUT. Un lote es un grupo de mercancías fabricadas juntas que comparten un número. Después envía dos pedidos.';

  @override
  String get tutRecallGoodsAction => 'Preparar los sensores';

  @override
  String get tutRecallOpenTitle => 'Busque el lote';

  @override
  String get tutRecallOpenBody =>
      'Vaya a Existencias y pulse Lotes. Abra el lote LS-2024-07. Verá que quedan 10 sensores.';

  @override
  String get tutRecallOpenHint =>
      '¿No lo ve? Escriba LS-2024 en el campo de búsqueda.';

  @override
  String get tutRecallBlockTitle => 'Primero, detenerlo';

  @override
  String get tutRecallBlockBody =>
      'Nadie debe enviar los 10 sensores que quedan. Pulse Bloquear, escriba Falla con el calor como motivo y pulse Bloquear otra vez.';

  @override
  String get tutRecallBlockHint =>
      'Un lote bloqueado no se puede reservar, enviar ni usar, esté donde esté. Solo un administrador de existencias puede liberarlo.';

  @override
  String get tutRecallTraceTitle => '¿Quién tiene los demás?';

  @override
  String get tutRecallTraceBody =>
      'Pulse Trazabilidad. TradoCraft sigue el lote: qué entró, qué salió y qué clientes lo recibieron. Verá Alpha Installaties y Brightwheel. Pulse Siguiente.';

  @override
  String get tutRecallTraceHint =>
      '¿Se montaron los sensores en algo con su propio número de lote o de serie? Entonces el rastro sigue desde allí, hasta quien lo tiene. Si puede faltar alguien, se indica.';

  @override
  String get tutRecallCallTitle => 'Pida que los devuelvan';

  @override
  String get tutRecallCallBody =>
      'En esta página, pulse Retirar los productos. Escriba Falla con el calor como motivo y pulse Retirar los productos otra vez. TradoCraft crea una retirada, con los dos clientes y lo que recibió cada uno.';

  @override
  String get tutRecallCallHint =>
      'Una retirada guarda esta lista, para que no se olvide a nadie. Un solo número de serie se retira de la misma manera.';

  @override
  String get tutRecallPhoneTitle => 'Alpha al teléfono';

  @override
  String get tutRecallPhoneBody =>
      'Usted llama a Alpha Installaties, que devuelve hoy sus 4 sensores. Pulse el lápiz junto a Alpha Installaties. Escriba Llamado, los devuelve como nota, active Resuelto y guarde.';

  @override
  String get tutRecallPhoneHint =>
      '¿Eligió Brightwheel por error? Pulse el lápiz junto a Brightwheel y desactive Resuelto.';

  @override
  String get tutRecallWriteTitle => 'Un correo a los demás';

  @override
  String tutRecallWriteBody(String goods) {
    return 'Brightwheel no contesta al teléfono. Pulse Escribir a los clientes. Como asunto, escriba Please send back your sensors. Como mensaje, escriba You received: $goods y pulse Guardar y previsualizar.';
  }

  @override
  String tutRecallWriteHint(String goods) {
    return 'TradoCraft sustituye $goods por lo que recibió cada cliente. ¿La vista previa dice que falta algo? Brightwheel recibe el texto en su propio idioma, así que elíjalo primero en Idioma.';
  }

  @override
  String get tutRecallSendTitle => 'Leer y luego enviar';

  @override
  String get tutRecallSendBody =>
      'Abra Brightwheel en la vista previa: ahí están los 6 sensores, con su lote y su albarán. Alpha no está en la lista, porque ya está resuelto. Pulse Confirmar el envío y después Poner en cola.';

  @override
  String get tutRecallSendHint =>
      'Nada sale de verdad de este entorno de práctica. Una retirada también llega a los clientes que se dieron de baja de los envíos, porque tienen que saberlo.';

  @override
  String get tutRecallAnswerTitle => 'Brightwheel responde';

  @override
  String get tutRecallAnswerBody =>
      'Brightwheel también devuelve los sensores. Un correo enviado no lo dice, así que dígalo usted. Vuelva a la retirada, pulse el lápiz junto a Brightwheel, active Resuelto y guarde.';

  @override
  String get tutRecallAnswerHint =>
      'La retirada muestra para cada cliente si se envió el correo y qué se acordó.';

  @override
  String get tutRecallCloseTitle => 'Todos están avisados';

  @override
  String get tutRecallCloseBody =>
      '2 de 2 resueltos. Solo ahora puede pulsar Cerrar la retirada.';

  @override
  String get tutRecallCloseHint =>
      'Mientras un cliente espere, la retirada no se puede cerrar. ¿Pone que el correo a Brightwheel no se envió? Este entorno de práctica no envía correos por sí mismo, y TradoCraft detiene un correo en espera si el cliente ya está resuelto.';

  @override
  String get tutRecallDoneTitle => 'No se olvidó a nadie';

  @override
  String get tutRecallDoneBody =>
      'De una llamada a dos clientes que saben qué hacer, en unos minutos. A continuación: mirar hacia delante, a lo que va a vender.';

  @override
  String get tutAheadTitle => 'Mirar hacia delante';

  @override
  String get tutAheadSummary =>
      'Sombrero: planificación. Nadie ha pedido nada todavía, pero usted sabe que llegará. Compre y fabrique a tiempo, también cuando el proveedor cierra.';

  @override
  String get tutAheadForecastTitle => '¿Qué va a vender?';

  @override
  String get tutAheadForecastBody =>
      'Brightwheel sigue creciendo. Usted espera vender 20 cintas transportadoras dentro de dos meses. Abra Propuestas de planificación, pulse Previsiones de venta y después Nueva previsión. Elija CONV-BELT-1M, tome como primer período el mes siguiente al próximo, escriba 20 y guarde.';

  @override
  String get tutAheadForecastHint =>
      'Una previsión es lo que usted espera, no un pedido. ¿Eligió otro mes u otra cantidad? Elimine la previsión con la papelera y añada una nueva.';

  @override
  String get tutAheadRunTitle => 'Deje que TradoCraft calcule';

  @override
  String get tutAheadRunBody =>
      'Vuelva a las propuestas de planificación y pulse Ejecutar la planificación. TradoCraft cuenta ahora también lo que usted espera vender.';

  @override
  String get tutAheadRunHint =>
      'La planificación mira 90 días hacia delante, y el mes de su previsión entra en ese plazo.';

  @override
  String get tutAheadReadTitle => 'Antes de que nadie pida';

  @override
  String get tutAheadReadBody =>
      'Fabricar 20 cintas transportadoras y comprar 20 motores y 18 variadores: quedan 2 en stock. Pero mire los motores. El día para pedirlos y el día en que se necesitan son el mismo, porque TradoCraft aún no sabe quién los entrega. Pulse Siguiente.';

  @override
  String get tutAheadReadHint =>
      '¿Ve otras cantidades? Entonces ha fabricado, comprado o usado algo más que en la historia. No pasa nada.';

  @override
  String get tutAheadSupplierTitle => '¿Quién entrega los motores?';

  @override
  String get tutAheadSupplierBody =>
      'Usted compra los motores a Voltaic. Abra Compras, después Proveedores, y elija Voltaic Drives Ltd.';

  @override
  String get tutAheadSupplierHint =>
      'Dos proveedores venden este motor. Voltaic es más barato, e Ironbridge es más rápido.';

  @override
  String get tutAheadPreferredTitle => 'Siempre Voltaic';

  @override
  String get tutAheadPreferredBody =>
      'En la lista de precios, pulse el lápiz junto a MOT-3P-055. El plazo de entrega es de 14 días. Active Proveedor preferido y guarde.';

  @override
  String get tutAheadPreferredHint =>
      'Un producto tiene un solo proveedor preferido. La planificación toma de ahí el plazo y el precio, y ya no pregunta a quién se lo compra.';

  @override
  String get tutAheadAgainTitle => 'Calcular otra vez';

  @override
  String get tutAheadAgainBody =>
      'Vuelva a las propuestas de planificación y pulse otra vez Ejecutar la planificación. Fíjese en la fecha de la línea de los motores.';

  @override
  String get tutAheadAgainHint =>
      'El plazo cuenta los días en que el proveedor trabaja, así que 14 días son casi tres semanas.';

  @override
  String get tutAheadClosedTitle => 'Voltaic cierra una semana';

  @override
  String get tutAheadClosedBody =>
      'Los motores hay que pedirlos ahora unas tres semanas antes. Pero Voltaic escribe que ese mes cierra, del 10 al 16. Abra Voltaic, pulse Añadir cierre, elija esos días del mes anterior a su previsión y guarde.';

  @override
  String get tutAheadClosedHint =>
      '¿Guardó otros días? Elimine el cierre con la papelera y añádalo de nuevo.';

  @override
  String get tutAheadEarlierTitle => 'Alrededor de la semana cerrada';

  @override
  String get tutAheadEarlierBody =>
      'Ejecute otra vez la planificación. Una semana cerrada no cuenta, así que los motores hay que pedirlos una semana antes.';

  @override
  String get tutAheadEarlierHint =>
      'En el proveedor también puede elegir los días en que acepta pedidos. La planificación nunca propone pedir otro día.';

  @override
  String get tutAheadOrderTitle => 'El primer pedido de verdad';

  @override
  String get tutAheadOrderBody =>
      'Los motores se han adelantado una semana, y usted lo sabe a tiempo. Y ahí está ya Brightwheel, con un pedido de 5 cintas transportadoras en el mes de su previsión. El botón de abajo lo pone en TradoCraft.';

  @override
  String get tutAheadOrderHint =>
      'El botón crea un presupuesto, lo convierte en pedido y lo confirma. Las cintas tienen que estar el día 10 de ese mes.';

  @override
  String get tutAheadOrderAction => 'Aceptar el pedido';

  @override
  String get tutAheadSoldTitle => 'Nada cuenta dos veces';

  @override
  String get tutAheadSoldBody =>
      'Abra de nuevo Previsiones de venta. Pedido: 5, aún previsto: 15. El pedido gasta una parte de la previsión, así que sigue fabricando 20 y no 25. Pulse Siguiente.';

  @override
  String get tutAheadSoldHint =>
      'Un pedido cuenta para el período en que hay que entregarlo.';

  @override
  String get tutAheadAutomaticTitle => 'Cada mañana, solo';

  @override
  String get tutAheadAutomaticBody =>
      'Abra Propuestas de planificación y pulse Planificación automática. Active Planificar automáticamente y guarde. Desde ahora, TradoCraft calcula cada día laborable, antes de que usted llegue.';

  @override
  String get tutAheadAutomaticHint =>
      'La página muestra cuándo será la próxima vez. En este entorno de práctica quizá no ocurra nada en ese momento, porque el programa que lo hace normalmente no está en marcha aquí.';

  @override
  String get tutAheadDoneTitle => 'Va por delante';

  @override
  String get tutAheadDoneBody =>
      'Lo que usted espera, lo que está pedido y cuándo cierra un proveedor: TradoCraft lo tiene todo en cuenta, y usted decide. A continuación: ¿quién lo fabrica todo y cuánto cuesta ese trabajo?';

  @override
  String get tutBenchesTitle => 'Bancos y pasos de trabajo';

  @override
  String get tutBenchesSummary =>
      'Sombrero: planificador de producción. Diga a TradoCraft dónde se fabrica una cinta transportadora, en qué pasos y cuánto tarda. Así sabrá cuánto cuesta el trabajo.';

  @override
  String get tutBenchesNeedsTitle => 'Primero el capítulo 1';

  @override
  String get tutBenchesNeedsBody =>
      'Este capítulo necesita la cinta transportadora CONV-BELT-1M con su lista de materiales, y no la ha encontrado. Termine antes el capítulo 1 (Cintas transportadoras y motores).';

  @override
  String get tutBenchesFirstTitle => 'El primer banco';

  @override
  String get tutBenchesFirstBody =>
      'Las piezas de una cinta transportadora cuestan dinero, pero el trabajo también. Abra Producción, luego Puestos de trabajo, y pulse Añadir puesto de trabajo. Código BENCH-1, nombre Banco de montaje 1, coste por hora 45. Guarde.';

  @override
  String get tutBenchesFirstHint =>
      'Un puesto de trabajo es un lugar donde se trabaja: un banco, una máquina o un equipo. ¿Ha guardado otro código u otro coste? Corríjalo con el lápiz.';

  @override
  String get tutBenchesSecondTitle => 'Y un segundo';

  @override
  String get tutBenchesSecondBody =>
      'En el taller hay dos bancos. Añada el otro de la misma manera: código BENCH-2, nombre Banco de montaje 2, coste por hora 45.';

  @override
  String get tutBenchesSecondHint =>
      'Sin horario propio, un banco trabaja de lunes a viernes, ocho horas al día. Con el reloj de la línea puede cambiarlo.';

  @override
  String get tutBenchesRevisionTitle => 'Una nueva revisión';

  @override
  String get tutBenchesRevisionBody =>
      'Abra CONV-BELT-1M, vaya a Lista de materiales y pulse Nueva revisión. Empieza con el mismo motor y el mismo variador.';

  @override
  String get tutBenchesRevisionHint =>
      'Una revisión en uso no se puede cambiar: así una orden muestra siempre cómo se fabricó de verdad. Por eso trabaja en un borrador.';

  @override
  String get tutBenchesStepsTitle => '¿Cómo se fabrica una?';

  @override
  String get tutBenchesStepsBody =>
      'En Ruta de fabricación, pulse dos veces Añadir operación. Primero Montar: preparación 60, duración por unidad 60. Luego Prueba: preparación 0, duración por unidad 15. Las dos en BENCH-1. Pulse Guardar borrador.';

  @override
  String get tutBenchesStepsHint =>
      'La preparación es el tiempo para dejar listo el banco, una vez por orden. La duración por unidad es el tiempo para cada cinta transportadora. El paso termina cuando estos números y el banco son correctos.';

  @override
  String get tutBenchesActivateTitle => 'A partir de ahora';

  @override
  String get tutBenchesActivateBody =>
      'Pulse Activar. Cada nueva orden de producción de esta cinta transportadora recibe estos dos pasos.';

  @override
  String get tutBenchesActivateHint =>
      'Las órdenes que ya estaban liberadas conservan la revisión con la que empezaron.';

  @override
  String get tutBenchesCostTitle => '¿Cuánto cuesta el trabajo?';

  @override
  String get tutBenchesCostBody =>
      'Pulse Cálculo de costes. La mano de obra de una cinta transportadora cuesta 101,25 euros. Escriba ahora 10 como cantidad y pulse Calcular: solo 60,75 euros de mano de obra por unidad, porque prepara el banco una sola vez. Cierre la ventana y pulse Siguiente.';

  @override
  String get tutBenchesCostHint =>
      'El motor y el variador solo cuentan si tienen un coste estándar. Si no, el material está a 0 y lo dice la lista de abajo.';

  @override
  String get tutBenchesBuildTitle => 'Fabrique una';

  @override
  String get tutBenchesBuildBody =>
      'Abra Producción y pulse Fabricar para stock. Elija CONV-BELT-1M, deje la cantidad en 1 y libere.';

  @override
  String get tutBenchesBuildHint =>
      'Este capítulo cuenta con una sola cinta transportadora. ¿Ha liberado otra cantidad? Entonces libere otra orden, para 1.';

  @override
  String get tutBenchesStartTitle => 'Inicie el primer paso';

  @override
  String get tutBenchesStartBody =>
      'La orden muestra ahora dos operaciones, cada una con su banco, sus minutos y su día. Pulse el botón de inicio de Montar.';

  @override
  String get tutBenchesStartHint =>
      'El primer paso que se inicia también inicia la orden.';

  @override
  String get tutBenchesFinishTitle => 'Ha tardado más';

  @override
  String get tutBenchesFinishBody =>
      'Estaban previstas dos horas, pero un tornillo estaba atascado. Pulse la marca de verificación de Montar, cambie los minutos a 150 y termine el paso.';

  @override
  String get tutBenchesFinishHint =>
      '¿Lo ha terminado con otros minutos? Pulse la flecha para reabrir el paso y termínelo de nuevo.';

  @override
  String get tutBenchesCompareTitle => 'Previsto y real';

  @override
  String get tutBenchesCompareBody =>
      'Mire en Coste, más abajo en la página. Previsto: 101,25 euros de mano de obra para toda la cinta transportadora. Real: ya 112,50, y la prueba aún está por hacer. Pulse Siguiente.';

  @override
  String get tutBenchesCompareHint =>
      'Un paso que tarda más dice poco. Si se repite, el tiempo de la ruta de fabricación es demasiado corto y su precio, demasiado bajo.';

  @override
  String get tutBenchesDoneTitle => 'Ahora el trabajo también cuenta';

  @override
  String get tutBenchesDoneBody =>
      'Los bancos, los pasos y los minutos: TradoCraft ya sabe qué hace falta para fabricar una cinta transportadora. A continuación: ¿qué hace cuando un banco tiene demasiado trabajo?';

  @override
  String get tutFullBenchTitle => 'Un banco lleno';

  @override
  String get tutFullBenchSummary =>
      'Sombrero: planificador de producción. Un banco recibe más trabajo del que cabe en un día. Busque sitio en el otro y decida qué se hace primero.';

  @override
  String get tutFullBenchNeedsTitle => 'Primero el capítulo 39';

  @override
  String get tutFullBenchNeedsBody =>
      'Este capítulo necesita los bancos BENCH-1 y BENCH-2, los dos activos y en la misma división, y no los ha encontrado. Termine antes el capítulo 39 (Bancos y pasos de trabajo), o corrija los bancos con el lápiz en Puestos de trabajo.';

  @override
  String get tutFullBenchRoutingTitle => 'Primero el capítulo 39';

  @override
  String get tutFullBenchRoutingBody =>
      'La cinta transportadora CONV-BELT-1M no tiene los dos pasos de trabajo del capítulo 39 en BENCH-1: Montar (preparación 60, duración por unidad 60) y Prueba (preparación 0, duración por unidad 15). Cree una nueva revisión con estos pasos y actívela.';

  @override
  String get tutFullBenchOrdersTitle => 'Dos órdenes para un mismo lunes';

  @override
  String get tutFullBenchOrdersBody =>
      'Dos clientes quieren cintas transportadoras en la misma semana. Pulse el botón de abajo: libera una orden de 5 cintas y otra de 2, las dos a partir del primer lunes libre.';

  @override
  String get tutFullBenchOrdersHint =>
      'TradoCraft planifica los pasos en el banco de la lista de materiales. No mueve trabajo por su cuenta cuando un día se llena demasiado: eso lo decide usted.';

  @override
  String get tutFullBenchOrdersAction => 'Liberar las dos órdenes';

  @override
  String get tutFullBenchNoFreeDay =>
      'En las próximas ocho semanas no hay ningún lunes en que los dos bancos estén libres 8 horas. No se ha liberado nada. En Producción › Puestos de trabajo, compruebe que BENCH-1 y BENCH-2 abren 8 horas el lunes con una capacidad de 1, o termine primero el trabajo planificado allí.';

  @override
  String get tutFullBenchOpenTitle => 'Abra la planificación';

  @override
  String get tutFullBenchOpenBody =>
      'Abra Producción, luego Capacidad y luego Planificación de centros de trabajo. Pulse la flecha a la derecha hasta ver la semana de ese lunes.';

  @override
  String get tutFullBenchOpenHint =>
      'Llévame allí abre directamente la semana correcta.';

  @override
  String get tutFullBenchFullTitle => 'Demasiado para un día';

  @override
  String get tutFullBenchFullBody =>
      'Detrás de los bloques de BENCH-1, el lunes está en rojo: demasiado trabajo. Las dos órdenes necesitan allí 645 minutos en total, y un día tiene 480. BENCH-2 no tiene nada que hacer. Mire los cuatro bloques y pulse Siguiente.';

  @override
  String get tutFullBenchFullHint =>
      'El porcentaje junto a un banco es de toda la semana. Por eso puede ser bajo mientras un día está demasiado lleno.';

  @override
  String get tutFullBenchMoveTitle => 'Busque un hueco libre';

  @override
  String get tutFullBenchMoveBody =>
      'Pulse la lista numerada junto a BENCH-1. Busque el montaje de 3 horas y pulse su lupa. Pulse No antes del y elija ese lunes. BENCH-2 está libre el mismo día, BENCH-1 solo más tarde: pulse Mover aquí en BENCH-2.';

  @override
  String get tutFullBenchMoveHint =>
      'También puede arrastrar el bloque a la fila de BENCH-2 en la planificación. Si eso causa un problema, TradoCraft lo dice antes de que lo suelte.';

  @override
  String get tutFullBenchQueueTitle => '¿Qué se hace primero?';

  @override
  String get tutFullBenchQueueBody =>
      'El lunes vuelve a caber en un día. Las 2 cintas están listas a las 11 en BENCH-2, mientras BENCH-1 sigue ocupado, así que pruébelas primero. En la lista de BENCH-1, arrastre la prueba de 30 minutos por encima de la de 75 minutos. Después pulse Cerrar.';

  @override
  String get tutFullBenchQueueHint =>
      '¿Lista cerrada? Pulse otra vez la lista numerada junto a BENCH-1. Una prueba no puede ir antes del montaje de la misma orden en el mismo banco: TradoCraft lo rechaza.';

  @override
  String get tutFullBenchDoneTitle => 'El día cabe';

  @override
  String get tutFullBenchDoneBody =>
      'Ningún banco está demasiado lleno y todos saben qué va primero. Después: ¿qué pasa antes de que un cliente pida un presupuesto?';

  @override
  String get tutFullBenchDoneHint =>
      'El trabajo que debía estar terminado antes de esta semana aparece a la derecha de la planificación, en Operaciones atrasadas. Quizá vea allí la prueba del capítulo 39.';

  @override
  String get tutChancesTitle => '¿Comprarán?';

  @override
  String get tutChancesSummary =>
      'Sombrero: vendedor. Quizá Brightwheel quiera una segunda nave llena de cintas transportadoras, pero nada es seguro. Siga la oportunidad hasta que digan que sí.';

  @override
  String get tutChancesNeedsTitle => 'Primero los capítulos anteriores';

  @override
  String get tutChancesNeedsBody =>
      'Este capítulo necesita el cliente Brightwheel Logistics BV (capítulo 10) y la cinta transportadora CONV-BELT-1M (capítulo 1), y no ha encontrado los dos. Termine antes esos capítulos.';

  @override
  String get tutChancesOpenTitle => 'Ventas que quizá lleguen';

  @override
  String get tutChancesOpenBody =>
      'Una venta empieza mucho antes del presupuesto. TradoCraft llama oportunidad a una venta posible. Abra Oportunidades y elija Tablero, arriba a la derecha.';

  @override
  String get tutChancesAddTitle => 'Una segunda nave';

  @override
  String get tutChancesAddBody =>
      'Brightwheel piensa en una segunda nave. Pulse el + de la columna «prospecto». Título: Cintas para la segunda nave. Cliente: Brightwheel Logistics BV. Valor esperado: 29000. Deje el resto y pulse Guardar.';

  @override
  String get tutChancesAddHint =>
      'Un prospecto tiene un 10 % de probabilidad. Estos 29.000 euros cuentan entonces como 2.900 en el importe ponderado sobre la columna: lo que de verdad puede esperar.';

  @override
  String get tutChancesCallTitle => 'No olvide llamar';

  @override
  String get tutChancesCallBody =>
      'Abra la tarjeta que acaba de crear. Las actividades están abajo del todo: Mostrar control le lleva allí. Pulse Programar actividad. Elija Llamada, con este resumen: ¿Cuántas cintas necesitan? La fecha ya es mañana. Pulse Programar actividad.';

  @override
  String get tutChancesCallHint =>
      'Todos los compañeros que pueden ver esta oportunidad ven también la llamada. También puede dársela a otra persona.';

  @override
  String get tutChancesCalledTitle => 'Ya ha llamado';

  @override
  String get tutChancesCalledBody =>
      'Un día después, ya ha llamado. Pulse la marca junto a la actividad. Escriba en qué quedó, por ejemplo: Veinte, dentro de dos meses. Pulse luego Marcar como hecha.';

  @override
  String get tutChancesCalledHint =>
      'La nota se queda en el historial de esta oportunidad. Quien la continúe lee lo que se dijo.';

  @override
  String get tutChancesQualifyTitle => 'Va en serio';

  @override
  String get tutChancesQualifyBody =>
      'Veinte cintas: es un plan de verdad. Vuelva al tablero. Mantenga pulsada la tarjeta un momento y arrástrela a la columna «cualificada».';

  @override
  String get tutChancesQualifyHint =>
      '¿Sin ratón? Use los tres puntos de la tarjeta. La probabilidad es ahora del 25 %. Con Editar en la oportunidad puede poner otro porcentaje.';

  @override
  String get tutChancesQuoteTitle => 'Ahora un presupuesto';

  @override
  String get tutChancesQuoteBody =>
      'Abra otra vez la tarjeta y pulse arriba Nuevo presupuesto. El cliente ya está puesto. Añada 20 de CONV-BELT-1M y pulse Guardar borrador.';

  @override
  String get tutChancesQuoteHint =>
      'Empiece el presupuesto aquí, no en Presupuestos: así pertenece a esta oportunidad.';

  @override
  String get tutChancesProposalTitle => 'Se ha movido sola';

  @override
  String get tutChancesProposalBody =>
      'Vuelva al tablero. La tarjeta está ahora en «propuesta», y no la ha movido usted: ha sido el presupuesto. La probabilidad es del 50 %, así que cuenta como 14.500 euros. Pulse Siguiente.';

  @override
  String get tutChancesProposalHint =>
      'La columna siguiente, «negociación», es para cuando todavía se habla del precio. Puede saltarse columnas.';

  @override
  String get tutChancesLostTitle => 'No todo sale bien';

  @override
  String get tutChancesLostBody =>
      'Bêta Industrie compró sus bombas en otro sitio. Mueva la tarjeta Pump retrofit a «perdida». TradoCraft pide el motivo, por ejemplo: Eligió un proveedor más barato.';

  @override
  String get tutChancesLostHint =>
      '«Perdida» es la última columna: desplace el tablero a la derecha o use los tres puntos de la tarjeta. ¿No ve Pump retrofit? Tome otra tarjeta, pero no la de Brightwheel.';

  @override
  String get tutChancesAcceptTitle => 'Dicen que sí';

  @override
  String get tutChancesAcceptBody =>
      'Abra el presupuesto para Brightwheel. Pulse Marcar como enviado. Una semana después están de acuerdo: pulse Aceptado.';

  @override
  String get tutChancesAcceptHint =>
      'Convertir en pedido hace lo mismo y crea también el pedido. Nosotros paramos en el sí: los capítulos 12 y 15 mostraron lo que viene después.';

  @override
  String get tutChancesDoneTitle => '¡Ganada!';

  @override
  String get tutChancesDoneBody =>
      'Mire el tablero: la tarjeta está en «ganada», otra vez sola. A continuación: ¿quiénes son sus mejores clientes?';

  @override
  String get tutChancesDoneHint =>
      'Las oportunidades ganadas y perdidas se quedan en el tablero. Los motivos de las perdidas muestran qué puede hacer mejor la próxima vez.';

  @override
  String get tutReportTitle => '¿Quién compra más?';

  @override
  String get tutReportSummary =>
      'Sombrero: dirección. Tiene una pregunta, y ninguna página ya hecha la responde. Cree su propio informe y recíbalo por correo cada lunes.';

  @override
  String get tutReportNeedsTitle => 'Primero los capítulos anteriores';

  @override
  String get tutReportNeedsBody =>
      'Este capítulo compara clientes, así que necesita pedidos de al menos dos de ellos. Termine primero los capítulos 12 y 21.';

  @override
  String get tutReportOpenTitle => 'Su propia pregunta';

  @override
  String get tutReportOpenBody =>
      '¿Quiénes son sus mejores clientes? Abra Informes, en el grupo Análisis, y pulse Nuevo informe.';

  @override
  String get tutReportCountTitle => '¿Cuántos pedidos cada uno?';

  @override
  String get tutReportCountBody =>
      'En Informe sobre, elija Pedidos. Pulse Añadir agrupación y elija Cliente. Después pulse Añadir columna: Número de registros ya está elegido. Pulse Ejecutar, abajo del todo.';

  @override
  String get tutReportCountHint =>
      'Agrupar reúne todos los pedidos de un cliente en una sola línea. Sin agrupar, ve cada pedido por separado.';

  @override
  String get tutReportTotalTitle => '¿Cuánto dinero?';

  @override
  String get tutReportTotalBody =>
      'El número de pedidos no lo dice todo. Pulse otra vez Añadir columna. Campo: Total. Resumen: Suma. Después pulse Añadir orden, elija Total (suma) y active Descendente. Pulse Ejecutar.';

  @override
  String get tutReportTotalHint =>
      'Descendente quiere decir: primero el importe más alto. ¿Cerró la página antes de guardar? Entonces empiece el informe de nuevo.';

  @override
  String get tutReportChartTitle => 'De un vistazo';

  @override
  String get tutReportChartBody =>
      'En Gráfico, elija Circular. Categorías sigue en Cliente. En Valores, elija Total (suma). Pulse Ejecutar. Brightwheel aporta casi todo.';

  @override
  String get tutReportChartHint =>
      'TradoCraft dibuja las partes como barras, con el porcentaje al lado. Un cliente muy grande está bien, pero también es un riesgo: ¿y si se va?';

  @override
  String get tutReportSaveTitle => 'Guárdelo';

  @override
  String get tutReportSaveBody =>
      'Vaya al principio de la página. Nombre: ¿Quién compra más? Active Compartir con toda la empresa. Después pulse Guardar.';

  @override
  String get tutReportSaveHint =>
      'TradoCraft guarda la pregunta, no la respuesta. Cada vez que abre el informe, vuelve a contar. Quien no puede ver los pedidos tampoco ve este informe.';

  @override
  String get tutReportPdfTitle => 'En papel';

  @override
  String get tutReportPdfBody =>
      'Este es su informe. Pulse Exportar PDF para llevarlo a una reunión.';

  @override
  String get tutReportPdfHint =>
      'Exportar CSV da un archivo para una hoja de cálculo, como Excel.';

  @override
  String get tutReportMailTitle => 'Cada lunes en su buzón';

  @override
  String get tutReportMailBody =>
      'Vuelva a Informes, pulse Envíos programados y después Nuevo calendario. Nombre: Mejores clientes. Informe: ¿Quién compra más? Cada semana, lunes, 07:00 y PDF ya están rellenados. Elija quién lo recibe, por ejemplo usted, y pulse Guardar.';

  @override
  String get tutReportMailHint =>
      'El archivo se crea el lunes por la mañana, con las cifras de ese momento.';

  @override
  String get tutReportDoneTitle => 'Usted pregunta, TradoCraft responde';

  @override
  String get tutReportDoneBody =>
      'Ha hecho un informe sin pedir ayuda a nadie, y le llega cada lunes. Ese mismo lunes se llena el buzón de atención al cliente. A continuación: ¿qué va primero?';

  @override
  String get tutReportDoneHint =>
      'Pruebe otra pregunta, por ejemplo: ¿cuántos presupuestos hizo cada mes? Elija Presupuestos y agrupe por Fecha del presupuesto, Por mes.';

  @override
  String get tutUrgentTitle => 'Lo más urgente primero';

  @override
  String get tutUrgentSummary =>
      'Sombrero: responsable de atención al cliente. El lunes por la mañana se llena el buzón. Cree una regla que ponga sola el correo urgente arriba.';

  @override
  String get tutUrgentNoRule =>
      'Todavía ninguna regla ordena estos correos, así que no se ha enviado nada. Vaya a Reglas de automatización y compruebe su regla: está activada, en El asunto contiene pone parada, las demás condiciones están vacías y hay tres acciones: prioridad urgente, una etiqueta y un correo al cliente.';

  @override
  String get tutUrgentNeedsTitle => 'Primero el capítulo 10';

  @override
  String get tutUrgentNeedsBody =>
      'Probará su regla en el ticket del capítulo 10, y ese ticket no está. Termine primero el capítulo 10.';

  @override
  String get tutUrgentOpenTitle => 'Que el correo se ordene solo';

  @override
  String get tutUrgentOpenBody =>
      'Un cliente con una cinta parada no debe esperar detrás de una pregunta sobre el horario. Abra Atención al cliente, en el grupo Servicio. Pulse Ajustes del helpdesk y luego Reglas de automatización.';

  @override
  String get tutUrgentOpenHint =>
      'Una regla hace lo que usted haría a mano con cada ticket nuevo, pero al momento, y también de noche.';

  @override
  String get tutUrgentRuleTitle => '¿Cuándo se aplica?';

  @override
  String get tutUrgentRuleBody =>
      'Pulse Nueva regla. Nombre: Máquina parada. En Cuándo ya está elegido Se crea un ticket. Baje hasta El asunto contiene y escriba: parada. Deje la ventana abierta y pulse aquí Siguiente.';

  @override
  String get tutUrgentRuleHint =>
      'Deben cumplirse todas las condiciones que rellene. Deje vacías las demás. Las mayúsculas no importan.';

  @override
  String get tutUrgentActionsTitle => '¿Qué debe pasar?';

  @override
  String get tutUrgentActionsBody =>
      'Baje y pulse Añadir acción. Asignar prioridad ya está elegido: elija urgente al lado. Pulse otra vez Añadir acción, elija Añadir etiqueta y escriba: avería. Deje la ventana abierta y pulse aquí Siguiente.';

  @override
  String get tutUrgentActionsHint =>
      'Una regla puede hacer varias cosas. Se hacen de arriba abajo.';

  @override
  String get tutUrgentMailTitle => 'Avise al cliente';

  @override
  String tutUrgentMailBody(String code) {
    return 'Pulse una vez más Añadir acción y elija Enviar correo. El cliente ya está elegido. Asunto: Estamos en ello: $code. Mensaje: Le llamamos en menos de una hora. Luego pulse Guardar.';
  }

  @override
  String tutUrgentMailHint(String code) {
    return 'TradoCraft cambia $code por el número real. ¿Ha guardado y este paso sigue aquí? Pulse el lápiz junto a su regla y compruébela: una condición y tres acciones.';
  }

  @override
  String get tutUrgentDryRunTitle => 'Pruébela primero';

  @override
  String get tutUrgentDryRunBody =>
      'Pulse Probar en un ticket. En Ticket, escriba CONV y elija el ticket del capítulo 10. Luego pulse Ejecutar prueba. Ese correo pedía un presupuesto, así que verá: no coincide.';

  @override
  String get tutUrgentDryRunHint =>
      'Una prueba no cambia nada ni envía nada. Así ve sin riesgo lo que haría una regla.';

  @override
  String get tutUrgentMondayTitle => 'Lunes por la mañana, las 8';

  @override
  String get tutUrgentMondayBody =>
      'Su regla está lista. Cierre la ventana de prueba. Pulse el botón: tres clientes le escriben, uno tras otro. El segundo mensaje es de Maya.';

  @override
  String get tutUrgentMondayHint =>
      'El botón hace de clientes. Con un buzón real, los correos llegan solos.';

  @override
  String get tutUrgentMondayAction => 'Hacer llegar tres correos';

  @override
  String get tutUrgentListTitle => '¿Qué hay arriba?';

  @override
  String tutUrgentListBody(String subject) {
    return 'Abra Atención al cliente y pulse Todos. $subject está por encima de los otros dos correos nuevos, aunque no fue el último en llegar. Ábralo.';
  }

  @override
  String get tutUrgentListHint =>
      'La lista muestra primero los tickets urgentes. Sin su regla, el correo más nuevo estaría arriba.';

  @override
  String get tutUrgentReadTitle => 'Ordenado antes de mirar';

  @override
  String get tutUrgentReadBody =>
      'Mire las propiedades: la prioridad es urgente y la etiqueta está puesta. En Primera respuesta tiene 1 hora, no las 8 habituales. La respuesta a Maya también está lista. Mire a su alrededor y pulse Siguiente.';

  @override
  String get tutUrgentReadHint =>
      'La respuesta espera a ser enviada. En este tutorial no sale ningún correo de verdad.';

  @override
  String get tutUrgentDoneTitle => 'El correo se ordena solo';

  @override
  String get tutUrgentDoneBody =>
      'Nadie ha tenido que leer tres correos para encontrar el que no podía esperar. Pero Maya todavía espera una respuesta. En el próximo capítulo la escribe, de una vez por todas.';

  @override
  String get tutUrgentDoneHint =>
      'Pruebe una segunda regla, por ejemplo: si el asunto contiene factura, añada la etiqueta contabilidad.';

  @override
  String get tutOnceTitle => 'Escribirlo una vez';

  @override
  String get tutOnceSummary =>
      'Sombrero: agente de atención al cliente. Maya todavía espera una respuesta. Escríbala una sola vez, y el helpdesk la ofrece de nuevo para el siguiente cliente, en su idioma.';

  @override
  String get tutOnceNoArticle =>
      'Todavía no hay un artículo adecuado, así que no se ha enviado nada. Abra Base de conocimiento y revise su artículo: trata de una cinta, en dos idiomas, el público es Portal de clientes, y está publicado.';

  @override
  String get tutOnceNeedsTitle => 'Primero el capítulo 43';

  @override
  String get tutOnceNeedsBody =>
      'El correo de Maya sobre la cinta parada viene del capítulo 43, y no está. Termine primero el capítulo 43.';

  @override
  String get tutOnceLanguagesTitle => 'Dos idiomas';

  @override
  String get tutOnceLanguagesBody =>
      'Usted escribe un artículo en español y en inglés, y su empresa no usa los dos. Abra Administración, pestaña Empresa. En Idiomas del contenido, pulse Añadir idioma, elija el idioma que falta y pulse Guardar.';

  @override
  String get tutOnceLanguagesHint =>
      'Después de guardar, este paso sigue solo.';

  @override
  String get tutOnceOpenTitle => 'Maya todavía espera';

  @override
  String get tutOnceOpenBody =>
      'La cinta de Maya está parada, y la respuesta son tres comprobaciones sencillas. Otros preguntarán lo mismo, así que escríbala una sola vez. Abra Base de conocimiento, en el grupo Servicio, y pulse Nuevo artículo.';

  @override
  String get tutOnceOpenHint =>
      'Un artículo es una respuesta que todo el helpdesk puede encontrar.';

  @override
  String get tutOnceWriteTitle => 'Escriba la respuesta';

  @override
  String get tutOnceWriteBody =>
      'Público: Portal de clientes. Título: Mi cinta está parada. Texto: Suelte el botón rojo. Retire lo que esté atascado. Apáguela y vuelva a encenderla. Después pulse Guardar.';

  @override
  String get tutOnceWriteHint =>
      'Deje el resto vacío. ¿Ha guardado y este paso sigue aquí? La palabra cinta debe estar en el título, y el público no debe ser Interno.';

  @override
  String get tutOnceTranslateTitle => 'Añada un segundo idioma';

  @override
  String get tutOnceTranslateBody =>
      'Encima del título hay una pestaña para cada idioma. Pulse English. Title: My conveyor has stopped. Text: Release the red button. Remove what is stuck. Switch it off and on again. Después pulse Guardar.';

  @override
  String get tutOnceTranslateHint =>
      'Sigue siendo un solo artículo, ahora en dos idiomas.';

  @override
  String get tutOncePublishTitle => 'Publíquelo';

  @override
  String get tutOncePublishBody =>
      'Su artículo todavía es un borrador, así que el helpdesk aún no lo ofrece. Pulse Publicar.';

  @override
  String get tutOncePublishHint =>
      'Más adelante podrá cambiarlo. TradoCraft guarda las versiones anteriores.';

  @override
  String get tutOnceInsertTitle => 'Encontrado para usted';

  @override
  String tutOnceInsertBody(String subject) {
    return 'Abra el ticket de Maya: $subject. Su artículo está ahora en Artículos sugeridos, debajo de los mensajes. Pulse Insertar texto.';
  }

  @override
  String get tutOnceInsertHint =>
      'TradoCraft compara las palabras del correo con sus artículos. ¿No está el suyo? Pulse Insertar artículo y elíjalo usted.';

  @override
  String get tutOnceSendTitle => 'Envíe la respuesta';

  @override
  String get tutOnceSendBody =>
      'Las tres comprobaciones están en su respuesta, sin volver a escribirlas. Si su empresa tiene una dirección de portal, un enlace debajo lleva al artículo en el portal de clientes. Cambie lo que quiera y pulse Enviar.';

  @override
  String get tutOnceSendHint =>
      'En este tutorial el enlace no funciona, y no sale ningún correo de verdad.';

  @override
  String get tutOnceNextTitle => 'El siguiente cliente';

  @override
  String get tutOnceNextBody =>
      'Una semana después, Robin Claes tiene el mismo problema y escribe en otro idioma. Pulse el botón.';

  @override
  String get tutOnceNextHint =>
      'El botón hace de cliente. Con un buzón real, los correos llegan solos.';

  @override
  String get tutOnceNextAction => 'Hacer llegar el correo';

  @override
  String get tutOnceFindTitle => 'De vuelta al helpdesk';

  @override
  String tutOnceFindBody(String subject) {
    return 'Abra Atención al cliente y pulse Todos. Hay un ticket nuevo: $subject. Ábralo.';
  }

  @override
  String get tutOnceFindHint => '¿No está en la lista? Pulse Llévame allí.';

  @override
  String get tutOnceAgainTitle => 'Misma respuesta, otro idioma';

  @override
  String get tutOnceAgainBody =>
      'Su artículo se sugiere de nuevo, ahora en el idioma de este cliente. Pulse Insertar texto y mire la respuesta.';

  @override
  String get tutOnceAgainHint =>
      'TradoCraft reconoce el idioma del correo. Si no hay texto en ese idioma, recibe el inglés, u otro si no hay texto en inglés.';

  @override
  String get tutOnceDoneTitle => 'Escrito una vez, útil siempre';

  @override
  String get tutOnceDoneBody =>
      'Dos clientes, dos idiomas, un artículo. Los clientes ya tienen ayuda. Pero ¿han pagado todos? Lo verá en el próximo capítulo.';

  @override
  String get tutOnceDoneHint =>
      'Escriba un segundo artículo, por ejemplo sobre su horario. En el capítulo 43, Tom preguntó por el sábado.';

  @override
  String get tutLateTitle => '¿Quién tiene que pagar todavía?';

  @override
  String get tutLateSummary =>
      'Sombrero: contabilidad. Dos clientes se retrasan. Vea quiénes, envíe un recordatorio amable y contabilice lo que pagan.';

  @override
  String get tutLateNeedsTitle => 'Primero el capítulo 17';

  @override
  String get tutLateNeedsBody =>
      'Este capítulo necesita una cuenta bancaria en euros para recibir un pago, y todavía no hay ninguna. Termine primero el capítulo 17.';

  @override
  String get tutLateOldTitle => 'Las facturas antiguas vienen también';

  @override
  String get tutLateOldBody =>
      'Enviar una factura no es lo mismo que cobrarla. Cuando empezó con TradoCraft, dos facturas de su programa anterior seguían pendientes. Pulse el botón para ponerlas en los libros.';

  @override
  String get tutLateOldHint =>
      'En una empresa real las introduce una sola vez, como saldos de apertura.';

  @override
  String get tutLateOldAction => 'Introducir las facturas antiguas';

  @override
  String get tutLateAgedTitle => '¿Quién le debe dinero?';

  @override
  String get tutLateAgedBody =>
      'Abra Contabilidad, en Administración, y elija Saldos por antigüedad.';

  @override
  String get tutLateAgedHint =>
      '¿La lista ya está abierta, sin Bêta? Elija otra pestaña, y después otra vez Saldos por antigüedad.';

  @override
  String get tutLateReadTitle => 'Más a la derecha, más tarde';

  @override
  String get tutLateReadBody =>
      'Bêta lleva 45 días de retraso con 1240 euros. Alpha lleva 5 días de retraso con 310 euros. Cada columna más a la derecha es un mes más. Empiece entonces por Bêta.';

  @override
  String get tutLateReadHint =>
      '¿Brightwheel está en negativo? Son los 200 euros de la nota de crédito del capítulo 29. Esta vez es usted quien les debe dinero.';

  @override
  String get tutLatePdfTitle => 'Todo en una página';

  @override
  String get tutLatePdfBody =>
      'Haga clic en Bêta. Verá lo que sigue pendiente. Después pulse Estado de cuenta en PDF, y mire la página que recibe su cliente.';

  @override
  String get tutLatePdfHint =>
      'Está en francés, el idioma de Bêta, con los días de retraso y su cuenta bancaria. La primera fecha es el día en que puso la factura en TradoCraft.';

  @override
  String get tutLateMailTitle => 'Envíe un recordatorio';

  @override
  String get tutLateMailBody =>
      'Pulse Enviar el estado de cuenta. La dirección de Bêta ya está puesta. Pulse Enviar.';

  @override
  String get tutLateMailHint =>
      'En este tutorial no sale ningún correo de verdad.';

  @override
  String get tutLatePaysTitle => 'Bêta paga una parte';

  @override
  String get tutLatePaysBody =>
      'Cierre la ventana. Unos días después llegan 500 euros a su banco. Pulse el botón para recibir el extracto.';

  @override
  String get tutLatePaysHint =>
      'El botón hace de banco. Normalmente pulsa Importar extracto.';

  @override
  String get tutLatePaysAction => 'Recibir el pago';

  @override
  String get tutLateBookTitle => 'Compruebe y confirme';

  @override
  String get tutLateBookBody =>
      'Elija Banco y abra el extracto de arriba. Bêta escribió el número de la factura, pero el importe es distinto. Por eso TradoCraft hace una propuesta y le pide que la compruebe. ¿Es correcta? Pulse Confirmar.';

  @override
  String get tutLateBookHint =>
      'TradoCraft solo está seguro cuando coinciden su referencia de pago y el importe.';

  @override
  String get tutLateAgainTitle => '¿Qué queda?';

  @override
  String get tutLateAgainBody =>
      'Elija otra vez Saldos por antigüedad, y mire Bêta.';

  @override
  String get tutLateAgainHint =>
      'Todo lo que contabiliza aparece enseguida en esta lista.';

  @override
  String get tutLateDoneTitle => 'Ya sabe quién tiene que pagar todavía';

  @override
  String get tutLateDoneBody =>
      'Bêta todavía debe 740 euros, y lo sabe sin buscar. Desde la primera idea hasta el último tornillo, y hasta el último euro: ya ha visto a toda la empresa trabajando. Todo lo que ha creado aquí se queda, así que mire a su alrededor cuanto quiera.';

  @override
  String get tutLateDoneHint =>
      'Envíe también un estado de cuenta a Alpha. Está en neerlandés, sin que usted lo elija.';

  @override
  String get cbAddLine => 'Añadir línea';

  @override
  String get cbAddSchedule => 'Añadir escala';

  @override
  String get cbAddTier => 'Añadir tramo';

  @override
  String get cbAnnualRebates => 'Descuentos anuales';

  @override
  String get cbApproveRate => 'Aprobar porcentaje';

  @override
  String get cbApprovedRate => 'Porcentaje aprobado';

  @override
  String get cbAssignedSchedule => 'Escala asignada';

  @override
  String get cbConversionBlocked =>
      'Expedida antes de registrar las conversiones de unidades: no se puede facturar hasta registrar la cantidad pedida en la unidad de stock.';

  @override
  String cbConversionIntro(
    String product,
    String ordered,
    String orderUnit,
    String shipped,
    String stockUnit,
  ) {
    return '$product: pedido $ordered $orderUnit, expedido $shipped $stockUnit. Introduzca la cantidad pedida completa en $stockUnit, verificada en un documento de origen. No se podrá cambiar después.';
  }

  @override
  String get cbConversionNote => 'Nota: cómo se verificó la conversión';

  @override
  String get cbCredit => 'Nota de crédito';

  @override
  String get cbCreditReason => 'Motivo del abono';

  @override
  String get cbCurrency => 'Moneda';

  @override
  String get cbCustomerInvoices => 'Facturas de clientes';

  @override
  String get cbCutoff => 'Fecha de corte';

  @override
  String get cbDate => 'Fecha del documento';

  @override
  String get cbDescription => 'Descripción';

  @override
  String get cbDiscard => 'Eliminar borrador';

  @override
  String get cbDomestic => 'Nacional';

  @override
  String get cbDraft => 'Borrador';

  @override
  String get cbEligible => 'Cuenta para el volumen elegible';

  @override
  String get cbEligibleSales => 'Ventas elegibles';

  @override
  String get cbEvidence => 'Referencia del justificante contable';

  @override
  String get cbHidden => 'Oculto en las facturas';

  @override
  String get cbHighestTierWording => 'Texto del tramo máximo';

  @override
  String get cbImportBalance => 'Importar saldo verificado';

  @override
  String get cbIntraEu => 'Intracomunitario';

  @override
  String get cbInvoice => 'Factura';

  @override
  String get cbInvoiceWording => 'Texto de la factura';

  @override
  String get cbLegacyInvoice => 'Factura histórica';

  @override
  String get cbNet => 'Sin IVA';

  @override
  String get cbNewCredit => 'Nueva nota de crédito';

  @override
  String get cbNewInvoice => 'Nueva factura de cliente';

  @override
  String get cbNextTierWording => 'Texto del siguiente tramo';

  @override
  String get cbNoDocuments => 'Sin facturas de clientes ni notas de crédito';

  @override
  String get cbNoSchedule => 'Sin escala';

  @override
  String get cbOpeningBalances => 'Saldos de apertura verificados';

  @override
  String get cbOrderedStockQuantity => 'Cantidad pedida en unidad de stock';

  @override
  String get cbOriginal => 'Número de factura original';

  @override
  String get cbOutsideEu => 'Fuera de la UE';

  @override
  String get cbPost => 'Contabilizar documento';

  @override
  String get cbProductCode => 'Código de producto';

  @override
  String get cbQuantity => 'Cantidad';

  @override
  String get cbRate => 'Descuento (%)';

  @override
  String get cbRateUnavailable => 'Porcentaje obtenido no disponible';

  @override
  String get cbRateYear => 'Año de aplicación';

  @override
  String get cbRecordConversion => 'Registrar conversión verificada';

  @override
  String get cbRegisterLegacy => 'Registrar factura histórica';

  @override
  String get cbRemoveLine => 'Eliminar';

  @override
  String get cbReverseCharge => 'Inversión del sujeto pasivo nacional';

  @override
  String get cbReviewRate => 'Revisar porcentaje obtenido';

  @override
  String get cbSalesYear => 'Año de ventas';

  @override
  String get cbSave => 'Guardar';

  @override
  String get cbSaveDraft => 'Guardar borrador';

  @override
  String get cbScheduleName => 'Nombre de la escala';

  @override
  String get cbSchedules => 'Escalas de descuento';

  @override
  String get cbShippedDelivery => 'Entrega expedida';

  @override
  String get cbShowProgress => 'Mostrar el progreso en las facturas';

  @override
  String get cbStockUnit => 'Unidad de stock';

  @override
  String get cbThreshold => 'Umbral de ventas elegibles';

  @override
  String get cbTotal => 'Total';

  @override
  String get cbUnit => 'Unidad';

  @override
  String get cbVatRate => 'Tipo de IVA (%)';

  @override
  String get cbVatRegime => 'Régimen de IVA';

  @override
  String get cbVatTotal => 'Importe del IVA';

  @override
  String get cbVisible => 'Visible en las facturas';

  @override
  String get cbWordingHelp => 'Use estos marcadores en el texto de la factura.';

  @override
  String get defaultMultiplier => 'Multiplicador predeterminado';

  @override
  String get defaultMultiplierHelp =>
      'Relativo a la primera zona (ej. 1.15 = +15%)';

  @override
  String get defaultMultiplierInvalid =>
      'El multiplicador debe ser un número positivo';

  @override
  String get defaultRounding => 'Redondeo';

  @override
  String get roundingNone => 'Ninguno';

  @override
  String get baseZone => 'Base';

  @override
  String get formula => 'Fórmula';

  @override
  String get enterAtLeastOnePrice => 'Introduzca al menos un precio';

  @override
  String get resetToFormula => 'Restablecer a fórmula';

  @override
  String get applyFormulas => 'Aplicar fórmulas';

  @override
  String get copyFromProduct => 'Copiar de producto...';

  @override
  String copiedFromProduct(String code) {
    return 'Copiado de $code';
  }

  @override
  String get selectProductToCopy =>
      'Seleccionar producto para copiar propiedades';

  @override
  String get filterSelectAll => 'Seleccionar todo';

  @override
  String get listDeselectAll => 'Deseleccionar todo';

  @override
  String get userPreferences => 'Preferencias';

  @override
  String get shortcutsTab => 'Atajos';

  @override
  String get shortcutSelectAll => 'Seleccionar todo / Deseleccionar todo';

  @override
  String get shortcutResetDefaults => 'Restablecer todo';

  @override
  String get shortcutReset => 'Restablecer';

  @override
  String get shortcutPressKeys => 'Pulse una combinación de teclas...';

  @override
  String shortcutConflict(String action, String keys) {
    return 'Conflicto con: $action ($keys)';
  }

  @override
  String get shortcutNeedsModifier => 'Use Ctrl, Alt o Cmd con una tecla';

  @override
  String get shortcutCustom => 'Personalizado';

  @override
  String get tutConveyorsTitle => 'Cintas transportadoras y motores';

  @override
  String get tutConveyorsSummary =>
      'Cree motores monofásicos y trifásicos, un variador VFD y una cinta transportadora con diagrama SVG y lista de materiales.';

  @override
  String get tutConveyorsOpenTitle => 'Productos';

  @override
  String get tutConveyorsOpenBody =>
      'Abra Productos para crear la línea de cintas transportadoras y motores.';

  @override
  String get tutConveyorsMotor1pTitle => 'Motor AC monofásico';

  @override
  String get tutConveyorsMotor1pBody =>
      'Cree el código MOT-1P-037, nombre Single-Phase AC Motor, tipo Comprado.';

  @override
  String get tutConveyorsMotorTitle => 'Motor AC trifásico';

  @override
  String get tutConveyorsMotorBody =>
      'Cree el código MOT-3P-055, nombre 3-Phase AC Motor, tipo Comprado.';

  @override
  String get tutConveyorsMotorHint =>
      'Los códigos de producto no necesitan prefijo; manténgalos claros y descriptivos.';

  @override
  String get tutConveyorsVfdTitle => 'Variador de frecuencia (VFD)';

  @override
  String get tutConveyorsVfdBody =>
      'Cree el código VFD-3P-055, nombre Variable Frequency Drive, tipo Comprado.';

  @override
  String get tutConveyorsConveyorTitle => 'Conjunto cinta transportadora';

  @override
  String get tutConveyorsConveyorBody =>
      'Cree el código CONV-BELT-1M, nombre Conveyor Belt Assembly, tipo Fabricado.';

  @override
  String get tutConveyorsOpenConveyorTitle => 'Abrir la cinta transportadora';

  @override
  String get tutConveyorsOpenConveyorBody =>
      'Abra CONV-BELT-1M para ver su diagrama SVG y lista de materiales.';

  @override
  String get tutConveyorsSvgPreviewTitle =>
      'Vista previa SVG (con o sin motor)';

  @override
  String get tutConveyorsSvgPreviewBody =>
      'Use los controles inferiores para ver la cinta con o sin motor (monofásico o trifásico + VFD). También puede subir archivos image/svg+xml en Multimedia.';

  @override
  String get tutConveyorsBomTabTitle => 'Lista de materiales';

  @override
  String get tutConveyorsBomTabBody =>
      'Abra la pestaña Lista de materiales en CONV-BELT-1M y pulse Siguiente.';

  @override
  String get tutConveyorsRevisionTitle => 'Crear una revisión';

  @override
  String get tutConveyorsRevisionBody =>
      'Pulse Nueva revisión para iniciar un borrador.';

  @override
  String get tutConveyorsLinesTitle => 'Añadir motor y VFD';

  @override
  String get tutConveyorsLinesBody =>
      'Añada MOT-3P-055 y VFD-3P-055 al borrador y guarde.';

  @override
  String get tutConveyorsLinesHint =>
      'Busque MOT-3P-055 y VFD-3P-055 en el selector de componentes.';

  @override
  String get tutConveyorsActivateTitle => 'Activar la lista de materiales';

  @override
  String get tutConveyorsActivateBody =>
      'Pulse Activar para que producción y configuradores usen esta revisión.';

  @override
  String get tutConveyorsDoneTitle => 'Cinta transportadora lista';

  @override
  String get tutConveyorsDoneBody =>
      'Ha creado la cinta, los motores, el VFD, el diagrama SVG y la lista de materiales activa.';

  @override
  String get tutPlcTitle => 'PLCs, licencias paralelas y red';

  @override
  String get tutPlcSummary =>
      'Modele PLCs estándar (10 salidas), licencias paralelas (30/50/100), expansión RS-485 y controlador maestro.';

  @override
  String get tutPlcOpenTitle => 'Abrir Productos';

  @override
  String get tutPlcOpenBody =>
      'Abra Productos para añadir la familia PLC y sus licencias paralelas.';

  @override
  String get tutPlcBaseTitle => 'PLC estándar (10 salidas)';

  @override
  String get tutPlcBaseBody =>
      'Cree el código PLC-BASE, nombre Standard PLC (10 Outputs), tipo Comprado.';

  @override
  String get tutPlcBaseHint =>
      'El PLC estándar incluye 10 salidas; las licencias paralelas desbloquean 30, 50 o 100 salidas.';

  @override
  String get tutPlcLic30Title => 'Licencia paralela de 30 salidas';

  @override
  String get tutPlcLic30Body =>
      'Cree el código PLC-LIC-30, nombre PLC 30-Output Parallel License, tipo Servicio.';

  @override
  String get tutPlcLic50Title => 'Licencia paralela de 50 salidas';

  @override
  String get tutPlcLic50Body =>
      'Cree el código PLC-LIC-50, nombre PLC 50-Output Parallel License, tipo Servicio.';

  @override
  String get tutPlcLic100Title => 'Licencia paralela de 100 salidas';

  @override
  String get tutPlcLic100Body =>
      'Cree el código PLC-LIC-100, nombre PLC 100-Output Parallel License, tipo Servicio.';

  @override
  String get tutPlcExpansionTitle => 'Módulo de expansión RS-485';

  @override
  String get tutPlcExpansionBody =>
      'Cree el código PLC-EXP-RS485, nombre RS-485 I/O Expansion Module, tipo Comprado.';

  @override
  String get tutPlcMasterTitle => 'Controlador maestro de red';

  @override
  String get tutPlcMasterBody =>
      'Cree el código PLC-MASTER, nombre Master Network Controller, tipo Comprado.';

  @override
  String get tutPlcDoneTitle => 'Catálogo PLC y licencias listo';

  @override
  String get tutPlcDoneBody =>
      'El configurador PLC-CONVEYOR-LINE valida las salidas necesarias frente a la licencia 10/30/50/100.';

  @override
  String get tutDisplaysTitle => 'Pantallas RS-485 y periféricos I2C';

  @override
  String get tutDisplaysSummary =>
      'Añada pantallas por bus RS-485 con lector de tarjetas y sensor de temperatura I2C.';

  @override
  String get tutDisplaysOpenTitle => 'Abrir Productos';

  @override
  String get tutDisplaysOpenBody =>
      'Abra Productos para añadir la pantalla RS-485 y los módulos I2C.';

  @override
  String get tutDisplaysDisplayTitle => 'Pantalla de operador RS-485';

  @override
  String get tutDisplaysDisplayBody =>
      'Cree el código DISP-RS485, nombre RS-485 Operator Display, tipo Comprado.';

  @override
  String get tutDisplaysDisplayHint =>
      'DISP-RS485 se conecta por RS-485 y ofrece un bus I2C para periféricos locales.';

  @override
  String get tutDisplaysSwipeTitle => 'Lector de tarjetas I2C';

  @override
  String get tutDisplaysSwipeBody =>
      'Cree el código MOD-I2C-SWIPE, nombre I2C Swipe Card Reader, tipo Comprado.';

  @override
  String get tutDisplaysTempTitle => 'Sensor de temperatura I2C';

  @override
  String get tutDisplaysTempBody =>
      'Cree el código SENS-I2C-TEMP, nombre I2C Temperature Sensor, tipo Comprado.';

  @override
  String get tutDisplaysDoneTitle => 'Pantallas y bus I2C listos';

  @override
  String get tutDisplaysDoneBody =>
      'Los operadores pueden identificarse con tarjeta y medir temperatura por el bus I2C.';

  @override
  String get tutSensorsTitle => 'Sensores y dispositivos PowerFET';

  @override
  String get tutSensorsSummary =>
      'Añada sensores IR, sensores 4-20 mA y actuadores solenoides gobernados por PowerFET.';

  @override
  String get tutSensorsOpenTitle => 'Abrir Productos';

  @override
  String get tutSensorsOpenBody =>
      'Abra Productos para añadir los sensores y dispositivos PowerFET.';

  @override
  String get tutSensorsIrTitle => 'Sensor fotoeléctrico IR';

  @override
  String get tutSensorsIrBody =>
      'Cree el código SENS-IR-24V, nombre IR Photoelectric Sensor, tipo Comprado.';

  @override
  String get tutSensorsIrHint =>
      'Detecta productos en la cinta transportadora mediante una entrada digital del PLC.';

  @override
  String get tutSensorsAnalogTitle => 'Sensor analógico 4-20 mA';

  @override
  String get tutSensorsAnalogBody =>
      'Cree el código SENS-420MA, nombre 4-20 mA Analog Sensor, tipo Comprado.';

  @override
  String get tutSensorsPusherTitle => 'Empujador solenoide PowerFET';

  @override
  String get tutSensorsPusherBody =>
      'Cree el código SOL-PUSH, nombre PowerFET Solenoid Pusher, tipo Comprado.';

  @override
  String get tutSensorsLabelerTitle => 'Etiquetadora solenoide PowerFET';

  @override
  String get tutSensorsLabelerBody =>
      'Cree el código SOL-LABEL, nombre PowerFET Label Stamper, tipo Comprado.';

  @override
  String get tutSensorsDoneTitle => 'Sensores y actuadores listos';

  @override
  String get tutSensorsDoneBody =>
      'Su catálogo ya cubre cintas, motores, PLCs, buses, sensores y dispositivos PowerFET.';

  @override
  String get tutAttributesAnalog420Title =>
      'Definir entradas analógicas 4-20 mA';

  @override
  String get tutAttributesAnalog420Body =>
      'Cree una propiedad Número con clave analog_4_20ma_inputs, etiqueta 4-20 mA analog inputs, ámbito Producto.';

  @override
  String get tutAttributesRs485PortsTitle => 'Definir puertos RS-485';

  @override
  String get tutAttributesRs485PortsBody =>
      'Cree una propiedad Número con clave rs485_ports, etiqueta RS-485 ports, ámbito Producto.';

  @override
  String get tutAttributesI2cBusTitle => 'Definir bus periférico I2C';

  @override
  String get tutAttributesI2cBusBody =>
      'Cree una propiedad Sí/No con clave i2c_bus, etiqueta I2C peripheral bus, ámbito Producto.';

  @override
  String get tutAttributesLicensedOutputsTitle =>
      'Definir nivel de salidas licenciadas';

  @override
  String get tutAttributesLicensedOutputsBody =>
      'Cree una propiedad Número con clave licensed_outputs_tier, etiqueta Licensed outputs tier, ámbito Producto.';

  @override
  String get tutConveyorsSvgWithMotor => 'Con motor';

  @override
  String get tutConveyorsSvgThreePhase => 'Trifásico + VFD';

  @override
  String get tutConveyorsSvgOnePhase => 'Monofásico';

  @override
  String get tutConveyorsSvgWithoutMotor => 'sin motor';

  @override
  String get quotationLineLayoutTitle => 'Diseño de líneas de presupuesto';

  @override
  String get quotationSingleLineLabel => 'Una sola línea por artículo';

  @override
  String get quotationSingleLineHelp =>
      'Mostrar cada artículo en una fila compacta con las observaciones en un diálogo; desactivar para mostrarlas en una segunda línea.';

  @override
  String get quotationSettingsSaved => 'Configuración de empresa guardada';

  @override
  String get remarks => 'Observaciones';

  @override
  String get autosaveTitle => 'Autoguardado de borradores';

  @override
  String get autosaveOff => 'Desactivado';

  @override
  String autosaveMinutes(int minutes) {
    return '$minutes min';
  }

  @override
  String autosaveDefault(int minutes) {
    return 'Por defecto ($minutes min)';
  }

  @override
  String get autosaveDefaultOff => 'Por defecto (Desactivado)';

  @override
  String get autosaveUserHelp =>
      'Anular la frecuencia de autoguardado de los borradores abiertos.';

  @override
  String get autosaveAdminHelp =>
      'Intervalo predeterminado para autoguardar borradores abiertos (los usuarios pueden anularlo en sus preferencias).';

  @override
  String get listGroupBy => 'Agrupar por';

  @override
  String get listGroupNone => 'Ninguno';

  @override
  String listGroupChip(String group) {
    return 'Grupo: $group';
  }

  @override
  String listRemoveGrouping(String group) {
    return 'Quitar agrupación $group';
  }

  @override
  String listGroupExpanded(String label, int count) {
    return '$label, $count filas, expandido';
  }

  @override
  String listGroupCollapsed(String label, int count) {
    return '$label, $count filas, contraído';
  }

  @override
  String get adminLanguagesTitle => 'Idiomas del contenido';

  @override
  String get adminLanguagesHelp =>
      'Los idiomas en los que su empresa escribe e imprime: textos de productos, listas de precios, base de conocimiento, respuestas, correos y documentos. Los selectores de idioma ofrecen estos idiomas en este orden.';

  @override
  String get adminLanguagesDefault => 'Predeterminado';

  @override
  String get adminLanguagesMakeDefault => 'Predeterminar';

  @override
  String get adminLanguagesRemove => 'Quitar idioma';

  @override
  String get adminLanguagesAdd => 'Añadir idioma';

  @override
  String get adminLanguagesSearch => 'Buscar por nombre o código';

  @override
  String get adminLanguagesSaved => 'Idiomas guardados';

  @override
  String get adminTranslations => 'Traducciones';

  @override
  String get translationsTitle => 'Traducciones';

  @override
  String get translationsHelp =>
      'Añada un idioma de interfaz o corrija textos sin una nueva versión: exporte la plantilla en inglés, tradúzcala e importe el archivo. Los textos que falten se muestran en inglés.';

  @override
  String get translationsDomainApp => 'Interfaz';

  @override
  String get translationsDomainDocuments => 'Documentos';

  @override
  String get translationsDomainMail => 'Correos del sistema';

  @override
  String get translationsExportTemplate => 'Exportar plantilla en inglés';

  @override
  String get translationsImport => 'Importar archivo';

  @override
  String get translationsExport => 'Exportar';

  @override
  String get translationsDelete => 'Quitar textos de la empresa';

  @override
  String get translationsShipped => 'Incluido';

  @override
  String translationsCompanyTexts(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count textos de la empresa',
      one: '1 texto de la empresa',
      zero: 'ningún texto de la empresa',
    );
    return '$_temp0';
  }

  @override
  String get translationsSaved => 'Traducciones guardadas';

  @override
  String get translationsDeleted => 'Textos de la empresa eliminados';

  @override
  String get translationsExported => 'Archivo exportado';

  @override
  String get translationsBadFile =>
      'El archivo no es un archivo ARB o JSON con textos.';

  @override
  String translationsBadKeys(String keys) {
    return 'Claves desconocidas o mensajes no válidos: $keys';
  }

  @override
  String get translationsMissingOnly => 'Solo faltantes';

  @override
  String get adminServiceAccounts => 'Cuentas de servicio';

  @override
  String get saHelp =>
      'Una cuenta de servicio es un acceso para una herramienta externa, no para una persona. Asígnele roles y una clave de acceso; la herramienta envía la clave con cada solicitud. Sean cuales sean sus roles, una cuenta de servicio no puede gestionar usuarios, claves de acceso ni el inicio de sesión.';

  @override
  String get saNew => 'Nueva cuenta de servicio';

  @override
  String get saEdit => 'Editar cuenta de servicio';

  @override
  String get saNone => 'Aún no hay cuentas de servicio.';

  @override
  String get saRolesHelp =>
      'Asigne solo los roles que la herramienta necesita.';

  @override
  String get saActiveHelp =>
      'Una cuenta desactivada no puede iniciar sesión; sus claves de acceso se conservan.';

  @override
  String get saNewKey => 'Nueva clave de acceso';

  @override
  String get saKeyLabel => '¿Para qué es?';

  @override
  String get saKeyDays => 'Válida durante (días, de 1 a 366)';

  @override
  String get saKeyCreate => 'Crear clave de acceso';

  @override
  String get saKeyShownOnce =>
      'Copie la clave de acceso ahora y guárdela en el almacén de secretos de la herramienta. Solo se muestra esta vez.';

  @override
  String get saCopy => 'Copiar';

  @override
  String get saCopied => 'Copiado';

  @override
  String get saRevoke => 'Revocar';

  @override
  String get saRevokeConfirm =>
      '¿Revocar esta clave de acceso? La herramienta que la usa ya no podrá iniciar sesión.';

  @override
  String get saNoKeys =>
      'Sin claves de acceso: esta cuenta aún no puede iniciar sesión.';

  @override
  String saKeyExpires(String date) {
    return 'caduca el $date';
  }

  @override
  String saKeyExpired(String date) {
    return 'caducó el $date';
  }

  @override
  String saKeyRevoked(String date) {
    return 'revocada el $date';
  }

  @override
  String saKeyLastUsed(String date) {
    return 'último uso el $date';
  }

  @override
  String get saKeyNeverUsed => 'nunca usada';

  @override
  String get adminPacks => 'Paquetes';

  @override
  String get packHelp =>
      'Un paquete es un archivo de su integrador con familias de productos, zonas de precios y sus márgenes, tipos de situación existente, atributos, reglas de coincidencia, asignaciones de importación, configuradores y plantillas de documentos. Elija el archivo para ver qué haría la carga; no se guarda nada hasta que lo cargue. La carga crea lo que falta y actualiza lo que difiere. Lo que no está en el paquete se conserva, con una excepción: para cada zona de precios que el paquete incluye en los márgenes, sus márgenes se sustituyen, de modo que se eliminan los márgenes que el paquete no indica para esa zona. Cargar márgenes no cambia ningún precio. Cargar el mismo paquete de nuevo no cambia nada.';

  @override
  String get packChoose => 'Elegir archivo de paquete';

  @override
  String get packChooseOther => 'Elegir otro archivo de paquete';

  @override
  String get packNotJson => 'Este archivo no es un documento JSON.';

  @override
  String get packNotObject =>
      'Este archivo no es un paquete: debe contener un objeto JSON.';

  @override
  String get packTooLarge =>
      'El archivo es demasiado grande: un paquete puede tener hasta 50 MiB.';

  @override
  String packSubtitle(String code, String version, String file) {
    return '$code · versión $version · $file';
  }

  @override
  String get packCanLoad =>
      'El paquete se puede cargar. Aún no se ha guardado nada.';

  @override
  String get packInPlace =>
      'Todo lo que contiene este paquete ya está en su sitio. Cargarlo no cambia nada.';

  @override
  String get packHasProblems =>
      'El paquete tiene problemas y no se puede cargar. No se ha guardado nada.';

  @override
  String get packWasLoaded => 'El paquete se ha cargado.';

  @override
  String packCounts(int created, int updated, int unchanged, int errors) {
    return 'Nuevos: $created · Modificados: $updated · Sin cambios: $unchanged · Problemas: $errors';
  }

  @override
  String packUnchangedHidden(int count) {
    return 'Los elementos sin cambios no se muestran ($count).';
  }

  @override
  String get packLoad => 'Cargar paquete';

  @override
  String get packKindFamily => 'Familia de productos';

  @override
  String get packKindAttribute => 'Atributo';

  @override
  String get packKindMapping => 'Asignación de importación';

  @override
  String get packKindConfigurator => 'Configurador';

  @override
  String get packOutcomeCreated => 'Nuevo';

  @override
  String get packOutcomeUpdated => 'Modificado';

  @override
  String get packOutcomeUnchanged => 'Sin cambios';

  @override
  String get packOutcomeError => 'Problema';

  @override
  String get packLoadedTitle => 'Paquetes cargados';

  @override
  String get packNoneLoaded => 'Aún no se ha cargado ningún paquete.';

  @override
  String packLoadedLine(String code, String version, String date) {
    return '$code · versión $version · cargado el $date';
  }

  @override
  String packLastLoad(int created, int updated, int unchanged) {
    return 'Última carga: $created nuevos, $updated modificados, $unchanged sin cambios';
  }

  @override
  String get packExportTitle => 'Exportar como paquete';

  @override
  String get packExportHelp =>
      'Escribe la configuración de esta empresa en un archivo de paquete: todas las familias de productos, zonas de precios con sus márgenes, tipos de situación existente, atributos, reglas de coincidencia y asignaciones de importación guardadas, la revisión activa de cada configurador en uso y las plantillas de documentos propias de la empresa. Guarde el archivo en un repositorio o cárguelo en otra instalación. Cargarlo aquí de nuevo no cambia nada, salvo que un configurador del archivo tenga un borrador: entonces la carga se rechaza para no sobrescribir el borrador.';

  @override
  String get packExportCode => 'Código (minúsculas, dígitos, . _ -)';

  @override
  String get packExportName => 'Nombre (vacío: el código)';

  @override
  String get packExportVersion => 'Versión (vacío: la fecha de hoy)';

  @override
  String get packExport => 'Exportar';

  @override
  String packExportSaved(String file) {
    return 'Guardado como $file';
  }

  @override
  String get packKindZone => 'Zona de precios';

  @override
  String get packKindBaselineType => 'Tipo de situación existente';

  @override
  String get packKindMatchRule => 'Regla de coincidencia';

  @override
  String get packKindZoneMarkups => 'Márgenes de la zona de precios';

  @override
  String get packKindDocumentTemplate => 'Plantilla de documento';

  @override
  String get adminTemplates => 'Plantillas de documentos';

  @override
  String get tplHelp =>
      'Los documentos se componen con plantillas en el lenguaje Typst. Esta empresa puede tener su propia plantilla para cada documento; los demás se crean con la plantilla que viene con TradoCraft. Una plantilla no se comprueba al guardarla. La vista previa crea un PDF de lo que hay en el editor con datos de ejemplo, antes de guardar nada. Un documento real puede contener datos que el ejemplo no tiene, así que cree uno también después de guardar. Si falla, corrija la plantilla o vuelva a la suministrada.';

  @override
  String get tplShipped => 'Plantilla suministrada';

  @override
  String get tplOwn => 'Plantilla propia';

  @override
  String tplOwnChanged(String date) {
    return 'Plantilla propia, modificada el $date';
  }

  @override
  String get tplEdit => 'Editar';

  @override
  String get tplIsOwn => 'Esta es la plantilla propia de la empresa.';

  @override
  String get tplIsOwnDirty =>
      'La plantilla propia de la empresa, con cambios sin guardar.';

  @override
  String get tplIsShipped =>
      'Esta es la plantilla suministrada. Modifíquela y guarde para dar a la empresa la suya.';

  @override
  String get tplIsShippedDirty =>
      'La plantilla suministrada, con cambios sin guardar.';

  @override
  String get tplSource => 'Código Typst';

  @override
  String get tplSave => 'Guardar como plantilla de la empresa';

  @override
  String get tplSaved =>
      'Guardado. El próximo documento de este tipo se crea con esta plantilla: cree uno para comprobarla.';

  @override
  String get tplChooseFile => 'Tomar de un archivo (.typ)';

  @override
  String get tplDownload => 'Descargar';

  @override
  String get tplUndo => 'Deshacer cambios';

  @override
  String get tplReset => 'Volver a usar la plantilla suministrada';

  @override
  String get tplResetBody =>
      'La plantilla propia de la empresa se elimina y no se puede recuperar desde aquí. Si puede volver a necesitarla, descárguela antes. Se descarga el texto del editor: para conservar la plantilla guardada, deshaga sus cambios antes de descargar, lo que los descarta.';

  @override
  String get tplResetConfirm => 'Eliminar plantilla propia';

  @override
  String get tplResetDone => 'Se vuelve a usar la plantilla suministrada.';

  @override
  String get tplDiscardTitle => '¿Descartar los cambios?';

  @override
  String tplDiscardBody(String document) {
    return 'Sus cambios en la plantilla de $document no están guardados.';
  }

  @override
  String get tplDiscard => 'Descartar cambios';

  @override
  String get tplKeep => 'Seguir editando';

  @override
  String get tplEmpty => 'La plantilla está vacía.';

  @override
  String get tplTooLarge =>
      'La plantilla es demasiado grande: puede tener hasta 256 KiB.';

  @override
  String get tplNotText =>
      'Este archivo no es texto sin formato (UTF-8), así que no es una plantilla Typst.';

  @override
  String get tplDocCustomerInvoice => 'Factura de cliente y nota de crédito';

  @override
  String get tplDocDeliveryNote => 'Albarán de entrega';

  @override
  String get tplDocOrderConfirmation => 'Confirmación de pedido';

  @override
  String get tplDocPriceList => 'Lista de precios';

  @override
  String get tplDocProductionOrder => 'Orden de producción';

  @override
  String get tplDocQuotation => 'Presupuesto';

  @override
  String get tplDocReport => 'Informe';

  @override
  String get tplDocServiceReport => 'Informe de servicio';

  @override
  String get tplPreviewSaved =>
      'Vista previa guardada: un PDF con datos de ejemplo. No se ha guardado nada.';

  @override
  String get loginErrInsecure =>
      'Un token de acceso no se envía por una conexión sin cifrar a otro equipo. Use una dirección https:// (http simple solo se permite para localhost).';

  @override
  String get portalSignOutNotForgotten =>
      'Ha cerrado la sesión, pero este dispositivo no pudo olvidar el inicio de sesión. Puede volver tras un reinicio; borre los datos del sitio en este navegador para estar seguro.';

  @override
  String get portalSessionEnded =>
      'Su sesión ha terminado: se cierra tras una hora sin actividad, y como máximo tras un día. Solicite un nuevo enlace de inicio de sesión para continuar.';

  @override
  String get portalSignOutEverywhere => 'Cerrar sesión en todas partes';

  @override
  String get portalSignOutEverywhereHelp =>
      '¿Ha iniciado sesión en un dispositivo que ya no utiliza? Esto cierra su sesión en todos los dispositivos y navegadores, incluido este.';

  @override
  String get signOutNotForgotten =>
      'Ha cerrado la sesión, pero este dispositivo no pudo olvidar el inicio de sesión. Puede volver la próxima vez que se inicie la aplicación.';

  @override
  String get signOutEverywhere => 'Cerrar sesión en todas partes';

  @override
  String get signOutEverywhereBody =>
      '¿Cerrar la sesión en todos los dispositivos y navegadores donde la tiene abierta ahora, también en este? Para seguir trabajando en alguno, vuelva a iniciar sesión allí.';

  @override
  String signOutEverywhereFailed(String error) {
    return 'No se ha podido confirmar el cierre de sesión en todas partes: $error';
  }

  @override
  String get baselineItemChangedElsewhere =>
      'Otra persona ha cambiado este elemento mientras tanto. Cierre esta ventana para ver su cambio y vuelva a hacer el suyo.';

  @override
  String get plGenCancelled => 'no guardado (cancelado)';

  @override
  String cbSavedNotRefreshed(String error) {
    return 'Guardado. No se pudo actualizar la lista: $error';
  }

  @override
  String get rsDayOfMonthInvalid => 'Introduzca un día del mes del 1 al 28.';

  @override
  String get adminCustomFields => 'Campos adicionales';

  @override
  String get cfEntityCustomer => 'Clientes';

  @override
  String get cfEntityContact => 'Contactos';

  @override
  String get cfEntitySupplier => 'Proveedores';

  @override
  String get cfEntityProduct => 'Productos';

  @override
  String get cfEntityLabel => 'Campos de';

  @override
  String get cfKindText => 'Texto';

  @override
  String get cfKindNumber => 'Número';

  @override
  String get cfKindBoolean => 'Sí/No';

  @override
  String get cfKindDate => 'Fecha';

  @override
  String get cfKindChoice => 'Opción';

  @override
  String get cfNew => 'Nuevo campo';

  @override
  String get cfEdit => 'Editar campo adicional';

  @override
  String get cfEmpty => 'Aún no hay campos adicionales definidos.';

  @override
  String get cfKey => 'Clave';

  @override
  String get cfKeyInvalid =>
      'La clave se compone de minúsculas, dígitos y guiones bajos, empieza por una letra y tiene como máximo 64 caracteres.';

  @override
  String cfLabelIn(String language) {
    return 'Etiqueta ($language)';
  }

  @override
  String get cfLabelRequired =>
      'Dé al campo una etiqueta en al menos un idioma.';

  @override
  String get cfOptionsNeeded => 'Una opción necesita entre 1 y 200 valores.';

  @override
  String get cfOptionValueBlank => 'Cada opción necesita un valor.';

  @override
  String get cfOptionDuplicate =>
      'Los valores de las opciones deben ser únicos.';

  @override
  String get cfOptionsTooMany =>
      'Una opción puede tener como máximo 200 valores.';

  @override
  String cfDeleteConfirm(String key) {
    return '¿Eliminar el campo adicional \"$key\"? Si ya hay registros con un valor, desactívelo en su lugar (desmarque Activo).';
  }

  @override
  String get cfDeleted => 'Campo adicional eliminado.';

  @override
  String cfLoadFailed(String error) {
    return 'No se pudieron cargar los campos adicionales: $error';
  }

  @override
  String get cfSection => 'Campos adicionales';

  @override
  String cfSectionFor(String name) {
    return 'Campos adicionales · $name';
  }

  @override
  String get cfLoading => 'Cargando campos adicionales...';

  @override
  String get cfSave => 'Guardar campos adicionales';

  @override
  String get cfSaved => 'Campos adicionales guardados.';

  @override
  String get cfChanged =>
      'Otra persona ha modificado estos campos. Se muestran los últimos valores; vuelva a hacer su cambio.';

  @override
  String get cfFix => 'Corrija los campos marcados y guarde de nuevo.';

  @override
  String get cfErrNumber => 'Introduzca un número, por ejemplo 12,5.';

  @override
  String get cfErrText => 'Use como máximo 2000 caracteres.';

  @override
  String get cfErrDate => 'Introduzca una fecha como AAAA-MM-DD.';

  @override
  String get cfUnset => 'Sin definir';

  @override
  String get cfYes => 'Sí';

  @override
  String get cfNo => 'No';

  @override
  String cfInactiveLabel(String label) {
    return '$label (inactivo)';
  }

  @override
  String get cfPickDate => 'Elegir una fecha';

  @override
  String get cfClear => 'Borrar';

  @override
  String get cfReload => 'Recargar';

  @override
  String get cfUnsavedTitle => 'Campos adicionales sin guardar';

  @override
  String get cfUnsavedBody =>
      'Los campos adicionales tienen cambios sin guardar. Vuelva atrás para guardarlos con \"Guardar campos adicionales\", o descártelos.';

  @override
  String get cfGoBack => 'Volver';

  @override
  String get cfDiscard => 'Descartar';

  @override
  String impCustomMissing(String fields) {
    return 'La asignación guardada usa campos adicionales que ya no existen o están inactivos: $fields. Esas columnas asignadas se ignoran y los valores fijos de esos campos se omiten en la importación.';
  }

  @override
  String impCustomUnknown(String fields) {
    return 'Campo adicional desconocido: $fields. Elija otro campo o Ignorar.';
  }

  @override
  String impCustomLoadFailed(String error) {
    return 'No se pudieron cargar los campos adicionales, por lo que no se pueden asignar: $error';
  }

  @override
  String get custMobile => 'Móvil';

  @override
  String get custFax => 'Fax';

  @override
  String get custWebsite => 'Sitio web';

  @override
  String get custDeliveryAddress => 'Dirección de entrega';

  @override
  String get custDeliverySame => 'Igual que la dirección principal';

  @override
  String get custDeliveryCountryRequired =>
      'El país de entrega es obligatorio cuando se indica una dirección de entrega.';

  @override
  String get custBlocked => 'Bloqueado';

  @override
  String get custNotBlocked => 'No bloqueado';

  @override
  String get custBlockedReason => 'Motivo del bloqueo';

  @override
  String get custBlockedHelp =>
      'Sin nuevos presupuestos ni pedidos. Los documentos existentes siguen disponibles.';

  @override
  String custMaxChars(int max) {
    return 'Máximo $max caracteres';
  }

  @override
  String get impChangeValues => 'Cambiar valores';

  @override
  String impChangeTranslate(int count) {
    return 'Traducir ($count)';
  }

  @override
  String impChangeDate(String pattern) {
    return 'Fecha $pattern';
  }

  @override
  String impChangeLookup(String entity) {
    return 'Buscar $entity';
  }

  @override
  String impChangeTitle(String column) {
    return 'Cambiar los valores de $column';
  }

  @override
  String get impChangeKind => 'Qué hacer con los valores';

  @override
  String get impChangeNone => 'Dejar los valores como están';

  @override
  String get impChangeKindTranslate => 'Traducir valores';

  @override
  String get impChangeKindDate => 'Formato de fecha';

  @override
  String get impChangeKindLookup => 'Buscar otro registro';

  @override
  String get impChangeSuggestDate =>
      'Este campo es una fecha, por eso se sugiere un formato de fecha.';

  @override
  String get impTrFrom => 'En el archivo';

  @override
  String get impTrTo => 'Pasa a ser';

  @override
  String get impTrAdd => 'Añadir valor';

  @override
  String impTrRemove(int n) {
    return 'Quitar la fila $n';
  }

  @override
  String get impTrLoad => 'Cargar valores del archivo';

  @override
  String impTrLoaded(int count) {
    return 'Se añadieron $count valores del archivo.';
  }

  @override
  String get impTrTruncated =>
      'El archivo tiene más de 500 valores distintos: solo se cargaron los 500 primeros.';

  @override
  String impTrRowCount(int count) {
    return '$count filas';
  }

  @override
  String get impTrCompareHelp =>
      'Los valores se comparan sin espacios alrededor y sin distinguir mayúsculas. Deje vacía la primera casilla para dar un valor por defecto a las celdas vacías.';

  @override
  String get impTrOtherwise => 'Otros valores';

  @override
  String get impTrKeep => 'Dejar como están';

  @override
  String get impTrMakeEmpty => 'Vaciar';

  @override
  String get impTrReportError => 'Informar de un error';

  @override
  String get impTrOtherwiseHelp =>
      'Se aplica a valores no vacíos que faltan en la lista. Las celdas vacías siguen vacías salvo que se defina un valor predeterminado.';

  @override
  String get impTrNoEntries => 'Añada al menos un valor.';

  @override
  String impTrTooMany(int max) {
    return 'Como máximo $max valores.';
  }

  @override
  String impTrFromLong(int max) {
    return 'Como máximo $max caracteres.';
  }

  @override
  String impTrToLong(int max) {
    return 'Como máximo $max caracteres.';
  }

  @override
  String get impTrDuplicate =>
      'Este valor está dos veces en la lista (se ignoran espacios y mayúsculas).';

  @override
  String get impDateHelp =>
      'Elija cómo escribe el archivo las fechas, por ejemplo 31/01/2026 es DD/MM/YYYY. Las celdas pasan a YYYY-MM-DD. Las celdas de fecha de una hoja de cálculo no necesitan formato.';

  @override
  String get impDatePattern => 'Patrón de fecha';

  @override
  String get impDateOther => 'Otro patrón';

  @override
  String get impDateCustom => 'Su patrón';

  @override
  String get impDateCustomHelp =>
      'Use YYYY o YY, MM o M, DD o D y separadores.';

  @override
  String get impDateTime => 'Los valores pueden incluir una hora';

  @override
  String get impDateTimeHelp =>
      'Se comprueba y descarta la hora del texto. Las celdas de fecha y hora de la hoja de cálculo conservan la hora.';

  @override
  String get impDatePreview => 'Vista previa';

  @override
  String get impDateNotRecognised => 'no reconocido';

  @override
  String get impDateNoSamples => 'No hay valores de ejemplo que mostrar.';

  @override
  String get impDateErrEmpty => 'Introduzca un patrón de fecha.';

  @override
  String impDateErrTooLong(int max) {
    return 'Como máximo $max caracteres.';
  }

  @override
  String impDateErrToken(String token) {
    return 'Parte desconocida \"$token\" en el patrón.';
  }

  @override
  String get impDateErrParts =>
      'Un patrón necesita un año (YYYY o YY), un mes (MM o M) y un día (DD o D), una vez cada uno.';

  @override
  String get impDateErrAdjacent =>
      'M y D deben estar separados del número siguiente por un separador, por ejemplo D/M/YYYY.';

  @override
  String get impLkHelp =>
      'Las celdas contienen el id que otro sistema dio a un registro. Pasan a ser la clave de ese registro. Importe antes esos registros, con sus id externos y la misma fuente; además necesita permiso para leerlos.';

  @override
  String get impLkEntity => 'Buscar en';

  @override
  String get impLkSource => 'Fuente';

  @override
  String get impLkSourceHelp =>
      'La etiqueta del otro sistema, tal como se dio al importar esos registros.';

  @override
  String get impLkNoEntities =>
      'Ninguna entidad que pueda leer guarda referencias externas.';

  @override
  String get impLkNoSources =>
      'Todavía no se ha importado ningún registro de este tipo con un identificador externo. Impórtelos primero, con su identificador externo y una fuente.';

  @override
  String impLkSourcesInUse(String sources) {
    return 'En uso: $sources';
  }

  @override
  String impLkNamesLong(int max) {
    return 'La fuente tiene como máximo $max caracteres.';
  }

  @override
  String get impSkipRaw =>
      'Las condiciones miran los valores tal como están en el archivo, antes de cualquier cambio de valores.';

  @override
  String get impProfExport => 'Exportar perfil…';

  @override
  String get impProfImport => 'Importar perfil…';

  @override
  String get impProfExportTitle => 'Exportar un perfil de importación';

  @override
  String get impProfExportHelp =>
      'Un perfil es un único archivo con las asignaciones guardadas que elija (columnas, cambios de valores, valores fijos, condiciones y reglas) y los campos adicionales que utilizan. No contiene registros importados ni datos de la empresa, pero los valores fijos, las condiciones y los valores traducidos se copian tal cual: revíselos antes de compartir el archivo.';

  @override
  String get impProfName => 'Nombre del perfil';

  @override
  String get impProfChoose =>
      'Asignaciones guardadas que se incluyen en el perfil';

  @override
  String get impProfNoMappings =>
      'Todavía no hay asignaciones guardadas. Guarde primero una asignación en el paso Columnas.';

  @override
  String impProfTooMany(int max) {
    return 'Un perfil admite como máximo $max asignaciones.';
  }

  @override
  String get impProfExportAction => 'Exportar';

  @override
  String get impProfSaved => 'Perfil guardado.';

  @override
  String get impProfWarnings => 'Conviene saber:';

  @override
  String get impProfImportTitle => 'Importar un perfil de importación';

  @override
  String get impProfImportHelp =>
      'Elija un archivo de perfil para ver qué haría su importación. No se guarda nada hasta que elija Importar. Los campos adicionales que faltan se crean; los campos y asignaciones existentes nunca se cambian sin su consentimiento.';

  @override
  String get impProfChooseFile => 'Elegir archivo de perfil';

  @override
  String get impProfNotJson => 'Este archivo no es un documento JSON.';

  @override
  String get impProfNotObject =>
      'Este archivo no es un perfil de importación: debe contener un único objeto JSON.';

  @override
  String get impProfApply => 'Importar';

  @override
  String get impProfExisting =>
      'Asignaciones guardadas con el mismo nombre que difieren';

  @override
  String get impProfExistingSkip =>
      'Conservar las asignaciones de esta empresa';

  @override
  String get impProfExistingReplace =>
      'Sustituirlas por las asignaciones del perfil';

  @override
  String get impProfFields => 'Campos adicionales';

  @override
  String get impProfMappings => 'Asignaciones guardadas';

  @override
  String get impProfCreated => 'Creado';

  @override
  String get impProfReplaced => 'Sustituido';

  @override
  String get impProfSkipped => 'Conservado (difiere del perfil)';

  @override
  String get impProfUnchanged => 'Ya es igual';

  @override
  String get impProfExists => 'Ya existe, se conserva tal cual';

  @override
  String get impProfConflict => 'Problema';

  @override
  String get impProfWouldCreate => 'Se creará';

  @override
  String get impProfWouldReplace => 'Se sustituirá';

  @override
  String get impProfVerdictApplied => 'El perfil se ha importado.';

  @override
  String get impProfVerdictConflicts =>
      'El perfil tiene problemas y no se puede importar. No se ha guardado nada.';

  @override
  String get impProfVerdictReady =>
      'El perfil se puede importar. Todavía no se ha guardado nada.';

  @override
  String get impProfVerdictNothing =>
      'Importar este perfil con las opciones elegidas no cambia nada.';

  @override
  String get impSuggested => 'Sugerido';

  @override
  String get impNewField => 'Nuevo campo adicional…';

  @override
  String impNewFieldFor(String column) {
    return 'Nuevo campo adicional para $column';
  }

  @override
  String get impNewFields =>
      'Nuevos campos adicionales para columnas sin emparejar…';

  @override
  String get impNewFieldsTitle =>
      'Nuevos campos adicionales para columnas sin emparejar';

  @override
  String get impNewFieldLabel => 'Etiqueta';

  @override
  String get impNewFieldKind => 'Tipo';

  @override
  String get impNewFieldOptions => 'Opciones, una por línea';

  @override
  String get impNewFieldReading => 'Leyendo los valores de la columna…';

  @override
  String impNewFieldValuesFailed(String error) {
    return 'No se pudieron leer los valores de la columna, así que no se propone un tipo: $error';
  }

  @override
  String impNewFieldDateFormat(String pattern) {
    return 'Las fechas están escritas como $pattern: la columna se leerá con ese patrón.';
  }

  @override
  String get impNewFieldCreate => 'Crear';

  @override
  String get impNewFieldKeyTaken =>
      'Otro campo adicional de esta entidad tiene esta clave.';

  @override
  String get impNewFieldLabelInvalid =>
      'Indique una etiqueta de 1 a 200 caracteres.';

  @override
  String get impNewFieldOptionsInvalid =>
      'Una lista de opciones necesita de 1 a 200 opciones de 200 caracteres como máximo cada una.';

  @override
  String impNewFieldCreated(String key, String column) {
    return 'Campo adicional $key creado y elegido para $column.';
  }

  @override
  String impNewFieldExisted(String key, String column) {
    return 'El campo adicional $key ya existía y se ha elegido para $column.';
  }

  @override
  String impNewFieldNotPaired(String key, String column) {
    return 'El campo adicional $key existe, pero $column no se ha emparejado con él: elíjalo en la lista de la columna.';
  }

  @override
  String get impNewFieldsHelp =>
      'Marque las columnas para las que crear un campo adicional. Cada campo se crea por turno y se elige para su columna.';

  @override
  String get impNewFieldsNone => 'Cada columna tiene un campo.';

  @override
  String get impNewFieldsCreateChecked => 'Crear los campos marcados';

  @override
  String impNewFieldsSelect(String column) {
    return 'Crear un campo adicional para $column';
  }

  @override
  String get impColLanguage => 'Idioma';

  @override
  String get impNewFieldsUndo => 'Deshacer (eliminar este campo)';

  @override
  String get impNewFieldsRowCreated => 'Creado';

  @override
  String get impNewFieldsRowExisted => 'Ya existía, elegido para la columna';

  @override
  String get impNewFieldsRowNotPaired =>
      'Existe, pero no se ha elegido para la columna: elíjalo en su lista';

  @override
  String impNewFieldsRowFailed(String error) {
    return 'Error: $error';
  }

  @override
  String impNewFieldsDone(int created, int failed) {
    String _temp0 = intl.Intl.pluralLogic(
      created,
      locale: localeName,
      other: '$created creados',
      one: '1 creado',
    );
    return '$_temp0, $failed con error.';
  }

  @override
  String get impLeaveRow => 'Omitir esta fila';

  @override
  String impLeaveRowHelp(String column, String value) {
    return 'Añade una condición en Omitir filas: se omite toda fila en la que $column sea «$value».';
  }

  @override
  String get impBlankValue => 'Importar sin este valor';

  @override
  String impBlankValueHelp(String column, String value) {
    return 'Cambia los valores de $column: «$value» se lee como una celda vacía. En un registro existente, el campo se vacía o conserva su valor si no puede estar vacío.';
  }

  @override
  String get scanWithCamera => 'Escanear con la cámara';

  @override
  String get scanTorch => 'Linterna';

  @override
  String scanCameraUnavailable(String error) {
    return 'No se puede usar la cámara: $error';
  }

  @override
  String get scanFieldLabel => 'Escanear';

  @override
  String get scanFieldHint => 'Escanee, o escriba un código y pulse Intro';

  @override
  String get scanSettings => 'Ajustes del escáner';

  @override
  String get scanSettingsHelp =>
      'Estos ajustes solo valen para este dispositivo. Un escáner en modo teclado debe terminar cada código con Intro.';

  @override
  String get scanSettingsMaxGap =>
      'Pausa máxima entre dos caracteres de un escaneo (ms)';

  @override
  String get scanSettingsMinLength => 'Código más corto';

  @override
  String get scanSettingsSeparator =>
      'Carácter que envía el escáner para el separador GS1';

  @override
  String get scanSettingsIntentAction => 'Acción del intent (terminal Android)';

  @override
  String get scanSettingsIntentExtras =>
      'Extras del intent con el código, separados por comas';

  @override
  String scanLocationSet(String location) {
    return 'Ubicación $location';
  }

  @override
  String scanAmbiguous(String code) {
    return '$code corresponde a varios registros: elija a mano.';
  }

  @override
  String scanDoesNotFit(String code) {
    return '$code no sirve aquí.';
  }

  @override
  String scanClearQuantityFirst(String code) {
    return '$code: borre primero la cantidad, que es de otro producto, lote o unidad.';
  }

  @override
  String scanNotInStock(String code) {
    return '$code no está en stock: no hay tal lote o unidad serializada que tomar.';
  }

  @override
  String productBarcodeGs1WithoutGtin(String code) {
    return '$code es un código GS1 sin GTIN; escanee o escriba el código de barras propio del producto.';
  }

  @override
  String scanNothingFound(String code) {
    return 'No se conoce nada con el código $code.';
  }

  @override
  String scanOtherProduct(String code, String product) {
    return '$code es el producto $product, no el de este movimiento.';
  }

  @override
  String get productBarcodes => 'Códigos de barras';

  @override
  String get productBarcodeAdd => 'Añadir un código de barras';

  @override
  String productBarcodeCheckDigit(String code, String kind, String digit) {
    return '$code parece un $kind, pero el dígito de control es incorrecto: el último dígito debería ser $digit.';
  }

  @override
  String productBarcodeTwice(String code) {
    return '$code ya es un código de barras de este producto.';
  }

  @override
  String countScanAt(String location) {
    return 'Escaneando en $location';
  }

  @override
  String countScanCounted(String product, String quantity, String location) {
    return '$product: $quantity contado(s) en $location';
  }

  @override
  String countScanWhichLocation(String product) {
    return '$product se cuenta en varias ubicaciones: escanee primero la ubicación.';
  }

  @override
  String countScanNoLine(String product) {
    return '$product aún no tiene línea aquí: añádala.';
  }

  @override
  String get labelsPrint => 'Imprimir etiquetas';

  @override
  String get labelsSize => 'Tamaño de etiqueta';

  @override
  String get labelsSizeSheet => 'Hoja A4, 3 × 8 etiquetas';

  @override
  String get locationBarcode => 'Código para escanear';

  @override
  String get tplDocLabels =>
      'Etiquetas de ubicaciones, lotes, números de serie y productos';

  @override
  String get calTitle => 'Calendario';

  @override
  String get moduleCalendar => 'Calendario';

  @override
  String get moduleAccounting => 'Contabilidad';

  @override
  String get calToday => 'Hoy';

  @override
  String get calDay => 'Día';

  @override
  String get calWeek => 'Semana';

  @override
  String get calMonth => 'Mes';

  @override
  String get calPrevious => 'Anterior';

  @override
  String get calNext => 'Siguiente';

  @override
  String get calNewMeeting => 'Nueva reunión';

  @override
  String get calPlanMeeting => 'Planificar reunión';

  @override
  String get calPeople => 'Personas';

  @override
  String get calMe => 'Yo';

  @override
  String get calOnlyMe => 'Solo yo';

  @override
  String calPeopleCount(int count) {
    return '$count personas';
  }

  @override
  String get calColleagues => 'Compañeros';

  @override
  String get calTeams => 'Equipos';

  @override
  String get calShow => 'Mostrar';

  @override
  String get calTruncated =>
      'No se muestra todo. Elija menos personas o un periodo más corto.';

  @override
  String get calEmptyDay => 'Nada previsto';

  @override
  String get calBusy => 'Ocupado';

  @override
  String get calKindMeeting => 'Reunión';

  @override
  String get calKindFieldJob => 'Intervención';

  @override
  String get calKindActivity => 'Actividad';

  @override
  String get calKindAbsence => 'Ausencia';

  @override
  String get calLoadFailed => 'No se pudo cargar el calendario.';

  @override
  String get calRetry => 'Reintentar';

  @override
  String get calAllDay => 'Todo el día';

  @override
  String get calSettings => 'Ajustes del calendario';

  @override
  String get calSettingsTimeZone => 'Mi zona horaria';

  @override
  String calSettingsTimeZoneHint(String zone) {
    return 'Sin zona propia, se usa la de la empresa ($zone)';
  }

  @override
  String get calSettingsReminder => 'Recordatorio antes de una reunión';

  @override
  String get calReminderOff => 'Sin recordatorio';

  @override
  String calReminderMinutes(int minutes) {
    return '$minutes minutos antes';
  }

  @override
  String get calSettingsMail =>
      'Enviarme un correo sobre invitaciones y cambios';

  @override
  String get calSettingsActivities => 'Enviarme mis actividades vencidas';

  @override
  String get calSettingsCompanyZone => 'Zona horaria de la empresa';

  @override
  String get calSettingsSaved => 'Ajustes guardados';

  @override
  String get calMeetingNew => 'Nueva reunión';

  @override
  String get calMeetingEdit => 'Cambiar reunión';

  @override
  String get calFieldTitle => 'Título';

  @override
  String get calStartDate => 'Primer día';

  @override
  String get calEndDate => 'Último día';

  @override
  String get calFrom => 'Desde';

  @override
  String get calUntilTime => 'Hasta';

  @override
  String get calDate => 'Fecha';

  @override
  String get calTimeZone => 'Zona horaria';

  @override
  String calTimesIn(String zone) {
    return 'Horas en $zone';
  }

  @override
  String get calZoneHint =>
      'El calendario muestra las horas en esta zona. Cámbiela en los ajustes del calendario.';

  @override
  String calMovedTo(String when) {
    return 'Reunión movida al $when';
  }

  @override
  String get calMoveHint =>
      'Mantenga pulsada una de sus reuniones para moverla.';

  @override
  String get calZonePick => 'Elegir una zona horaria';

  @override
  String get calZoneSearch => 'Buscar una ciudad o región';

  @override
  String get calZoneNoMatch => 'Ninguna zona horaria coincide.';

  @override
  String calZoneCompany(String zone) {
    return 'La zona de la empresa ($zone)';
  }

  @override
  String get calRepeat => 'Repetir';

  @override
  String get calRepeatNone => 'No se repite';

  @override
  String get calRepeatDaily => 'Cada día';

  @override
  String get calRepeatWeekly => 'Cada semana';

  @override
  String get calRepeatMonthly => 'Cada mes';

  @override
  String get calRepeatCustom => 'Regla personalizada (se conserva)';

  @override
  String get calRepeatEvery => 'Cada';

  @override
  String get calUnitDays => 'día(s)';

  @override
  String get calUnitWeeks => 'semana(s)';

  @override
  String get calUnitMonths => 'mes(es)';

  @override
  String get calRepeatOn => 'El';

  @override
  String get calRepeatEnds => 'Termina';

  @override
  String get calEndsNever => 'Nunca';

  @override
  String get calEndsOnDate => 'En una fecha';

  @override
  String get calEndsAfter => 'Tras un número de veces';

  @override
  String get calCount => 'Veces';

  @override
  String get calLocation => 'Lugar';

  @override
  String get calOnlineUrl => 'Enlace a la reunión en línea';

  @override
  String get calDescription => 'Descripción';

  @override
  String get calVisibility => 'Visibilidad';

  @override
  String get calPublic => 'Público: los compañeros ven los detalles';

  @override
  String get calPrivate => 'Privado: los demás solo ven «ocupado»';

  @override
  String get calAbout => 'Sobre';

  @override
  String get calNoRecord => 'Nada';

  @override
  String get calAttendees => 'Invitados';

  @override
  String get calAddColleague => 'Añadir compañero';

  @override
  String get calAddTeam => 'Añadir equipo';

  @override
  String get calAddContact => 'Añadir contacto';

  @override
  String get calAddEmail => 'Añadir dirección de correo';

  @override
  String get calEmail => 'Correo electrónico';

  @override
  String get calRequired => 'Obligatorio';

  @override
  String get calOptional => 'Opcional';

  @override
  String get calRemove => 'Quitar';

  @override
  String calConflict(String names) {
    return 'Ocupado a esta hora: $names';
  }

  @override
  String get calNoConflict =>
      'Los compañeros invitados están libres a esta hora.';

  @override
  String calOutsideHours(String names) {
    return 'Fuera del horario laboral: $names';
  }

  @override
  String get calFindTime => 'Buscar un hueco';

  @override
  String get calFindLength =>
      'Los huecos libres se buscan para reuniones de 5 minutos a un día.';

  @override
  String get calNoFreeTime =>
      'No se encontraron horas dentro del horario laboral en las dos semanas a partir del día elegido.';

  @override
  String get calResources => 'Salas y recursos';

  @override
  String get calResourcesHint =>
      'Salas, vehículos y equipos que se pueden reservar con una reunión. Cada uno lo reserva una sola reunión a la vez; desactive uno para impedir nuevas reservas.';

  @override
  String get calResourceRoom => 'Sala';

  @override
  String get calResourceVehicle => 'Vehículo';

  @override
  String get calResourceEquipment => 'Equipo';

  @override
  String get calResourceName => 'Nombre';

  @override
  String get calResourceCapacity => 'Plazas';

  @override
  String get calResourceAdd => 'Añadir';

  @override
  String calResourceSeats(int count) {
    return '$count plazas';
  }

  @override
  String get calErrTitle => 'Introduzca un título';

  @override
  String get calErrEnd => 'El final debe ser posterior al inicio';

  @override
  String get calErrUrl => 'El enlace debe empezar por http:// o https://';

  @override
  String get calErrEmail => 'Dirección de correo no válida';

  @override
  String get calErrCount => 'Introduzca un número de 1 o más';

  @override
  String get calErrWeekdays => 'Elija al menos un día de la semana';

  @override
  String get calErrUntil =>
      'El último día no puede ser anterior a la primera reunión';

  @override
  String calOrganizer(String name) {
    return 'Organizador: $name';
  }

  @override
  String get calYourAnswer => 'Su respuesta';

  @override
  String get calAccept => 'Aceptar';

  @override
  String get calTentative => 'Quizás';

  @override
  String get calDecline => 'Rechazar';

  @override
  String get calRespNeedsAction => 'Sin respuesta';

  @override
  String get calRespAccepted => 'Aceptado';

  @override
  String get calRespDeclined => 'Rechazado';

  @override
  String get calRespTentative => 'Quizás';

  @override
  String get calEdit => 'Cambiar';

  @override
  String get calCancelMeeting => 'Cancelar reunión';

  @override
  String calCancelConfirm(String title) {
    return '¿Cancelar «$title»? Los clientes e invitados externos con dirección de correo reciben una cancelación para su calendario; se avisa a los compañeros que reciben correos de reuniones.';
  }

  @override
  String get calKeep => 'Conservar';

  @override
  String get calScopeTitle => 'Reunión periódica';

  @override
  String get calScopeChange => '¿Qué reuniones quiere cambiar?';

  @override
  String get calScopeCancel => '¿Qué reuniones quiere cancelar?';

  @override
  String get calScopeThis => 'Solo esta reunión';

  @override
  String get calScopeFollowing => 'Esta y las siguientes';

  @override
  String get calScopeAll => 'Todas las reuniones';

  @override
  String calOpenRecord(String label) {
    return 'Abrir $label';
  }

  @override
  String get calJoin => 'Unirse en línea';

  @override
  String get calSaved => 'Reunión guardada';

  @override
  String get calCancelled => 'Reunión cancelada';

  @override
  String get calAnswered => 'Respuesta enviada';

  @override
  String get calClose => 'Cerrar';

  @override
  String get calSave => 'Guardar';

  @override
  String get calRepeating => 'Periódica';

  @override
  String get calOrganizerShort => 'Organizador';

  @override
  String get calPickDate => 'Elegir fecha';

  @override
  String get calPickTime => 'Elegir hora';

  @override
  String chatterMeetingScheduled(String who, String title) {
    return '$who programó la reunión «$title»';
  }

  @override
  String chatterMeetingRescheduled(String who, String title) {
    return '$who cambió la hora de la reunión «$title»';
  }

  @override
  String chatterMeetingCancelled(String who, String title) {
    return '$who canceló la reunión «$title»';
  }

  @override
  String get calSettingsInvites => 'Invitaciones como archivo de calendario';

  @override
  String get calSettingsInvitesHint =>
      'Reciba una invitación real que su programa de calendario añade y responde, en lugar de un correo simple';

  @override
  String get calFeedTitle => 'Suscribirse en su aplicación de calendario';

  @override
  String get calFeedHint =>
      'Un enlace privado a sus reuniones, desde hace 30 días hasta un año adelante. Quien tenga el enlace puede leerlas.';

  @override
  String get calFeedNone => 'Todavía no tiene un enlace.';

  @override
  String calFeedActive(String date) {
    return 'Enlace creado el $date.';
  }

  @override
  String get calFeedCreate => 'Crear enlace';

  @override
  String get calFeedRotate => 'Nuevo enlace';

  @override
  String get calFeedRevoke => 'Revocar enlace';

  @override
  String get calFeedCopy => 'Copiar enlace';

  @override
  String get calFeedCopied => 'Copiado';

  @override
  String get calFeedShownOnce =>
      'Copie el enlace ahora y añádalo como suscripción en su aplicación de calendario: solo se muestra una vez. Un enlace nuevo anula el anterior.';

  @override
  String get calFeedRevoked => 'El enlace ya no funciona.';

  @override
  String chatterMeetingAnswered(String who, String answer, String title) {
    return '$who respondió \"$answer\" a la invitación a la reunión \"$title\"';
  }

  @override
  String get calErrInterval => 'Introduzca un intervalo de 1 o más';

  @override
  String get calErrOccurrenceOnly =>
      'Solo para esta reunión puede cambiar la hora, el título, el lugar, el enlace y la descripción. Para cambiar todo el día, los invitados, quién la ve, la zona horaria o la repetición, elija las reuniones siguientes o todas.';

  @override
  String calRepeatOnZone(String zone) {
    return 'El (días en $zone)';
  }

  @override
  String get calSettingsMicrosoft =>
      'Poner mis reuniones en mi calendario de Microsoft 365';

  @override
  String get calSettingsMicrosoftHint =>
      'Las reuniones que organice a partir de ahora van al calendario de Outlook de su dirección de correo electrónico en TradoCraft, y Outlook envía las invitaciones y recoge las respuestas. Una reunión que se repite de una forma que Outlook no admite (por ejemplo, el día 31) conserva sus invitaciones por correo electrónico.';

  @override
  String get calMicrosoftTitle => 'Calendarios de Microsoft 365';

  @override
  String get calMicrosoftHint =>
      'La aplicación Entra de la empresa (permiso de aplicación Calendars.ReadWrite). El worker lee su secreto de MAILBOX_SECRET_<nombre>, autorizado por MAILBOX_BIND_<nombre>, como para un buzón del helpdesk.';

  @override
  String get calMicrosoftTenant => 'Inquilino (ID de directorio o dominio)';

  @override
  String get calMicrosoftClient => 'ID de aplicación (cliente)';

  @override
  String get calMicrosoftSecretRef => 'Nombre del secreto';

  @override
  String get calMicrosoftActive => 'Sincronización activada';

  @override
  String get calMicrosoftSave => 'Guardar la conexión';

  @override
  String get calMicrosoftRemove => 'Eliminar la conexión';

  @override
  String get calMicrosoftSaved => 'Conexión guardada.';

  @override
  String calMicrosoftError(String error) {
    return 'El último intento falló: $error';
  }

  @override
  String calMicrosoftOk(String at) {
    return 'Última sincronización: $at';
  }

  @override
  String get calMicrosoftWaiting => 'Aún no sincronizado.';

  @override
  String get calSettingsGoogle =>
      'Poner mis reuniones en mi calendario de Google';

  @override
  String get calSettingsGoogleHint =>
      'Las reuniones que organice a partir de ahora van al calendario de Google de su dirección de correo electrónico en TradoCraft, y Google envía las invitaciones y recoge las respuestas. Sus reuniones van a un solo calendario: Microsoft 365 o Google.';

  @override
  String get calGoogleTitle => 'Calendarios de Google';

  @override
  String get calGoogleHint =>
      'La cuenta de servicio de Google Workspace de la empresa, con delegación de todo el dominio para el ámbito https://www.googleapis.com/auth/calendar.events. El worker lee su clave (el archivo de clave JSON) de MAILBOX_SECRET_<nombre>, autorizado por MAILBOX_BIND_<nombre>.';

  @override
  String get calGoogleAccount => 'Cuenta de servicio (dirección)';

  @override
  String get accTitle => 'Contabilidad';

  @override
  String get accEntries => 'Asientos';

  @override
  String get accEntry => 'Asiento contable';

  @override
  String get accChart => 'Plan de cuentas';

  @override
  String get accJournals => 'Diarios';

  @override
  String get accJournal => 'Diario';

  @override
  String get accKind => 'Tipo';

  @override
  String get accKindAsset => 'Activo';

  @override
  String get accKindLiability => 'Pasivo';

  @override
  String get accKindEquity => 'Patrimonio neto';

  @override
  String get accKindIncome => 'Ingreso';

  @override
  String get accKindExpense => 'Gasto';

  @override
  String get accKindFixedWhenUsed =>
      'El tipo no puede cambiar una vez que la cuenta tiene asientos.';

  @override
  String get accSubkind => 'Subtipo';

  @override
  String get accSubkindHint =>
      'Por ejemplo receivable, payable, bank, cash, stock o vat';

  @override
  String get accReconcilable => 'Conciliable';

  @override
  String get accNewAccount => 'Nueva cuenta';

  @override
  String get accLedger => 'Mayor';

  @override
  String get accNewJournal => 'Nuevo diario';

  @override
  String get accJournalGeneral => 'General';

  @override
  String get accJournalSales => 'Ventas';

  @override
  String get accJournalPurchase => 'Compras';

  @override
  String get accJournalBank => 'Banco';

  @override
  String get accJournalCash => 'Caja';

  @override
  String get accJournalStock => 'Existencias';

  @override
  String get accJournalOpening => 'Apertura';

  @override
  String get accJournalClosing => 'Cierre';

  @override
  String get accDraft => 'Borrador';

  @override
  String get accPosted => 'Contabilizado';

  @override
  String get accNumber => 'Número';

  @override
  String get accReference => 'Referencia';

  @override
  String get accMemo => 'Concepto';

  @override
  String get accDebit => 'Debe';

  @override
  String get accCredit => 'Haber';

  @override
  String get accBalance => 'Saldo';

  @override
  String get accAccount => 'Cuenta';

  @override
  String get accAccountHint => 'Código o nombre';

  @override
  String get accLabel => 'Descripción';

  @override
  String get accNewEntry => 'Nuevo asiento';

  @override
  String get accAddLine => 'Añadir línea';

  @override
  String get accRemoveLine => 'Quitar línea';

  @override
  String get accSaveDraft => 'Guardar borrador';

  @override
  String get accPost => 'Contabilizar';

  @override
  String get accEntryPosted => 'El asiento está contabilizado.';

  @override
  String get accReverse => 'Anular';

  @override
  String get accReversalOf => 'Anulación de';

  @override
  String get accReversedBy => 'Anulado por';

  @override
  String get accSourceDocument => 'Documento de origen';

  @override
  String get accDeleteDraft => 'Eliminar borrador';

  @override
  String get accDeleteDraftConfirm =>
      '¿Eliminar este borrador de asiento? No se puede deshacer.';

  @override
  String get accEntryChangedElsewhere =>
      'Otra persona ha cambiado este asiento. Vuelva a cargarlo para ver la última versión.';

  @override
  String get accJournalRequired => 'Elija un diario.';

  @override
  String get accDateInvalid => 'Introduzca una fecha como dd/mm/aaaa.';

  @override
  String get accAccountRequired =>
      'Cada línea con un importe necesita una cuenta.';

  @override
  String get accAmountInvalid =>
      'Un importe no es un número; corríjalo o bórrelo.';

  @override
  String get accBalanced => 'Cuadrado';

  @override
  String get accEntryShortcuts =>
      'Ctrl+S guarda el borrador, Ctrl+Intro lo contabiliza, Ctrl+L añade una línea; Intro en el último haber también.';

  @override
  String get accOpening => 'Saldo inicial';

  @override
  String get accClosing => 'Saldo final';

  @override
  String get accLedgerEmpty => 'No hay líneas contabilizadas.';

  @override
  String get accLedgerTruncated =>
      'Solo se muestran las primeras líneas; acote el período para ver el resto.';

  @override
  String accOutOfBalance(String amount) {
    return 'Descuadre de $amount';
  }

  @override
  String get accPosting => 'Contabilización';

  @override
  String get accAutomaticPosting => 'Contabilización automática';

  @override
  String get accAutomaticPostingHint =>
      'Las facturas de cliente y los abonos se contabilizan en el libro mayor al contabilizar el documento, las recepciones de mercancía al registrarlas y las facturas de proveedor al aprobarlas. Solo se puede activar cuando cada función contable tiene una cuenta.';

  @override
  String get accSetupTitle => 'Empiece con un conjunto de cuentas estándar';

  @override
  String get accSetupHint =>
      'Añade un plan de cuentas genérico, los diarios, una cuenta para cada función contable, los tipos de IVA de su país y un ejercicio para este año natural. Lo que ya existe se deja como está.';

  @override
  String get accSetupRun => 'Configurar la contabilidad';

  @override
  String accSetupDone(int accounts, int journals) {
    return 'La contabilidad está configurada: $accounts cuentas y $journals diarios añadidos.';
  }

  @override
  String get accBackfill => 'Contabilizar documentos anteriores';

  @override
  String get accBackfillHint =>
      'Contabiliza lo registrado mientras la contabilización automática estaba desactivada, cada documento en su propia fecha, con las cuentas asignadas ahora: revíselas primero. Primero ve lo que se contabilizaría.';

  @override
  String accBackfillPreview(int count) {
    return 'Se contabilizarían $count asientos. Sus fechas necesitan periodos abiertos.';
  }

  @override
  String accBackfillDone(int count) {
    return '$count asientos contabilizados.';
  }

  @override
  String get accBackfillNothing =>
      'No hay documentos anteriores que contabilizar.';

  @override
  String get accBackfillBlocked =>
      'Estos no se pueden contabilizar automáticamente, porque el asiento del documento entre paréntesis se anuló o está en otra cuenta. Contabilícelos a mano:';

  @override
  String get accBackfillRun => 'Contabilizar';

  @override
  String accBackfillKind(String kind) {
    String _temp0 = intl.Intl.selectLogic(kind, {
      'customer_invoice': 'Facturas de cliente',
      'customer_credit_note': 'Abonos',
      'goods_receipt': 'Recepciones de mercancía',
      'stock_opening_value': 'Valor inicial del stock',
      'delivery_note': 'Envíos',
      'production_order': 'Órdenes de producción',
      'stock_count': 'Recuentos de stock',
      'stock_move': 'Movimientos de stock',
      'supplier_invoice': 'Facturas de proveedor',
      'replaced_invoice_lines':
          'Revalorizaciones de líneas de factura sustituidas',
      'landed_cost': 'Gastos accesorios de compra',
      'deleted_landed_cost':
          'Gastos accesorios deshechos de facturas eliminadas',
      'other': '$kind',
    });
    return '$_temp0';
  }

  @override
  String get accExports => 'Exportaciones';

  @override
  String get accExportHint =>
      'Exporta los asientos contabilizados que aún no se han exportado, para su programa de contabilidad, en CSV o en XML. Cada asiento va en una sola exportación; un archivo anterior se puede volver a descargar.';

  @override
  String accExportPending(int count, String total) {
    return '$count asientos por exportar, $total en el debe.';
  }

  @override
  String get accExportNothing =>
      'No quedan asientos contabilizados por exportar.';

  @override
  String get accExportRun => 'Exportar';

  @override
  String get accExportAllJournals => 'Todos los diarios';

  @override
  String accExportDone(int number, int count) {
    return 'La exportación $number tiene $count asientos.';
  }

  @override
  String accExportNumber(int number) {
    return 'Exportación $number';
  }

  @override
  String accExportLine(int count, String total, String name, String date) {
    return '$count asientos, $total, por $name el $date';
  }

  @override
  String get accExportNone => 'Aún no hay exportaciones.';

  @override
  String get accExportDownload => 'Descargar';

  @override
  String get accBank => 'Banco';

  @override
  String get accBankHint =>
      'Importe los extractos de su banco e indique qué es cada movimiento. No se contabiliza nada antes de que lo confirme.';

  @override
  String get accBankImport => 'Importar extracto';

  @override
  String accBankImported(int count) {
    return 'Extractos importados: $count';
  }

  @override
  String get accBankAccounts => 'Cuentas bancarias';

  @override
  String get accBankNoAccounts =>
      'Añada primero su cuenta bancaria e importe después sus extractos.';

  @override
  String get accBankNewAccount => 'Nueva cuenta bancaria';

  @override
  String get accBankJournalNeeded => 'Diario de banco';

  @override
  String get accBankNoJournal =>
      'No hay ningún diario de banco con una cuenta predeterminada. Añada primero uno en Diarios.';

  @override
  String get accBankJournalOff =>
      'Este diario está desactivado o no tiene cuenta predeterminada. Elija otro o desactive la cuenta bancaria.';

  @override
  String get accBankNone => 'Todavía no hay extractos.';

  @override
  String accBankToDo(int open, int lines) {
    return '$open de $lines pendientes';
  }

  @override
  String get accBankDone => 'Terminado';

  @override
  String get accBankGap => 'Falta un extracto anterior a este.';

  @override
  String accBankDuplicate(String date) {
    return 'También está en el extracto del $date. Nada que hacer.';
  }

  @override
  String accBankMaybeDuplicate(String date) {
    return 'Quizá figure también en el extracto del $date. ¿Es el mismo pago?';
  }

  @override
  String get accBankSamePayment => 'Mismo pago';

  @override
  String accBankDuplicates(int count) {
    return '$count también en otro extracto';
  }

  @override
  String accBankBalance(String opening, String closing) {
    return 'Saldo $opening → $closing';
  }

  @override
  String get accBankAll => 'Todos los extractos';

  @override
  String accBankConfirmCertain(int count) {
    return 'Confirmar $count seguros';
  }

  @override
  String get accBankDelete => 'Eliminar extracto';

  @override
  String get accBankDeleteAsk =>
      '¿Eliminar este extracto? Podrá importarlo de nuevo.';

  @override
  String get accBankCertain => 'Seguro';

  @override
  String get accBankLikely => 'Compruébelo';

  @override
  String get accBankWhyReference => 'referencia de pago';

  @override
  String get accBankWhyBatch => 'referencias de pago del lote';

  @override
  String accBankWhyRegistered(String number) {
    return 'registrado antes como $number';
  }

  @override
  String get accBankWhyNumber => 'número de factura en el texto';

  @override
  String get accBankWhyAccount => 'cuenta usada antes';

  @override
  String get accBankConfirm => 'Confirmar';

  @override
  String get accBankMatch => 'Asignar…';

  @override
  String accBankLinked(String number) {
    return 'Vinculado a $number';
  }

  @override
  String accBankBooked(String number) {
    return 'Contabilizado como $number';
  }

  @override
  String get accBankUndoAsk =>
      '¿Deshacer? El asiento se revierte y las partidas vuelven a estar abiertas.';

  @override
  String accBankBatch(int count) {
    return 'Lote de $count';
  }

  @override
  String get accBankPartner => 'Buscar un cliente o proveedor';

  @override
  String get accBankForPartner => 'Importe para estas partidas';

  @override
  String accBankSettles(String currency) {
    return 'Liquida en $currency';
  }

  @override
  String accBankRest(String amount) {
    return '$amount va a una cuenta:';
  }

  @override
  String get accBankRestLabel => 'Descripción';

  @override
  String accBankAdvance(String name) {
    return 'Sin partidas elegidas: el importe queda abierto para $name.';
  }

  @override
  String get accBankBook => 'Contabilizar';

  @override
  String get accOpenItems => 'Partidas abiertas';

  @override
  String get accOpenItemsHint =>
      'Facturas, facturas de proveedor y pagos que aún no están liquidados. Seleccione partidas de un mismo tercero para conciliarlas o para registrar lo que se cobró o pagó por ellas.';

  @override
  String get accOpenCustomers => 'Clientes';

  @override
  String get accOpenSuppliers => 'Proveedores';

  @override
  String get accOpenNone => 'No hay nada abierto.';

  @override
  String accOpenDue(String date) {
    return 'vence el $date';
  }

  @override
  String accOpenResidual(String residual, String amount) {
    return '$residual abierto de $amount';
  }

  @override
  String accOpenSelected(int count, String total) {
    return '$count seleccionadas, $total';
  }

  @override
  String get accOnePartner => 'Seleccione partidas de un mismo tercero.';

  @override
  String get accReconcile => 'Conciliar';

  @override
  String get accReconciled => 'La conciliación está guardada.';

  @override
  String get accUndo => 'Deshacer';

  @override
  String get accRegisterPayment => 'Registrar pago';

  @override
  String get accPaymentDiscount => 'Descuento por pronto pago';

  @override
  String get accPaymentReference => 'Referencia';

  @override
  String accPaymentRegistered(String number) {
    return '$number está registrado.';
  }

  @override
  String get accAccountMappings => 'Asignación de cuentas';

  @override
  String get accTaxMappings => 'Asignación de impuestos';

  @override
  String get accAddOverride => 'Añadir excepción';

  @override
  String get accCompanyWide => 'Toda la empresa';

  @override
  String get accNoAccount => 'Sin cuenta';

  @override
  String get accRole => 'Función contable';

  @override
  String get accDirection => 'Sentido';

  @override
  String get accDirectionSales => 'Ventas';

  @override
  String get accDirectionPurchase => 'Compras';

  @override
  String get accVatRate => 'Tipo de IVA';

  @override
  String get accTaxCode => 'Código de impuesto';

  @override
  String get accBaseTags => 'Etiquetas de la base';

  @override
  String get accTaxTags => 'Etiquetas del IVA';

  @override
  String get accTagsHint => 'Separadas por comas';

  @override
  String get accNewTaxMapping => 'Nueva asignación de impuesto';

  @override
  String get accRemoveMappingConfirm => '¿Quitar esta asignación?';

  @override
  String signInWith(String name) {
    return 'Iniciar sesión con $name';
  }

  @override
  String get signInOrOther => 'o';

  @override
  String get signInWaiting =>
      'Continúe en su navegador. Esta ventana espera hasta que haya iniciado sesión allí.';

  @override
  String get signInNoBrowserHint =>
      '¿No se abrió ningún navegador? Copie el enlace y ábralo usted mismo.';

  @override
  String get signInCopyLink => 'Copiar enlace';

  @override
  String get signInLinkCopied => 'Enlace copiado';

  @override
  String get signInErrNoBrowserAnswer =>
      'No llegó respuesta del navegador. Es posible que el proveedor de identidad no acepte la dirección de inicio de sesión de esta aplicación; consulte a su administrador.';

  @override
  String get signInErrRejected =>
      'El proveedor de identidad rechazó el inicio de sesión.';

  @override
  String get signInErrUnreachable =>
      'No se puede contactar con el proveedor de identidad. Compruebe la conexión e inténtelo de nuevo.';

  @override
  String get signInErrInsecure =>
      'Los tokens de inicio de sesión no se envían por una conexión sin cifrar a otro equipo. Use una dirección https:// (http simple solo se permite para localhost).';

  @override
  String get signInExpired =>
      'Su sesión ha finalizado. Vuelva a iniciar sesión para continuar.';

  @override
  String get signInMemoryOnly =>
      'El inicio de sesión no se pudo guardar de forma segura en este dispositivo, así que solo dura hasta que se cierre la aplicación.';

  @override
  String get finMatchOverCredited => 'abona más de lo facturado';

  @override
  String get finCreditNote => 'Nota de crédito';

  @override
  String get finLandedSpread => 'Repartir entre recepciones';

  @override
  String get finLandedCosts => 'Gastos accesorios de compra';

  @override
  String get finLandedHelp =>
      'El gasto pasa a formar parte del valor de las mercancías elegidas. Para las que ya salieron del stock, se contabiliza como diferencia de precio.';

  @override
  String get finLandedBasis => 'Repartir según';

  @override
  String get finLandedByValue => 'Valor';

  @override
  String get finLandedByQuantity => 'Cantidad';

  @override
  String get finLandedByWeight => 'Peso';

  @override
  String get finLandedSearch =>
      'Buscar una recepción, un pedido, un proveedor o un producto';

  @override
  String get finLandedNone => 'No se encontraron recepciones.';

  @override
  String get finLandedPreview => 'Mostrar el reparto';

  @override
  String finLandedChosen(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count líneas elegidas',
      one: '1 línea elegida',
      zero: 'Nada elegido',
    );
    return '$_temp0';
  }

  @override
  String get finLandedShare => 'Parte';

  @override
  String get finLandedInStock => 'En el valor del stock';

  @override
  String get finLandedIssued => 'Diferencia de precio';

  @override
  String finLandedEarlier(String amount) {
    return 'ya $amount de gastos accesorios';
  }

  @override
  String get finLandedNoWeight => 'sin peso';

  @override
  String get finLandedTakeBack => 'Deshacer';

  @override
  String get finLandedTakeBackConfirm =>
      'La parte del coste que sigue en stock sale del valor del stock, y todo el importe vuelve a ser un gasto. Después puede repartirlo de otra forma.';

  @override
  String finLandedTakenBack(String date) {
    return 'Deshecho el $date';
  }

  @override
  String get finCreateCreditNote => 'Registrar nota de crédito';

  @override
  String finCreditsInvoice(String number) {
    return 'Abona la factura $number';
  }

  @override
  String get finCreditNoteHelp =>
      'Indique lo que el proveedor abona de cada línea de la factura. Una línea vacía no se abona.';

  @override
  String get finCreditNoteNoLines =>
      'Indique una cantidad en al menos una línea.';

  @override
  String get finCreditNoteNumber => 'Número de la nota de crédito';

  @override
  String get finCreditNotes => 'Notas de crédito';

  @override
  String get payRuns => 'Remesas de pago';

  @override
  String get payHint =>
      'Una remesa de pago paga las facturas de proveedor aprobadas que vencen hasta una fecha, menos sus notas de crédito, en un único fichero de transferencias SEPA. Una segunda persona aprueba la remesa antes de crear el fichero, salvo que los ajustes de finanzas permitan pagar a una sola persona; después el pago del lote en el extracto bancario la contabiliza.';

  @override
  String get payNew => 'Nueva remesa de pago';

  @override
  String get payNone => 'Aún no hay remesas de pago.';

  @override
  String get payNoBankAccount =>
      'Registre primero una cuenta bancaria en euros, con un diario de banco activo, en Contabilidad › Extractos bancarios.';

  @override
  String paySkipped(String reasons) {
    return 'Fuera de esta remesa: $reasons';
  }

  @override
  String get payStatusDraft => 'Borrador';

  @override
  String get payStatusApproved => 'Aprobada';

  @override
  String get payStatusExported => 'Fichero creado';

  @override
  String get payStatusExecuted => 'Ejecutada';

  @override
  String get payStatusCancelled => 'Cancelada';

  @override
  String payExecutionOn(String date) {
    return 'Pagada el $date';
  }

  @override
  String payPlannedOn(String date) {
    return 'A pagar el $date';
  }

  @override
  String payDueByOn(String date) {
    return 'Vencidas hasta el $date';
  }

  @override
  String payTransfers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count transferencias',
      one: '1 transferencia',
      zero: 'ninguna transferencia',
    );
    return '$_temp0';
  }

  @override
  String get payBankAccount => 'Pagar desde';

  @override
  String get payDueBy => 'Facturas vencidas hasta';

  @override
  String get payExecutionDate => 'Día en que paga el banco';

  @override
  String get payPrepare => 'Preparar';

  @override
  String get payApprove => 'Aprobar';

  @override
  String get payExport => 'Crear el fichero';

  @override
  String get payDownload => 'Descargar el fichero';

  @override
  String get payExecute => 'Contabilizar como pagada';

  @override
  String get payCancelRun => 'Cancelar la remesa';

  @override
  String payCancelTitle(String number) {
    return '¿Cancelar $number?';
  }

  @override
  String get payCancelBody =>
      'Sus facturas vuelven a estar abiertas y pueden pagarse en otra remesa.';

  @override
  String get payNotUploaded => 'El fichero no se subió al banco';

  @override
  String get payRemove => 'Sacar de la remesa';

  @override
  String get payRemoved => 'sacada';

  @override
  String payRejectTitle(String supplier) {
    return '¿Sacar $supplier de la remesa?';
  }

  @override
  String get payRejectBody =>
      'Solo para una transferencia que el banco rechazó. Sus facturas vuelven a estar abiertas y el fichero de esta remesa ya no se puede descargar. Si el fichero aún no se subió, cancele la remesa.';

  @override
  String get payBankRejected => 'El banco rechazó esta transferencia';

  @override
  String get payUndo => 'Deshacer la contabilización';

  @override
  String payUndoTitle(String number) {
    return '¿Deshacer la contabilización de $number?';
  }

  @override
  String get payUndoBody =>
      'Su asiento se revierte y sus facturas vuelven a estar en pago.';

  @override
  String get payCreditNote => 'nota de crédito';

  @override
  String payDue(String date) {
    return 'Vence $date';
  }

  @override
  String payEntry(String number) {
    return 'Asiento $number';
  }

  @override
  String get sbaTitle => 'Cuentas bancarias de proveedores';

  @override
  String get sbaHint =>
      'Las remesas de pago pagan a los proveedores en estas cuentas. Una cuenta nueva o modificada solo se paga cuando una segunda persona la confirma, preferiblemente llamando al proveedor a un número que ya tenía. Si los ajustes de finanzas permiten pagar a una sola persona, esa persona la confirma.';

  @override
  String get sbaAdd => 'Añadir una cuenta bancaria';

  @override
  String get sbaNone => 'No hay cuentas bancarias de proveedores.';

  @override
  String get sbaUnconfirmedOnly => 'Pendientes de confirmación';

  @override
  String get sbaUnconfirmed => 'Pendiente de confirmación';

  @override
  String get sbaConfirmed => 'Confirmada';

  @override
  String sbaChangedOn(String date) {
    return 'modificada el $date';
  }

  @override
  String sbaConfirmedOn(String date) {
    return 'confirmada el $date';
  }

  @override
  String get sbaConfirm => 'Confirmar';

  @override
  String sbaConfirmTitle(String supplier) {
    return '¿Confirmar la cuenta de $supplier?';
  }

  @override
  String sbaConfirmBody(String iban) {
    return 'Confirme solo después de haber comprobado usted mismo $iban con el proveedor.';
  }

  @override
  String sbaDeleteConfirm(String supplier) {
    return '¿Eliminar la cuenta bancaria de $supplier?';
  }

  @override
  String get sbaIban => 'IBAN';

  @override
  String get sbaBic => 'BIC (opcional)';

  @override
  String get sbaHolder => 'Titular de la cuenta (opcional)';

  @override
  String get sbaHolderHelp => 'Si difiere del nombre del proveedor';

  @override
  String get sbaNeedsConfirmation =>
      'Una segunda persona confirma la cuenta antes de pagarla, salvo que una sola persona pueda pagar.';

  @override
  String get finPaymentInPayment => 'En pago';

  @override
  String get finPaymentsOnePerson => 'Una sola persona puede pagar';

  @override
  String get finPaymentsOnePersonHelp =>
      'Permite que quien preparó una remesa de pago la apruebe, y que quien introdujo una cuenta bancaria de proveedor la confirme. Solo para empresas con una sola persona en finanzas.';

  @override
  String get finRemittanceReference => 'Referencia de pago';

  @override
  String get finRemittanceReferenceHelp =>
      'La referencia con la que el proveedor quiere cobrar: +++090/9337/55493+++, RF… o un texto; una remesa de pago la envía cuando la transferencia paga solo esta factura';

  @override
  String accBankWhyRun(String number, int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count transferencias',
      one: '1 transferencia',
    );
    return 'remesa de pago $number, $_temp0';
  }

  @override
  String get tplDocCustomerStatement => 'Estado de cuenta del cliente';

  @override
  String get accAged => 'Saldos por antigüedad';

  @override
  String get accAgedHint =>
      'Lo que está pendiente al final de un día, según el tiempo de retraso, en la moneda de la empresa. Se restan los pagos y abonos que aún no liquidan ninguna factura. Seleccione una fila para ver sus partidas.';

  @override
  String accAgedOn(String date) {
    return 'A $date';
  }

  @override
  String get accAgedPartner => 'Nombre';

  @override
  String get accAgedNotDue => 'No vencido';

  @override
  String accAgedDays(String range) {
    return '$range días';
  }

  @override
  String get accAgedNoPartner => 'Sin cliente ni proveedor';

  @override
  String accAgedAgrees(String accounts) {
    return 'El total es el saldo de $accounts en ese día.';
  }

  @override
  String accAgedDiffers(String account, String open, String balance) {
    return '$account: las partidas suman $open, pero el saldo es $balance.';
  }

  @override
  String get accStatementPdf => 'Estado de cuenta en PDF';

  @override
  String get accStatementMail => 'Enviar el estado de cuenta';

  @override
  String get accStatementTo => 'Enviar a';

  @override
  String accStatementSent(String to) {
    return 'El estado de cuenta va camino de $to.';
  }

  @override
  String get accRevalue => 'Revaluar moneda extranjera';

  @override
  String get accRevalueHint =>
      'Registra lo que las facturas pendientes en moneda extranjera valen de más o de menos a los tipos de un día, y lo revierte al día siguiente.';

  @override
  String accRevalueLine(String booked, String value, String rate, String date) {
    return 'registrado en $booked, vale $value a $rate (tipo del $date)';
  }

  @override
  String accRevalueTotals(String gain, String loss) {
    return 'Ganancia $gain, pérdida $loss';
  }

  @override
  String get accRevalueNothing => 'No hay nada que revaluar en este día.';

  @override
  String get accRevalueBooked =>
      'Este día ya está revaluado. Deshágalo primero para repetirlo.';

  @override
  String get accRevalueBook => 'Registrar';

  @override
  String get accRevalueEarlier => 'Revaluaciones anteriores';

  @override
  String get accRevalueUndone => 'Deshecha';

  @override
  String accRevalueUndoAsk(String date) {
    return '¿Deshacer la revaluación del $date? Los asientos contrarios se registran en los mismos días.';
  }

  @override
  String get accReports => 'Informes financieros';

  @override
  String get accReportProfitLoss => 'Pérdidas y ganancias';

  @override
  String get accReportBalanceSheet => 'Balance de situación';

  @override
  String get accReportTrialBalance => 'Balance de sumas y saldos';

  @override
  String get accReportVat => 'IVA por casilla';

  @override
  String get accReportGeneralLedger => 'Libro mayor';

  @override
  String get accReportYear => 'Ejercicio';

  @override
  String get accReportFrom => 'Desde el período';

  @override
  String get accReportTo => 'Hasta el período';

  @override
  String get accReportFirst => 'El primero';

  @override
  String get accReportLast => 'El último';

  @override
  String get accReportCompare => 'Comparar con';

  @override
  String get accReportNoCompare => 'Nada';

  @override
  String get accReportPreviousYear => 'Los mismos períodos del año anterior';

  @override
  String get accReportPreviousPeriod => 'Los períodos anteriores';

  @override
  String get accReportPerPeriod => 'Una columna por período';

  @override
  String get accReportAnalytic => 'Analítica';

  @override
  String get accReportAll => 'Toda la empresa';

  @override
  String accReportPerValue(String dimension) {
    return 'Una columna por valor de $dimension';
  }

  @override
  String get accReportWithoutValue => 'Sin valor';

  @override
  String get accReportLayout => 'Esquema';

  @override
  String get accReportDefaultLayout => 'El predeterminado';

  @override
  String get accReportAccounts => 'Mostrar las cuentas';

  @override
  String get accReportFileOnly =>
      'Este informe puede ser largo, por eso se crea como archivo. Una sola cuenta se puede consultar en pantalla desde el plan contable.';

  @override
  String get accReportUnassigned => 'Fuera del esquema';

  @override
  String get accReportUnassignedHint =>
      'El esquema no tiene línea para algunas cuentas. Los totales no las incluyen; figuran como debe menos haber.';

  @override
  String get accReportOpening => 'Saldo inicial';

  @override
  String get accReportClosing => 'Saldo final';

  @override
  String get accReportBalance => 'Saldo';

  @override
  String get accReportGrid => 'Casilla';

  @override
  String get accReportVatHint =>
      'Lo registrado con cada casilla de las asignaciones de IVA, para compararlo con la declaración. Seleccione una fila para ver sus líneas.';

  @override
  String get accReportNoGrids =>
      'No se registró nada con una casilla. Rellene las casillas de las asignaciones de IVA en los ajustes de contabilización; valen para los asientos posteriores.';

  @override
  String get accReportBelgianVat => 'Declaración de IVA (Bélgica)';

  @override
  String get accReportBelgianVatHint =>
      'Los importes de las casillas de la declaración periódica, a partir de facturas y notas de abono contabilizadas. Los asientos manuales cuentan si sus líneas tienen una casilla. Elija un mes o un trimestre. Seleccione una casilla para ver sus asientos.';

  @override
  String get accReportBelgianVatEmpty => 'Ningún importe para estos períodos.';

  @override
  String get accReportClientListing => 'Listado de clientes (Bélgica)';

  @override
  String get accReportClientListingHint =>
      'Clientes con número de IVA belga y más de 250 euros de facturación en el año, descontadas las notas de abono, o menos de -250. Preséntelo en Intervat antes del 31 de marzo.';

  @override
  String get accReportIntraEuListing =>
      'Declaración intracomunitaria (Bélgica)';

  @override
  String get accReportIntraEuListingHint =>
      'Ventas a clientes con número de IVA de otro país de la UE. L son bienes, S servicios. Elija el mes o trimestre de su declaración de IVA.';

  @override
  String get accReportListingEmpty => 'Ningún cliente que declarar.';

  @override
  String get accReportCalendarYear => 'Año natural';

  @override
  String get accReportTurnover => 'Facturación sin IVA';

  @override
  String get accReportVatAmount => 'IVA';

  @override
  String get accReportListingCode => 'Código';

  @override
  String get accReportCorrects => 'Corrige';

  @override
  String get accReportIntervat => 'Archivo para Intervat';

  @override
  String get accIntervatHint =>
      'Crea el archivo XML que usted sube a Intervat. TradoCraft no lo envía. Compruebe antes las cifras y los mensajes sobre el informe.';

  @override
  String get accIntervatRefund => 'Pedir la devolución del IVA';

  @override
  String get accIntervatNoListing => 'No hay clientes para el listado anual';

  @override
  String get accIntervatReplaces =>
      'Sustituye la presentación con esta referencia';

  @override
  String get accIntervatReplacesHint =>
      'Solo si corrige una presentación anterior. La referencia está en el acuse de recibo de Intervat.';

  @override
  String get accIntervatMake => 'Crear el archivo';

  @override
  String get finNature => 'Tipo de compra';

  @override
  String get finNatureAutomatic => 'Según el producto';

  @override
  String get finNatureGoods => 'Mercancías y materias';

  @override
  String get finNatureOtherGoods => 'Otros bienes';

  @override
  String get finNatureServices => 'Servicios';

  @override
  String get finNatureInvestment => 'Bienes de inversión';

  @override
  String get accReportWithoutGrid => 'En cuentas de IVA sin casilla';

  @override
  String get accReportWithoutGridHint =>
      'Asientos manuales, como el pago del IVA, o asignaciones de IVA sin casillas.';

  @override
  String accReportTruncated(int count) {
    return 'Solo se muestran las primeras $count líneas.';
  }

  @override
  String get tplDocFinancialReport => 'Informe financiero';

  @override
  String get accReportLedgerResult => 'Resultado en la contabilidad';

  @override
  String get accReportLedgerScope =>
      'El detalle de una cuenta muestra todos sus asientos de esos días, no solo los del valor analítico.';

  @override
  String get accReportCashFlow => 'Flujo de efectivo';

  @override
  String get rsSourceFinancial => 'Informe financiero';

  @override
  String get rsPeriodLastFiscal => 'El último período terminado';

  @override
  String get rsPeriodYearToDate => 'El ejercicio hasta ese período inclusive';

  @override
  String get rsPeriodLastYear => 'El último ejercicio terminado';

  @override
  String get accAssets => 'Inmovilizado';

  @override
  String get accNewAsset => 'Nuevo activo';

  @override
  String get accAssetCategories => 'Categorías de activos';

  @override
  String get accNewAssetCategory => 'Nueva categoría';

  @override
  String get accAssetNoCategory =>
      'Todavía no hay categorías de activos. Añada una en Contabilidad > Inmovilizado > Categorías de activos.';

  @override
  String get accAssetAccount => 'Cuenta de activo';

  @override
  String get accDepreciationAccount => 'Cuenta de amortización acumulada';

  @override
  String get accDepreciationExpense => 'Cuenta de gastos';

  @override
  String get accAssetStart => 'En uso desde';

  @override
  String get accSalvageValue => 'Valor residual';

  @override
  String get accAssetMethod => 'Método';

  @override
  String get accMethodStraight => 'Lineal';

  @override
  String get accMethodDeclining => 'Decreciente';

  @override
  String get accLifeMonths => 'Vida útil en meses';

  @override
  String get accDecliningRate => 'Porcentaje anual (%)';

  @override
  String get accDecliningRateHint => 'Vacío: el doble del porcentaje lineal';

  @override
  String get accProration => 'Primer mes';

  @override
  String get accProrationMonth => 'Cuenta entero';

  @override
  String get accProrationDay => 'Cuenta por días';

  @override
  String get accAssetFromAccount => 'Comprado en la cuenta';

  @override
  String get accAssetFromAccountHint =>
      'Al activar, el valor pasa de esta cuenta a la cuenta de activo. Déjelo vacío si ya está allí.';

  @override
  String get accPriorDepreciation => 'Amortizado antes, fuera de TradoCraft';

  @override
  String get accPriorUntil => 'Amortizado antes hasta';

  @override
  String get accDepreciated => 'Amortizado';

  @override
  String get accBookValue => 'Valor contable';

  @override
  String get accAssetEntry => 'Asiento';

  @override
  String get accAssetActivate => 'Activar';

  @override
  String accAssetActivateAsk(String number) {
    return '¿Activar $number? Después quedan fijos su valor y su fecha de inicio, y se puede contabilizar su amortización.';
  }

  @override
  String get accAssetToDraft => 'Volver a borrador';

  @override
  String accAssetToDraftAsk(String number) {
    return '¿Devolver $number a borrador? Se revierte el asiento que movió su valor, si existe.';
  }

  @override
  String get accAssetUndo => 'Deshacer el último mes';

  @override
  String accAssetUndoAsk(String date) {
    return '¿Deshacer la amortización del $date? Se revierte el asiento.';
  }

  @override
  String accAssetDeleteAsk(String number) {
    return '¿Eliminar $number?';
  }

  @override
  String get accAssetOtherDate => 'Otra fecha para el asiento';

  @override
  String get accDepreciation => 'Amortización';

  @override
  String get accDepreciationHint =>
      'Contabiliza un asiento por activo y mes, para cada mes aún no contabilizado.';

  @override
  String accDepreciationThrough(String date) {
    return 'Hasta el $date incluido';
  }

  @override
  String get accDepreciationMonth => 'Mes hasta';

  @override
  String accDepreciationMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count meses',
      one: '1 mes',
    );
    return '$_temp0';
  }

  @override
  String accDepreciationTotal(String amount) {
    return 'Total: $amount';
  }

  @override
  String get accDepreciationNothing => 'No hay nada que contabilizar.';

  @override
  String accDepreciationDone(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count asientos contabilizados',
      one: '1 asiento contabilizado',
    );
    return '$_temp0';
  }

  @override
  String get accDepreciationPlanned => 'Previsto';

  @override
  String get accDepreciationAutomatic =>
      'Contabilizar cada mes automáticamente';

  @override
  String get accDepreciationAutomaticHint =>
      'Cuando termina un mes, su amortización se contabiliza a nombre de quien activa esto.';

  @override
  String get accDepreciationProblem =>
      'La última ejecución automática no pudo hacerlo todo:';

  @override
  String get accAssetFromLine => 'Crear activo';

  @override
  String get accAssetPerUnit => 'Un activo por unidad';

  @override
  String accAssetsMade(String numbers) {
    return 'Añadidos como borradores: $numbers';
  }

  @override
  String get accAssetDispose => 'Vender o dar de baja';

  @override
  String get accAssetDisposed => 'Vendido o dado de baja';

  @override
  String get accAssetDisposedOn => 'Día de la baja';

  @override
  String get accAssetProceeds => 'Vendido por, sin IVA';

  @override
  String get accAssetProceedsHint => 'Déjelo vacío si se desechó.';

  @override
  String get accAssetProceedsAccount => 'La venta está contabilizada en';

  @override
  String get accAssetProceedsAccountHint =>
      'Normalmente la cuenta de ingresos de la factura de venta. El precio pasa de ahí al beneficio o la pérdida del activo.';

  @override
  String accAssetDisposalDepreciation(String amount) {
    return 'Amortización contabilizada primero: $amount';
  }

  @override
  String accAssetDisposalBookValue(String amount) {
    return 'Valor contable entonces: $amount';
  }

  @override
  String accAssetDisposalGain(String amount) {
    return 'Beneficio: $amount';
  }

  @override
  String accAssetDisposalLoss(String amount) {
    return 'Pérdida: $amount';
  }

  @override
  String get accAssetResult => 'Beneficio o pérdida';

  @override
  String get accAssetDisposalEntry => 'Asiento de la baja';

  @override
  String get accAssetDisposalUndo => 'Deshacer la baja';

  @override
  String accAssetDisposalUndoAsk(String number) {
    return '¿Deshacer la baja de $number? Se revierten su asiento y la amortización contabilizada con ella, y el activo vuelve a estar activo.';
  }

  @override
  String get accAssetGainAccount => 'Cuenta de beneficio por venta';

  @override
  String get accAssetLossAccount => 'Cuenta de pérdida por baja';

  @override
  String get accReportFixedAssets => 'Cuadro de amortización';

  @override
  String get whPickLists => 'Listas de picking';

  @override
  String get whPickList => 'Lista de picking';

  @override
  String get whWavePlan => 'Planificar picking';

  @override
  String get whWaveCreate => 'Crear listas de picking';

  @override
  String get whWaveHelp =>
      'Elija los albaranes que se preparan en un recorrido. Solo se muestran los planificados con líneas que aún no están en una lista de picking.';

  @override
  String get whWaveSplit => 'Una lista por zona';

  @override
  String get whWaveSplitHelp => 'Para que varias personas preparen a la vez';

  @override
  String whWaveMade(String numbers) {
    return 'Creado: $numbers';
  }

  @override
  String get whWaveNothing => 'Nada que preparar.';

  @override
  String get whWave => 'Ola';

  @override
  String get whZone => 'Zona';

  @override
  String get whAllZones => 'Todas las zonas';

  @override
  String get whAllWarehouses => 'Todos los almacenes';

  @override
  String whPlannedFrom(String date) {
    return 'Desde $date';
  }

  @override
  String whPlannedTo(String date) {
    return 'Hasta $date';
  }

  @override
  String get whLinesToPick => 'Por preparar';

  @override
  String get whAssignedTo => 'Preparado por';

  @override
  String get whAnybody => 'Cualquiera';

  @override
  String get whMine => 'Asignadas a mí';

  @override
  String get whTake => 'Yo preparo esta lista';

  @override
  String get whStatusOpen => 'abierta';

  @override
  String get whStatusCompleted => 'completada';

  @override
  String get whProgress => 'Progreso';

  @override
  String get whLinePicked => 'preparado';

  @override
  String whLineShort(String picked, String asked) {
    return 'falta: recogidas $picked de $asked';
  }

  @override
  String get whLineReleased => 'liberada';

  @override
  String whScanLocation(String location) {
    return 'Escanee la ubicación $location';
  }

  @override
  String whScanProduct(String product) {
    return 'Escanee $product';
  }

  @override
  String whScanLot(String lot) {
    return 'Escanee el lote $lot';
  }

  @override
  String get whScanAnyLot => 'Escanee el lote';

  @override
  String get whScanSerial => 'Escanee el número de serie';

  @override
  String whWrongLocation(String location) {
    return 'Ubicación equivocada: este artículo está en $location.';
  }

  @override
  String whLocationFirst(String location) {
    return 'Escanee primero la ubicación $location.';
  }

  @override
  String whWrongLot(String lot) {
    return 'Lote equivocado: tome el lote $lot.';
  }

  @override
  String whWrongSerial(String serial) {
    return 'Unidad equivocada: tome el número de serie $serial.';
  }

  @override
  String whTooMany(String quantity) {
    return 'Más de lo pedido: solo hay que preparar $quantity.';
  }

  @override
  String whCounted(String counted, String asked) {
    return '$counted de $asked escaneados';
  }

  @override
  String whPickedAll(String quantity) {
    return '$quantity preparados';
  }

  @override
  String get whPickLess => 'Hay menos';

  @override
  String get whSkip => 'Más tarde';

  @override
  String get whFoundQuantity => '¿Cuánto ha preparado?';

  @override
  String get whShortReason => '¿Por qué hay menos?';

  @override
  String get whReasonNotFound => 'No está';

  @override
  String get whReasonTooFew => 'No hay suficiente';

  @override
  String get whReasonDamaged => 'Dañado';

  @override
  String get whReasonOther => 'Otro';

  @override
  String get whShortRest => '¿Y el resto?';

  @override
  String get whBackOrder => 'Entregar más tarde';

  @override
  String get whBackOrderHelp =>
      'Queda pendiente en el pedido para una próxima entrega.';

  @override
  String get whReallocate => 'Buscar en otro sitio';

  @override
  String get whReallocateHelp =>
      'Lo que haya en otras ubicaciones se añade a esta lista.';

  @override
  String whReallocated(String quantity) {
    return '$quantity encontrados en otro sitio y añadidos a la lista';
  }

  @override
  String get whNothingElsewhere =>
      'No hay en otro sitio: queda pendiente en el pedido.';

  @override
  String get whListDone => 'Todo lo de esta lista está hecho.';

  @override
  String get whListClose => 'Cerrar la lista';

  @override
  String get whListCloseConfirm =>
      'Las líneas aún sin preparar se liberan para otra lista.';

  @override
  String get whPack => 'Embalar';

  @override
  String get whPackages => 'Bultos';

  @override
  String whPackage(int position) {
    return 'Bulto $position';
  }

  @override
  String get whNewPackage => 'Nuevo bulto';

  @override
  String get whPackageType => 'Tipo';

  @override
  String get whTypeBox => 'Caja';

  @override
  String get whTypePallet => 'Palé';

  @override
  String get whTypeCrate => 'Cajón';

  @override
  String get whTypeEnvelope => 'Sobre';

  @override
  String get whTypeOther => 'Otro';

  @override
  String get whWeight => 'Peso (kg)';

  @override
  String get whLength => 'Longitud (cm)';

  @override
  String get whWidth => 'Ancho (cm)';

  @override
  String get whHeight => 'Alto (cm)';

  @override
  String get whSscc => 'SSCC';

  @override
  String get whSsccHelp =>
      '18 dígitos; escanee la etiqueta o escríbalo. Opcional.';

  @override
  String get whSsccGenerate => 'Generar un SSCC';

  @override
  String get whPackageRemove => 'Quitar bulto';

  @override
  String get whPackageRemoveConfirm =>
      'Su contenido tendrá que embalarse de nuevo.';

  @override
  String get whPackageEmpty => 'Vacío';

  @override
  String get whToPack => 'Por embalar';

  @override
  String whPackedOf(String packed, String quantity) {
    return '$packed de $quantity embalados';
  }

  @override
  String whPackRest(int position) {
    return 'El resto en el bulto $position';
  }

  @override
  String whPackedInto(String product, int position) {
    return '$product en el bulto $position';
  }

  @override
  String whPackingInto(int position) {
    return 'Escanee en el bulto $position';
  }

  @override
  String whPackedAlready(String product) {
    return '$product está totalmente embalado.';
  }

  @override
  String get whStillToPick => 'aún por preparar';

  @override
  String get whPackComplete => 'Todo está embalado.';

  @override
  String get whPackingSlips => 'Listas de empaque';

  @override
  String get whPackageLabels => 'Etiquetas de bultos';

  @override
  String get whScanTracking =>
      'Escanee o escriba el número de seguimiento del transportista.';

  @override
  String whBeingPicked(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          'Quedan $count líneas por preparar de una lista de picking. Hasta entonces las líneas no pueden cambiar.',
      one: 'Queda 1 línea por preparar de una lista de picking. Hasta entonces las líneas no pueden cambiar.',
    );
    return '$_temp0';
  }

  @override
  String get whPickSequence => 'Orden de picking';

  @override
  String get whPickSequenceHelp =>
      'Las listas siguen estos números de menor a mayor; 0 va al final.';

  @override
  String get whPickSequenceInvalid => 'Escriba un número entero de 0 o más.';

  @override
  String get putAwayTitle => 'Ubicar';

  @override
  String get putAwayRules => 'Reglas de ubicación';

  @override
  String get putAwayRulesHelp =>
      'Primero vale la regla del producto, luego la de su familia y luego la de todo. Sin regla, el producto va adonde ya está.';

  @override
  String get putAwayNewRule => 'Nueva regla';

  @override
  String get putAwayNoRules => 'Todavía no hay reglas.';

  @override
  String get putAwayGoods => 'Para';

  @override
  String get putAwayFamily => 'Familia de productos';

  @override
  String get putAwayEverything => 'Todo';

  @override
  String get putAwayOrder => 'Orden';

  @override
  String get putAwayOrderHelp =>
      'Las reglas para la misma mercancía se prueban de menor a mayor.';

  @override
  String get putAwayRuleIncomplete => 'Elija para qué es la regla y adónde va.';

  @override
  String get putAwayNoPlace => 'Elija adónde va.';

  @override
  String get putAwayNoProposal =>
      'Ninguna regla indica un sitio con espacio. Elija uno.';

  @override
  String get putAwayNothing => 'No hay nada por ubicar.';

  @override
  String get putAwayNoReceiving =>
      'Este almacén no tiene ubicación de recepción. Ponga el tipo Recepción a una ubicación en Almacenes.';

  @override
  String get putAwayScanGoods => 'Escanee la mercancía';

  @override
  String get putAwayScanPlace => 'Escanee la ubicación';

  @override
  String get putAwayGoodsFirst => 'Escanee o elija primero la mercancía.';

  @override
  String get putAwayWrongPlace =>
      'Ahí no se ubica mercancía: no es una ubicación de almacenaje, picking o cuarentena de este almacén.';

  @override
  String get locationPurposeLabel => 'Tipo';

  @override
  String get locationPurposeReceiving => 'Recepción';

  @override
  String get locationPurposeStorage => 'Almacenaje';

  @override
  String get locationPurposePicking => 'Picking';

  @override
  String get locationPurposePacking => 'Embalaje';

  @override
  String get locationPurposeShipping => 'Envío';

  @override
  String get locationPurposeQuarantine => 'Cuarentena';

  @override
  String get locationReceivingHelp =>
      'La mercancía llega aquí y espera a ser ubicada.';

  @override
  String get locationQuarantineHelp =>
      'Las existencias de aquí no se pueden reservar, enviar ni usar.';

  @override
  String get locationMaxQuantity => 'Máximo de unidades';

  @override
  String get locationMaxWeight => 'Peso máximo (kg)';

  @override
  String get locationMaxVolume => 'Volumen máximo (m³)';

  @override
  String get locationLimitHelp =>
      'Vacío: sin límite. Solo la ubicación respeta los límites. Un producto sin peso o medidas no cuenta para ese límite, pero siempre cuenta para las unidades.';

  @override
  String get locationMixedProducts => 'Admite productos distintos';

  @override
  String get locationMixedLots => 'Admite lotes distintos de un producto';

  @override
  String putAwayNotHere(String code) {
    return '$code no está por ubicar aquí.';
  }

  @override
  String putAwayOtherPlace(String place) {
    return '$place no es la ubicación propuesta. Escanéela otra vez o pulse el botón para usarla.';
  }

  @override
  String putAwayReserved(String amount) {
    return '$amount reservado para pedidos se queda aquí';
  }

  @override
  String putAwayAnyOf(String zone) {
    return 'Cualquier sitio de la zona $zone';
  }

  @override
  String putAwayDone(String goods, String place) {
    return '$goods ubicado en $place';
  }

  @override
  String get whGs1Prefix => 'Prefijo de empresa GS1';

  @override
  String get whGs1PrefixHelp =>
      'De 4 a 12 dígitos, de su afiliación a GS1. Solo hace falta para generar SSCC para las etiquetas de bultos.';

  @override
  String get tplDocPackingSlip => 'Lista de empaque';

  @override
  String get tplDocPackageLabels => 'Etiquetas de bultos';

  @override
  String whWrongProduct(String product) {
    return 'Producto equivocado: tome $product.';
  }

  @override
  String get accBudget => 'Presupuesto';

  @override
  String get accBudgets => 'Presupuestos';

  @override
  String get accNewBudget => 'Nuevo presupuesto';

  @override
  String get accBudgetApproved => 'Aprobado';

  @override
  String get accBudgetApprove => 'Aprobar';

  @override
  String accBudgetApproveAsk(String name) {
    return '¿Aprobar el presupuesto $name? Ya no puede cambiar, y los informes de su ejercicio lo usan salvo que elija otro.';
  }

  @override
  String get accBudgetToDraft => 'Volver a borrador';

  @override
  String accBudgetToDraftAsk(String name) {
    return '¿Volver a borrador el presupuesto $name? Los informes ya no lo usarán por sí solos.';
  }

  @override
  String accBudgetDeleteAsk(String name) {
    return '¿Eliminar el presupuesto $name con todas sus líneas?';
  }

  @override
  String get accBudgetCopy => 'Copiar';

  @override
  String get accBudgetCopyFrom => 'Copiar las líneas de';

  @override
  String get accBudgetRaise => 'Aumentar los importes en';

  @override
  String get accBudgetRaiseHint =>
      'Negativo para bajarlos; vacío los mantiene.';

  @override
  String get accBudgetIncome => 'Ingresos';

  @override
  String get accBudgetExpense => 'Gastos';

  @override
  String get accBudgetResult => 'Resultado';

  @override
  String get accBudgetActual => 'Real';

  @override
  String get accBudgetDifference => 'Diferencia';

  @override
  String get accBudgetPercentage => '% del presupuesto';

  @override
  String get accBudgetAddLine => 'Añadir una línea';

  @override
  String get accBudgetLine => 'Línea de presupuesto';

  @override
  String get accBudgetNoLines => 'Este presupuesto aún no tiene líneas.';

  @override
  String get accBudgetAnalytics => 'Cuentas analíticas';

  @override
  String get accBudgetPerYear => 'Por ejercicio';

  @override
  String get accBudgetPerPeriod => 'Por periodo';

  @override
  String get accBudgetYearAmount => 'Importe del ejercicio';

  @override
  String get accBudgetYearHint => 'Repartido por igual entre los periodos.';

  @override
  String get accBudgetImport => 'Importar líneas de presupuesto';

  @override
  String get accReportBudget => 'Presupuesto y real';

  @override
  String get accReportLatestBudget => 'Último aprobado';

  @override
  String get accLedgerAnalyticOnly => 'Solo el valor analítico elegido';

  @override
  String get accLedgerWithoutOnly => 'Solo sin valor analítico';

  @override
  String get impEntityBudgetLines => 'Líneas de presupuesto';

  @override
  String get accLedgerNoClosing => 'Sin asientos de cierre';

  @override
  String get analyticChoose => 'Elegir';

  @override
  String purchBudgetOver(String name, String amount) {
    return '$name supera su presupuesto en $amount';
  }

  @override
  String purchBudgetDetail(String budget, String used, String order) {
    return 'Presupuesto $budget, ya contabilizado y pedido $used, este pedido $order';
  }

  @override
  String purchBudgetCheckFailed(String error) {
    return 'No se pudo comprobar el presupuesto: $error';
  }

  @override
  String get purchBudgetConfirm => '¿Aprobar este pedido de todos modos?';

  @override
  String get accReportOrderBudget => 'Presupuesto con pedidos';

  @override
  String get accOrderBudgetReceived => 'Recibido';

  @override
  String get accOrderBudgetOpen => 'Pendiente de recibir';

  @override
  String get accOrderBudgetAvailable => 'Disponible';

  @override
  String get accOrderBudgetHint =>
      'Gastos de todo el año, con los pedidos de ese año a sus precios sin IVA. La mercancía recibida está en existencias, no en los gastos reales. Si después se contabiliza como gasto del mismo proyecto, cuenta dos veces.';

  @override
  String get accOrderBudgetEmpty =>
      'Nada previsto, contabilizado ni pedido en este año.';

  @override
  String get accCostCentres => 'Centros de coste';

  @override
  String get accAnalyticAccounts => 'Centros de coste y proyectos';

  @override
  String get accNewAnalyticAccount => 'Nuevo centro de coste o proyecto';

  @override
  String get accAnalyticDimension => 'Tipo';

  @override
  String get accAnalyticActiveHint =>
      'Desactivado ya no se puede elegir. Lo contabilizado en él se conserva.';

  @override
  String get accYears => 'Ejercicios';

  @override
  String get accYearNew => 'Nuevo ejercicio';

  @override
  String get accYearStart => 'Primer día del ejercicio';

  @override
  String get accYearNone => 'Todavía no hay ningún ejercicio.';

  @override
  String get accYearOpen => 'Abierto';

  @override
  String get accYearClosed => 'Cerrado';

  @override
  String get accYearLocked => 'Bloqueado';

  @override
  String accYearResult(String amount) {
    return 'resultado $amount';
  }

  @override
  String get accYearClose => 'Cerrar el ejercicio';

  @override
  String accYearEntry(String number) {
    return 'Asiento de cierre $number';
  }

  @override
  String get accYearReopen => 'Reabrir el ejercicio';

  @override
  String accYearReopenAsk(String name) {
    return '¿Reabrir $name? Se anula su asiento de cierre. Los meses siguen cerrados: reabra los que necesite.';
  }

  @override
  String get accYearLock => 'Bloquear definitivamente';

  @override
  String accYearLockAsk(String name) {
    return '¿Bloquear $name definitivamente? Después nadie podrá reabrirlo.';
  }

  @override
  String get accPeriodClose => 'Cerrar';

  @override
  String get accPeriodReopen => 'Reabrir';

  @override
  String get accBookOfRecord => 'TradoCraft es nuestra contabilidad oficial';

  @override
  String get accBookOfRecordHint =>
      'Desactivado: sus asientos van a otro programa de contabilidad, y el ejercicio se cierra allí.';

  @override
  String get accBookOfRecordOnAsk =>
      '¿Hacer de TradoCraft su contabilidad oficial? Consulte antes a su contable.';

  @override
  String get accBookOfRecordOffAsk =>
      '¿Llevar su contabilidad oficial en otro programa? Ya no podrá cerrar ejercicios aquí.';

  @override
  String get accYearCloseHint =>
      'El resultado del ejercicio pasa al patrimonio neto y se cierran todos sus meses. Los demás saldos pasan solos al ejercicio siguiente.';

  @override
  String get accYearIncome => 'Ingresos';

  @override
  String get accYearExpenses => 'Gastos';

  @override
  String accYearProfit(String amount, String account) {
    return 'Beneficio de $amount a $account';
  }

  @override
  String accYearLoss(String amount, String account) {
    return 'Pérdida de $amount a $account';
  }

  @override
  String get accYearProblems => 'Corrija esto primero:';

  @override
  String get accYearWarnings => 'Compruebe esto antes de cerrar:';

  @override
  String get accYearIssueExportMode =>
      'TradoCraft no es su contabilidad oficial. Actívelo en Ejercicios, o cierre el ejercicio en su programa de contabilidad.';

  @override
  String get accYearIssueNotEnded => 'El ejercicio todavía no ha terminado.';

  @override
  String get accYearIssueEarlier =>
      'Hay un ejercicio anterior abierto. Ciérrelo primero.';

  @override
  String get accYearIssueDrafts =>
      'Hay asientos en borrador en este ejercicio. Regístrelos o elimínelos.';

  @override
  String get accYearIssueLedger =>
      'Los saldos no coinciden con los asientos. Pida a su administrador que los reconstruya.';

  @override
  String get accYearIssueAccount =>
      'No hay cuenta de patrimonio neto para el resultado. Elija una en la configuración de contabilización, en retained_earnings.';

  @override
  String get accYearIssueJournal =>
      'No hay ningún diario activo del tipo Cierre. Añada uno en Diarios.';

  @override
  String get accYearIssueDepreciation =>
      'Quedan amortizaciones de este ejercicio por registrar.';

  @override
  String get accYearIssuePostingOff =>
      'La contabilización automática está desactivada: pueden faltar facturas y movimientos de stock.';

  @override
  String get accYearIssueNextYear =>
      'Todavía no existe el ejercicio siguiente. Añádalo, o no se podrá registrar nada después de este.';

  @override
  String get purchRegimeDomestic => 'IVA en la factura, o ninguno exigible';

  @override
  String get purchRegimeReverseCharge =>
      'Inversión del sujeto pasivo en nuestro país';

  @override
  String get purchRegimeIntraEu => 'Otro país de la UE, sin IVA cobrado';

  @override
  String get purchRegimeOutsideEu => 'Fuera de la UE, sin IVA cobrado';

  @override
  String get finVatRegimeAuto => 'Automático, según el país del proveedor';

  @override
  String get finVatChargedHint =>
      'Indique 0 como IVA % si el proveedor no lo ha cobrado.';

  @override
  String get finReverseChargeHint =>
      'Este IVA lo debe usted. Se registra como devengado y como deducible, y no se suma a lo que paga al proveedor.';

  @override
  String get finReverseChargeRate => 'IVA que debe %';

  @override
  String get finReverseChargeVat => 'IVA que debe usted';

  @override
  String get accVatDueAccount => 'Cuenta del IVA devengado';

  @override
  String get accVatDeductible => 'Cuenta del IVA deducible';

  @override
  String get accDueTags => 'Etiquetas del IVA devengado';

  @override
  String get transferTitle => 'Traslados entre almacenes';

  @override
  String get transferNew => 'Nuevo traslado';

  @override
  String get transferTwoWarehouses => 'Elija dos almacenes distintos.';

  @override
  String get transferExpected => 'Previsto el';

  @override
  String get transferLate => 'Esta mercancía ya debería haber llegado.';

  @override
  String get transferStatusInTransit => 'en camino';

  @override
  String get transferInTransit => 'En camino';

  @override
  String get transferSend => 'Enviar';

  @override
  String transferSendAsk(String from, String to) {
    return 'La mercancía sale ahora de $from. Está en camino hasta que se reciba en $to.';
  }

  @override
  String get transferCancel => 'Anular traslado';

  @override
  String get transferCancelAsk =>
      'Todavía no se ha enviado nada. El traslado ya no se podrá utilizar.';

  @override
  String get transferAdd => 'Añadir mercancía';

  @override
  String get transferNoGoods => 'Este traslado todavía no tiene mercancía.';

  @override
  String get transferTakenFrom => 'Se toma de';

  @override
  String get transferChooseFrom => 'Elija de dónde sale la mercancía.';

  @override
  String get transferScanFrom =>
      'Escanee o elija primero la ubicación de la que sale la mercancía.';

  @override
  String transferNoStock(String product) {
    return '$product no está en stock en este almacén.';
  }

  @override
  String transferAlreadyOnIt(String code) {
    return '$code ya está en este traslado.';
  }

  @override
  String transferNotOnIt(String code) {
    return '$code no está en este traslado.';
  }

  @override
  String get transferSent => 'Enviado';

  @override
  String get transferReceived => 'recibido';

  @override
  String get transferReturned => 'devuelto';

  @override
  String get transferLost => 'perdido';

  @override
  String get transferReceiveInto => 'Se recibe en';

  @override
  String get transferChooseInto =>
      'Elija la ubicación en la que se recibe la mercancía.';

  @override
  String get transferEverything => 'Ha llegado todo';

  @override
  String get transferEnterQuantities =>
      'Introduzca la cantidad de al menos una línea.';

  @override
  String transferTooMany(String quantity, String product) {
    return 'Solo quedan $quantity de $product en camino.';
  }

  @override
  String transferCounted(String goods, String quantity, String open) {
    return '$goods: $quantity de $open';
  }

  @override
  String get transferReturn => 'Devolver';

  @override
  String get transferReturnAsk =>
      'Las cantidades introducidas vuelven al stock en la ubicación de la que salieron.';

  @override
  String get transferWriteOff => 'Dar por perdido';

  @override
  String get transferWriteOffHelp =>
      'Las cantidades introducidas salen definitivamente del stock. Con la contabilización automática activada, su valor se registra como gasto.';

  @override
  String get transferLossNote => '¿Qué ha pasado?';

  @override
  String get stockReasonTransferSent => 'Enviado a otro almacén';

  @override
  String get stockReasonTransferReceived => 'Recibido de otro almacén';

  @override
  String get stockReasonTransferReturned => 'Traslado devuelto';

  @override
  String get stockReasonTransitLoss => 'Perdido en el camino';

  @override
  String get transferScanAgain =>
      'Ese escaneo no se ha usado. Termine primero este paso y vuelva a escanear.';

  @override
  String get transferUnanswered =>
      'El servidor no ha respondido, así que el último paso puede estar registrado o no. Inténtelo de nuevo primero; nada se registra dos veces.';

  @override
  String get stockValueTitle => 'Valor del stock';

  @override
  String stockValueOn(String date) {
    return 'El $date';
  }

  @override
  String get stockValueTotal => 'Valor total';

  @override
  String get stockAverageCost => 'Coste medio';

  @override
  String get stockValueHint =>
      'Lo que han costado los artículos en stock, incluidos los que van de un almacén a otro.';

  @override
  String stockValueNoCost(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          '$count productos en stock no tienen precio de coste, por lo que el total puede ser demasiado bajo.',
      one: '1 producto en stock no tiene precio de coste, por lo que el total puede ser demasiado bajo.',
    );
    return '$_temp0';
  }

  @override
  String get stockValueNone => 'No hay stock en este día';

  @override
  String get stockNoCost => 'Sin precio de coste';

  @override
  String get stockCostTitle => 'Precio de coste';

  @override
  String get stockCostNoChanges =>
      'Nada ha cambiado todavía el precio de coste';

  @override
  String stockCostChanged(String before, String after) {
    return 'Coste medio $before → $after';
  }

  @override
  String stockCostSame(String cost) {
    return 'El coste medio sigue en $cost';
  }

  @override
  String stockCostFirst(String cost) {
    return 'Coste medio $cost';
  }

  @override
  String get stockCostNothingLeft => 'No queda nada en stock';

  @override
  String stockCostDifference(String amount) {
    return '$amount por artículos que ya habían salido';
  }

  @override
  String get stockCostReasonInvoice => 'Precio en la factura del proveedor';

  @override
  String get stockCostReasonLanded => 'Costes adicionales';

  @override
  String get stockCostReasonOpening => 'Valor inicial';

  @override
  String get stockCostKeepsChanging =>
      'Se están registrando movimientos en este momento, así que no se ha podido volver a leer la lista. Inténtelo de nuevo.';

  @override
  String get replenishTitle => 'Reponer ubicaciones de picking';

  @override
  String get replenishConfirm => 'Mover';

  @override
  String replenishDone(String goods, String place) {
    return '$goods movido a $place';
  }

  @override
  String replenishTake(String product, String from, String to) {
    return '$product: de $from a $to';
  }

  @override
  String replenishNotHere(String code) {
    return '$code no está en esta lista.';
  }

  @override
  String replenishHolds(String quantity, String min) {
    return 'contiene $quantity, mínimo $min';
  }

  @override
  String get replenishNoRoom => 'hay más en almacenaje, pero no cabe aquí';

  @override
  String get replenishNoStock => 'no hay suficiente libre en almacenaje';

  @override
  String get replenishNothing =>
      'Ninguna ubicación con un mínimo necesita reposición.';

  @override
  String get replenishLevels => 'Mínimo y máximo';

  @override
  String get replenishLevelsHelp =>
      'Cuando una ubicación de picking contiene menos del mínimo de un producto, se proponen movimientos desde el almacenaje para rellenarla hasta el máximo.';

  @override
  String get replenishNoLevels =>
      'Todavía no hay ningún mínimo ni máximo definido.';

  @override
  String get replenishNoPicking =>
      'Este almacén no tiene ubicaciones de picking. Ponga el tipo de una ubicación en Picking, en Almacenes.';

  @override
  String get replenishNewLevel => 'Añadir producto';

  @override
  String get replenishPickingLocation => 'Ubicación de picking';

  @override
  String get replenishMin => 'Mínimo';

  @override
  String get replenishMax => 'Máximo';

  @override
  String get replenishLevelIncomplete =>
      'Elija un producto y una ubicación de picking.';

  @override
  String get replenishMinMax =>
      'Introduzca un mínimo superior a 0 y un máximo que no sea inferior.';

  @override
  String get countPlanTitle => 'Recuentos planificados';

  @override
  String get countPlanHelp =>
      'Los productos reciben una clase según el valor de lo consumido. Cada clase se cuenta una vez en su número de días, y cada día laborable se crea un recuento con una parte de lo pendiente. Los productos con número de serie no se planifican; cuéntelos por separado.';

  @override
  String get countPlanNone =>
      'Todavía no se planifican recuentos para este almacén.';

  @override
  String get countPlanPaused => 'No se crean recuentos automáticamente.';

  @override
  String get countPlanSettings => 'Ajustes';

  @override
  String get countPlanActive => 'Crear un recuento cada día laborable';

  @override
  String get countPlanMonths => 'Consumo de los últimos meses';

  @override
  String get countPlanAShare => 'Clase A hasta % del valor';

  @override
  String get countPlanBShare => 'Clase B hasta % del valor';

  @override
  String countPlanDays(String name) {
    return 'Contar la clase $name cada (días)';
  }

  @override
  String get countPlanInvalid =>
      'Indique meses (1 a 36) y días (1 a 1095) enteros, y porcentajes mayores que 0 y hasta 100, con la clase A inferior a la clase B.';

  @override
  String get countPlanNow => 'Crear un recuento ahora';

  @override
  String countPlanOpen(String number) {
    return 'Abrir el recuento $number';
  }

  @override
  String countPlanClass(String name) {
    return 'Clase $name';
  }

  @override
  String countPlanProgress(int due, int places, int perDay, int days) {
    return '$due de $places ubicaciones pendientes · $perDay por día laborable · cada $days días';
  }

  @override
  String countPlanProducts(int count) {
    return '$count productos';
  }

  @override
  String countPlanClassified(String date) {
    return 'Clases del $date';
  }

  @override
  String countPlanOlder(String share) {
    return 'El $share % del valor es anterior al coste medio y usa el coste estándar de entonces.';
  }

  @override
  String countPlanUnknown(int count) {
    return '$count producto(s) se consumieron sin coste conocido. Compruebe su clase.';
  }

  @override
  String countPlanUnknownUse(String quantity) {
    return 'consumido sin coste conocido: $quantity';
  }

  @override
  String countPlanUsed(String value) {
    return 'consumido: $value';
  }

  @override
  String countPlanAuto(String name) {
    return 'Automática ($name)';
  }

  @override
  String get countPlanAllClasses => 'Todas las clases';

  @override
  String get countPlanNoCost => 'Sin coste conocido';

  @override
  String get countPlanned => 'Planificado';

  @override
  String get countBlind => 'Usted cuenta sin ver lo que se espera.';

  @override
  String get countCheck => 'Comprobar';

  @override
  String get countChecked => 'No hay que volver a contar nada.';

  @override
  String countRecount(int count) {
    return 'Hay que volver a contar $count línea(s).';
  }

  @override
  String get countAgain => 'Volver a contar';

  @override
  String get countTwice => 'Contado dos veces';

  @override
  String countFirst(String quantity) {
    return 'Primer recuento: $quantity';
  }

  @override
  String get countPlanTolerance =>
      'Volver a contar cuando la diferencia supera';

  @override
  String get countPlanTolerancePercent =>
      '% del stock (vacío: no se comprueba)';

  @override
  String countPlanToleranceValue(String currency) {
    return 'Valor en $currency (vacío: no se comprueba)';
  }

  @override
  String get countPlanToleranceInvalid =>
      'Indique un porcentaje de hasta 100 y un valor de 0 o más, o déjelos vacíos.';

  @override
  String get accuracyTitle => 'Exactitud del stock';

  @override
  String get accuracyHelp =>
      'Con qué frecuencia el stock del sistema coincidía exactamente con lo contado, según los recuentos contabilizados.';

  @override
  String get accuracyNone => 'No se contó nada en este período.';

  @override
  String accuracyMonths(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: 'Últimos $count meses',
      one: 'Último mes',
    );
    return '$_temp0';
  }

  @override
  String get accuracyAllWarehouses => 'Todos los almacenes';

  @override
  String accuracyShare(String share) {
    return '$share % correcto';
  }

  @override
  String accuracyLines(int correct, int counted) {
    return '$correct de $counted líneas';
  }

  @override
  String accuracyRecounted(int count) {
    return '$count contadas dos veces';
  }

  @override
  String accuracySurplus(String value) {
    return 'sobrante $value';
  }

  @override
  String accuracyShortage(String value) {
    return 'faltante $value';
  }

  @override
  String get accuracyByClass => 'Por clase';

  @override
  String get accuracyByMonth => 'Por mes';

  @override
  String get accuracyProducts => 'Productos con las mayores diferencias';

  @override
  String get serialCountTitle => 'Recuentos de números de serie';

  @override
  String get serialCountNew => 'Nuevo recuento de números de serie';

  @override
  String get serialCountHelp =>
      'Escanee cada unidad con número de serie en una ubicación. El recuento muestra después lo que falta y lo que debería estar en otro lugar.';

  @override
  String get serialCountLocationRequired => 'Elija una ubicación.';

  @override
  String get serialCountScanned => 'Escaneadas';

  @override
  String get serialCountBlind =>
      'Escanee cada unidad que vea. Un administrador de inventario ve lo que falta.';

  @override
  String serialCountOtherLocation(String scanned, String location) {
    return 'Esto es $scanned. El recuento es de $location.';
  }

  @override
  String serialCountAgain(String serial) {
    return '$serial ya se había escaneado.';
  }

  @override
  String serialCountChooseLocation(String serial) {
    return 'Elija dónde está $serial.';
  }

  @override
  String serialCountPostConfirm(int found, int scrapped, int moved, int kept) {
    return 'Encontradas y registradas en esta ubicación: $found. Faltantes: $scrapped dadas de baja, $moved trasladadas, $kept sin cambios.';
  }

  @override
  String get serialGroupMissing => 'Faltantes';

  @override
  String get serialGroupToBook =>
      'Encontradas, se registrarán en esta ubicación';

  @override
  String get serialGroupFound => 'Encontradas, no aquí según el sistema';

  @override
  String get serialGroupNotBooked => 'Escaneadas, no se registra nada';

  @override
  String get serialGroupHere => 'En su lugar';

  @override
  String get serialGroupLeft => 'Salieron durante el recuento';

  @override
  String get serialAllMissing => 'Todas las unidades faltantes';

  @override
  String get serialKeep => 'Dejar como está';

  @override
  String get serialWriteOff => 'Dar de baja';

  @override
  String get serialMoveElsewhere => 'Está en otra ubicación';

  @override
  String get serialWrittenOff => 'Dada de baja';

  @override
  String serialMovedTo(String location) {
    return 'Trasladada a $location';
  }

  @override
  String get serialMissing => 'No escaneada';

  @override
  String serialElsewhere(String location) {
    return 'En $location según el sistema';
  }

  @override
  String get serialUnlocated => 'En stock, pero sin ubicación';

  @override
  String get serialScrappedBefore => 'Se había dado de baja';

  @override
  String serialUnavailable(String status) {
    return '$status según el sistema: compruebe qué ha pasado';
  }

  @override
  String get serialOnItsWay => 'en camino a otro almacén';

  @override
  String get serialMoved =>
      'Se movió después de escanearla. Escanéela de nuevo si sigue aquí.';

  @override
  String get serialLeft => 'Salió de esta ubicación durante el recuento';

  @override
  String get serialHere => 'En su lugar';

  @override
  String get serialUnscan => 'Deshacer este escaneo';

  @override
  String get lotsTitle => 'Lotes';

  @override
  String get lotStatusAvailable => 'Disponible';

  @override
  String get lotStatusQuarantine => 'En cuarentena';

  @override
  String get lotStatusBlocked => 'Bloqueado';

  @override
  String get lotToQuarantine => 'Poner en cuarentena';

  @override
  String get lotBlock => 'Bloquear';

  @override
  String get lotRelease => 'Liberar';

  @override
  String get lotReason => 'Motivo';

  @override
  String get lotReasonRequired => 'Indique un motivo.';

  @override
  String get lotRestrictedHelp =>
      'Este lote cuenta como stock, pero no se puede reservar, enviar ni usar. Se puede trasladar, contar y dar de baja.';

  @override
  String lotReservedHelp(String quantity) {
    return '$quantity está reservado en este lote y no cubre nada. Reserve de nuevo en los pedidos para tomar otro stock.';
  }

  @override
  String get lotReleaseHelp =>
      'Un administrador de inventario puede liberarlo.';

  @override
  String get lotHistory => 'Lo que se ha decidido';

  @override
  String get lotArrivedInQuarantine => 'Llegó en cuarentena';

  @override
  String get lotRulesTitle => 'Cuarentena a la llegada';

  @override
  String get lotRulesHelp =>
      'Los lotes nuevos de estos productos y de estos proveedores empiezan en cuarentena. Los lotes que ya tiene conservan su estado.';

  @override
  String get lotRulesNone => 'Ningún lote empieza en cuarentena.';

  @override
  String get lotRuleProduct => 'Añadir un producto';

  @override
  String get lotRuleSupplier => 'Añadir un proveedor';

  @override
  String get traceTitle => 'Trazabilidad';

  @override
  String get traceCustomers => 'Clientes que lo recibieron';

  @override
  String get traceNoCustomers => 'Ningún cliente lo recibió.';

  @override
  String get traceInAndOut => 'Entradas y salidas de existencias';

  @override
  String get traceNoMoves => 'No entró ni salió nada.';

  @override
  String get traceMadeOf => 'De qué está hecho';

  @override
  String get traceNoSources =>
      'No se conocen piezas con número de lote o de serie.';

  @override
  String get traceUsedIn => 'En qué se usó';

  @override
  String get traceNoUses => 'No se usó en nada.';

  @override
  String get traceIn => 'Entrada';

  @override
  String get traceOut => 'Salida';

  @override
  String traceMadeWith(String what) {
    return 'Hecho con $what';
  }

  @override
  String traceUsedFor(String what) {
    return 'Usado para $what';
  }

  @override
  String traceRemoved(String date) {
    return 'retirado el $date';
  }

  @override
  String get traceUntracked =>
      'No tiene lotes ni números de serie, así que no se puede seguir más allá.';

  @override
  String get traceOpenEnds =>
      'Una parte se usó en productos sin lotes ni números de serie. No se sabe quién los recibió.';

  @override
  String traceWithoutCustomer(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other:
          'Salió $count veces sin que se indicara un cliente, por ejemplo para una reparación.',
      one: 'Salió una vez sin que se indicara un cliente, por ejemplo para una reparación.',
    );
    return '$_temp0';
  }

  @override
  String get traceHidden =>
      'Se han omitido algunos números o nombres, porque no puede verlos.';

  @override
  String get traceTruncated =>
      'Esto no es todo: hay demasiados lotes y unidades para seguirlos.';

  @override
  String get stockReasonOpeningBalance => 'Existencias iniciales';

  @override
  String get recallsTitle => 'Retiradas';

  @override
  String get recallTitle => 'Retirada';

  @override
  String get recallStart => 'Retirar los productos';

  @override
  String get recallOpen => 'Abierta';

  @override
  String get recallClosed => 'Cerrada';

  @override
  String get recallStarted => 'Iniciada';

  @override
  String get recallCustomers => 'Clientes';

  @override
  String recallProgress(int handled, int total) {
    return '$handled de $total resueltos';
  }

  @override
  String get recallNoCustomers => 'No hay clientes en la lista.';

  @override
  String recallNewCustomers(int count) {
    String _temp0 = intl.Intl.pluralLogic(
      count,
      locale: localeName,
      other: '$count clientes que recibieron parte aún no están en la lista.',
      one: 'Un cliente que recibió parte aún no está en la lista.',
    );
    return '$_temp0';
  }

  @override
  String get recallLotUsable =>
      'Este lote todavía se puede enviar y usar. Bloquéelo para impedirlo.';

  @override
  String get recallRefresh => 'Volver a buscar clientes';

  @override
  String get recallAddCustomer => 'Añadir cliente';

  @override
  String get recallByHand => 'Añadido a mano';

  @override
  String get recallHandled => 'Resuelto';

  @override
  String get recallHandledHelp => 'No recibe más correos sobre esta retirada.';

  @override
  String get recallNotHandled => 'Aún sin resolver';

  @override
  String recallHandledBy(String name, String date) {
    return 'Resuelto por $name el $date';
  }

  @override
  String recallMailed(String date) {
    return 'Correo del $date';
  }

  @override
  String get recallMail => 'Escribir a los clientes';

  @override
  String get recallMailHelp =>
      'Esto se envía a cada cliente de la retirada que aún no esté resuelto, también a quienes se dieron de baja de los envíos. Escriba solo sobre la retirada. El marcador goods enumera lo que recibió cada cliente.';

  @override
  String get recallNoDocument => 'Sin PDF';

  @override
  String get recallClose => 'Cerrar la retirada';

  @override
  String get recallReopen => 'Volver a abrir';

  @override
  String get lineDeliveryDate => 'Fecha de entrega';

  @override
  String get lineDeliveryAsOrder => 'Como el pedido';

  @override
  String lineDeliveryOn(String date) {
    return 'Entrega $date';
  }

  @override
  String get lineDeliveryClear => 'Usar la fecha del pedido';

  @override
  String get purchOrderDays => 'Días de pedido';

  @override
  String get purchOrderDaysHelp =>
      'La planificación solo propone fechas de pedido en estos días y cuenta el plazo de entrega en ellos.';

  @override
  String get purchOrderDaysRequired => 'Elija al menos un día de pedido.';

  @override
  String get purchClosuresHelp =>
      'En estos días el proveedor no acepta pedidos ni entrega nada. La planificación lo tiene en cuenta.';
}
