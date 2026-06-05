import { NextRequest, NextResponse } from "next/server"
import {
  isAcceptedClientId,
  normalizeRedirectUri,
} from "@/lib/auth-clients"

type AuthServiceResponse = {
  access_token: string
  refresh_token: string
  code?: string
}

export async function POST(request: NextRequest) {
  const payload = await request.json()
  const hasClientRedirectParams =
    payload.client_id !== undefined || payload.redirect_uri !== undefined
  const redirectUri = normalizeRedirectUri(payload.redirect_uri)

  if (hasClientRedirectParams && !isAcceptedClientId(payload.client_id)) {
    return NextResponse.json(
      { error: "Unknown client application" },
      { status: 400 },
    )
  }

  if (hasClientRedirectParams && !redirectUri) {
    return NextResponse.json(
      { error: "Missing or invalid redirect URL" },
      { status: 400 },
    )
  }

  const authServiceUrl = process.env.AUTH_SERVICE_URL ?? "http://localhost:8080"

  let authResponse: Response

  try {
    authResponse = await fetch(`${authServiceUrl}/signin`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        name: payload.name,
        pin: payload.pin,
        client_id: hasClientRedirectParams ? payload.client_id : undefined,
      }),
    })
  } catch {
    return NextResponse.json(
      { error: "Auth service is unavailable" },
      { status: 502 },
    )
  }

  if (!authResponse.ok) {
    const body = await authResponse.json().catch(() => null)

    return NextResponse.json(
      { error: body?.error ?? "Unable to sign in" },
      { status: authResponse.status },
    )
  }

  const auth = (await authResponse.json()) as AuthServiceResponse
  const callbackUrl = redirectUri ? new URL(redirectUri, request.url) : null

  if (callbackUrl && auth.code) {
    callbackUrl.searchParams.set("code", auth.code)
  }

  const response = NextResponse.json({
    ok: true,
    redirect_uri: callbackUrl?.toString() ?? "/welcome",
  })
  const secure = process.env.NODE_ENV === "production"

  response.cookies.set("access_token", auth.access_token, {
    httpOnly: true,
    sameSite: "lax",
    secure,
    path: "/",
    maxAge: 60 * 60 * 24,
  })

  response.cookies.set("refresh_token", auth.refresh_token, {
    httpOnly: true,
    sameSite: "lax",
    secure,
    path: "/",
    maxAge: 60 * 60 * 24,
  })

  return response
}
