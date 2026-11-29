# Self-hosted CI runners for mnemonic-refugium

`.github/workflows/ci.yml` runs every job on three machines of your own,
registered to **this repository only**:

| Runner | Where | Labels it must carry | Jobs |
|---|---|---|---|
| Linux | a VM on the 24-core Linux box | `self-hosted`, `Linux` | test (linux), clippy, fmt, doc, vendor-freshness, manual-mr, regtest (needs outbound HTTPS to bitcoincore.org; NAT is enough) |
| Windows | a Windows 11 VM on the same box (two runner instances) | `self-hosted`, `Windows` | test (windows) |
| macOS | the 2017 Intel Mac | `self-hosted`, `macOS` | test (macos), only while the variable `MAC_RUNNER` is `true` |

The runner program adds those labels by itself (`self-hosted` plus the OS
name), so no custom labels are needed.

These runs bill no GitHub Actions minutes. When the machines are off, jobs wait
in the queue. To run on GitHub's runners instead, which bills minutes, go to
**Actions → CI → Run workflow** and pick `runners: github`.

## Safety rules

- Register runners to **mnemonic-refugium only**, never to your account or to a
  public repo. On a public repo, anyone's pull request could run code on your
  machine.
- Run each runner as an unprivileged user with no sudo/admin rights. On the
  Linux box, keep the runners inside VMs, not on the host that holds the Bitcoin
  node, wallets or seeds.
- Give the VMs NAT networking only, with no shared folders into your home
  directory.

## 1. Get a registration token

On GitHub, go to **mnemonic-refugium → Settings → Actions → Runners → New
self-hosted runner**. Pick the OS. The page shows the download commands and a
`./config.sh --url … --token …` line. The token expires after an hour, so
register right after copying it.

## 2. Linux VM

1. Create an Ubuntu 24.04 server VM (KVM/libvirt, `virt-manager` or
   `virt-install`): 8 vCPU, 16 GB RAM, 200 GB disk (with three runner
   instances, their build caches alone reached 68 GB in a day). Set
   `discard='unmap'` on the disk's driver so space freed inside the VM is
   returned to the host image.
2. Inside the VM, install the build tools:
   ```sh
   sudo apt update && sudo apt install -y build-essential git curl python3 pkg-config fish zsh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
   ```
   `fish` and `zsh` are required: CI sets `MR_REQUIRE_SHELLS: fish,zsh` on
   the Linux leg, so the printed-call shell rows fail when either is missing
   (this VM has fish 3.7.0 and zsh 5.9, installed by hand 2026-10-02; hosted
   runners install them in the workflow).
3. Create a `runner` user and, as that user, follow the download and
   `./config.sh` commands from step 1.
4. Keep the build cache between runs. `actions/checkout` wipes the workspace,
   so put the target dir outside it:
   ```sh
   echo "CARGO_TARGET_DIR=/home/runner/cargo-target" >> .env
   ```
5. Install it as a service so it starts with the VM:
   ```sh
   sudo ./svc.sh install runner && sudo ./svc.sh start
   ```
6. Optional, for speed: the Linux runner takes six jobs per push. Register
   two or three runner instances in separate folders (`actions-runner`,
   `actions-runner-2`, …; the nightly cleanup below expects these names)
   so those jobs run side by side. Give each one its own `CARGO_TARGET_DIR`,
   its own `HOME` and `TMPDIR` (for example `/home/runner/home-2` and
   `/home/runner/home-2/tmp`; actions such as `taiki-e/install-action`
   download into `$HOME`, and two at once collide), and its own Rust install
   too: set `CARGO_HOME` and `RUSTUP_HOME` in each
   instance's `.env` (for example `/home/runner/cargo-home-2` and
   `/home/runner/rustup-home-2`), and put that `CARGO_HOME/bin` first on `PATH`
   in the same file. Write the same `PATH` to the instance's `.path` file too:
   the runner service takes its `PATH` from `.path`, and without rustup on it
   every job re-runs the Rust installer. Instances that share one `~/.cargo`
   and `~/.rustup` run the installer at the same moment and break each other's
   tools (a `cargo fmt` job failed with "no such command: `fmt`").

## 3. Windows VM

1. Create a Windows 11 VM on the same box, with 12 vCPU, 16 GB RAM and 100 GB
   disk, with `discard='unmap'` on the disk's driver. You need a licence, or
   Microsoft's free 90-day evaluation image to try it out.
   Give the vCPUs as **one socket**. Without a `<topology>` element libvirt
   presents each vCPU as its own socket (`-smp 12,sockets=12`), and Windows 11
   uses at most 4 sockets: the VM had 12 vCPUs and Windows used 4
   (`echo %NUMBER_OF_PROCESSORS%` printed `4`) until 2026-10-11. Fix it from
   the host, then power the VM fully off and start it again (a reboot from
   inside Windows keeps the old topology):
   ```sh
   virt-xml -c qemu:///system refugium-ci-windows --edit --vcpus 12,sockets=1,cores=12,threads=1
   ```
   Everything CI touches lives under `C:\ci`: the runner in
   `C:\ci\actions-runner`, Rust in `C:\ci\cargo` and `C:\ci\rustup`, and
   the build cache in `C:\ci\cargo-target`.
2. In an Admin PowerShell, allow local scripts (Windows 11 ships with script
   execution set to Restricted, and the runner's `.ps1` job hook in
   "Automatic disk cleanup" then fails every job), and keep Microsoft
   Defender out of the CI folder:
   ```powershell
   Set-ExecutionPolicy -Scope LocalMachine RemoteSigned
   Add-MpPreference -ExclusionPath C:\ci
   ```
3. Install:
   - the Visual Studio 2022 **Build Tools**, with the "Desktop development with
     C++" workload (the MSVC linker Rust needs),
   - Git for Windows (it also provides `bash`),
   - PowerShell 7 (`winget install --id Microsoft.PowerShell -e`). Some
     actions, `taiki-e/install-action` among them, run their steps with
     `pwsh`, and Windows ships only PowerShell 5.1,
   - rustup, from https://rustup.rs. Set the machine environment variables
     `CARGO_HOME=C:\ci\cargo` and `RUSTUP_HOME=C:\ci\rustup` first, then
     run `rustup-init.exe` and accept the defaults.
4. In PowerShell (as a normal user), follow the Windows download and
   `.\config.cmd` commands from step 1 inside `C:\ci\actions-runner`. Answer
   **Y** to "run as a service". The service is set to Automatic (Delayed), so
   the runner comes online about 2 minutes after the VM boots.
5. Add `CARGO_TARGET_DIR=C:\ci\cargo-target` to `C:\ci\actions-runner\.env`.
6. For access from the host, enable OpenSSH Server in an Admin PowerShell and
   authorise the host's `~/.ssh/refugium_ci_vm.pub` for your admin account:
   ```powershell
   Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0
   Set-Service sshd -StartupType Automatic; Start-Service sshd
   # paste the public key into this file, then restrict it:
   notepad C:\ProgramData\ssh\administrators_authorized_keys
   icacls C:\ProgramData\ssh\administrators_authorized_keys /inheritance:r /grant Administrators:F /grant SYSTEM:F
   ```
   Then `ssh -i ~/.ssh/refugium_ci_vm <user>@<VM IP>` works from the host
   (`virsh domifaddr refugium-ci-windows` shows the IP).
7. Reboot the VM so the runner service picks up the new `PATH` (with `pwsh`
   and `cargo`).
8. Optional, so a PR run and the push run after its merge don't queue behind
   each other: a second runner instance, `refugium-ci-windows-2`. Its build
   cache needs ~19 GB that `C:` doesn't have, so it lives on its own 100 GB
   disk, `E:`:
   - On the host, create the disk and add it to the VM (SATA, like `sda`; the
     guest has no virtio drivers), then power the VM off and on:
     ```sh
     virsh -c qemu:///system vol-create-as vmpool refugium-ci-windows-cache.qcow2 100G --format qcow2
     virt-xml -c qemu:///system refugium-ci-windows --add-device --disk path=/btrfs_raid0/@vm/vmpool/refugium-ci-windows-cache.qcow2,format=qcow2,bus=sata,target.dev=sdc,driver.discard=unmap --define
     ```
   - In an Admin PowerShell, format it as `E:`, grant the runner service
     access and keep Defender out:
     ```powershell
     Initialize-Disk -Number 1 -PartitionStyle GPT
     New-Partition -DiskNumber 1 -UseMaximumSize -DriveLetter E | Format-Volume -FileSystem NTFS -NewFileSystemLabel ci-cache
     New-Item -ItemType Directory E:\ci, E:\ci\cargo-target-2, E:\ci\hooks
     icacls E:\ci /grant 'NT AUTHORITY\NETWORK SERVICE:(OI)(CI)M'
     Add-MpPreference -ExclusionPath E:\ci
     ```
   - Give it its own Rust install (two instances sharing one run the
     installer at the same moment and break each other's tools) by copying
     the first one, and copy the runner program without the first
     instance's identity, workspace or logs:
     ```powershell
     robocopy C:\ci\cargo  E:\ci\cargo-2  /E
     robocopy C:\ci\rustup E:\ci\rustup-2 /E
     robocopy C:\ci\actions-runner E:\ci\actions-runner-2 /E /XD _work _diag /XF .credentials .credentials_rsaparams .runner .runner_migrated .service .env
     ```
   - Write `E:\ci\actions-runner-2\.env`:
     ```
     CARGO_TARGET_DIR=E:\ci\cargo-target-2
     CARGO_HOME=E:\ci\cargo-2
     RUSTUP_HOME=E:\ci\rustup-2
     ACTIONS_RUNNER_HOOK_JOB_STARTED=E:\ci\hooks\pre-job-2.ps1
     ```
     then add its `PATH`: the machine `PATH` with `C:\ci\cargo\bin`
     replaced by `E:\ci\cargo-2\bin`, so instance 2 runs its own cargo and
     rustup rather than the first instance's:
     ```powershell
     $m = [Environment]::GetEnvironmentVariable('Path','Machine')
     Add-Content E:\ci\actions-runner-2\.env ('PATH=' + $m.Replace('C:\ci\cargo\bin','E:\ci\cargo-2\bin')) -Encoding ascii
     ```
     and the hook `E:\ci\hooks\pre-job-2.ps1` (in "Full texts" below).
   - Register it with a fresh token from step 1:
     ```powershell
     cd E:\ci\actions-runner-2
     .\config.cmd --unattended --url https://github.com/bg002h/mnemonic-refugium --token <token> --name refugium-ci-windows-2 --work _work --runasservice
     ```

## 4. The 2017 Mac

1. Update to the newest macOS the model supports (most 2017 Macs stop at
   macOS 13 Ventura).
2. Create a separate standard (non-admin) user named `runner` and log in as it.
3. Install:
   ```sh
   xcode-select --install
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
   ```
4. Follow the macOS (x64) download and `./config.sh` commands from step 1, then:
   ```sh
   echo "CARGO_TARGET_DIR=$HOME/cargo-target" >> .env
   ./svc.sh install && ./svc.sh start
   ```
5. Stop the Mac from sleeping while it's plugged in (**System Settings →
   Displays/Energy**), or jobs will wait.
6. Once the Mac runner shows *Idle*, turn its job on. In mnemonic-refugium →
   **Settings → Secrets and variables → Actions → Variables**, add a
   repository variable `MAC_RUNNER` with the value `true`. Until then, CI runs
   no macOS job at all (a manual `runners: github` run still includes one), so
   nothing waits in the queue for a Mac that isn't there. To pause it later,
   set the variable to `false`.

This Mac is Intel (x86_64). GitHub's `macos-latest` is Apple Silicon (arm64).
To check arm64 before a release, run CI manually with `runners: github`.

## 5. Check it works

**Settings → Actions → Runners** should list the runners as *Idle*. Push any
commit (or use **Run workflow**). The jobs should start within seconds and show
the runner's name in the job log's "Set up job" step. That's seven jobs, or
eight once `MAC_RUNNER` is `true`.

## Automatic disk cleanup

Each runner keeps its build cache between jobs, and the caches grow fast (68 GB
in a day across three Linux instances). Two things keep them in check:

- **A job-start hook on every runner.** `ACTIONS_RUNNER_HOOK_JOB_STARTED` in
  each runner's `.env` points at a script that runs before every job:
  - Linux `/home/runner/hooks/pre-job.sh` (root-owned, mode 755) empties that
    instance's `CARGO_TARGET_DIR` when `/` has under 40 GB free.
  - Windows `C:\ci\hooks\pre-job.ps1` empties `C:\ci\cargo-target` when
    it is over 25 GB or `C:` has under 20 GB free. The second instance's
    `E:\ci\hooks\pre-job-2.ps1` does the same for `E:\ci\cargo-target-2`
    and `E:`. It needs the execution
    policy from Windows step 2. Put it in place with `Copy-Item`, not
    `Move-Item`: a moved file keeps its old permissions with inheritance off,
    so the runner service (`NT AUTHORITY\NETWORK SERVICE`) can't read it and
    every Windows job fails with "Access to the path ... is denied". If it
    was moved, run `icacls C:\ci\hooks\pre-job.ps1 /reset` as an
    administrator so it inherits `C:\ci`'s permissions.

  Neither touches the Rust installs or `_work/_tool` (the Bitcoin Core cache).
- **A nightly timer on the Linux VM.** `ci-nightly-clean.timer` runs
  `/usr/local/sbin/ci-nightly-clean.sh` at 03:30 (`Persistent=true`,
  `RandomizedDelaySec=15m`). For each idle instance whose cache is over 20 GB,
  it stops the runner service, empties the cache and starts the service again.
  It also deletes `_diag` logs older than 7 days and caps the journal at
  200 MB.

### Full texts

#### /home/runner/hooks/pre-job.sh
```bash
#!/bin/bash
set -u
MIN_FREE_GB=40
target=${CARGO_TARGET_DIR:-}
case "$target" in
  /home/runner/cargo-target|/home/runner/cargo-target-[0-9]) ;;
  *) echo "pre-job: unexpected CARGO_TARGET_DIR '$target'; skipping"; exit 0 ;;
esac
free_gb=$(df --output=avail -BG / | tail -1 | tr -dc 0-9)
if [ "$free_gb" -lt "$MIN_FREE_GB" ] && [ -d "$target" ]; then
  echo "pre-job: / has ${free_gb}G free (< ${MIN_FREE_GB}G); emptying $target"
  find "$target" -mindepth 1 -delete
else
  echo "pre-job: / has ${free_gb}G free; keeping $target"
fi
exit 0
```

#### /usr/local/sbin/ci-nightly-clean.sh
```bash
#!/bin/bash
set -u
MAX_TARGET_GB=20
for rdir in /home/runner/actions-runner /home/runner/actions-runner-[0-9] /home/runner/actions-runner-wallet /home/runner/actions-runner-wallet-[0-9]; do
  [ -f "$rdir/.env" ] || continue
  svc=$(cat "$rdir/.service")
  target=$(sed -n 's/^CARGO_TARGET_DIR=//p' "$rdir/.env")
  find "$rdir/_diag" -name '*.log' -mtime +7 -delete
  case "$target" in /home/runner/cargo-target|/home/runner/cargo-target-[0-9]) ;; *) continue ;; esac
  [ -d "$target" ] || continue
  size_gb=$(du -s --block-size=1G "$target" | cut -f1)
  if [ "$size_gb" -le "$MAX_TARGET_GB" ]; then echo "$rdir: keeping"; continue; fi
  if pgrep -f "$rdir/bin/Runner.Worker" >/dev/null; then echo "$rdir: busy; skipping"; continue; fi
  systemctl stop "$svc"
  if pgrep -f "$rdir/bin/Runner.Worker" >/dev/null; then echo "$rdir: job started; skipping"
  else find "$target" -mindepth 1 -delete; fi
  systemctl start "$svc"
done
journalctl --vacuum-size=200M
```

#### /etc/systemd/system/ci-nightly-clean.service / .timer
```ini
[Unit]
Description=Nightly cleanup of GitHub runner build caches
[Service]
Type=oneshot
ExecStart=/usr/local/sbin/ci-nightly-clean.sh
```
```ini
[Unit]
Description=Run ci-nightly-clean nightly
[Timer]
OnCalendar=*-*-* 03:30:00
RandomizedDelaySec=15m
Persistent=true
[Install]
WantedBy=timers.target
```

#### C:\ci\hooks\pre-job.ps1
```powershell
$target = 'C:\ci\cargo-target'
$freeGB = [math]::Round((Get-Volume -DriveLetter C).SizeRemaining / 1GB, 1)
$sizeGB = 0
if (Test-Path $target) {
  $sizeGB = [math]::Round(((Get-ChildItem $target -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum) / 1GB, 1)
}
if (($freeGB -lt 20 -or $sizeGB -gt 25) -and (Test-Path $target)) {
  Write-Host "pre-job: C: ${freeGB}GB free, $target ${sizeGB}GB; emptying"
  Get-ChildItem $target -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
} else {
  Write-Host "pre-job: C: ${freeGB}GB free, $target ${sizeGB}GB; keeping"
}
exit 0
```

#### E:\ci\hooks\pre-job-2.ps1
```powershell
$target = 'E:\ci\cargo-target-2'
$freeGB = [math]::Round((Get-Volume -DriveLetter E).SizeRemaining / 1GB, 1)
$sizeGB = 0
if (Test-Path $target) {
  $sizeGB = [math]::Round(((Get-ChildItem $target -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum) / 1GB, 1)
}
if (($freeGB -lt 20 -or $sizeGB -gt 25) -and (Test-Path $target)) {
  Write-Host "pre-job: E: ${freeGB}GB free, $target ${sizeGB}GB; emptying"
  Get-ChildItem $target -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
} else {
  Write-Host "pre-job: E: ${freeGB}GB free, $target ${sizeGB}GB; keeping"
}
exit 0
```

## Upkeep

- The runner program updates itself.
- If a build ever misbehaves because of old files, delete the
  `CARGO_TARGET_DIR` folder on that runner.
- Snapshot a VM before a risky change, and delete the snapshot once the change
  works. A snapshot keeps every block it covers, including deleted build
  caches: the Linux image grew to 151.8 GiB with three internal snapshots,
  and fell to 45.2 GiB once they were deleted.
