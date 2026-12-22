#!/usr/bin/env python3
"""Falla si un enlace interno de los Markdown versionados no existe."""
import os
import re
import subprocess
import sys
from urllib.parse import unquote

os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
files = subprocess.check_output(["git", "ls-files", "*.md"], text=True).splitlines()
broken = 0
for path in filter(os.path.exists, files):
    in_code = False
    with open(path, encoding="utf-8") as f:
        for number, line in enumerate(f, 1):
            if line.lstrip().startswith(("```", "~~~")):
                in_code = not in_code
                continue
            if in_code:
                continue
            line = re.sub(r"`[^`]*`", "", line)
            links = re.findall(r"\]\(([^)\s]+)[^)]*\)", line)
            links += re.findall(r'(?:src|href)="([^"]+)"', line)
            for link in links:
                if re.match(r"[a-z]+:|#", link):
                    continue
                target = os.path.join(os.path.dirname(path), unquote(link.split("#")[0]))
                if not os.path.exists(target):
                    print(f"{path}:{number}: {link}")
                    broken += 1
print(f"Enlaces internos rotos: {broken}")
sys.exit(broken > 0)
