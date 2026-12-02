#!/usr/bin/env bash
set -euo pipefail
src=$(cd -- "$(dirname -- "$0")" && pwd)
out=$(realpath -m "${1:-./agent-machine-out}")
test "$(uname -m)" = aarch64 || { echo "Build on a Linux ARM64 runner" >&2; exit 2; }
test ! -e "$out" || { echo "Output already exists: $out" >&2; exit 2; }
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
inputs="$tmp/inputs"
mkdir -p "$inputs" "$tmp/host"
download() {
  local repo="$1" tag="$2" asset="$3" checks="$4" dir="$5"
  local url="https://github.com/$repo/releases/download/$tag"
  mkdir -p "$dir"
  curl --fail --location --retry 3 --silent --show-error "$url/$asset" -o "$dir/$asset"
  curl --fail --location --retry 3 --silent --show-error "$url/$checks" -o "$dir/checksums"
  awk -v name="$asset" '{f=$2; sub(/^\*/, "", f); sub(/^\.\//, "", f); if(f==name) print $1 "  " name}' "$dir/checksums" > "$dir/selected"
  test "$(wc -l < "$dir/selected")" -eq 1
  (cd "$dir"; sha256sum --strict --check selected)
  cat "$dir/selected" >> "$out/input-sha256.txt"
  if [[ "$repo" == NJannasch/* ]]; then
    tar -xzf "$dir/$asset" -C "$tmp/host"
  else
    cp "$dir/$asset" "$inputs/"
  fi
}
while IFS=$'\t' read -r repo tag asset checks; do
  [[ -z "$repo" || "$repo" == \#* ]] && continue
  download "$repo" "$tag" "$asset" "$checks" "$tmp/download/$asset"
done < "$src/releases.tsv"
runner=$(find "$tmp/host" -type f -name unkernel-rs -print -quit)
test -n "$runner" && test -x "$runner"
"$runner" --version
"$runner" fetch

# Build the unreleased SWE_SEED CLI on real ARM64, not the emulated guest.
git clone --no-checkout https://github.com/GodSpeedAI/swe_seed.git "$tmp/swe"
git -C "$tmp/swe" checkout --detach 737f0b344591cd13a4f9008e652b02285223e0d9
cargo build --manifest-path "$tmp/swe/Cargo.toml" --locked --release -p swe-seed
install -m 0755 "$tmp/swe/target/release/swe-seed" "$inputs/swe-seed"
cp "$src/provision.sh" "$src/smoke.sh" "$src/guest-bootstrap.py" "$inputs/"
cp "$src/releases.tsv" "$out/"
disk="$out/agent-machine.ext4"
# Use the upstream persistent-disk template; grow it offline for the stack.
"$runner" exec --distro debian --mem 1024 --sandbox --disk "$disk" -- uname -m
rc=0
e2fsck -pf "$disk" || rc=$?
test "$rc" -le 1
truncate -s 12G "$disk"
resize2fs "$disk"

# Only the temporary build inputs are mounted, read-only. No runner home,
# credentials, repository checkout, or host service is exposed.
"$runner" exec --distro debian --mem 2048 --sandbox --net --timeout-ms 1800000 --vm-timeout-ms 1860000 --disk "$disk" \
  --mount "$inputs:/build-input:ro" -u root -- bash /build-input/provision.sh \
  2>&1 | tee "$out/provision.log"

# Fresh boot, no network, no host mount. Prove installation is in the image.
"$runner" exec --distro debian --mem 2048 --sandbox --timeout-ms 120000 --disk "$disk" \
  -- sh /opt/godspeed/smoke.sh 2>&1 | tee "$out/smoke.log"
rc=0
e2fsck -pf "$disk" || rc=$?
test "$rc" -le 1
gzip -1 "$disk"
cp "$src/README.md" "$src/agent-machine.py" "$out/"
cp -r "$src/profiles" "$out/profiles"
(cd "$out"; sha256sum agent-machine.ext4.gz > SHA256SUMS)
