<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Network identifiers

Outside facts behind the [value reference](../reference/values.md). Where the product departs from a recommendation, the
departure is named here and decided in its requirement.

## MAC address and EUI-64

- A MAC address (EUI-48) has 48 bits; an EUI-64 has 64. Both are written on the wire first byte first. Source: IEEE Std 802,
  § Universal addresses and protocol identifiers.
- Bit 0 of the first byte (the first bit sent) is the I/G bit: set marks a group (multicast) address, clear an individual
  (unicast) address. Bit 1 is the U/L bit: set marks a locally administered address, clear a universally administered
  one. Both bits have the same place and meaning in an EUI-64. Source: IEEE Std 802.
- The all-ones address `FF:FF:FF:FF:FF:FF` is the broadcast address; it has both bits set. Source: IEEE Std 802.

## IPv4

- Private ranges: 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16. Source: RFC 1918 § 3.
- Loopback: 127.0.0.0/8. Source: RFC 1122 § 3.2.1.3.
- Multicast: 224.0.0.0/4. Source: RFC 5771.
- Link-local: 169.254.0.0/16. Source: RFC 3927.
- Limited broadcast: 255.255.255.255. Source: RFC 919, RFC 922.
- Dotted decimal with leading zeros is ambiguous: some parsers read `010` as octal 8. Source: RFC 6943 § 3.1.1. The product
  refuses an octet with a leading zero (REQ-VALUES-IPV4-PARSE).

## IPv6

- Loopback `::1`, unspecified `::`, multicast ff00::/8, link-local fe80::/10, IPv4-mapped ::ffff:0:0/96. Source: RFC 4291
  § 2.4, § 2.5.2, § 2.5.3, § 2.5.5.2, § 2.5.6, § 2.7.
- Unique local addresses: fc00::/7. Source: RFC 4193 § 3.1.
- Text input: eight groups of up to four hex digits; one `::` may stand for one or more zero groups; an IPv4 dotted tail is
  allowed. Source: RFC 4291 § 2.2. The product refuses the dotted tail (REQ-VALUES-IPV6-PARSE).
- Text output: no leading zeros (RFC 5952 § 4.1), the longest run of two or more zero groups as `::`, the first on a tie
  (§ 4.2.2, § 4.2.3), lower case (§ 4.3), dotted tail for IPv4-mapped addresses (§ 5). The product writes upper case by
  default and never a dotted tail (REQ-VALUES-HEX-CASE, REQ-VALUES-IPV6-TEXT).
- A zone index (`fe80::1%eth0`) belongs to the text of a scoped address, not to the address. Source: RFC 4007 § 11; its
  form inside an address literal of a URI: RFC 6874.

## UUID

- A UUID has 128 bits, written as 32 hex digits in groups of 8, 4, 4, 4, and 12 with hyphens. Input is case-insensitive;
  output is in lower case. Source: RFC 9562 § 4. The product writes upper case by default, as for its other hex texts, and
  lower case on request (REQ-VALUES-HEX-CASE).
- The binary form is the 16 bytes in network byte order, the order of the text. Source: RFC 9562 § 4. Some platforms store
  their GUID type with the first three groups in little-endian order; that is a storage form, not the UUID's binary form.
