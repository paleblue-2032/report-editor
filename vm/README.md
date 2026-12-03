# Windows VM での動作確認

このディレクトリは、Windows 実機の代わりにアプリを試すための VM 環境。
**配布物（`dist/`）には含まれない**開発用の道具。

- VirtualBox で確認する手順: [VIRTUALBOX.md](./VIRTUALBOX.md)（推奨）
- QEMU で確認する手順: このファイル（Microsoft の ISO は UDF ブートのため
  QEMU の UEFI では起動できないことがある）

## 構成

| ファイル | 用途 |
| --- | --- |
| `run.sh` | VM 起動スクリプト |
| `autounattend.xml` | 無人インストール用の应答ファイル |
| `win11.iso` | Windows 11 Enterprise 評価版（5.0GB, git 管理外） |
| `win11.qcow2` | VM のディスク（git 管理外） |
| `OVMF_VARS.fd` | UEFI 変数（git 管理外） |

## 準備

```bash
cd vm
curl -L -o win11.iso \
  "https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1742.240906-0331.ge_release_svc_refresh_CLIENTENTERPRISEEVAL_OEMRET_x64FRE_en-us.iso"

# ディスクと UEFI 変数
qemu-img create -f qcow2 win11.qcow2 40G
cp "$(nix build nixpkgs#OVMF.fd --print-out-paths)/FV/OVMF_VARS.fd" .
chmod +w OVMF_VARS.fd
```

`OVMF_CODE.fd` のパスは `run.sh` の先頭で指定している（NixOS の store パス）。

## インストール

```bash
./run.sh headless     # VNC :1 で画面を見る（vncviewer 127.0.0.1:1）
```

UEFI の起動画面で `Esc` → `Boot Manager` → CD-ROM を選ぶ。
Windows セットアップで `Shift+F10` → `diskpart` などは不要。
`autounattend.xml` を使う場合は、インストールメディアのルートに置く。

## アプリの確認

インストール後は `BOOT=disk ./run.sh headless` で通常起動し、
共有フォルダ `\\10.0.2.4\qemu`（`-virtfs` で `dist/` を公開）から
`report-editor.exe` を実行する。

```bash
BOOT=disk ./run.sh headless
```

## 注意

- Windows 11 は TPM が必須なので `swtpm` をソケットで渡している（`run.sh` 内）。
- 4GB のメモリと 4 vCPU を割り当てている。ホストは KVM が有効であること（`/dev/kvm`）。
- ISO は UDF なので、`xorriso` では中身が見えないことがある。
