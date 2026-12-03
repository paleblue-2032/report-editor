# Windows VM (VirtualBox) での動作確認

Windows 実機の代わりに VirtualBox 上でアプリを確認する手順。
**配布物（`dist/`）には含まれない**開発用の道具。

## 前提（ホスト側）

`~/dotfiles/modules/virtualbox.nix` で有効化してある。

```nix
virtualisation.virtualbox.host.enable = true;
users.extraGroups.vboxusers.members = [ "paleblue_2032" ];
```

反映:

```bash
sudo nixos-rebuild switch
# vboxusers への追加を反映するため、一度ログアウトして入り直す
```

確認:

```bash
groups | grep vboxusers
VBoxManage --version
```

## VM の作成

```bash
cd ~/Projects/report-editor/vm

# 1) 新しい VM を作る（Windows 11 / 4GB / 4vCPU / 60GB）
VBoxManage createvm --name win11 --ostype Windows11_64 --register
VBoxManage modifyvm win11 --memory 4096 --cpus 4 --vram 128 \
  --firmware efi --tpm-type 2.0 --graphicscontroller vmsvga \
  --audio none --nic1 nat

# 2) ディスク
VBoxManage createmedium disk --filename win11.vdi --size 61440
VBoxManage storagectl win11 --name SATA --add sata --controller IntelAhci
VBoxManage storageattach win11 --storagectl SATA --port 0 --device 0 \
  --type hdd --medium win11.vdi

# 3) ISO を接続（ダウンロードした Windows 11 の ISO）
VBoxManage storageattach win11 --storagectl SATA --port 1 --device 0 \
  --type dvddrive --medium /home/paleblue_2032/Downloads/Windows11_Client_x64_ja-jp_26300_9457.iso

# 4) 起動
VBoxManage startvm win11
```

VirtualBox は ISO の El Torito を正しく解釈するので、QEMU で起きた
「UDF のブートレコードが読めず PXE に落ちる」問題は起きない。

## アプリを VM に渡す

```bash
# ホストの dist/ を VM から見える共有フォルダにする
VBoxManage sharedfolder add win11 --name dist \
  --hostpath ~/Projects/report-editor/dist --automount

# または ISO/zip をそのまま渡す
#   dist/report-editor-windows.zip を Windows 内で展開する
```

Windows 側では `\\VBoxSvr\dist` または自動マウントされたドライブから
`report-editor.exe` を実行する。

## 確認

`DIST_CHECKLIST.md` の項目を上から試す。特に:

- 既存レポートの `.docx` を取り込める
- docx / PDF に書き出して Word / PDF ビューアで開ける
- PDF の日本語が豆腐にならない（`fonts/` が exe と同じ場所）

## 後片付け

```bash
VBoxManage controlvm win11 poweroff
VBoxManage unregistervm win11 --delete   # ディスクごと削除
```
