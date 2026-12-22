import { expect, test } from '@playwright/test';
import { api, asAdmin, attachErrorCollector, openModule, signInAsAdmin, unique } from './support';

// Gate: the calendar shows times in the person's own zone, and the organizer drags a meeting to
// another day and hour; the server gets the new time.

const ZONE = 'America/New_York';
const HOUR_PX = 40;

/** The date (YYYY-MM-DD) of `at` in New York. */
const nyDate = (at: Date): string =>
  new Intl.DateTimeFormat('en-CA', { timeZone: ZONE, year: 'numeric', month: '2-digit', day: '2-digit' }).format(at);

/** The hour and minute of `at` in New York. */
const nyClock = (at: Date): [number, number] => {
  const [h, m] = new Intl.DateTimeFormat('en-GB', { timeZone: ZONE, hour: '2-digit', minute: '2-digit', hourCycle: 'h23' })
    .format(at)
    .split(':')
    .map(Number);
  return [h, m];
};

/** The instant at which the New York clock reads `hour`:`minute` on `day` (a clock change on that
 *  day is not crossed: the test's times are around noon). */
const nyInstant = (day: string, hour: number, minute: number): Date => {
  const wanted = Date.UTC(+day.slice(0, 4), +day.slice(5, 7) - 1, +day.slice(8, 10), hour, minute);
  // Start from the clock as if it were UTC, then correct by the offset New York has then.
  let at = wanted;
  for (let i = 0; i < 2; i++) {
    const [h, m] = nyClock(new Date(at));
    const d = nyDate(new Date(at));
    const shown = Date.UTC(+d.slice(0, 4), +d.slice(5, 7) - 1, +d.slice(8, 10), h, m);
    at += wanted - shown;
  }
  return new Date(at);
};

const addDays = (day: string, n: number): string => {
  const d = new Date(`${day}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
};

test('Calendar: times in the own zone, and a meeting dragged to another day and hour', async ({ page, request }) => {
  const errors = attachErrorCollector(page);
  const title = unique('Zone review');
  const today = nyDate(new Date());
  // Mid-day in New York whatever the season: 16:00 UTC is 11:00 or 12:00 there.
  const start = new Date(`${today}T16:00:00Z`);
  const [hour, minute] = nyClock(start);
  // The next day, unless today is the last one of the week shown (Monday to Sunday).
  const sunday = new Date(`${today}T12:00:00Z`).getUTCDay() === 0;
  const target = addDays(today, sunday ? -1 : 1);

  // The settings as they are, with only the zone changed; put back at the end.
  const before = await (await request.get(`${api}/calendar/settings`, { headers: asAdmin })).json();
  const settingsWith = (timeZone: string | null) => ({
    time_zone: timeZone,
    reminder_minutes: before.reminder_minutes,
    email_notifications: before.email_notifications,
    activity_reminders: before.activity_reminders,
  });
  const settings = await request.put(`${api}/calendar/settings`, { headers: asAdmin, data: settingsWith(ZONE) });
  expect(settings.ok()).toBeTruthy();
  const created = await request.post(`${api}/calendar/events`, {
    headers: asAdmin,
    data: {
      title,
      starts_at: start.toISOString(),
      ends_at: new Date(start.getTime() + 3_600_000).toISOString(),
      time_zone: ZONE,
    },
  });
  expect(created.ok()).toBeTruthy();
  const { id } = await created.json();

  await signInAsAdmin(page);
  await openModule(page, 'nav-calendar', /\/app\/calendar$/);
  const block = page.locator('.tc-cal-block', { hasText: title });

  await test.step('times are those of the own zone', async () => {
    await expect(page.locator('[data-target="calendar-zone"]')).toHaveText(`Times in ${ZONE}`);
    await expect(block).toBeVisible();
    const clock = `${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}`;
    await expect(block).toContainText(clock);
    await expect(page.locator(`[data-target="calendar-col-${today}"] .tc-cal-block`, { hasText: title })).toHaveCount(1);
  });

  await test.step('dragging it to another day, an hour later, moves it', async () => {
    await block.scrollIntoViewIfNeeded();
    await block.dragTo(page.locator(`[data-target="calendar-col-${target}"]`), {
      sourcePosition: { x: 5, y: 5 },
      targetPosition: { x: 5, y: (hour + 1) * HOUR_PX + (minute * HOUR_PX) / 60 + 5 },
    });
    await expect(page.locator('[data-target="calendar-feedback"]').or(page.getByText('Meeting moved to'))).toContainText(
      'Meeting moved to',
    );
    await expect(page.locator(`[data-target="calendar-col-${target}"] .tc-cal-block`, { hasText: title })).toHaveCount(1);
    const moved = await (await request.get(`${api}/calendar/events/${id}`, { headers: asAdmin })).json();
    // An hour later by the New York clock on the target day (whatever its offset is then).
    const expected = nyInstant(target, hour + 1, minute);
    expect(new Date(moved.starts_at).toISOString()).toBe(expected.toISOString());
    expect(new Date(moved.ends_at).getTime() - new Date(moved.starts_at).getTime()).toBe(3_600_000);
  });

  // Leave the shared admin as the other specs expect it.
  await request.put(`${api}/calendar/settings`, { headers: asAdmin, data: settingsWith(before.time_zone ?? null) });
  errors.assertClean();
});
