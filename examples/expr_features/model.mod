# Small capacity expansion model exercising expression features:
# ** and ^, exp/log, min/max with arguments, ranges with computed bounds,
# setof with expressions in the result, and var bounds from expressions.

set YEARS;
set TECHS;

param Demand{y in YEARS};
param BaseCost{t in TECHS};
param LearningRate{t in TECHS};
param Lifetime{t in TECHS} integer, > 0;
param MaxBuild{t in TECHS};
param Existing{t in TECHS};
param DiscountRate := 0.05;

param FirstYear := min{y in YEARS} y;

# Cost falls by LearningRate each year: exp/log, and ** for discounting
param Cost{t in TECHS, y in YEARS} :=
    BaseCost[t] * exp(log(1 - LearningRate[t]) * (y - FirstYear));
param DiscountFactor{y in YEARS} := 1 / (1 + DiscountRate) ** (y - FirstYear);

# Ranges with computed bounds
set AGES{t in TECHS} := 0 .. (Lifetime[t] - 1);
set EVEN_AGES := 0 .. (max{t in TECHS} Lifetime[t]) by 2;

# Fraction of capacity surviving to age a, clamped to [0, 1] with two-argument min/max
param Survival{t in TECHS, a in AGES[t]} :=
    min(1, max(0, 1.2 - 0.3 * a ^ 1.5 / Lifetime[t]));

# setof with an expression in the result: (tech, build year, retirement year)
set RETIRE := setof{t in TECHS, y in YEARS} (t, y, y + Lifetime[t]);

# Bounds given by expressions
var NewCap{t in TECHS, y in YEARS} >= 0, <= MaxBuild[t] * 1.1 ** (y - FirstYear);
var Capacity{t in TECHS, y in YEARS} >= min(Existing[t], 5), <= if Existing[t] > 0 then 1000 else 500;
var Retired{(t, y, r) in RETIRE} >= 0;

minimize cost:
    sum{t in TECHS, y in YEARS} DiscountFactor[y] * Cost[t, y] * NewCap[t, y]
    + sum{t in TECHS, y in YEARS, a in EVEN_AGES} 0.01 * a * Capacity[t, y];

s.t. CapacityBalance{t in TECHS, y in YEARS}:
    Capacity[t, y] = Existing[t]
        + sum{y2 in YEARS, a in AGES[t]: y2 + a = y} Survival[t, a] * NewCap[t, y2];

s.t. MeetDemand{y in YEARS}: sum{t in TECHS} Capacity[t, y] >= Demand[y];

s.t. Retirement{(t, y, r) in RETIRE}: Retired[t, y, r] = NewCap[t, y];

data;

set YEARS := 2020 2021 2022 2023 2024;
set TECHS := solar gas;

param Demand := 2020 10 2021 14 2022 18 2023 22 2024 26;

param:   BaseCost LearningRate Lifetime MaxBuild Existing :=
  solar  1000     0.1          3        6        0
  gas    800      0            4        8        8;

end;
