# Mutation score (AFE decoding)

Measured locally on 2026-12-13 UTC at [9a2037f5e704ee3bb2aa71ee7dcb70072cd04692](https://github.com/ryanduguid/Ozzit/commit/9a2037f5e704ee3bb2aa71ee7dcb70072cd04692) · [tools/ozzit/src/afe.rs](https://github.com/ryanduguid/Ozzit/blob/9a2037f5e704ee3bb2aa71ee7dcb70072cd04692/tools/ozzit/src/afe.rs).

**44.3%** from 95 caught, 110 missed and 9 timed out. Excluded for compilation errors in the mutated source · 7.

Selected tests passed in both the clean run and the baseline · 4.

| Mutation | Outcome |
| --- | --- |
| `src/afe.rs:26:5: replace find_blob -> Result<&[u8]> with Ok(Vec::leak(Vec::new()))` | CaughtMutant |
| `src/afe.rs:26:5: replace find_blob -> Result<&[u8]> with Ok(Vec::leak(vec![0]))` | CaughtMutant |
| `src/afe.rs:26:5: replace find_blob -> Result<&[u8]> with Ok(Vec::leak(vec![1]))` | CaughtMutant |
| `src/afe.rs:26:64: replace \|\| with && in find_blob` | MissedMutant |
| `src/afe.rs:26:51: replace \|\| with && in find_blob` | CaughtMutant |
| `src/afe.rs:26:56: replace == with != in find_blob` | CaughtMutant |
| `src/afe.rs:26:69: replace == with != in find_blob` | CaughtMutant |
| `src/afe.rs:28:13: replace < with == in find_blob` | CaughtMutant |
| `src/afe.rs:28:13: replace < with > in find_blob` | CaughtMutant |
| `src/afe.rs:28:13: replace < with <= in find_blob` | Timeout |
| `src/afe.rs:29:29: replace && with \|\| in find_blob` | CaughtMutant |
| `src/afe.rs:29:17: replace < with == in find_blob` | Timeout |
| `src/afe.rs:29:17: replace < with > in find_blob` | Timeout |
| `src/afe.rs:29:17: replace < with <= in find_blob` | CaughtMutant |
| `src/afe.rs:29:32: delete ! in find_blob` | Timeout |
| `src/afe.rs:30:15: replace += with -= in find_blob` | CaughtMutant |
| `src/afe.rs:30:15: replace += with *= in find_blob` | Timeout |
| `src/afe.rs:33:29: replace && with \|\| in find_blob` | CaughtMutant |
| `src/afe.rs:33:17: replace < with == in find_blob` | Timeout |
| `src/afe.rs:33:17: replace < with > in find_blob` | Timeout |
| `src/afe.rs:33:17: replace < with <= in find_blob` | CaughtMutant |
| `src/afe.rs:34:15: replace += with -= in find_blob` | CaughtMutant |
| `src/afe.rs:34:15: replace += with *= in find_blob` | Timeout |
| `src/afe.rs:36:22: replace >= with < in find_blob` | CaughtMutant |
| `src/afe.rs:36:14: replace - with + in find_blob` | MissedMutant |
| `src/afe.rs:36:14: replace - with / in find_blob` | CaughtMutant |
| `src/afe.rs:38:31: replace == with != in find_blob` | CaughtMutant |
| `src/afe.rs:39:23: replace += with -= in find_blob` | MissedMutant |
| `src/afe.rs:39:23: replace += with *= in find_blob` | MissedMutant |
| `src/afe.rs:43:59: replace > with == in find_blob` | CaughtMutant |
| `src/afe.rs:43:59: replace > with < in find_blob` | CaughtMutant |
| `src/afe.rs:43:59: replace > with >= in find_blob` | MissedMutant |
| `src/afe.rs:52:5: replace base64_decode -> Result<Vec<u8>> with Ok(vec![])` | CaughtMutant |
| `src/afe.rs:52:5: replace base64_decode -> Result<Vec<u8>> with Ok(vec![0])` | CaughtMutant |
| `src/afe.rs:52:5: replace base64_decode -> Result<Vec<u8>> with Ok(vec![1])` | CaughtMutant |
| `src/afe.rs:54:27: replace != with == in base64_decode` | CaughtMutant |
| `src/afe.rs:55:26: replace + with - in base64_decode` | CaughtMutant |
| `src/afe.rs:55:26: replace + with * in base64_decode` | CaughtMutant |
| `src/afe.rs:56:17: replace == with != in base64_decode` | CaughtMutant |
| `src/afe.rs:56:13: replace % with / in base64_decode` | CaughtMutant |
| `src/afe.rs:56:13: replace % with + in base64_decode` | MissedMutant |
| `src/afe.rs:61:33: replace - with + in base64_decode` | MissedMutant |
| `src/afe.rs:61:33: replace - with / in base64_decode` | CaughtMutant |
| `src/afe.rs:62:22: replace && with \|\| in base64_decode` | CaughtMutant |
| `src/afe.rs:62:17: replace != with == in base64_decode` | CaughtMutant |
| `src/afe.rs:62:13: replace % with / in base64_decode` | CaughtMutant |
| `src/afe.rs:62:13: replace % with + in base64_decode` | CaughtMutant |
| `src/afe.rs:62:33: replace < with == in base64_decode` | CaughtMutant |
| `src/afe.rs:62:33: replace < with > in base64_decode` | MissedMutant |
| `src/afe.rs:62:33: replace < with <= in base64_decode` | CaughtMutant |
| `src/afe.rs:62:37: replace - with + in base64_decode` | CaughtMutant |
| `src/afe.rs:62:37: replace - with / in base64_decode` | MissedMutant |
| `src/afe.rs:62:44: replace % with / in base64_decode` | CaughtMutant |
| `src/afe.rs:62:44: replace % with + in base64_decode` | CaughtMutant |
| `src/afe.rs:79:5: replace utf16le -> Result<String> with Ok(String::new())` | CaughtMutant |
| `src/afe.rs:79:5: replace utf16le -> Result<String> with Ok("xyzzy".into())` | CaughtMutant |
| `src/afe.rs:80:31: replace == with != in utf16le` | MissedMutant |
| `src/afe.rs:80:40: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:80:40: replace + with * in utf16le` | MissedMutant |
| `src/afe.rs:89:13: replace < with == in utf16le` | CaughtMutant |
| `src/afe.rs:89:13: replace < with > in utf16le` | CaughtMutant |
| `src/afe.rs:89:13: replace < with <= in utf16le` | CaughtMutant |
| `src/afe.rs:90:18: replace == with != in utf16le` | CaughtMutant |
| `src/afe.rs:90:14: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:90:14: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:91:35: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:91:35: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:93:59: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:93:59: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:95:22: replace >= with < in utf16le` | CaughtMutant |
| `src/afe.rs:95:18: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:95:18: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:98:54: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:98:54: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:98:68: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:98:68: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:99:16: delete ! in utf16le` | CaughtMutant |
| `src/afe.rs:100:39: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:100:39: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:102:92: replace - with + in utf16le` | CaughtMutant |
| `src/afe.rs:102:92: replace - with / in utf16le` | CaughtMutant |
| `src/afe.rs:102:72: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:102:72: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:102:34: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:102:34: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:102:65: replace << with >> in utf16le` | CaughtMutant |
| `src/afe.rs:102:55: replace - with + in utf16le` | CaughtMutant |
| `src/afe.rs:102:55: replace - with / in utf16le` | CaughtMutant |
| `src/afe.rs:104:15: replace += with -= in utf16le` | CaughtMutant |
| `src/afe.rs:104:15: replace += with *= in utf16le` | Timeout |
| `src/afe.rs:106:35: replace + with - in utf16le` | CaughtMutant |
| `src/afe.rs:106:35: replace + with * in utf16le` | CaughtMutant |
| `src/afe.rs:109:15: replace += with -= in utf16le` | MissedMutant |
| `src/afe.rs:109:15: replace += with *= in utf16le` | MissedMutant |
| `src/afe.rs:116:5: replace decode -> Result<Json> with Ok(Default::default())` | Unviable |
| `src/afe.rs:120:5: replace base64_decode_strict -> Result<Vec<u8>> with Ok(vec![])` | CaughtMutant |
| `src/afe.rs:120:5: replace base64_decode_strict -> Result<Vec<u8>> with Ok(vec![0])` | CaughtMutant |
| `src/afe.rs:120:5: replace base64_decode_strict -> Result<Vec<u8>> with Ok(vec![1])` | CaughtMutant |
| `src/afe.rs:120:24: replace == with != in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:125:26: replace == with != in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:129:59: replace && with \|\| in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:129:45: replace && with \|\| in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:129:18: delete ! in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:129:51: replace != with == in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:129:65: replace != with == in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:133:17: replace == with != in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:133:13: replace % with / in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:133:13: replace % with + in base64_decode_strict` | MissedMutant |
| `src/afe.rs:138:61: replace == with != in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:139:35: replace % with / in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:139:35: replace % with + in base64_decode_strict` | MissedMutant |
| `src/afe.rs:139:23: replace - with + in base64_decode_strict` | MissedMutant |
| `src/afe.rs:139:23: replace - with / in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:139:30: replace % with / in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:139:30: replace % with + in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:140:16: replace > with == in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:140:16: replace > with < in base64_decode_strict` | MissedMutant |
| `src/afe.rs:140:16: replace > with >= in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:146:9: replace && with \|\| in base64_decode_strict` | Unviable |
| `src/afe.rs:145:9: replace && with \|\| in base64_decode_strict` | Unviable |
| `src/afe.rs:144:9: replace && with \|\| in base64_decode_strict` | Unviable |
| `src/afe.rs:143:42: replace + with - in base64_decode_strict` | MissedMutant |
| `src/afe.rs:143:42: replace + with * in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:144:12: delete ! in base64_decode_strict` | MissedMutant |
| `src/afe.rs:145:18: replace != with == in base64_decode_strict` | MissedMutant |
| `src/afe.rs:146:18: replace != with == in base64_decode_strict` | MissedMutant |
| `src/afe.rs:150:23: replace != with == in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:150:13: replace + with - in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:150:13: replace + with * in base64_decode_strict` | CaughtMutant |
| `src/afe.rs:151:31: replace < with == in base64_decode_strict` | MissedMutant |
| `src/afe.rs:151:31: replace < with > in base64_decode_strict` | MissedMutant |
| `src/afe.rs:151:31: replace < with <= in base64_decode_strict` | MissedMutant |
| `src/afe.rs:161:5: replace decode_strict_blob -> Result<Json> with Ok(Default::default())` | Unviable |
| `src/afe.rs:165:5: replace decode_store -> Result<Json> with Ok(Default::default())` | Unviable |
| `src/afe.rs:171:8: delete ! in decode_store` | MissedMutant |
| `src/afe.rs:181:12: delete ! in decode_store` | MissedMutant |
| `src/afe.rs:187:13: replace \|\| with && in decode_store` | MissedMutant |
| `src/afe.rs:194:8: delete ! in decode_store` | MissedMutant |
| `src/afe.rs:202:5: replace duplicates with ()` | MissedMutant |
| `src/afe.rs:204:43: replace += with -= in duplicates` | MissedMutant |
| `src/afe.rs:204:43: replace += with *= in duplicates` | MissedMutant |
| `src/afe.rs:207:18: replace > with == in duplicates` | MissedMutant |
| `src/afe.rs:207:18: replace > with < in duplicates` | MissedMutant |
| `src/afe.rs:207:18: replace > with >= in duplicates` | MissedMutant |
| `src/afe.rs:219:5: replace compare_module with ()` | MissedMutant |
| `src/afe.rs:227:38: replace match guard e.kind() == std::io::ErrorKind::NotFound with true in compare_module` | MissedMutant |
| `src/afe.rs:227:38: replace match guard e.kind() == std::io::ErrorKind::NotFound with false in compare_module` | MissedMutant |
| `src/afe.rs:227:47: replace == with != in compare_module` | MissedMutant |
| `src/afe.rs:243:16: replace != with == in compare_module` | MissedMutant |
| `src/afe.rs:245:68: replace + with - in compare_module` | MissedMutant |
| `src/afe.rs:245:68: replace + with * in compare_module` | MissedMutant |
| `src/afe.rs:246:71: replace + with - in compare_module` | MissedMutant |
| `src/afe.rs:246:71: replace + with * in compare_module` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![], vec![])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![], vec![""])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![], vec!["xyzzy"])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("", "")], vec![])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("", "")], vec![""])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("", "")], vec!["xyzzy"])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("", "xyzzy")], vec![])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("", "xyzzy")], vec![""])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("", "xyzzy")], vec!["xyzzy"])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("xyzzy", "")], vec![])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("xyzzy", "")], vec![""])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("xyzzy", "")], vec!["xyzzy"])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("xyzzy", "xyzzy")], vec![])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("xyzzy", "xyzzy")], vec![""])` | MissedMutant |
| `src/afe.rs:257:5: replace store_entries -> (Vec<(&str, &str)>, Vec<&str>) with (vec![("xyzzy", "xyzzy")], vec!["xyzzy"])` | MissedMutant |
| `src/afe.rs:284:5: replace check -> Vec<String> with vec![]` | MissedMutant |
| `src/afe.rs:284:5: replace check -> Vec<String> with vec![String::new()]` | MissedMutant |
| `src/afe.rs:284:5: replace check -> Vec<String> with vec!["xyzzy".into()]` | MissedMutant |
| `src/afe.rs:293:15: replace != with == in check` | MissedMutant |
| `src/afe.rs:328:5: replace verify -> Output with Default::default()` | MissedMutant |
| `src/afe.rs:328:19: replace > with == in verify` | MissedMutant |
| `src/afe.rs:328:19: replace > with < in verify` | MissedMutant |
| `src/afe.rs:328:19: replace > with >= in verify` | MissedMutant |
| `src/afe.rs:350:5: replace index_order -> Vec<String> with vec![]` | MissedMutant |
| `src/afe.rs:350:5: replace index_order -> Vec<String> with vec![String::new()]` | MissedMutant |
| `src/afe.rs:350:5: replace index_order -> Vec<String> with vec!["xyzzy".into()]` | MissedMutant |
| `src/afe.rs:357:21: delete ! in index_order` | MissedMutant |
| `src/afe.rs:364:47: replace == with != in index_order` | MissedMutant |
| `src/afe.rs:365:39: replace + with - in index_order` | MissedMutant |
| `src/afe.rs:365:39: replace + with * in index_order` | MissedMutant |
| `src/afe.rs:372:5: replace replace_bytes -> Vec<u8> with vec![]` | MissedMutant |
| `src/afe.rs:372:5: replace replace_bytes -> Vec<u8> with vec![0]` | MissedMutant |
| `src/afe.rs:372:5: replace replace_bytes -> Vec<u8> with vec![1]` | MissedMutant |
| `src/afe.rs:374:76: replace == with != in replace_bytes` | MissedMutant |
| `src/afe.rs:377:35: replace + with - in replace_bytes` | MissedMutant |
| `src/afe.rs:377:35: replace + with * in replace_bytes` | MissedMutant |
| `src/afe.rs:385:5: replace member -> Option<&'a Json> with None` | MissedMutant |
| `src/afe.rs:385:5: replace member -> Option<&'a Json> with Some(Box::leak(Box::new(Default::default())))` | Unviable |
| `src/afe.rs:385:34: replace == with != in member` | MissedMutant |
| `src/afe.rs:389:5: replace set_member with ()` | MissedMutant |
| `src/afe.rs:389:63: replace == with != in set_member` | MissedMutant |
| `src/afe.rs:397:5: replace hashable_key -> Result<(&'static str, String)> with Ok(("", String::new()))` | MissedMutant |
| `src/afe.rs:397:5: replace hashable_key -> Result<(&'static str, String)> with Ok(("", "xyzzy".into()))` | MissedMutant |
| `src/afe.rs:397:5: replace hashable_key -> Result<(&'static str, String)> with Ok(("xyzzy", String::new()))` | MissedMutant |
| `src/afe.rs:397:5: replace hashable_key -> Result<(&'static str, String)> with Ok(("xyzzy", "xyzzy".into()))` | MissedMutant |
| `src/afe.rs:401:27: replace match guard f.is_finite() && f.fract() == 0.0 with true in hashable_key` | MissedMutant |
| `src/afe.rs:401:27: replace match guard f.is_finite() && f.fract() == 0.0 with false in hashable_key` | MissedMutant |
| `src/afe.rs:401:41: replace && with \|\| in hashable_key` | MissedMutant |
| `src/afe.rs:401:54: replace == with != in hashable_key` | MissedMutant |
| `src/afe.rs:412:5: replace sync -> Result<Vec<String>> with Ok(vec![])` | MissedMutant |
| `src/afe.rs:412:5: replace sync -> Result<Vec<String>> with Ok(vec![String::new()])` | MissedMutant |
| `src/afe.rs:412:5: replace sync -> Result<Vec<String>> with Ok(vec!["xyzzy".into()])` | MissedMutant |
| `src/afe.rs:422:73: replace == with != in sync` | MissedMutant |
| `src/afe.rs:432:42: replace && with \|\| in sync` | MissedMutant |
| `src/afe.rs:432:31: replace == with != in sync` | MissedMutant |
| `src/afe.rs:442:5: replace sync_modules -> Result<()> with Ok(())` | MissedMutant |
| `src/afe.rs:443:12: delete ! in sync_modules` | MissedMutant |
| `src/afe.rs:459:20: replace match guard member(pairs, "path").and_then(Json::as_str) == Some(path.as_str()) with true in sync_modules` | MissedMutant |
| `src/afe.rs:459:20: replace match guard member(pairs, "path").and_then(Json::as_str) == Some(path.as_str()) with false in sync_modules` | MissedMutant |
| `src/afe.rs:459:65: replace == with != in sync_modules` | MissedMutant |
| `src/afe.rs:466:61: replace != with == in sync_modules` | MissedMutant |
| `src/afe.rs:487:5: replace sync_project_names -> Result<()> with Ok(())` | MissedMutant |
| `src/afe.rs:506:15: replace != with == in sync_project_names` | MissedMutant |
| `src/afe.rs:523:5: replace sync_command -> Output with Default::default()` | MissedMutant |
| `src/afe.rs:523:19: replace > with == in sync_command` | MissedMutant |
| `src/afe.rs:523:19: replace > with < in sync_command` | MissedMutant |
| `src/afe.rs:523:19: replace > with >= in sync_command` | MissedMutant |
| `src/afe.rs:528:8: delete ! in sync_command` | MissedMutant |

Rust mutation score v1 uses 100 × caught / (caught + missed + timed out), rounded down to one decimal place. No viable mutants gives N/A. Only the named production file is in scope. No extra exclusions.

## Reproduce the measurement

Use a disposable checkout of the measured commit on Linux x86-64 with Rust 1.100.1 and cargo-mutants 27.1.0. The run used default features and offline dependencies. The command temporarily changes the selected source file.

~~~sh
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_TERM_COLOR=never RUST_TEST_THREADS=1
cd tools/ozzit
cargo test --locked -p ozzit-tools --test=afe_contracts decod
cargo mutants --no-config --no-shuffle --package ozzit-tools --file src/afe.rs --cargo-arg=--locked --cargo-arg=--test=afe_contracts --cargo-test-arg=decod --in-place --timeout 90
~~~

## Updates

This is the last verified result for the scope above. To refresh it, run the manual mutation workflow on the default branch, check the evidence and submit the report and badge together for review. A failed run leaves the last verified result in place.
