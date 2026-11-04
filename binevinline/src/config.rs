use obfstr::obfstr;

// bot token + chat_id from BotFather. obfstr! xor-encodes at compile time,
// decrypts at runtime, never sits in .rdata as plaintext.
pub fn bot_token() -> String { obfstr!("8630096865:AAF1s663vKHlH7Vefg05d0pfgPLuWuhVTz").to_string() }
pub fn chat_id() -> String   { obfstr!("7654603406").to_string() }
