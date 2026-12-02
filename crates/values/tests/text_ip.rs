// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of the address texts: an IPv4 address in dotted decimal, an IPv6 address in compressed groups, the exact
//! text length asked before formatting, a caller buffer exactly as long as the text, and one IPv6 value formatted by
//! eight threads at once.
//!
//! Every text is read twice where the card allows it: written into a caller buffer by `format_into` and formatted by
//! `{}`. The fixture bytes come from `docs/reference/fixtures.md` § Values through [`common::fixtures`].
//!
//! Host effect: Contained — in-process formatting only; the thread test starts eight threads of its own and joins them.

pub mod common;

use common::fixtures::{IPV4_A, IPV6_DOC, IPV6_MAPPED};
use common::format_owned;
use network_inspector_values::{HexCase, Ipv4Address, Ipv6Address};

// region: Helpers

/// Builds the IPv6 address of eight 16-bit groups, the first group the most significant, as the rows of
/// `docs/reference/values.md` § IPv6 text write them.
fn from_groups(groups: [u16; 8]) -> Ipv6Address {
    let value = groups
        .into_iter()
        .fold(0_u128, |value, group| (value << 16) | u128::from(group));
    Ipv6Address::from_u128(value)
}

/// Returns the IPv4 text written by `format_into` into a buffer of the maximum length, and the text of `{}`.
fn ipv4_texts(address: Ipv4Address) -> (Result<String, (usize, usize)>, String) {
    let (written, _) = format_owned::<{ Ipv4Address::MAX_TEXT_LEN }>(|buffer| address.format_into(buffer));
    (written, format!("{address}"))
}

/// Returns the IPv6 text in upper case written by `format_into` into a buffer of the maximum length, and the text of
/// `{}`.
fn ipv6_texts(address: Ipv6Address) -> (Result<String, (usize, usize)>, String) {
    let (written, _) =
        format_owned::<{ Ipv6Address::MAX_TEXT_LEN }>(|buffer| address.format_into(buffer, HexCase::default()));
    (written, format!("{address}"))
}

// endregion: Helpers

// region: IPv4

/// `ipv4-a` and the address 0A 00 00 01 are written in dotted decimal, the first byte first, without leading zeros.
// card: TEST-VALUES-IPV4-TEXT
#[test]
fn ipv4_text_fixture_and_ten_net_are_dotted_decimal() {
    let fixture = Ipv4Address::from_array(IPV4_A);
    let ten_net = Ipv4Address::from_array([0x0A, 0x00, 0x00, 0x01]);

    let texts = (ipv4_texts(fixture), ipv4_texts(ten_net));

    assert_eq!(
        texts.0,
        (Ok(String::from("192.168.1.10")), String::from("192.168.1.10"))
    );
    assert_eq!(texts.1, (Ok(String::from("10.0.0.1")), String::from("10.0.0.1")));
}

/// The addresses 0.0.0.0, 9.10.99.100, and 255.255.255.255 from their bytes: exactly these texts, of 7, 11, and 15
/// characters, so each octet has one digit up to 9, two from 10 to 99, and three from 100.
// card: TEST-VALUES-IPV4-TEXT-DIGITS
#[test]
fn ipv4_text_digit_counts_change_at_10_and_100() {
    let addresses = [[0, 0, 0, 0], [9, 10, 99, 100], [255, 255, 255, 255]].map(Ipv4Address::from_array);

    let texts = addresses.map(ipv4_texts);

    let expected = [("0.0.0.0", 7), ("9.10.99.100", 11), ("255.255.255.255", 15)];
    for ((written, displayed), (want, length)) in texts.into_iter().zip(expected) {
        assert_eq!(written, Ok(String::from(want)));
        assert_eq!(displayed, want);
        assert_eq!(displayed.len(), length, "{want}");
    }
}

// endregion: IPv4

// region: IPv6

/// `ipv6-doc` and `ipv6-mapped` are written as compressed hex groups: the zero run becomes `::`, and the mapped
/// address keeps its last 32 bits as two hex groups, never as a dotted IPv4 tail.
// card: TEST-VALUES-IPV6-TEXT
#[test]
fn ipv6_text_fixtures_are_compressed_without_dotted_tail() {
    let doc = Ipv6Address::from_array(IPV6_DOC);
    let mapped = Ipv6Address::from_array(IPV6_MAPPED);

    let texts = (ipv6_texts(doc), ipv6_texts(mapped));

    assert_eq!(texts.0, (Ok(String::from("2001:DB8::1")), String::from("2001:DB8::1")));
    assert_eq!(
        texts.1,
        (Ok(String::from("::FFFF:C000:201")), String::from("::FFFF:C000:201"))
    );
}

/// Every row of the table `docs/reference/values.md` § IPv6 text, formatted from its groups, gives the row's text: no
/// leading zeros, the longest run wins, the first of two equal runs wins, a single zero group stays `0`, a run at the
/// start or the end, all zero, and no dotted IPv4 part.
// card: TEST-VALUES-IPV6-TEXT-RULES
#[test]
fn ipv6_text_every_rule_row_holds() {
    let rows: [([u16; 8], &str); 9] = [
        ([0x2001, 0x0DB8, 0x0001, 0, 0, 0, 0, 0x0ABC], "2001:DB8:1::ABC"),
        ([0x2001, 0x0DB8, 0, 0, 0, 0, 0, 0x0001], "2001:DB8::1"),
        ([0x0001, 0, 0, 0x0002, 0, 0, 0, 0x0003], "1:0:0:2::3"),
        ([0x0001, 0, 0, 0x0002, 0, 0, 0x0003, 0x0004], "1::2:0:0:3:4"),
        (
            [0x2001, 0x0DB8, 0, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001],
            "2001:DB8:0:1:1:1:1:1",
        ),
        ([0, 0, 0, 0, 0, 0, 0, 0x0001], "::1"),
        ([0x0001, 0, 0, 0, 0, 0, 0, 0], "1::"),
        ([0; 8], "::"),
        ([0, 0, 0, 0, 0, 0xFFFF, 0xC000, 0x0201], "::FFFF:C000:201"),
    ];

    for (groups, want) in rows {
        let texts = ipv6_texts(from_groups(groups));

        assert_eq!(texts, (Ok(String::from(want)), String::from(want)), "{groups:04X?}");
    }
}

// endregion: IPv6

// region: Text length

/// The length asked of 0.0.0.0, 255.255.255.255, `::`, and an IPv6 address with four digits in every group and no zero
/// group is 7, 15, 2, and 39, and each equals the text written; the stated maxima are 15 and 39.
// card: TEST-VALUES-TEXT-LENGTH-BOUNDS
#[test]
fn text_len_shortest_and_longest_ip_texts() {
    let ipv4_short = Ipv4Address::ZERO;
    let ipv4_long = Ipv4Address::from_array([0xFF; 4]);
    let ipv6_short = Ipv6Address::ZERO;
    let ipv6_long = from_groups([0x1234, 0x5678, 0x9ABC, 0xDEF0, 0xFEDC, 0xBA98, 0x7654, 0x3210]);

    let lengths = (
        ipv4_short.text_len(),
        ipv4_long.text_len(),
        ipv6_short.text_len(HexCase::default()),
        ipv6_long.text_len(HexCase::default()),
    );
    let written = (
        ipv4_texts(ipv4_short).1.len(),
        ipv4_texts(ipv4_long).1.len(),
        ipv6_texts(ipv6_short).1.len(),
        ipv6_texts(ipv6_long).1.len(),
    );

    assert_eq!(lengths, (7, 15, 2, 39));
    assert_eq!(written, lengths);
    assert_eq!((Ipv4Address::MAX_TEXT_LEN, Ipv6Address::MAX_TEXT_LEN), (15, 39));
}

// endregion: Text length

// region: Caller buffer

/// `ipv4-a` into a buffer of exactly 12 characters: the call reports the 12 characters of `192.168.1.10`, and the
/// buffer holds them; no spare room is needed.
// card: TEST-VALUES-FORMAT-BUFFER
#[test]
fn ipv4_format_into_exact_buffer_holds_text() {
    let address = Ipv4Address::from_array(IPV4_A);

    let (written, buffer) = format_owned::<12>(|buffer| address.format_into(buffer));

    assert_eq!(written.map(|text| text.len()), Ok(12));
    assert_eq!(&buffer, b"192.168.1.10");
}

// endregion: Caller buffer

// region: Shared value

/// One `ipv6-doc` value is shared by eight named threads, released together by a barrier; each formats it 10,000 times
/// into its own buffer, upper and lower case in turn, and every text is `2001:DB8::1` or `2001:db8::1` in its turn.
///
/// Left out on WebAssembly, which has no threads there (decision record `docs/decisions/target-matrix.md`).
#[cfg(not(target_family = "wasm"))]
// card: TEST-VALUES-IMMUTABLE
#[test]
fn ipv6_shared_by_eight_threads_formats_each_turn_alike() {
    // Inside the test, so WebAssembly, where the test is left out, has no unused constant.
    const THREADS: usize = 8;
    const FORMATS_PER_THREAD: usize = 10_000;
    let address = Ipv6Address::from_array(IPV6_DOC);
    let barrier = std::sync::Barrier::new(THREADS);

    // Each thread reads the one shared value and writes only its own buffer; it returns its count of texts that
    // differ from the text of their turn, and the first such text.
    let results: Vec<(usize, Option<String>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..THREADS)
            .map(|index| {
                let (barrier, address) = (&barrier, &address);
                std::thread::Builder::new()
                    .name(format!("ipv6-formatter-{index}"))
                    .spawn_scoped(scope, move || {
                        let mut buffer = [0u8; Ipv6Address::MAX_TEXT_LEN];
                        let mut wrong = 0;
                        let mut first_wrong = None;
                        barrier.wait();
                        for turn in 0..FORMATS_PER_THREAD {
                            let (case, want) = if turn % 2 == 0 {
                                (HexCase::Upper, "2001:DB8::1")
                            } else {
                                (HexCase::Lower, "2001:db8::1")
                            };
                            let text = address.format_into(&mut buffer, case);
                            if text != Ok(want) {
                                wrong += 1;
                                first_wrong.get_or_insert_with(|| format!("turn {turn}: {text:?}"));
                            }
                        }
                        (wrong, first_wrong)
                    })
                    .unwrap()
            })
            .collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect()
    });

    assert_eq!(results.len(), THREADS);
    for (index, result) in results.into_iter().enumerate() {
        assert_eq!(result, (0, None), "thread {index}");
    }
}

// endregion: Shared value
