// A JSON reader that keeps every whole number exact: a definitions file writes limits as 64-bit whole numbers (an amount's most may be
// 9223372036854775807), which `JSON.parse` would round to a double. Every number here is read as a `bigint`; a number with a fraction or an
// exponent is no number the file takes and is refused, naming where. The front is the judge of the file's shape and of its limits; this
// reader only turns the text into values the SDK can read exactly.

export type Exact = null | boolean | bigint | string | readonly Exact[] | { readonly [name: string]: Exact };

/** An answer's JSON as `parseHeld` reads it: a whole number a JavaScript number holds exactly is a `number`, one beyond 2^53 a `bigint`. */
export type Held = null | boolean | number | bigint | string | readonly Held[] | { readonly [name: string]: Held };

/** The text is not JSON the definitions file is written in, with the offset it was found at. */
export class ExactJsonUnreadable extends Error {
  constructor(readonly at: number, readonly why: string) {
    super(`the text is not readable as the definitions file's JSON at character ${at}: ${why}`);
    this.name = "ExactJsonUnreadable";
  }
}

const SPACE = " \t\n\r";
const DIGITS = "0123456789";
const FRACTION = "0123456789+-.eE";

/** A value whose numbers are each an `N`. */
type Value<N> = null | boolean | N | string | readonly Value<N>[] | { readonly [name: string]: Value<N> };

/** What a reader makes of a number's text: a whole one, and one with a fraction or an exponent, or null when it takes none. */
interface Numbers<N> {
  readonly whole: (digits: string) => N;
  readonly fraction: ((text: string) => N) | null;
}

/** The definitions file's numbers: every one whole and a `bigint`. */
const EXACT: Numbers<bigint> = { whole: (digits) => BigInt(digits), fraction: null };

/** An answer's numbers: none is rounded to another whole number. */
const HELD: Numbers<number | bigint> = {
  whole: (digits) => (Number.isSafeInteger(Number(digits)) ? Number(digits) : BigInt(digits)),
  fraction: (text) => Number(text),
};

class Reader<N> {
  #at = 0;

  constructor(readonly text: string, readonly numbers: Numbers<N>) {}

  #fail(why: string): never {
    throw new ExactJsonUnreadable(this.#at, why);
  }

  #skip(): void {
    while (this.#at < this.text.length && SPACE.includes(this.text.charAt(this.#at))) {
      this.#at += 1;
    }
  }

  /** The whole text as one value, nothing after it. */
  whole(): Value<N> {
    const value = this.#value();
    this.#skip();
    if (this.#at < this.text.length) {
      this.#fail("more text after the value");
    }
    return value;
  }

  #word(word: string): void {
    if (this.text.startsWith(word, this.#at)) {
      this.#at += word.length;
    } else {
      this.#fail(`expected ${word}`);
    }
  }

  #value(): Value<N> {
    this.#skip();
    const first = this.text.charAt(this.#at);
    if (first === "{") {
      return this.#object();
    }
    if (first === "[") {
      return this.#list();
    }
    if (first === '"') {
      return this.#string();
    }
    if (first === "t") {
      this.#word("true");
      return true;
    }
    if (first === "f") {
      this.#word("false");
      return false;
    }
    if (first === "n") {
      this.#word("null");
      return null;
    }
    if (first === "-" || (first !== "" && DIGITS.includes(first))) {
      return this.#number();
    }
    return this.#fail("expected a value");
  }

  #number(): N {
    const start = this.#at;
    if (this.text.charAt(this.#at) === "-") {
      this.#at += 1;
    }
    const digits = this.#at;
    while (this.#at < this.text.length && DIGITS.includes(this.text.charAt(this.#at))) {
      this.#at += 1;
    }
    if (this.#at === digits) {
      this.#fail("a number holds digits");
    }
    if (this.text.charAt(digits) === "0" && this.#at - digits > 1) {
      this.#fail("a number has no leading zero");
    }
    const next = this.text.charAt(this.#at);
    if (next === "." || next === "e" || next === "E") {
      if (this.numbers.fraction === null) {
        this.#fail("a number is a whole number: no fraction and no exponent");
      }
      while (this.#at < this.text.length && FRACTION.includes(this.text.charAt(this.#at))) {
        this.#at += 1;
      }
      const written = this.text.slice(start, this.#at);
      const last = written.charAt(written.length - 1);
      const read = Number(written);
      if (!Number.isFinite(read) || !DIGITS.includes(last) || written.includes(".e") || written.includes(".E")) {
        this.#at = start;
        this.#fail("a number is malformed");
      }
      return this.numbers.fraction(written);
    }
    return this.numbers.whole(this.text.slice(start, this.#at));
  }

  #string(): string {
    const start = this.#at;
    this.#at += 1;
    while (this.#at < this.text.length) {
      const char = this.text.charAt(this.#at);
      if (char === "\\") {
        this.#at += 2;
      } else if (char === '"') {
        this.#at += 1;
        try {
          const parsed: Exact = JSON.parse(this.text.slice(start, this.#at));
          if (typeof parsed !== "string") {
            this.#fail("not a text");
          }
          return parsed;
        } catch (failure) {
          if (failure instanceof ExactJsonUnreadable) {
            throw failure;
          }
          this.#at = start;
          return this.#fail("a text is malformed");
        }
      } else {
        this.#at += 1;
      }
    }
    this.#at = start;
    return this.#fail("a text is not closed");
  }

  #list(): Value<N>[] {
    this.#at += 1;
    const items: Value<N>[] = [];
    this.#skip();
    if (this.text.charAt(this.#at) === "]") {
      this.#at += 1;
      return items;
    }
    for (;;) {
      items.push(this.#value());
      this.#skip();
      const char = this.text.charAt(this.#at);
      this.#at += 1;
      if (char === "]") {
        return items;
      }
      if (char !== ",") {
        this.#at -= 1;
        this.#fail("expected , or ]");
      }
    }
  }

  #object(): { [name: string]: Value<N> } {
    this.#at += 1;
    const members: { [name: string]: Value<N> } = {};
    this.#skip();
    if (this.text.charAt(this.#at) === "}") {
      this.#at += 1;
      return members;
    }
    for (;;) {
      this.#skip();
      if (this.text.charAt(this.#at) !== '"') {
        this.#fail("expected a name");
      }
      const name = this.#string();
      this.#skip();
      if (this.text.charAt(this.#at) !== ":") {
        this.#fail("expected :");
      }
      this.#at += 1;
      if (Object.hasOwn(members, name)) {
        this.#fail(`the name ${JSON.stringify(name)} is written twice`);
      }
      members[name] = this.#value();
      this.#skip();
      const char = this.text.charAt(this.#at);
      this.#at += 1;
      if (char === "}") {
        return members;
      }
      if (char !== ",") {
        this.#at -= 1;
        this.#fail("expected , or }");
      }
    }
  }
}

/** The value `text` holds, every whole number a `bigint`. */
export function parseExact(text: string): Exact {
  return new Reader(text, EXACT).whole();
}

/** The value an answer's `text` holds, no whole number rounded: one beyond 2^53 is a `bigint`. */
export function parseHeld(text: string): Held {
  return new Reader(text, HELD).whole();
}
