# ptimeout-cli

`ptimeout` runs a command under a hard wall-clock budget, prints the
child exit status and returns its own exit code so scripts can branch on
timeouts. The binary uses only the Rust standard library.

## Quick start

git clone https://github.com/eeric2978/ptimeout-cli
cd ptimeout-cli
cargo build --release
./target/release/ptimeout 5s -- sleep 10

## Options

| flag | argument | default | notes |
| --- | --- | --- | --- |
| `-t`, `--timeout` | duration | `10s` | budget for the whole child run |
| `--poll` | duration | `20ms` | how often the child status is checked |
| `-q`, `--quiet` | none | off | drop child stdio and runner notes |
| `-h`, `--help` | none | | usage text |
| `-V`, `--version` | none | | crate version |

Durations take a plain number of seconds or a suffix: `250ms`, `5s`,
`2m`, `1h`. Fractional values such as `0.5s` are accepted; zero is not.

## Command form

The first positional argument is the duration; everything after `--` is
the command. These two lines are equivalent:

    ptimeout 5s -- sleep 10
    ptimeout --timeout 5s -- sleep 10

No shell is involved, so quoting and pipes belong to the caller.

## Exit codes

| code | meaning |
| --- | --- |
| `0` | child exited successfully |
| `1`..`123` | the child's own exit code, passed through |
| `124` | child was killed after the budget expired |
| `125` | the runner could not spawn or track the child |
| `2` | the arguments did not parse |

## Sample run

    $ ptimeout 2s -- sh -c 'sleep 5'
    ptimeout: killed after 2s
    $ echo $?
    124

    $ ptimeout 5s -- sh -c 'exit 7'
    ptimeout: finished with exit status: 7
    $ echo $?
    7

## How it works

The child is spawned with inherited stdio. The runner calls `try_wait`
on every poll interval, and once `Instant::now()` passes the deadline it
sends `kill`, reaps the process and reports `124`. A zero poll interval
falls back to 10ms so the wait loop never spins hot.

## Tests

    cargo test

The suite covers duration parsing, exit-code pass-through and the
timeout path against short-lived `sh` children.
