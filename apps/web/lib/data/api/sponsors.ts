import { apiFetch } from "@/lib/api/client";
import { DEMO_IDS } from "@/lib/demo/catalogue";
import type { Package, Sponsor } from "@/lib/demo/types";

// TEMPORARY: real sponsor accounts, labelled by email until profiles exist (step 6B).
export async function getSponsors(): Promise<Sponsor[]> {
  const rows = await apiFetch<{ id: string; email: string }[]>("/sponsors");
  return rows.map((r) => ({
    id: r.id,
    businessName: r.email,
    industry: "",
    city: "",
    verified: false,
  }));
}

// TEMPORARY: packages have no table yet (step 8), so every sponsor offers the same two demo packages.
export async function getSponsorPackages(sponsorId: string): Promise<Package[]> {
  return [
    {
      id: DEMO_IDS.packageCampusCup,
      sponsorId,
      name: "Campus Cup",
      tier: "Gold",
      minAmountPaise: 15000000,
      maxAmountPaise: 25000000,
      currency: "INR",
      deliverables: ["Logo on stage banner", "Stall space", "Two social mentions"],
      status: "published",
    },
    {
      id: DEMO_IDS.packageBuilderTrack,
      sponsorId,
      name: "Builder Track",
      tier: "Title",
      minAmountPaise: 50000000,
      maxAmountPaise: 80000000,
      currency: "INR",
      deliverables: ["Naming rights", "Speaker slot", "Recruitment booth"],
      status: "published",
    },
  ];
}
