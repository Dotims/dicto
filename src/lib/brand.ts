// The fork's name and links; translations and code keep upstream's "Handy".
export const APP_NAME = "Dicto";
export const REPO_URL = "https://github.com/Dotims/dicto";
export const UPSTREAM_NAME = "Handy";
export const UPSTREAM_URL = "https://github.com/cjpais/Handy";

export const withAppName = (text: string): string =>
  text.replace(/Handy/g, APP_NAME);

export const withAppNameDeep = <T>(value: T): T => {
  if (typeof value === "string") return withAppName(value) as T;
  if (Array.isArray(value)) return value.map(withAppNameDeep) as T;
  if (value && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value).map(([key, inner]) => [
        key,
        withAppNameDeep(inner),
      ]),
    ) as T;
  }
  return value;
};
