import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/session.dart';
import '../../core/theme/tokens.dart';
import '../../l10n/l10n.dart';
import 'calendar_repository.dart';

/// A new feed link whose section was closed before it arrived: the server already replaced the
/// old link, so it is kept here and shown when the section opens again.
class FreshFeedLink extends Notifier<String?> {
  @override
  String? build() => null;

  void set(String? url) => state = url;
}

final freshFeedLinkProvider = NotifierProvider<FreshFeedLink, String?>(
  FreshFeedLink.new,
);

/// "Subscribe in your calendar app" (ADR 0125): make, renew or revoke the private link of the
/// caller's calendar feed. A new link is shown once, with a copy button.
class CalendarFeedSection extends ConsumerStatefulWidget {
  const CalendarFeedSection({super.key});

  @override
  ConsumerState<CalendarFeedSection> createState() => _FeedState();
}

class _FeedState extends ConsumerState<CalendarFeedSection> {
  FeedTokenStatus? _status;
  String? _url;
  bool _busy = false;
  bool _copied = false;
  bool _revoked = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    final waiting = ref.read(freshFeedLinkProvider);
    if (waiting != null) {
      _url = waiting;
      // Shown now: it is not kept any longer (not while building).
      Future.microtask(
        () => ref.read(freshFeedLinkProvider.notifier).set(null),
      );
    }
    ref
        .read(calendarRepositoryProvider)
        .feedToken()
        .then((s) {
          if (mounted) setState(() => _status = s);
        })
        .catchError((Object e) {
          if (mounted) setState(() => _error = errorMessage(e));
        });
  }

  Future<void> _run(
    Future<void> Function(CalendarRepository repo) action,
  ) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await action(ref.read(calendarRepositoryProvider));
    } catch (e) {
      if (mounted) setState(() => _error = errorMessage(e));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _create() => _run((repo) async {
    // Read before waiting: the section may be gone when the answer comes.
    final fresh = ref.read(freshFeedLinkProvider.notifier);
    final server = ref.read(sessionProvider).serverUrl;
    final made = await repo.createFeedToken();
    final url = feedUrl(server, made.path);
    if (!mounted) {
      fresh.set(url);
      return;
    }
    setState(() {
      _url = url;
      _copied = false;
      _revoked = false;
      _status = FeedTokenStatus(active: true, createdAt: made.createdAt);
    });
  });

  Future<void> _revoke() => _run((repo) async {
    final fresh = ref.read(freshFeedLinkProvider.notifier);
    await repo.revokeFeedToken();
    fresh.set(null);
    if (!mounted) return;
    setState(() {
      _url = null;
      _revoked = true;
      _status = const FeedTokenStatus(active: false);
    });
  });

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final status = _status;
    final url = _url;
    final active = status?.active ?? false;
    final made = status?.createdAt;
    // While a link is being made, back and a tap outside do not close the dialog: the old
    // link is replaced by then, and the new one must be seen.
    return PopScope(
      canPop: !_busy,
      child: Column(
        key: const ValueKey('settings-feed'),
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(l.calFeedTitle, style: Theme.of(context).textTheme.titleSmall),
          const SizedBox(height: Space.xs),
          Text(l.calFeedHint, style: Theme.of(context).textTheme.bodySmall),
          const SizedBox(height: Space.sm),
          if (status == null && _error == null)
            const LinearProgressIndicator()
          else ...[
            if (url != null) ...[
              Text(l.calFeedShownOnce),
              const SizedBox(height: Space.xs),
              SelectableText(
                url,
                key: const ValueKey('settings-feed-url'),
                style: const TextStyle(fontFamily: 'monospace'),
              ),
              const SizedBox(height: Space.xs),
              OutlinedButton.icon(
                key: const ValueKey('settings-feed-copy'),
                onPressed: () async {
                  await Clipboard.setData(ClipboardData(text: url));
                  if (mounted) setState(() => _copied = true);
                },
                icon: const Icon(Icons.copy, size: 18),
                label: Text(_copied ? l.calFeedCopied : l.calFeedCopy),
              ),
            ] else if (active && made != null)
              Text(
                l.calFeedActive(
                  MaterialLocalizations.of(context)
                      .formatMediumDate(made.toLocal()),
                ),
              )
            else
              Text(_revoked ? l.calFeedRevoked : l.calFeedNone),
            const SizedBox(height: Space.sm),
            Wrap(
              spacing: Space.sm,
              runSpacing: Space.xs,
              children: [
                FilledButton.tonal(
                  key: const ValueKey('settings-feed-create'),
                  onPressed: _busy ? null : _create,
                  child: Text(active ? l.calFeedRotate : l.calFeedCreate),
                ),
                if (active)
                  TextButton(
                    key: const ValueKey('settings-feed-revoke'),
                    onPressed: _busy ? null : _revoke,
                    child: Text(l.calFeedRevoke),
                  ),
              ],
            ),
          ],
          if (_error != null)
            Padding(
              padding: const EdgeInsets.only(top: Space.sm),
              child: Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ),
        ],
      ),
    );
  }
}
