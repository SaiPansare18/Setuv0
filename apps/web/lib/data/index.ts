// Single entry point for screen data. NEXT_PUBLIC_DATA_SOURCE: "mock" (default) or "api".
import * as mock from "./mock";
import * as apiRequests from "./api/requests";
import * as apiSponsors from "./api/sponsors";

const useApi = process.env.NEXT_PUBLIC_DATA_SOURCE === "api";

export * from "./mock";
// Auth only exists on the API path. The login page tells the user when the mock is active.
export * from "./api/auth";

export const getSponsors = useApi ? apiSponsors.getSponsors : mock.getSponsors;
export const getSponsorPackages = useApi ? apiSponsors.getSponsorPackages : mock.getSponsorPackages;
export const createRequest = useApi ? apiRequests.createRequest : mock.createRequest;
export const getReceivedRequests = useApi ? apiRequests.getReceivedRequests : mock.getReceivedRequests;
export const acceptRequest = useApi ? apiRequests.acceptRequest : mock.acceptRequest;
export const rejectRequest = useApi ? apiRequests.rejectRequest : mock.rejectRequest;
export const requestChanges = useApi ? apiRequests.requestChanges : mock.requestChanges;
