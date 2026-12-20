/// GTIN check digits on entry (ADR 0125), as the server checks them: a code of 8, 12, 13 or 14
/// digits is a GTIN (EAN-8, UPC-A, EAN-13, GTIN-14) and needs the right last digit.
library;

final _digits = RegExp(r'^[0-9]+$');

/// The GS1 mod-10 check digit of [body] (the code without its check digit).
int gs1CheckDigit(String body) {
  var sum = 0;
  for (var i = 0; i < body.length; i++) {
    final d = body.codeUnitAt(body.length - 1 - i) - 0x30;
    sum += i.isEven ? d * 3 : d;
  }
  return (10 - sum % 10) % 10;
}

/// The kind of GTIN [code] has the shape of, or null.
String? gtinKind(String code) {
  if (!_digits.hasMatch(code)) return null;
  return switch (code.length) {
    8 => 'EAN-8',
    12 => 'UPC-A',
    13 => 'EAN-13',
    14 => 'GTIN-14',
    _ => null,
  };
}

/// The digit [code] should end with when it looks like a GTIN with a wrong check digit; null
/// when it is fine or no GTIN.
int? expectedCheckDigit(String code) {
  if (gtinKind(code) == null) return null;
  final expected = gs1CheckDigit(code.substring(0, code.length - 1));
  return code.codeUnitAt(code.length - 1) - 0x30 == expected ? null : expected;
}

/// A GTIN in its GTIN-14 form (every length compares that way); null for other codes.
String? gtin14(String code) =>
    gtinKind(code) == null ? null : code.padLeft(14, '0');
