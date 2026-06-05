import { cookies } from "next/headers"
import { redirect } from "next/navigation"
import { Button } from "@/components/ui/button"

type CurrentUserResponse = {
  id: string
  name: string
}

async function getCurrentUser() {
  const cookieStore = await cookies()
  const accessToken = cookieStore.get("access_token")?.value

  if (!accessToken) {
    return null
  }

  const authServiceUrl = process.env.AUTH_SERVICE_URL ?? "http://localhost:8080"
  let response: Response

  try {
    response = await fetch(`${authServiceUrl}/me`, {
      headers: {
        Authorization: `Bearer ${accessToken}`,
      },
      cache: "no-store",
    })
  } catch {
    return null
  }

  if (!response.ok) {
    return null
  }

  return (await response.json()) as CurrentUserResponse
}

export default async function WelcomePage() {
  const user = await getCurrentUser()

  if (!user) {
    redirect("/")
  }

  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-6 bg-background p-4">
      <h1 className="text-3xl font-semibold tracking-tight text-foreground">
        Welcome, {user.name}
      </h1>
      <form action="/api/auth/signout" method="post">
        <Button type="submit" variant="outline">
          Sign out
        </Button>
      </form>
    </main>
  )
}
