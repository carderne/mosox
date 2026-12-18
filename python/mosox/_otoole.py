"""Reading otoole's `config.yaml`, which needs PyYAML (installed with otoole)"""

import importlib
from collections.abc import Mapping
from os import PathLike
from pathlib import Path
from typing import Any, Literal

Config = str | PathLike[str] | Mapping[str, Mapping[str, Any]]
"""An otoole config: the path to its `config.yaml`, or the file as loaded"""


def load(config: Config) -> Mapping[str, Mapping[str, Any]]:
    if isinstance(config, Mapping):
        return config
    try:
        # Imported by name, as PyYAML is optional
        yaml = importlib.import_module("yaml")
    except ImportError as e:
        raise ImportError(
            "reading an otoole config needs PyYAML (installed with otoole), or pass the config as a dict"
        ) from e
    return yaml.safe_load(Path(config).read_text())


def results(config: Mapping[str, Mapping[str, Any]]) -> dict[str, Mapping[str, Any]]:
    return {name: d for name, d in config.items() if d.get("type") == "result"}


def columns(indices: list[str]) -> list[str]:
    """Index column names as otoole writes them: the first repeat of a set gets a `_` prefix,
    eg `REGION, _REGION` (as `otoole.results.results.rename_duplicate_column`)"""
    columns = list(indices)
    seen: set[str] = set()
    for i, name in enumerate(columns):
        if name in seen:
            columns[i] = "_" + name
            break
        seen.add(name)
    return columns


def dtype(config: Mapping[str, Mapping[str, Any]], set_name: str) -> Literal["int64", "float64", "str"]:
    """The pandas dtype for a set's members, as otoole casts them"""
    match config.get(set_name, {}).get("dtype"):
        case "int":
            return "int64"
        case "float":
            return "float64"
        case _:
            return "str"
