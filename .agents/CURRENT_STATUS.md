# Current status

**Status revision:** 572

**Stage:** The check of a ledger's last line looks its stream up once

**Summary:** An append compares the last line it builds on with the file. It looked the stream up in the cache twice; a stream pushed out in between left no line to compare, so a change that the system had not reported would have gone unseen. One look-up serves both steps now. The test of this check now keeps its stream in the cache, as its neighbours do: another test pushed it out on hosted CI and stopped release 0.8.3.

**Verified:**

- Worker: sea-forge-ledger unit tests pass 25 of 25 runs
- Journeys of the connected stack: seven of seven pass in one run on the start-up fix (#264)

**Limits:**

- A start still checks the permissions of every file, and the cell still keeps four files for each request
- Where the system has no change time (Windows), every read compares as before

**Next:** Hosted CI, merge, release 0.8.3

**Evidence:**

- crates/sea-forge-ledger/src/parsed.rs
