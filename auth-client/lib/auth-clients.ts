export const ACCEPTED_CLIENT_IDS = ["expenses", "workout"] as const;

export type AcceptedClientId = (typeof ACCEPTED_CLIENT_IDS)[number];

export function isAcceptedClientId(
  clientId: unknown,
): clientId is AcceptedClientId {
  return (
    typeof clientId === "string" &&
    ACCEPTED_CLIENT_IDS.includes(clientId as AcceptedClientId)
  );
}

export function normalizeRedirectUri(redirectUri: unknown) {
  if (typeof redirectUri !== "string") {
    return null;
  }

  const trimmed = redirectUri.trim();

  if (!trimmed) {
    return null;
  }

  if (trimmed.startsWith("/") && !trimmed.startsWith("//")) {
    return trimmed;
  }

  try {
    const url = new URL(trimmed);

    if (url.protocol === "http:" || url.protocol === "https:") {
      return url.toString();
    }
  } catch {
    return null;
  }

  return null;
}
