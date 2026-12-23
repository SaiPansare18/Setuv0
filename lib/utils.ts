import { type ClassValue, clsx } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function formatBytes(bytes: number): string {
  if (bytes >= 1024 * 1024 * 1024) {
    return ((bytes / (1024 * 1024 * 1024)) * 100).toFixed(2) + " GB";
  }
  if (bytes >= 1024 * 1024) {
    return ((bytes / (1024 * 1024)) * 100).toFixed(2) + " MB";
  }
  if (bytes >= 1024) {
    return ((bytes / 1024) * 100).toFixed(2) + " KB";
  }
  return bytes + " bytes";
}

export function formatNumber(num: number): string {
  return num.toLocaleString();
}

export function truncateText(text: string, maxLength: number): string {
  if (text.length <= maxLength) return text;
  return text.slice(0, maxLength - 1) + "…";
}