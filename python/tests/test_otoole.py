"""otoole interop. Tests needing PyYAML or otoole skip without them (`uv run --with otoole pytest`).

The round trip against `otoole results glpk` also needs a checkout of
https://github.com/OSeMOSYS/simplicity in `MOSOX_SIMPLICITY`, and `glpsol` on the path."""

import math
import os
import shutil
import subprocess
from pathlib import Path

import pandas as pd
import pyarrow as pa
import pytest

import mosox

EXAMPLES = Path(__file__).parents[2] / "examples"
TRANSPORT = mosox.Model.from_file(EXAMPLES / "2d_params/model.mod")
STATS = mosox.Stats(1, 1, 1, 0.0, 0.0)

CONFIG = {
    "REGION": {"type": "set", "dtype": "str"},
    "YEAR": {"type": "set", "dtype": "int"},
    "FUEL": {"type": "set", "dtype": "str"},
    "Trade": {"type": "result", "indices": ["REGION", "REGION", "FUEL", "YEAR"], "dtype": "float", "default": 0},
    "Total": {"type": "result", "indices": ["REGION"], "dtype": "float", "default": 0},
    "Calculated": {"type": "result", "indices": ["REGION"], "dtype": "float", "default": 0},
    "Rate": {"type": "param", "indices": ["REGION"], "dtype": "float", "default": 0},
}

CONFIG_YAML = """\
REGION:
    dtype: str
    type: set
Total:
    indices: [REGION]
    type: result
    dtype: float
    default: 0
"""


def solution() -> mosox.Solution:
    trade = pa.table(
        {
            "r": ["A", "A"],
            "rr": ["A", "B"],
            "FUEL": ["F", "F"],
            "YEAR": [2020, 2021],
            "VALUE": [-0.0, 1.5],
            "MARGINAL": [0.0, 2.0],
        }
    )
    total = pa.table({"REGION": ["A"], "VALUE": [3.0], "MARGINAL": [0.0]})
    other = pa.table({"VALUE": [1.0], "MARGINAL": [0.0]})
    return mosox.Solution("optimal", 1.0, STATS, {"Trade": trade, "Total": total, "Other": other}, {})


def test_to_otoole() -> None:
    results = solution().to_otoole(CONFIG)
    # Only results in the config, and not those otoole would calculate
    assert list(results) == ["Total", "Trade"]
    trade = results["Trade"]
    assert list(trade.index.names) == ["REGION", "_REGION", "FUEL", "YEAR"]
    assert list(trade.columns) == ["VALUE"]
    assert [math.copysign(1, v) for v in trade["VALUE"]] == [1, 1]
    assert trade.index.get_level_values("YEAR").dtype == "int64"
    # The solution itself is unchanged
    assert list(solution()["Trade"].columns) == ["r", "rr", "FUEL", "YEAR", "VALUE", "MARGINAL"]


def test_to_otoole_index_mismatch() -> None:
    config = {**CONFIG, "Total": {**CONFIG["Total"], "indices": ["REGION", "YEAR"]}}
    with pytest.raises(ValueError, match="Total has 1 index columns, but 2"):
        solution().to_otoole(config)


def test_write_otoole(tmp_path: Path) -> None:
    solution().write_otoole(tmp_path, CONFIG)
    assert sorted(p.name for p in tmp_path.iterdir()) == ["Total.csv", "Trade.csv"]
    assert (tmp_path / "Trade.csv").read_text() == ("REGION,_REGION,FUEL,YEAR,VALUE\nA,A,F,2020,0.0\nA,B,F,2021,1.5\n")


def test_config_from_yaml(tmp_path: Path) -> None:
    pytest.importorskip("yaml")
    (tmp_path / "config.yaml").write_text(CONFIG_YAML)
    assert list(solution().to_otoole(tmp_path / "config.yaml")) == ["Total"]


def test_otoole_results() -> None:
    config = {"ship": {"type": "result", "indices": ["PLANTS", "WAREHOUSES"]}, "Missing": {"type": "result"}}
    assert TRANSPORT.otoole_results(config) == ["ship"]
    keep = TRANSPORT.otoole_results(config)
    assert list(TRANSPORT.solve(keep=keep).variables) == ["ship"]


def test_to_dat(tmp_path: Path) -> None:
    cost = pd.DataFrame({"i": ["P2"], "j": ["W3"], "v": [1.25]})
    data = mosox.Data().update({"supply": {"P1": 400}, "cost": cost})
    dat = TRANSPORT.to_dat(data)
    assert dat.startswith("# Data file written by mosox\nset PLANTS :=\nP1\nP2\n;\n")
    assert "P2 W3 1.25\n" in dat and dat.endswith("end;\n")
    # Reads back to the same problem
    (tmp_path / "data.dat").write_text(dat)
    assert TRANSPORT.to_mps(mosox.Data.from_dat(tmp_path / "data.dat")) == TRANSPORT.to_mps(data)


def test_to_dat_unwritable() -> None:
    with pytest.raises(mosox.MosoxError, match="can't be written to a .dat file"):
        TRANSPORT.to_dat({"PLANTS": ["P 1", "P2"]})


SIMPLICITY = os.environ.get("MOSOX_SIMPLICITY")


@pytest.mark.skipif(not SIMPLICITY or not shutil.which("glpsol"), reason="needs MOSOX_SIMPLICITY and glpsol")
def test_simplicity_round_trip(tmp_path: Path) -> None:
    otoole = pytest.importorskip("otoole")
    root = Path(str(SIMPLICITY))
    config = root / "config.yaml"
    model = mosox.Model.from_file(root / "OSeMOSYS.txt")
    data = mosox.Data.from_otoole(*otoole.read(str(config), "csv", str(root / "data")))

    # The reference: otoole's datafile, glpsol, then `otoole results glpk`
    otoole.convert(str(config), "csv", "datafile", str(root / "data"), str(tmp_path / "data.txt"))
    (tmp_path / "results").mkdir()  # the model writes SelectedResults.csv here
    glpsol = ["glpsol", "-m", str(root / "OSeMOSYS.txt"), "-d", "data.txt", "--wglp", "model.lp", "--write", "sol"]
    subprocess.run(glpsol, cwd=tmp_path, check=True, capture_output=True)
    otoole.convert_results(
        str(config), "glpk", "csv", str(tmp_path / "sol"), str(tmp_path / "ref"),
        "csv", str(root / "data"), glpk_model=str(tmp_path / "model.lp"),
    )  # fmt: skip

    solution = model.solve(data, keep=model.otoole_results(config))
    solution.write_otoole(tmp_path / "out", config)
    ref = {p.stem: pd.read_csv(p) for p in sorted((tmp_path / "ref").iterdir())}
    out = {p.stem: pd.read_csv(p) for p in sorted((tmp_path / "out").iterdir())}
    assert list(out) == list(ref)

    sol = (tmp_path / "sol").read_text().splitlines()
    glpk_objective = float(next(line for line in sol if line.startswith("c Objective")).split()[4])
    assert solution.objective == pytest.approx(glpk_objective, rel=1e-6)
    # Costs and emissions are the same at any optimum; quantities (eg NewCapacity) depend on the vertex
    strict = {
        "TotalDiscountedCost", "AnnualEmissions", "CapitalInvestment", "AnnualFixedOperatingCost",
        "AnnualVariableOperatingCost", "DiscountedSalvageValue", "SalvageValue",
        "DiscountedTechnologyEmissionsPenalty", "AnnualTechnologyEmission", "AnnualTechnologyEmissionByMode",
    }  # fmt: skip
    for name, expected in ref.items():
        actual = out[name]
        assert list(actual.columns) == list(expected.columns), name
        index = list(expected.columns[:-1])
        pd.testing.assert_frame_equal(actual[index], expected[index], obj=name)
        if name in strict:
            pd.testing.assert_series_equal(actual["VALUE"], expected["VALUE"], rtol=1e-6, atol=1e-6, obj=name)
        assert not any(v == 0 and math.copysign(1, v) < 0 for v in actual["VALUE"]), f"-0.0 in {name}"

    # Data back out to a .dat file, read by otoole and glpsol
    (tmp_path / "mosox.dat").write_text(model.to_dat(data))
    again = mosox.Data.from_otoole(*otoole.read(str(config), "datafile", str(tmp_path / "mosox.dat")))
    assert model.solve(again).objective == pytest.approx(solution.objective, rel=1e-9)
