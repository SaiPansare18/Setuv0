// Single entry point for screen data. Source chosen by NEXT_PUBLIC_DATA_SOURCE ("mock" default, or "api").
// Only the request functions have an API version so far; the others stay on mock.
import * as mock from "./mock";
import * as api from "./api/requests";

const useApi = process.env.NEXT_PUBLIC_DATA_SOURCE === "api";

export * from "./mock";
export const getReceivedRequests = useApi ? api.getReceivedRequests : mock.getReceivedRequests;
export const acceptRequest = useApi ? api.acceptRequest : mock.acceptRequest;
export const rejectRequest = useApi ? api.rejectRequest : mock.rejectRequest;
export const requestChanges = useApi ? api.requestChanges : mock.requestChanges;
