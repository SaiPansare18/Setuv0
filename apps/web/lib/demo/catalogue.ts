// Shared demo ids. Must match the ids the API expects (UUIDs).
// Used by the mock catalogue and by the API client, so both paths agree.
export const DEMO_IDS = {
  organizerId: "00000000-0000-0000-0000-000000000001",
  eventId: "00000000-0000-0000-0000-000000000010",
  sponsorBrewLane: "00000000-0000-0000-0000-000000000030",
  sponsorKodestack: "00000000-0000-0000-0000-000000000031",
  packageCampusCup: "00000000-0000-0000-0000-000000000020",
  packageBuilderTrack: "00000000-0000-0000-0000-000000000021",
} as const;
