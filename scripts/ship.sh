#!/usr/bin/env bash
# ship — one command for a release: checks, version bump, push, GitHub build, verification.
#   ship            next patch version (1.0.0 → 1.0.1)
#   ship minor      1.0.3 → 1.1.0
#   ship major      1.4.2 → 2.0.0
#   ship 1.2.0      exact version
#   ship --dry      only checks and shows what would happen
# Uncommitted changes go into the release commit.
set -euo pipefail

REPO="hurbatushka/dictt"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"

say()  { printf '\n\033[1;33m▸ %s\033[0m\n' "$*"; }
ok()   { printf '\033[32m  ✓ %s\033[0m\n' "$*"; }
fail() { printf '\n\033[1;31m✗ %s\033[0m\n' "$*" >&2; exit 1; }

DRY=0; ARG="patch"
for a in "$@"; do
  case "$a" in
    --dry|-n) DRY=1 ;;
    *) ARG="$a" ;;
  esac
done

command -v gh >/dev/null || fail "Нет gh: brew install gh, затем gh auth login"
gh auth status >/dev/null 2>&1 || fail "gh не вошёл в GitHub: gh auth login"
[ "$(git branch --show-current)" = "main" ] || fail "Нужна ветка main"

say "Свежая версия с GitHub"
DIRTY=$(git status --porcelain)
[ -n "$DIRTY" ] && echo "  несохранённые правки войдут в выпуск:" && sed 's/^/    /' <<<"$DIRTY"
# правки откладываются на время подтягивания и возвращаются обратно
if ! git pull -q --ff-only --autostash origin main; then
  git stash list | grep -q autostash && echo "  ваши правки целы: git stash list → git stash pop"
  fail "Не удалось подтянуть main: на GitHub изменены те же места, что и у вас. Нужно разобраться вручную"
fi
ok "main актуальна, правки на месте"

# секреты не должны попасть в публичный репозиторий
SECRETS=$(git status --porcelain --untracked-files=all | cut -c4- | grep -Ei '(^|/)\.env|\.(pem|key|p12|p8|cer|keystore)$|secret|credential|password' || true)
[ -n "$SECRETS" ] && { sed 's/^/    /' <<<"$SECRETS"; fail "Похоже на ключи или пароли: уберите эти файлы или добавьте их в .gitignore"; }

CUR=$(python3 -c 'import json;print(json.load(open("package.json"))["version"])')
NEXT=$(python3 - "$CUR" "$ARG" <<'PY'
import re, sys
cur, arg = sys.argv[1], sys.argv[2]
ma, mi, pa = map(int, cur.split("."))
if re.fullmatch(r"\d+\.\d+\.\d+", arg): print(arg)
elif arg == "major": print(f"{ma+1}.0.0")
elif arg == "minor": print(f"{ma}.{mi+1}.0")
elif arg == "patch": print(f"{ma}.{mi}.{pa+1}")
else: sys.exit(f"непонятная версия: {arg}")
PY
) || fail "Версия: patch, minor, major или число вида 1.2.3"
TAG="v$NEXT"
git rev-parse -q --verify "refs/tags/$TAG" >/dev/null && fail "$TAG уже есть"
gh release view "$TAG" -R "$REPO" >/dev/null 2>&1 && fail "Релиз $TAG уже есть на GitHub"
echo "  $CUR → $NEXT"
# the list of new features goes into the release and into the app's update window
NEWS="docs/releases/$NEXT.md"
[ -s "$NEWS" ] || fail "Напишите, что нового в $NEXT: $NEWS (список, его покажет окно обновления)"
ok "что нового: $NEWS"

say "Проверки (TypeScript, Biome, тесты Rust)"
bunx tsc --noEmit -p . || fail "TypeScript нашёл ошибки"
bunx biome check src >/dev/null || { bunx biome check src | tail -20; fail "Biome нашёл ошибки"; }
bun run build >/dev/null || fail "Интерфейс не собирается"
if (cd src-tauri && cargo metadata --offline --format-version 1 >/dev/null 2>&1); then
  (cd src-tauri && cargo test --lib -q 2>&1 | tail -3) || fail "Тесты Rust не прошли"
  ok "всё чисто"
else
  # a new dependency is not downloaded yet (tinyasr is ~700 MB): GitHub runs the same tests on
  # Mac and Windows anyway, and nothing is published until they pass
  ok "интерфейс чист; Rust проверит GitHub (новые зависимости ещё не скачаны на этот Mac)"
fi

if [ "$DRY" = 1 ]; then
  say "Пробный запуск: дальше выпустил бы $TAG"
  git status --short
  exit 0
fi

say "Версия $NEXT, коммит и отправка"
python3 - "$CUR" "$NEXT" <<'PY'
import re, sys
cur, new = sys.argv[1], sys.argv[2]
def sub(path, old, rep, count=1):
    s = open(path).read()
    if old not in s: sys.exit(f"{path}: не нашёл {old!r}")
    open(path, "w").write(s.replace(old, rep, count))
sub("package.json", f'"version": "{cur}"', f'"version": "{new}"')
sub("src-tauri/tauri.conf.json", f'"version": "{cur}"', f'"version": "{new}"')
sub("src-tauri/Cargo.toml", f'\nversion = "{cur}"', f'\nversion = "{new}"')
sub("src-tauri/Cargo.lock", f'name = "dictt"\nversion = "{cur}"', f'name = "dictt"\nversion = "{new}"')
PY
git add -A
git commit -q -m "Release $NEXT"
git push -q origin main
SHA=$(git rev-parse HEAD)
ok "отправлено $(git rev-parse --short HEAD)"

# waits for a workflow run of this commit, prints its id
run_of() {
  local wf="$1" id=""
  for _ in $(seq 1 60); do
    id=$(gh run list -R "$REPO" --workflow "$wf" --commit "$SHA" -L 1 --json databaseId -q '.[0].databaseId' 2>/dev/null || true)
    [ -n "$id" ] && { echo "$id"; return 0; }
    sleep 5
  done
  return 1
}

say "Проверка и сборка одновременно (GitHub, ~25 мин)"
echo "  релиз собирается скрытым черновиком: пользователи его не увидят, пока всё не пройдёт"
git tag "$TAG"
git push -q origin "$TAG"
CHECK=$(run_of Check) || fail "Проверка на GitHub не запустилась"
RELEASE=$(run_of Release) || fail "Сборка релиза не запустилась"
echo "  проверка: https://github.com/$REPO/actions/runs/$CHECK"
echo "  сборка:   https://github.com/$REPO/actions/runs/$RELEASE"
# both runs are watched at once; the first failure stops everything
gh run watch "$CHECK" -R "$REPO" --exit-status --interval 30 >/dev/null 2>&1 & W1=$!
gh run watch "$RELEASE" -R "$REPO" --exit-status --interval 30 >/dev/null 2>&1 & W2=$!
CHECK_OK=1; RELEASE_OK=1
wait $W1 || CHECK_OK=0
[ "$CHECK_OK" = 1 ] && ok "Mac и Windows: тесты прошли"
wait $W2 || RELEASE_OK=0
if [ "$CHECK_OK" = 0 ] || [ "$RELEASE_OK" = 0 ]; then
  [ "$CHECK_OK" = 0 ] && gh run view "$CHECK" -R "$REPO" --json jobs -q '.jobs[] | "  проверка · \(.name): \(.conclusion)"' || true
  [ "$RELEASE_OK" = 0 ] && gh run view "$RELEASE" -R "$REPO" --json jobs -q '.jobs[] | "  сборка · \(.name): \(.conclusion)"' || true
  # a run cancelled by GitHub (no free machine) is not a code problem
  fail "Не прошло, релиз $TAG остался скрытым черновиком и пользователям не ушёл. Если GitHub просто отменил задачу, перезапустите её по ссылке выше и затем: gh release edit $TAG -R $REPO --draft=false --latest"
fi
ok "собрано и подписано"

say "Проверка черновика"
NEED=("dictt_${NEXT}_aarch64.dmg" "dictt_${NEXT}_x64.dmg" "dictt_${NEXT}_x64-setup.exe"
      "dictt_${NEXT}_x64-offline-setup.exe" "dictt_aarch64.app.tar.gz" "dictt_x64.app.tar.gz" "latest.json")
HAVE=$(gh release view "$TAG" -R "$REPO" --json assets -q '.assets[].name')
for f in "${NEED[@]}"; do grep -qxF "$f" <<<"$HAVE" || fail "В черновике нет $f, релиз не опубликован"; done
ok "все установщики на месте"

say "Публикация"
gh release edit "$TAG" -R "$REPO" --draft=false --latest >/dev/null || fail "Не удалось опубликовать черновик $TAG"
MANIFEST=""
for _ in $(seq 1 12); do
  MANIFEST=$(curl -fsSL "https://github.com/$REPO/releases/latest/download/latest.json" 2>/dev/null || true)
  grep -q "\"$NEXT\"" <<<"$MANIFEST" && break
  sleep 5
done
MANIFEST="$MANIFEST" python3 - "$NEXT" <<'PY' || fail "Опубликовано, но latest.json неполный: обновление может не прийти"
import json, os, sys
d = json.loads(os.environ["MANIFEST"]); want = sys.argv[1]
need = {"darwin-aarch64", "darwin-x86_64", "windows-x86_64"}
assert d["version"] == want, f"версия {d['version']}, а не {want}"
missing = need - set(d["platforms"])
assert not missing, f"нет {missing}"
assert all(p.get("signature") for p in d["platforms"].values()), "нет подписи"
PY
ok "обновление видят Mac (M1–M4, Intel) и Windows"

printf '\n\033[1;32m✅ Всё готово: dictt %s опубликован.\033[0m\n' "$NEXT"
echo "   Открой dictt → «О приложении» → «Проверить» → «Установить и перезапустить»."
echo "   https://github.com/$REPO/releases/tag/$TAG"
