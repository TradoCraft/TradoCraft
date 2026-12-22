import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import 'einvoice_sending.dart';
import 'einvoice_settings_page.dart';

/// A Peppol address as it is written: the scheme, a colon and the number. The server also checks
/// the check digits.
final peppolIdPattern = RegExp(r'^\d{4}:[!-~]+$');

/// What is wrong, in the user's language. A code this app does not know keeps the server's text.
String einvoiceProblemText(AppLocalizations l, EinvoiceProblem p) {
  final value = p.value ?? '';
  final text = switch (p.code) {
    'unit_code_missing' || 'line_unit_invalid' => l.eiProblemUnit(value),
    'zero_vat_undecided' => l.eiProblemZeroVat,
    'exemption_reason_missing' => l.eiProblemExemption,
    'exchange_rate_missing' => l.eiProblemRate(value),
    'seller_vat_number_missing' ||
    'seller_vat_number_invalid' => l.eiProblemSellerVat,
    'seller_endpoint_missing' ||
    'seller_endpoint_invalid' => l.eiProblemSellerAddress,
    'iban_invalid' => l.eiProblemIban(value),
    'buyer_vat_number_missing' ||
    'buyer_vat_number_invalid' => l.eiProblemBuyerVat,
    'buyer_endpoint_missing' ||
    'buyer_endpoint_invalid' => l.eiProblemBuyerAddress,
    'buyer_country_invalid' ||
    'seller_country_invalid' ||
    'delivery_country_invalid' => l.eiProblemCountry,
    'delivery_missing' => l.eiProblemDelivery,
    _ => p.message,
  };
  return text;
}

/// The electronic invoice of one customer document: whether it gets one, everything that is still
/// wrong, and the way to each field that solves it.
class EinvoicePanel extends ConsumerWidget {
  const EinvoicePanel({
    super.key,
    required this.state,
    required this.documentId,
    required this.customerId,
    required this.draft,
    required this.busy,
    required this.onRefreshParties,
    required this.onChanged,
    required this.onAct,
  });

  final EinvoiceState state;
  final String documentId;
  final String customerId;
  final bool draft;
  final bool busy;

  /// Copies the present details of customer and company into the draft.
  final VoidCallback onRefreshParties;

  /// Something that can solve a problem was closed.
  final VoidCallback onChanged;

  /// Runs an action that answers with the new state.
  final void Function(Future<EinvoiceState> Function()) onAct;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    if (state.scope == EinvoiceScope.historical) return const SizedBox.shrink();
    final theme = Theme.of(context);
    final fixes = {for (final p in state.problems) p.fix};
    final parties =
        fixes.contains(EinvoiceFix.customer) ||
        fixes.contains(EinvoiceFix.company);
    final settings =
        fixes.contains(EinvoiceFix.settings) ||
        fixes.contains(EinvoiceFix.unit);
    return Padding(
      key: const ValueKey('einvoice-panel'),
      padding: const EdgeInsets.only(top: 16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(l.eiTitle, style: theme.textTheme.titleSmall),
          const SizedBox(height: 4),
          if (state.scope == EinvoiceScope.notApplicable)
            Text(l.eiNotApplicable)
          else if (state.problems.isEmpty)
            Text(l.eiReady(state.recipientId ?? ''))
          else ...[
            Text(
              state.blocksPosting ? l.eiFixFirst : l.eiIncomplete,
              style: TextStyle(color: theme.colorScheme.error),
            ),
            for (final p in state.problems)
              Padding(
                padding: const EdgeInsets.only(top: 4),
                child: Text('• ${einvoiceProblemText(l, p)}'),
              ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                if (fixes.contains(EinvoiceFix.customer) &&
                    can(ref, 'customers.read'))
                  OutlinedButton(
                    key: const ValueKey('einvoice-open-customer'),
                    onPressed: busy
                        ? null
                        : () {
                            final router = GoRouter.of(context);
                            Navigator.of(context).pop();
                            router.push('/customers/$customerId');
                          },
                    child: Text(l.eiOpenCustomer),
                  ),
                if (settings && can(ref, 'einvoicing.admin'))
                  OutlinedButton(
                    key: const ValueKey('einvoice-open-settings'),
                    onPressed: busy
                        ? null
                        : () async {
                            await showEinvoiceSettings(context);
                            onChanged();
                          },
                    child: Text(l.eiOpenSettings),
                  ),
                if (draft && parties && can(ref, 'billing.write'))
                  OutlinedButton(
                    key: const ValueKey('einvoice-refresh-parties'),
                    onPressed: busy ? null : onRefreshParties,
                    child: Text(l.eiRefresh),
                  ),
              ],
            ),
          ],
          if (!draft && state.scope != EinvoiceScope.notApplicable)
            EinvoiceSendingSection(
              state: state,
              documentId: documentId,
              busy: busy,
              onAct: onAct,
            ),
        ],
      ),
    );
  }
}
