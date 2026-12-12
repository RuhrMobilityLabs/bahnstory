import { createHash, randomBytes } from "node:crypto";
import { describe, expect, it } from "vitest";
import { sha256Hex } from "./sha256";
import { searchRange } from "./pow";

const nodeHash = (s: string) => createHash("sha256").update(s, "utf8").digest("hex");

describe("sha256", () => {
  it("matches the FIPS test vector", () => {
    expect(sha256Hex("abc")).toBe("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    expect(sha256Hex("")).toBe("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
  });

  it("matches node:crypto for many lengths (block boundaries) and unicode", () => {
    for (let len = 0; len < 200; len++) {
      const s = randomBytes(len).toString("base64").slice(0, len);
      expect(sha256Hex(s)).toBe(nodeHash(s));
    }
    expect(sha256Hex("Köln → Bonn 🚆")).toBe(nodeHash("Köln → Bonn 🚆"));
  });

  it("matches the backend hashing scheme (salt + decimal number)", () => {
    // backend/src/captcha.rs known_vector: hash_hex("abc.1", 42) == sha256("abc.142")
    expect(sha256Hex("abc.1" + 42)).toBe(nodeHash("abc.142"));
  });
});

describe("proof of work", () => {
  it("finds the secret number", () => {
    const salt = "0123456789abcdef0123456789abcdef.1800000000";
    const challenge = nodeHash(salt + 777);
    expect(searchRange({ salt, challenge, max_number: 1000 }, 0, 1000)).toBe(777);
    expect(searchRange({ salt, challenge, max_number: 1000 }, 0, 500)).toBeNull();
  });
});
