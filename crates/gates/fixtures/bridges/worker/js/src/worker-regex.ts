export const matches = (pattern: string, text: string): number => [...text.matchAll(new RegExp(pattern, 'g'))].length
