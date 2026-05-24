"use client"

import { useState } from "react"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import Image from "next/image"

export function LoginForm() {
  const [isLoading, setIsLoading] = useState(false)
  const [user, setUser] = useState("nidhi")
  const [pin, setPin] = useState("")

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault()
    setIsLoading(true)
    
    // Simulate API call
    await new Promise((resolve) => setTimeout(resolve, 1000))
    
    setIsLoading(false)
  }

  const isPinValid = pin.length >= 4 && pin.length <= 6

  return (
    <div className="w-full max-w-md space-y-6">
      {/* Dog Guard Section */}
      <div className="flex flex-col items-center space-y-4">
        <div className="relative">
          <div className="size-32 overflow-hidden rounded-full border-4 border-primary/20 shadow-lg">
            <Image
              src="/detective-paws.png"
              alt="Detective Paws checking your identity"
              width={128}
              height={128}
              className="size-full object-cover"
              priority
            />
          </div>
          {/* Paw print badge */}
          <div className="absolute -bottom-1 -right-1 flex size-10 items-center justify-center rounded-full bg-primary text-primary-foreground shadow-md">
            <PawPrintIcon className="size-5" />
          </div>
        </div>
        
        <div className="space-y-1 text-center">
          <h1 className="text-2xl font-semibold tracking-tight text-foreground">
            Hold on there, hooman!
          </h1>
          <p className="text-sm text-muted-foreground">
            Detective Paws needs to verify your credentials
          </p>
        </div>
      </div>

      <form onSubmit={onSubmit} className="space-y-5">
        <div className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="user" className="text-xs font-medium uppercase tracking-wider text-muted-foreground">
              Who goes there?
            </Label>
            <select
              id="user"
              value={user}
              onChange={(e) => setUser(e.target.value)}
              required
              disabled={isLoading}
              className="flex h-12 w-full rounded-md border border-border bg-card px-4 text-foreground ring-offset-background transition-colors focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
            >
              <option value="" disabled>Pick your name...</option>
              <option value="dhan">Dhan</option>
              <option value="nidhi">Nidhi</option>
            </select>
          </div>

          <div className="space-y-2">
            <Label htmlFor="pin" className="text-xs font-medium uppercase tracking-wider text-muted-foreground">
              Secret Sniff Code
            </Label>
            <Input
              id="pin"
              type="password"
              inputMode="numeric"
              pattern="[0-9]*"
              maxLength={6}
              placeholder="Enter 4-6 digit PIN"
              value={pin}
              onChange={(e) => {
                const value = e.target.value.replace(/\D/g, "")
                setPin(value)
              }}
              required
              disabled={isLoading}
              className="h-12 bg-card border-border px-4 text-foreground placeholder:text-muted-foreground/60"
            />
            {pin.length > 0 && !isPinValid && (
              <p className="text-xs text-muted-foreground">
                *examines clues* Need {pin.length < 4 ? `${4 - pin.length} more` : "fewer"} digits...
              </p>
            )}
          </div>
        </div>

        <Button
          type="submit"
          disabled={isLoading || !isPinValid}
          className="h-12 w-full text-sm font-medium uppercase tracking-wider"
        >
          {isLoading ? (
            <span className="flex items-center gap-2">
              <LoaderIcon className="size-4 animate-spin" />
              Investigating...
            </span>
          ) : (
            <span className="flex items-center gap-2">
              <PawPrintIcon className="size-4" />
              Let Me In!
            </span>
          )}
        </Button>

        <p className="text-center text-xs text-muted-foreground">
          Protected by Detective Paws - Top Dog Detective
        </p>
      </form>
    </div>
  )
}

function PawPrintIcon({ className }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      fill="currentColor"
      className={className}
    >
      <ellipse cx="12" cy="17" rx="5" ry="4" />
      <circle cx="6" cy="10" r="2.5" />
      <circle cx="18" cy="10" r="2.5" />
      <circle cx="9" cy="6" r="2" />
      <circle cx="15" cy="6" r="2" />
    </svg>
  )
}

function LoaderIcon({ className }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
    >
      <path d="M21 12a9 9 0 1 1-6.219-8.56" />
    </svg>
  )
}
