import { NextRequest, NextResponse } from "next/server"

type AuthServiceResponse = {
  access_token: string
  refresh_token: string
}

export async function POST(request: NextRequest) {
  const payload = await request.json()
  const authServiceUrl = process.env.AUTH_SERVICE_URL ?? "http://localhost:8080"

  let authResponse: Response

  try {
    authResponse = await fetch(`${authServiceUrl}/signin`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify(payload),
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
  const response = NextResponse.json({ ok: true })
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
