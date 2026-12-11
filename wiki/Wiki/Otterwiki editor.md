# Otterwiki editor

Otterwiki is the wiki editor. It runs in a container on Mikey's Fedora laptop and works on a copy of the wiki: every save becomes a commit, and once a minute a sync sends new commits to GitHub and brings GitHub's changes back, so pages Claude writes appear in it within a minute or two. Only the laptop can reach it, at `http://localhost:8080`.

The setup files are `_tools/editor/compose.yaml`, `_tools/editor/wiki-sync.sh` and `_tools/editor/env.example` in the repo.

## How it sees only the pages

The pages are in the `wiki/` folder of the hub repo, next to the site tools and the skills. Otterwiki shows every Markdown file of its repo as a page, from the top of the repo, so it cannot open the hub repo directly. Since November 30, 2026, when the pages moved into `wiki/`, that made every page show as `wiki/Home` and so on, and links between pages failed.

So the container keeps two copies. One is a full copy of the hub repo, which Otterwiki never sees. The other is Otterwiki's own repo, which holds only the `wiki/` folder, with its history. Once a minute, `wiki-sync.sh` copies GitHub's changes into Otterwiki's repo and Otterwiki's saves into the hub repo, under `wiki/`, and pushes them. The page history in Otterwiki starts on November 30, 2026, the day of the move.

## First-time setup

1. Make a GitHub token. On GitHub, open Settings, then Developer settings, Personal access tokens, Fine-grained tokens, and Generate new token. Name it "Otterwiki", choose the longest expiration offered, and under Repository access choose Only select repositories and pick `nowmichaelclark/hub`. Under Permissions, set Contents to Read and write. Generate it and copy it.
2. Install the compose tool, once: `sudo dnf install podman-compose`
3. Make a folder and fetch the three setup files:

```sh
mkdir -p ~/wiki-editor && cd ~/wiki-editor
curl -fsSLO https://raw.githubusercontent.com/nowmichaelclark/hub/main/_tools/editor/compose.yaml
curl -fsSLO https://raw.githubusercontent.com/nowmichaelclark/hub/main/_tools/editor/wiki-sync.sh
curl -fsSL -o .env https://raw.githubusercontent.com/nowmichaelclark/hub/main/_tools/editor/env.example
```

4. Open `.env` in a text editor (`nano .env`), paste the token after `GITHUB_TOKEN=`, and save.
5. Start it: `podman compose up -d`. The first start downloads Otterwiki and the wiki, which takes a minute.
6. Open `http://localhost:8080`, choose Register, and make an account. The first account is the admin, and only signed-in accounts can edit.
7. To have it start by itself after a reboot: `systemctl --user enable --now podman-restart.service`

## Moving from the old setup

If the editor was set up before December 2026, it still opens the whole repo. Move it to the new setup once:

1. Copy any page you changed in the editor and that is not on GitHub yet into a text file.
2. `cd ~/wiki-editor && podman compose down -v`. This deletes the old local copy and the account.
3. Fetch `compose.yaml` and `wiki-sync.sh` again, with the first three commands in step 3 above. Keep the `.env` file with the token: do not fetch `env.example` over it.
4. `podman compose up -d`, then register again, as in step 6 above.

## Everyday use

- Edit and save as normal. The change is on GitHub within a minute, and on the website a few minutes after that.
- Upload images, audio and other files with the Attachments button on a page. They are committed with the page.
- To stop it: `cd ~/wiki-editor && podman compose down`. Nothing is lost; the wiki is on GitHub and in a podman volume.
- To update Otterwiki: `cd ~/wiki-editor && podman compose pull && podman compose up -d`.

## When something goes wrong

- **A page I just saved isn't on GitHub.** The push failed, usually because GitHub had a newer change. The next sync, within a minute, merges the two and pushes. If the same lines were changed in both places, the sync can't merge them: it stops, and `podman compose logs` says "wiki-sync: an edit here clashes with one on GitHub". Copy your version of the page into a text file, start over (below), and paste it back in.
- **"this git has no 'git subtree'" in the logs.** The Otterwiki image changed and lost a part of git that the sync needs. Ask Claude to change the sync.
- **"Permission denied" or "Authentication failed" in the logs.** The token has expired or lacks Contents: Read and write. Make a new one, put it in `.env`, and run `podman compose up -d` again.
- **Start over completely:** `podman compose down -v` deletes the local copies and the account, and the next `podman compose up -d` clones the wiki again from GitHub.
