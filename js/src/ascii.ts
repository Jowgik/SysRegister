// The ASCII character classes the SDK reads names, numbers and encodings by, each once, compared character by character. Internal: index.ts
// does not export it.

export function isDigit(char: string): boolean {
  return char >= "0" && char <= "9";
}

export function isLower(char: string): boolean {
  return char >= "a" && char <= "z";
}

export function isCapital(char: string): boolean {
  return char >= "A" && char <= "Z";
}

/** A hexadecimal digit of either case. */
export function isHexDigit(char: string): boolean {
  return isDigit(char) || (char >= "a" && char <= "f") || (char >= "A" && char <= "F");
}

/** A character of standard base64 (RFC 4648 section 4), the padding left out. */
export function isBase64Character(char: string): boolean {
  return isDigit(char) || isLower(char) || isCapital(char) || char === "+" || char === "/";
}

/** Whether every character of `text` is one `held` takes; true of an empty text. */
export function everyCharacter(text: string, held: (char: string) => boolean): boolean {
  for (const char of text) {
    if (!held(char)) {
      return false;
    }
  }
  return true;
}
