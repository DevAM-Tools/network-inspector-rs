<!-- Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information. -->

# Time

- Unix time counts from 1970-01-01T00:00:00Z and counts every day as 86,400 seconds; leap seconds are not counted.
  Source: POSIX.1-2017, § 4.16 Seconds Since the Epoch. The product therefore refuses a second of 60
  (REQ-VALUES-TIME-PARSE, REQ-VALUES-TIME-FROM-CIVIL).
- The text `yyyy-MM-ddTHH:mm:ss.fffffffffZ` is a profile of ISO 8601 and of RFC 3339 § 5.6: `T` between date and time, a
  fraction after a dot, `Z` for UTC. RFC 3339 allows any number of fraction digits, numeric offsets, and lower-case `t` and
  `z`; the product writes exactly nine digits with `T` and `Z` (REQ-VALUES-TIME-TEXT) and reads RFC 3339 date-times with up
  to nine fraction digits and any of these offsets (REQ-VALUES-TIME-PARSE, REQ-VALUES-PARSE-CASE). An offset of `-00:00`
  says the local offset is unknown; the instant is still UTC. Source: RFC 3339 § 4.3.
- RFC 3339 opens a fraction of a second only with a full stop (`time-secfrac = "." 1*DIGIT`); ISO 8601 also allows a comma
  as the decimal sign (`time-fraction = ("," / ".") 1*DIGIT`). Source: RFC 3339 § 5.6 and Appendix A. The product refuses
  the comma (REQ-VALUES-TIME-PARSE).
- The calendar is the proleptic Gregorian calendar in UTC: a year is a leap year when it divides by 4, except a year that
  divides by 100 and not by 400. Source: ISO 8601-1 § 3.2.1.
- The signed 64-bit nanosecond range spans the day counts −106,752 to 106,751 from 1970-01-01, 213,504 days. Its first
  day, 1677-09-21, was a Tuesday; its last day, 2262-04-11, a Friday; 1970-01-01 was a Thursday. Source: the
  days-from-civil algorithm of H. Hinnant ("chrono-compatible low-level date algorithms"), checked by the round trip of
  every day in the code tests of the Values crate.
- Capture formats store time in several units (seconds plus microseconds, seconds plus nanoseconds, ticks of a given
  resolution). A nanosecond count holds each of them exactly within the time range of the
  [value reference](../reference/values.md#time-range).
