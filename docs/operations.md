# Operations

## Moderation

Open `/admin` (not linked anywhere, `noindex`) and sign in with the token from
`BAHNSTORY_ADMIN_TOKEN`. The token is kept in the tab's `sessionStorage` only.

- Tab "Beanstandet": stories with flags (reason, note, date).
- Tab "Ausgeblendet": stories hidden automatically or by you.
- Actions: hide, unhide (also clears the flags; the story is then never hidden
  automatically again) and delete (with confirmation).

The same is possible with the admin API:

```bash
TOKEN=...            # from .env
BASE=https://bahnstory.example.org

# flagged stories with reasons and notes (default filter)
curl -s -H "Authorization: Bearer $TOKEN" "$BASE/api/admin/stories" | jq

# hidden stories (auto-hidden after BAHNSTORY_FLAG_HIDE_THRESHOLD flags, or by you)
curl -s -H "Authorization: Bearer $TOKEN" "$BASE/api/admin/stories?filter=hidden" | jq

curl -X POST   -H "Authorization: Bearer $TOKEN" "$BASE/api/admin/stories/<id>/hide"
curl -X POST   -H "Authorization: Bearer $TOKEN" "$BASE/api/admin/stories/<id>/unhide"   # also clears flags
curl -X DELETE -H "Authorization: Bearer $TOKEN" "$BASE/api/admin/stories/<id>"
```

Suggested routine: check flagged stories daily. Hide first if unsure, decide later.
Deletion requests from authors who lost their edit token (Art. 17 GDPR): verify
plausibility (they know the story's content and date) and delete.

Under the DSA, when you remove or hide content following a notice, you should be able to
explain the reason; keep a short log (date, story id, reason) outside the app.

## Stop database

Place suggestions come from three sources: a built-in list of cities and main stations,
places used in at least two stories, and an optional stop list imported from a GTFS feed
(V8, ADR-015). There is no automatic download: the app never contacts external services
at runtime.

1. Download a GTFS feed, for example:
   - Germany-wide: DELFI e. V. via [opendata-oepnv.de](https://www.opendata-oepnv.de),
     licence CC BY 4.0;
   - or the free feeds from [gtfs.de](https://gtfs.de).
2. Unpack `stops.txt` and import it. It keeps stations (`location_type` 1) and stops
   without a parent station, and replaces the previously imported list. Story places and
   the built-in list are kept.

```bash
# Compose: copy the file into the volume, then run the subcommand in the app image
docker compose cp stops.txt app:/data/stops.txt
docker compose run --rm --no-deps app import-stops /data/stops.txt

# Without Docker
./bahnstory import-stops /path/to/stops.txt
```

Monthly cron example (adjust URL and paths to your feed):

```cron
# m h dom mon dow
30 3 1 * *  cd /srv/bahnstory && curl -fsSL -o /tmp/gtfs.zip "$GTFS_URL" \
  && unzip -o -j /tmp/gtfs.zip stops.txt -d /tmp && docker compose cp /tmp/stops.txt app:/data/stops.txt \
  && docker compose run --rm --no-deps app import-stops /data/stops.txt
```

Name the data source and its licence in your imprint (e.g. "Haltestellendaten: DELFI
e. V., CC BY 4.0").

## PDF report

`/api/report.pdf` (button "PDF-Bericht herunterladen" on `/statistik`) renders a German
report with the selected filters on the server. Notes:

- Rendering takes about 0.2–2 s, depending on the number of stories. At most 2 renders
  run at the same time. The result is cached for 10 minutes per filter and stays valid
  until the next change to the data.
- The report lists at most the newest 600 problem stories (by travel date, with all details
  and the full comment) and 300 positive stories, and says how many there are in total.
  With 600 detailed stories and long comments the PDF can reach about 300 pages.
- Each report states its period and that the data is self-reported. Downloaded PDFs are
  copies: stories deleted later remain in them.

## Raw data export

`/api/export.csv` and `/api/export.json` (buttons "Rohdaten (CSV)" and "Rohdaten (JSON)"
on `/statistik`) return all visible stories matching the selected filters, uncut and
without a cap. They are built per request (no cache) and have their own rate limit.
Format: [api.md](api.md#get-apiexportjson-and-get-apiexportcsv).

## Backups

All state is the SQLite file in the volume `bahnstory-data` (plus `-wal`/`-shm` files while
running). Consistent online backup with SQLite's `VACUUM INTO`:

```bash
docker run --rm -v bahnstory_bahnstory-data:/data:z -v "$PWD":/backup:z alpine:3 \
  sh -c "apk add --no-cache sqlite >/dev/null && sqlite3 /data/bahnstory.db \"VACUUM INTO '/backup/bahnstory-\$(date +%F).db'\""
```

(The volume is mounted writable because SQLite needs the WAL index; the database is only
read. Volume name = `<compose project>_bahnstory-data`, check with `docker volume ls`.)

Or stop the app (`docker compose stop app`), copy the volume contents, start again.
Restore: stop the app, replace `bahnstory.db` (remove stale `-wal`/`-shm`), start.

Keep backups encrypted: they contain the stories and, unless `BAHNSTORY_SECRET` is set, the
server secret.

## Logs

`docker compose logs -f app` – one line per API request: method, path with story ids
replaced by `:id`, status, duration. No IPs, no query strings, no bodies. Traefik logs
only warnings and errors; its access log is disabled on purpose (client IPs).

## Health

- Container health: `bahnstory healthcheck` (calls `/api/health`), see `docker compose ps`.
- Traefik also health-checks `/api/health` every 30 s.

## Troubleshooting

| Symptom | Cause / fix |
|---|---|
| Traefik answers 404 for everything | Dynamic config not loaded: check `docker compose logs traefik` (e.g. SELinux "permission denied" → keep the `:z` mount option) |
| No certificate | DNS not pointing to the server, port 80 blocked, or Let's Encrypt rate limit; see Traefik logs |
| "Spam-Schutz konnte nicht geladen werden" | `/api/challenge` rate-limited or app unreachable; Web Workers blocked by an extension |
| Everyone gets 429 | `BAHNSTORY_TRUST_PROXY` missing behind a proxy (all clients share the proxy IP) |
| Imprint shows "keine Kontaktdaten" | Set `BAHNSTORY_OPERATOR_NAME` / `_EMAIL` and recreate the app container |
