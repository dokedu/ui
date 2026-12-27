"""Snapshot the workspace's @dokedu/icons package for standalone Cargo builds."""
import json
from pathlib import Path

source = Path("../node_modules/@dokedu/icons/svg")
if not source.is_dir():
    raise SystemExit("Install the workspace packages with pnpm install --frozen-lockfile first.")

icons = {path.stem: path.read_text().strip() for path in sorted(source.glob("*.svg"))}
if not icons or "star" not in icons:
    raise SystemExit("Incomplete @dokedu/icons installation")
# The web Toggle fills the star when pressed.
icons["star-filled"] = icons["star"].replace('fill="none"', 'fill="currentColor"', 1)
print(json.dumps(icons, indent=2, sort_keys=True, ensure_ascii=False))