#!/usr/bin/env bash
# Windows 検証用 VM の起動スクリプト。
#   ./vm/run.sh          … GUI (SPICE) 付きで起動
#   ./vm/run.sh headless … 画面なしで起動（VNC :1 で接続）
#
# 初回は Windows のインストーラが起動する。インストール後に ./vm/run.sh で
# 通常起動し、共有フォルダ (\\10.0.2.4\qemu) の report-editor.exe を実行する。
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
cd "$HERE"
QEMU=/nix/store/7bqpkprnbfwvpfd6hylzywwifmsh5icb-qemu-10.2.4/bin/qemu-system-x86_64
OVMF_CODE=/nix/store/k4b96rsdlykrk853frq61w5ahgkb668m-OVMF-202602-fd/FV/OVMF_CODE.fd
SWTPM=/nix/store/kvxdp8a0hz6mjlq4ia9njjww5aqrql2a-swtpm-0.10.1/bin/swtpm

DISK=win11.qcow2
VARS=OVMF_VARS.fd
ISO="${ISO:-$HERE/win11.iso}"
SHARE="$(cd "$HERE/.." && pwd)/dist"

# TPM (Windows 11 requirement) via swtpm socket.
TPMDIR=$(mktemp -d)
"$SWTPM" socket --tpmstate dir="$TPMDIR" --ctrl type=unixio,path="$TPMDIR/sock" --tpm2 --daemon

MODE="${1:-gui}"
if [ "$MODE" = "headless" ]; then
  DISPLAY_OPTS=(-display none -vnc :1)
else
  DISPLAY_OPTS=(-display gtk)
fi

BOOT="${BOOT:-iso}"
if [ "$BOOT" = "iso" ]; then
  # UEFI から確実に見えるよう、AHCI の CD-ROM として接続する。
  BOOT_OPTS=(-drive file="$ISO",media=cdrom,if=none,id=cd0,readonly=on \
    -device ich9-ahci,id=sata -device ide-cd,drive=cd0,bus=sata.2 -boot order=d)
else
  BOOT_OPTS=(-boot order=c)
fi

mkdir -p "$SHARE"

exec "$QEMU" \
  -machine q35,accel=kvm \
  -cpu host \
  -smp 4 \
  -m 4096 \
  -drive if=pflash,format=raw,readonly=on,file="$OVMF_CODE" \
  -drive if=pflash,format=raw,file="$VARS" \
  -drive file="$DISK",if=virtio,format=qcow2 \
  "${BOOT_OPTS[@]}" \
  -chardev socket,id=chrtpm,path="$TPMDIR/sock" \
  -tpmdev emulator,id=tpm0,chardev=chrtpm \
  -device tpm-tis,tpmdev=tpm0 \
  -device virtio-net-pci,netdev=n0 \
  -netdev user,id=n0 \
  -device qemu-xhci \
  -device usb-tablet \
  -virtfs local,path="$SHARE",mount_tag=share,security_model=none,id=share \
  -monitor unix:/tmp/report-editor-vm.monitor,server,nowait \
  -serial file:/tmp/report-editor-vm.serial \
  "${DISPLAY_OPTS[@]}"
