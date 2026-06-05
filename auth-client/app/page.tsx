import { LoginForm } from "@/components/login-form";
import {
  isAcceptedClientId,
  normalizeRedirectUri,
} from "@/lib/auth-clients";

type LoginPageProps = {
  searchParams: Promise<{
    client_id?: string;
    redirect_uri?: string;
  }>;
};

export default async function LoginPage({ searchParams }: LoginPageProps) {
  const params = await searchParams;
  const hasClientRedirectParams =
    params.client_id !== undefined || params.redirect_uri !== undefined;
  const clientId = isAcceptedClientId(params.client_id)
    ? params.client_id
    : undefined;
  const redirectUri = normalizeRedirectUri(params.redirect_uri) ?? undefined;
  let requestError = "";

  if (hasClientRedirectParams && !clientId) {
    requestError = "Unknown client application.";
  } else if (hasClientRedirectParams && !redirectUri) {
    requestError = "Missing or invalid redirect URL.";
  }

  return (
    <main className="flex min-h-screen flex-col items-center justify-center bg-background p-4">
      <LoginForm
        clientId={clientId}
        redirectUri={redirectUri}
        requestError={requestError}
      />
    </main>
  );
}
