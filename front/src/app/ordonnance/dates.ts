const FUSEAU = 'Europe/Paris';

/** "2026-12-08" -> "08/12/2026" (date sans heure : pas de conversion de fuseau). */
export function dateFr(iso: string): string {
  const [annee, mois, jour] = iso.slice(0, 10).split('-');
  return `${jour}/${mois}/${annee}`;
}

/** "2026-12-09T10:42:00+01:00" -> "09/12/2026 à 10 h 42" (heure de Paris). */
export function dateHeureFr(iso: string): string {
  const d = new Date(iso);
  const parties = Object.fromEntries(
    new Intl.DateTimeFormat('fr-FR', {
      timeZone: FUSEAU,
      day: '2-digit',
      month: '2-digit',
      year: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    })
      .formatToParts(d)
      .map((p) => [p.type, p.value]),
  );
  return `${parties['day']}/${parties['month']}/${parties['year']} à ${parties['hour']} h ${parties['minute']}`;
}

/** Date du jour à Paris, au format AAAA-MM-JJ (comparable aux dates du contrat). */
export function aujourdhuiIso(maintenant: Date = new Date()): string {
  return new Intl.DateTimeFormat('en-CA', { timeZone: FUSEAU }).format(maintenant);
}
