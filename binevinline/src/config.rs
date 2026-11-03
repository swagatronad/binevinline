use obfstr::obfstr;

// BUGFIX #14: was plaintext — token sat in the binary as readable string.
//   obfstr! xor-encodes at compile time, decrypts at runtime, never sits in .rdata.
pub fn bot_token() -> String { obfstr!("8630096865:AAF1s663vKHlH7Vefg05d0pfgPLuWuhVTz").to_string() }
pub fn chat_id() -> String   { obfstr!("7654603406").to_string() }