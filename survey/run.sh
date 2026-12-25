#!/usr/bin/env bash
# Counts how many contracts on Stellar's main network carry a security contact.
#
#   survey/run.sh [FOLDER]
#
# The whole state of the network is public, in files called buckets. This reads
# all of them. Several gigabytes are downloaded, but only small text files are
# kept in FOLDER (survey/work if none is given). If it stops, start it again:
# finished buckets are not read twice. Delete FOLDER/state.json to count again
# at a newer ledger.
#
# Needs: cargo, curl, gunzip, jq, sha256sum
set -euo pipefail
cd "$(dirname "$0")/.."

export ARCHIVE="${ARCHIVE:-https://history.stellar.org/prd/core-live/core_live_001}"
export WORK="${1:-survey/work}"
NETWORK="Public Global Stellar Network ; September 2015"
mkdir -p "$WORK"

cargo build -q --release -p contractcontact-survey
export SURVEY="$PWD/target/release/contractcontact-survey"

if [ ! -s "$WORK/state.json" ]; then
  curl -fsS --retry 5 "$ARCHIVE/.well-known/stellar-history.json" -o "$WORK/state.new"
  jq -e --arg n "$NETWORK" '.networkPassphrase == $n' "$WORK/state.new" > /dev/null \
    || { echo "this archive belongs to another network" >&2; exit 2; }
  # The archive says which ledger, but not when. New archives are written every
  # five minutes, so the day of the download is the day of the ledger.
  jq --arg d "$(date -u +%F)" '. + {date: $d}' "$WORK/state.new" > "$WORK/state.json"
  rm "$WORK/state.new"
fi

# Newest first. A hash of only zeros means that the bucket is empty.
buckets=$(jq -r '.currentBuckets[] | .curr, .snap' "$WORK/state.json" | grep -vE '^0+$')

read_bucket() {
  set -euo pipefail
  local hash=$1 part="$WORK/$1.part" got pipe
  [ -s "$part" ] && return 0
  pipe=$(mktemp -u)
  mkfifo "$pipe"
  trap 'rm -f "$pipe"' RETURN
  for try in 1 2 3 4; do
    "$SURVEY" scan < "$pipe" > "$part.new" &
    local scan=$!
    got=$(curl -fsS "$ARCHIVE/bucket/${hash:0:2}/${hash:2:2}/${hash:4:2}/bucket-$hash.xdr.gz" \
      | gunzip -c | tee "$pipe" | sha256sum | cut -d' ' -f1) || got=failed
    # The name of a bucket is the hash of its content. This finds a download
    # that was cut off or changed on the way.
    if wait "$scan" && [ "$got" = "$hash" ]; then
      mv "$part.new" "$part"
      echo "read ${hash:0:8}" >&2
      return 0
    fi
    echo "bucket ${hash:0:8} failed, try $try" >&2
    sleep $((try * 5))
  done
  return 1
}
export -f read_bucket
echo "$buckets" | sort -u | xargs -P 4 -I{} bash -c 'read_bucket {}'

# shellcheck disable=SC2046
"$SURVEY" total \
  --ledger "$(jq -r .currentLedger "$WORK/state.json")" \
  --date "$(jq -r .date "$WORK/state.json")" \
  $(for b in $buckets; do echo "$WORK/$b.part"; done)
