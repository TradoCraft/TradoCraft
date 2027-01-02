import 'dart:convert';

import 'package:dio/dio.dart';

/// The simulated customer of the story (a made-up person at a fictitious company, on the reserved
/// domain `example.test`).
const tutorialCustomerMail = 'maya.okafor@example.test';

/// Name of the simulated sender.
const tutorialCustomerPerson = 'Maya Okafor';

/// The company name the simulated customer gives in its second e-mail.
const tutorialCustomerCompany = 'Brightwheel Logistics BV';

/// The address the simulated e-mails are sent to.
const tutorialMailbox = 'support@example.test';

bool _isAscii(String s) => s.codeUnits.every((c) => c < 128);

/// Header text as an ASCII-safe value: ASCII as is, anything else as RFC 2047 encoded words of at
/// most 36 bytes each (split on character boundaries).
String encodeHeaderText(String s) {
  if (_isAscii(s)) return s;
  final words = <String>[];
  var bytes = <int>[];
  void flush() {
    if (bytes.isEmpty) return;
    words.add('=?UTF-8?B?${base64.encode(bytes)}?=');
    bytes = [];
  }

  for (final r in s.runes) {
    final b = utf8.encode(String.fromCharCode(r));
    if (bytes.length + b.length > 36) flush();
    bytes.addAll(b);
  }
  flush();
  return words.join(' ');
}

const _days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];

String _two(int n) => n.toString().padLeft(2, '0');

/// An RFC 5322 date in UTC, e.g. `Thu, 12 Nov 2026 10:00:00 +0000`.
String rfc2822Date(DateTime d) {
  final u = d.toUtc();
  return '${_days[u.weekday - 1]}, ${u.day} ${_months[u.month - 1]} ${u.year} '
      '${_two(u.hour)}:${_two(u.minute)}:${_two(u.second)} +0000';
}

/// A Message-ID that is unique per run: the moment in microseconds, the [kind] of mail and a
/// [salt] (a counter or random number).
String newMessageId(DateTime now, String kind, int salt) =>
    '<tut.${now.toUtc().microsecondsSinceEpoch}.$kind.$salt@example.test>';

/// An RFC 822 message with CRLF line endings. The subject and the sender's name are encoded
/// when they are not ASCII; a non-ASCII body is sent as base64 UTF-8, an ASCII one as 7bit.
String buildRfc822({
  required String messageId,
  required String fromName,
  required String fromAddress,
  required String toAddress,
  required String subject,
  required String body,
  required DateTime date,
  String? inReplyTo,
}) {
  final headers = <String>[
    'Message-ID: $messageId',
    if (inReplyTo != null) ...[
      'In-Reply-To: $inReplyTo',
      'References: $inReplyTo',
    ],
    'Date: ${rfc2822Date(date)}',
    'From: ${encodeHeaderText(fromName)} <$fromAddress>',
    'To: $toAddress',
    'Subject: ${encodeHeaderText(subject)}',
    'MIME-Version: 1.0',
    'Content-Type: text/plain; charset=UTF-8',
  ];
  final text = body.replaceAll('\r\n', '\n').replaceAll('\n', '\r\n');
  final String encoded;
  if (_isAscii(body)) {
    headers.add('Content-Transfer-Encoding: 7bit');
    encoded = text.endsWith('\r\n') ? text : '$text\r\n';
  } else {
    headers.add('Content-Transfer-Encoding: base64');
    final b64 = base64.encode(utf8.encode(text));
    encoded = [
      for (var i = 0; i < b64.length; i += 76)
        b64.substring(i, i + 76 > b64.length ? b64.length : i + 76),
    ].join('\r\n');
  }
  return '${headers.join('\r\n')}\r\n\r\n$encoded\r\n';
}

/// The three canned e-mails of the story.
enum TutorialMailKind {
  /// The first request for a quotation.
  request,

  /// The answer with company details.
  details,

  /// The acceptance with a change.
  change,
}

/// The languages the canned e-mails exist in; anything else gets English.
const tutorialMailLanguages = ['en', 'nl', 'fr', 'de', 'es'];

/// Subject and body of a canned mail in [lang].
({String subject, String body}) tutorialMailText(
  TutorialMailKind kind,
  String lang,
) {
  final l = tutorialMailLanguages.contains(lang) ? lang : 'en';
  final t = _texts[kind]![l]!;
  return (subject: t.$1, body: t.$2);
}

const _sign = '\n\nMaya Okafor\nBrightwheel Logistics';

final _texts = <TutorialMailKind, Map<String, (String, String)>>{
  TutorialMailKind.request: {
    'en': (
      'Request for quotation: CONV-BELT-1M',
      'Hello,\n\nWe are looking for 8 conveyor belt assemblies (your model CONV-BELT-1M) for our warehouse. Could you send us a quotation with a delivery time?\n\nKind regards$_sign',
    ),
    'nl': (
      'Offerteaanvraag: CONV-BELT-1M',
      'Goedendag,\n\nWij zoeken 8 transportbanden (uw model CONV-BELT-1M) voor ons magazijn. Kunt u ons een offerte met leveringstermijn sturen?\n\nMet vriendelijke groet$_sign',
    ),
    'fr': (
      'Demande de devis : CONV-BELT-1M',
      'Bonjour,\n\nNous cherchons 8 convoyeurs (votre modèle CONV-BELT-1M) pour notre entrepôt. Pouvez-vous nous envoyer un devis avec un délai de livraison ?\n\nCordialement$_sign',
    ),
    'de': (
      'Angebotsanfrage: CONV-BELT-1M',
      'Guten Tag,\n\nwir suchen 8 Förderbänder (Ihr Modell CONV-BELT-1M) für unser Lager. Können Sie uns ein Angebot mit Lieferzeit schicken?\n\nMit freundlichen Grüßen$_sign',
    ),
    'es': (
      'Solicitud de presupuesto: CONV-BELT-1M',
      'Hola,\n\nBuscamos 8 cintas transportadoras (su modelo CONV-BELT-1M) para nuestro almacén. ¿Pueden enviarnos un presupuesto con plazo de entrega?\n\nUn saludo$_sign',
    ),
  },
  TutorialMailKind.details: {
    'en': (
      'Re: Request for quotation: CONV-BELT-1M',
      'Hello,\n\nThank you. Our company details:\n\nBrightwheel Logistics BV\nVAT number: BE0123456749\nVoorbeeldlaan 12, 9000 Gent, Belgium\n\nKind regards$_sign',
    ),
    'nl': (
      'Re: Offerteaanvraag: CONV-BELT-1M',
      'Goedendag,\n\nBedankt. Onze bedrijfsgegevens:\n\nBrightwheel Logistics BV\nBTW-nummer: BE0123456749\nVoorbeeldlaan 12, 9000 Gent, België\n\nMet vriendelijke groet$_sign',
    ),
    'fr': (
      'Re: Demande de devis : CONV-BELT-1M',
      'Bonjour,\n\nMerci. Les coordonnées de notre société :\n\nBrightwheel Logistics BV\nNuméro de TVA : BE0123456749\nVoorbeeldlaan 12, 9000 Gand, Belgique\n\nCordialement$_sign',
    ),
    'de': (
      'Re: Angebotsanfrage: CONV-BELT-1M',
      'Guten Tag,\n\nvielen Dank. Unsere Firmendaten:\n\nBrightwheel Logistics BV\nUSt-IdNr.: BE0123456749\nVoorbeeldlaan 12, 9000 Gent, Belgien\n\nMit freundlichen Grüßen$_sign',
    ),
    'es': (
      'Re: Solicitud de presupuesto: CONV-BELT-1M',
      'Hola,\n\nGracias. Los datos de nuestra empresa:\n\nBrightwheel Logistics BV\nNIF-IVA: BE0123456749\nVoorbeeldlaan 12, 9000 Gante, Bélgica\n\nUn saludo$_sign',
    ),
  },
  TutorialMailKind.change: {
    'en': (
      'Re: Quotation for 8 conveyor assemblies',
      'Hello,\n\nWe accept your quotation, but we need 10 conveyor assemblies instead of 8. Could you send an updated quotation?\n\nKind regards$_sign',
    ),
    'nl': (
      'Re: Offerte voor 8 transportbanden',
      'Goedendag,\n\nWij gaan akkoord met uw offerte, maar we hebben 10 transportbanden nodig in plaats van 8. Kunt u een aangepaste offerte sturen?\n\nMet vriendelijke groet$_sign',
    ),
    'fr': (
      'Re: Devis pour 8 convoyeurs',
      'Bonjour,\n\nNous acceptons votre devis, mais il nous faut 10 convoyeurs au lieu de 8. Pouvez-vous envoyer un devis mis à jour ?\n\nCordialement$_sign',
    ),
    'de': (
      'Re: Angebot für 8 Förderbänder',
      'Guten Tag,\n\nwir nehmen Ihr Angebot an, brauchen aber 10 Förderbänder statt 8. Können Sie ein angepasstes Angebot schicken?\n\nMit freundlichen Grüßen$_sign',
    ),
    'es': (
      'Re: Presupuesto para 8 cintas transportadoras',
      'Hola,\n\nAceptamos su presupuesto, pero necesitamos 10 cintas transportadoras en lugar de 8. ¿Pueden enviar un presupuesto actualizado?\n\nUn saludo$_sign',
    ),
  },
};

/// What a scripted "customer writes in" button needs.
class InboundMailResult {
  /// Creates a result.
  const InboundMailResult({
    required this.ticketId,
    required this.ticketNumber,
    required this.messageId,
    required this.newTicket,
  });

  /// The ticket the mail landed in.
  final String ticketId;

  /// Its number (also usable as `[Ticket#number]` in a subject).
  final String ticketNumber;

  /// The Message-ID that was sent.
  final String messageId;

  /// Whether a new ticket was opened (false: the mail joined an existing thread).
  final bool newTicket;
}

/// Builds the canned mail [kind] in [lang] and posts it to `POST /api/v1/helpdesk/inbound`.
/// [inReplyTo] is the Message-ID of the customer's previous mail; [ticketNumber] adds the
/// [messageId] fixes the Message-ID (a retry reuses it); the `[Ticket#...]` tag in the subject, which threads the mail when the reply headers are missing.
Future<InboundMailResult> sendTutorialMail(
  Dio dio, {
  required TutorialMailKind kind,
  required String lang,
  String? inReplyTo,
  String? ticketNumber,
  DateTime? now,
  int? salt,
  String? messageId,
}) async {
  final at = now ?? DateTime.now();
  final id = messageId ?? newMessageId(at, kind.name, salt ?? at.microsecond);
  final text = tutorialMailText(kind, lang);
  final tag = ticketNumber == null ? '' : ' [Ticket#$ticketNumber]';
  return _postMail(
    dio,
    fromName: tutorialCustomerPerson,
    fromAddress: tutorialCustomerMail,
    subject: '${text.subject}$tag',
    body: text.body,
    date: at,
    messageId: id,
    inReplyTo: inReplyTo,
  );
}

/// Hands one e-mail to the helpdesk, as the mail importer does.
Future<InboundMailResult> _postMail(
  Dio dio, {
  required String fromName,
  required String fromAddress,
  required String subject,
  required String body,
  required DateTime date,
  required String messageId,
  String? inReplyTo,
}) async {
  final raw = buildRfc822(
    messageId: messageId,
    inReplyTo: inReplyTo,
    fromName: fromName,
    fromAddress: fromAddress,
    toAddress: tutorialMailbox,
    subject: subject,
    body: body,
    date: date,
  );
  final res = await dio.post<Object?>(
    '/api/v1/helpdesk/inbound',
    data: raw,
    options: Options(contentType: 'message/rfc822'),
  );
  final json = res.data;
  if (json is! Map) {
    throw StateError('unexpected answer of the inbound endpoint');
  }
  return InboundMailResult(
    ticketId: '${json['ticket_id']}',
    ticketNumber: '${json['ticket_number']}',
    messageId: messageId,
    newTicket: json['new_ticket'] == true,
  );
}

/// One of the three e-mails of Monday morning (chapter 43).
typedef TutorialMondayMail = ({
  String kind,
  String name,
  String address,
  String subject,
  String body,
});

/// The three e-mails of Monday morning in [lang], in the order they arrive. The second one cannot
/// wait: a conveyor at Brightwheel stands still. The other two have a domain of their own, as the
/// helpdesk takes everybody at `example.test` for Brightwheel.
List<TutorialMondayMail> tutorialMondayMails(String lang) {
  final [hours, stopped, invoice] =
      _monday[tutorialMailLanguages.contains(lang) ? lang : 'en']!;
  return [
    (
      kind: 'hours',
      name: 'Tom Verbeke',
      address: 'tom@verbeke.test',
      subject: hours.$1,
      body: '${hours.$2}\n\nTom Verbeke',
    ),
    (
      kind: 'stopped',
      name: tutorialCustomerPerson,
      address: tutorialCustomerMail,
      subject: stopped.$1,
      body: '${stopped.$2}$_sign',
    ),
    (
      kind: 'invoice',
      name: 'Ana Silva',
      address: 'ana@silva.test',
      subject: invoice.$1,
      body: '${invoice.$2}\n\nAna Silva',
    ),
  ];
}

const _monday = <String, List<(String, String)>>{
  'en': [
    ('Opening hours', 'Hello,\n\nAre you open on Saturday?'),
    (
      'Conveyor stopped',
      'Hello,\n\nThe conveyor in hall 2 has not moved since this morning, and our trucks are waiting. Can you help us quickly?',
    ),
    (
      'Copy of an invoice',
      'Hello,\n\nCould you send me a copy of last month’s invoice?',
    ),
  ],
  'nl': [
    ('Openingsuren', 'Goedendag,\n\nZijn jullie open op zaterdag?'),
    (
      'Transportband gestopt',
      'Goedendag,\n\nDe transportband in hal 2 staat stil sinds vanmorgen, en onze vrachtwagens wachten. Kunnen jullie ons snel helpen?',
    ),
    (
      'Kopie van een factuur',
      'Goedendag,\n\nKunt u mij een kopie van de factuur van vorige maand sturen?',
    ),
  ],
  'fr': [
    ("Heures d'ouverture", 'Bonjour,\n\nÊtes-vous ouverts le samedi ?'),
    (
      'Convoyeur en panne',
      "Bonjour,\n\nLe convoyeur du hall 2 est à l'arrêt depuis ce matin, et nos camions attendent. Pouvez-vous nous aider rapidement ?",
    ),
    (
      "Copie d'une facture",
      "Bonjour,\n\nPourriez-vous m'envoyer une copie de la facture du mois dernier ?",
    ),
  ],
  'de': [
    ('Öffnungszeiten', 'Guten Tag,\n\nhaben Sie am Samstag geöffnet?'),
    (
      'Förderband gestoppt',
      'Guten Tag,\n\ndas Förderband in Halle 2 steht seit heute Morgen still, und unsere Lkw warten. Können Sie uns schnell helfen?',
    ),
    (
      'Kopie einer Rechnung',
      'Guten Tag,\n\nkönnen Sie mir eine Kopie der Rechnung vom letzten Monat schicken?',
    ),
  ],
  'es': [
    ('Horario de apertura', 'Hola:\n\n¿Abren los sábados?'),
    (
      'Cinta parada',
      'Hola:\n\nLa cinta transportadora de la nave 2 está parada desde esta mañana, y nuestros camiones esperan. ¿Pueden ayudarnos rápido?',
    ),
    (
      'Copia de una factura',
      'Hola:\n\n¿Podría enviarme una copia de la factura del mes pasado?',
    ),
  ],
};

/// The next customer with a conveyor that stands still, in [lang] (chapter 44). The subject is not
/// the one of Maya, and the rule of chapter 43 leaves this mail alone.
TutorialMondayMail tutorialNextMail(String lang) {
  final (subject, body) =
      _next[tutorialMailLanguages.contains(lang) ? lang : 'en']!;
  return (
    kind: 'next',
    name: 'Robin Claes',
    address: 'robin@claes.test',
    subject: subject,
    body: '$body\n\nRobin Claes',
  );
}

const _next = <String, (String, String)>{
  'en': (
    'Conveyor does not start',
    'Hello,\n\nWe have a problem with our conveyor: it does not start any more. What can we do?',
  ),
  'nl': (
    'Transportband start niet',
    'Goedendag,\n\nWij hebben een probleem met onze transportband: hij start niet meer. Wat kunnen wij doen?',
  ),
  'fr': (
    'Le convoyeur ne démarre plus',
    'Bonjour,\n\nNous avons un problème avec notre convoyeur : il ne démarre plus. Que pouvons-nous faire ?',
  ),
  'de': (
    'Förderband startet nicht',
    'Guten Tag,\n\nwir haben ein Problem mit unserem Förderband: Es startet nicht mehr. Was können wir tun?',
  ),
  'es': (
    'La cinta no arranca',
    'Hola:\n\nTenemos un problema con nuestra cinta transportadora: ya no arranca. ¿Qué podemos hacer?',
  ),
};

/// The language of the story whose urgent e-mail has [word] in its subject, and the two others
/// do not; [preferred] goes first. Null when a rule on that word sorts out nothing.
String? tutorialMondayLanguage(String word, [String preferred = 'en']) {
  final wanted = word.trim().toLowerCase();
  if (wanted.isEmpty) return null;
  bool sorts(String lang) => tutorialMondayMails(lang).every(
    (m) => m.subject.toLowerCase().contains(wanted) == (m.kind == 'stopped'),
  );
  return [
    if (tutorialMailLanguages.contains(preferred)) preferred,
    ...tutorialMailLanguages,
  ].where(sorts).firstOrNull;
}

/// Lets [mail] arrive in the helpdesk. [messageId] stays the same in a retry, so that it does not
/// arrive twice.
Future<InboundMailResult> sendTutorialMondayMail(
  Dio dio,
  TutorialMondayMail mail, {
  required String messageId,
}) => _postMail(
  dio,
  fromName: mail.name,
  fromAddress: mail.address,
  subject: mail.subject,
  body: mail.body,
  date: DateTime.now(),
  messageId: messageId,
);
