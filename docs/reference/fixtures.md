<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Fixtures

Inputs that two or more test cards use. A card names the fixture; it never repeats or changes its bytes.

## Values

| Name | Bytes or build rule | Holds | Source |
|------|---------------------|-------|--------|
| `mac-a` | 00 1A 2B 3C 4D 5E | A universal individual MAC address; text `00:1A:2B:3C:4D:5E` | Crate README |
| `eui-a` | 00 11 22 33 44 55 66 77 | An EUI-64; text `00:11:22:33:44:55:66:77` | Crate README |
| `ipv4-a` | C0 A8 01 0A | A private IPv4 address; text `192.168.1.10` | Crate README |
| `ipv6-doc` | 20 01 0D B8, then 11 zero bytes, then 01 | The documentation address; text `2001:DB8::1` | RFC 3849 prefix |
| `ipv6-mapped` | 10 zero bytes, FF FF, C0 00 02 01 | An IPv4-mapped address of 192.0.2.1; text `::FFFF:C000:201` | RFC 4291 § 2.5.5.2, RFC 5737 |
| `uuid-a` | 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F 10 | A UUID whose bytes count up; text `01020304-0506-0708-090A-0B0C0D0E0F10` | Crate README |
| `time-a` | 1,700,000,000 seconds = 1,700,000,000,000,000,000 ns | Text `2023-11-14T22:13:20.000000000Z`; bytes 17 97 9C FE 36 2A 00 00 | Crate README |
| `time-min` | −9,223,372,036,854,775,808 ns | The smallest timestamp | Signed 64-bit range |
| `time-max` | 9,223,372,036,854,775,807 ns | The largest timestamp | Signed 64-bit range |
| `limit-entry-size` | The [example declaration](limit-values.md#example-declaration) `archive.maxEntrySize` | A byte limit, 128 MiB in 1 KiB – 1 TiB, off allowed | Limits reference |
| `limit-frames` | Unit `frames`, example `10 kframes`, words `frames` 1, `kframes` 1,000, `Mframes` 1,000,000; limit `capture.maxFrames`, default 50,000,000, range 1,000 – 10,000,000,000, off not allowed | A composed count unit and a limit without off | Limits reference |
| `random-text` | 100,000 strings of 0 to 64 characters, drawn from ASCII 0x00–0x7F and from `0-9a-fA-F:.-TZ`, seed 1 | Untrusted text with many near misses | — |
