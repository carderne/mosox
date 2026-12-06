NAME model
ROWS
E CapacityBalance[gas,2020]
E CapacityBalance[gas,2021]
E CapacityBalance[gas,2022]
E CapacityBalance[gas,2023]
E CapacityBalance[gas,2024]
E CapacityBalance[solar,2020]
E CapacityBalance[solar,2021]
E CapacityBalance[solar,2022]
E CapacityBalance[solar,2023]
E CapacityBalance[solar,2024]
E Retirement[gas,2020,2024]
E Retirement[gas,2021,2025]
E Retirement[gas,2022,2026]
E Retirement[gas,2023,2027]
E Retirement[gas,2024,2028]
E Retirement[solar,2020,2023]
E Retirement[solar,2021,2024]
E Retirement[solar,2022,2025]
E Retirement[solar,2023,2026]
E Retirement[solar,2024,2027]
G MeetDemand[2020]
G MeetDemand[2021]
G MeetDemand[2022]
G MeetDemand[2023]
G MeetDemand[2024]
N cost
COLUMNS
Capacity[gas,2020] CapacityBalance[gas,2020] 1
Capacity[gas,2020] MeetDemand[2020] 1
Capacity[gas,2020] cost 0.06
Capacity[gas,2021] CapacityBalance[gas,2021] 1
Capacity[gas,2021] MeetDemand[2021] 1
Capacity[gas,2021] cost 0.06
Capacity[gas,2022] CapacityBalance[gas,2022] 1
Capacity[gas,2022] MeetDemand[2022] 1
Capacity[gas,2022] cost 0.06
Capacity[gas,2023] CapacityBalance[gas,2023] 1
Capacity[gas,2023] MeetDemand[2023] 1
Capacity[gas,2023] cost 0.06
Capacity[gas,2024] CapacityBalance[gas,2024] 1
Capacity[gas,2024] MeetDemand[2024] 1
Capacity[gas,2024] cost 0.06
Capacity[solar,2020] CapacityBalance[solar,2020] 1
Capacity[solar,2020] MeetDemand[2020] 1
Capacity[solar,2020] cost 0.06
Capacity[solar,2021] CapacityBalance[solar,2021] 1
Capacity[solar,2021] MeetDemand[2021] 1
Capacity[solar,2021] cost 0.06
Capacity[solar,2022] CapacityBalance[solar,2022] 1
Capacity[solar,2022] MeetDemand[2022] 1
Capacity[solar,2022] cost 0.06
Capacity[solar,2023] CapacityBalance[solar,2023] 1
Capacity[solar,2023] MeetDemand[2023] 1
Capacity[solar,2023] cost 0.06
Capacity[solar,2024] CapacityBalance[solar,2024] 1
Capacity[solar,2024] MeetDemand[2024] 1
Capacity[solar,2024] cost 0.06
NewCap[gas,2020] CapacityBalance[gas,2020] -1
NewCap[gas,2020] CapacityBalance[gas,2021] -1
NewCap[gas,2020] CapacityBalance[gas,2022] -0.987867966
NewCap[gas,2020] CapacityBalance[gas,2023] -0.810288568
NewCap[gas,2020] Retirement[gas,2020,2024] -1
NewCap[gas,2020] cost 800
NewCap[gas,2021] CapacityBalance[gas,2021] -1
NewCap[gas,2021] CapacityBalance[gas,2022] -1
NewCap[gas,2021] CapacityBalance[gas,2023] -0.987867966
NewCap[gas,2021] CapacityBalance[gas,2024] -0.810288568
NewCap[gas,2021] Retirement[gas,2021,2025] -1
NewCap[gas,2021] cost 761.9047619
NewCap[gas,2022] CapacityBalance[gas,2022] -1
NewCap[gas,2022] CapacityBalance[gas,2023] -1
NewCap[gas,2022] CapacityBalance[gas,2024] -0.987867966
NewCap[gas,2022] Retirement[gas,2022,2026] -1
NewCap[gas,2022] cost 725.62358277
NewCap[gas,2023] CapacityBalance[gas,2023] -1
NewCap[gas,2023] CapacityBalance[gas,2024] -1
NewCap[gas,2023] Retirement[gas,2023,2027] -1
NewCap[gas,2023] cost 691.07007883
NewCap[gas,2024] CapacityBalance[gas,2024] -1
NewCap[gas,2024] Retirement[gas,2024,2028] -1
NewCap[gas,2024] cost 658.16197983
NewCap[solar,2020] CapacityBalance[solar,2020] -1
NewCap[solar,2020] CapacityBalance[solar,2021] -1
NewCap[solar,2020] CapacityBalance[solar,2022] -0.917157288
NewCap[solar,2020] Retirement[solar,2020,2023] -1
NewCap[solar,2020] cost 1000
NewCap[solar,2021] CapacityBalance[solar,2021] -1
NewCap[solar,2021] CapacityBalance[solar,2022] -1
NewCap[solar,2021] CapacityBalance[solar,2023] -0.917157288
NewCap[solar,2021] Retirement[solar,2021,2024] -1
NewCap[solar,2021] cost 857.14285714
NewCap[solar,2022] CapacityBalance[solar,2022] -1
NewCap[solar,2022] CapacityBalance[solar,2023] -1
NewCap[solar,2022] CapacityBalance[solar,2024] -0.917157288
NewCap[solar,2022] Retirement[solar,2022,2025] -1
NewCap[solar,2022] cost 734.69387755
NewCap[solar,2023] CapacityBalance[solar,2023] -1
NewCap[solar,2023] CapacityBalance[solar,2024] -1
NewCap[solar,2023] Retirement[solar,2023,2026] -1
NewCap[solar,2023] cost 629.73760933
NewCap[solar,2024] CapacityBalance[solar,2024] -1
NewCap[solar,2024] Retirement[solar,2024,2027] -1
NewCap[solar,2024] cost 539.77509371
Retired[gas,2020,2024] Retirement[gas,2020,2024] 1
Retired[gas,2021,2025] Retirement[gas,2021,2025] 1
Retired[gas,2022,2026] Retirement[gas,2022,2026] 1
Retired[gas,2023,2027] Retirement[gas,2023,2027] 1
Retired[gas,2024,2028] Retirement[gas,2024,2028] 1
Retired[solar,2020,2023] Retirement[solar,2020,2023] 1
Retired[solar,2021,2024] Retirement[solar,2021,2024] 1
Retired[solar,2022,2025] Retirement[solar,2022,2025] 1
Retired[solar,2023,2026] Retirement[solar,2023,2026] 1
Retired[solar,2024,2027] Retirement[solar,2024,2027] 1
RHS
RHS1 CapacityBalance[gas,2020] 8
RHS1 CapacityBalance[gas,2021] 8
RHS1 CapacityBalance[gas,2022] 8
RHS1 CapacityBalance[gas,2023] 8
RHS1 CapacityBalance[gas,2024] 8
RHS1 MeetDemand[2020] 10
RHS1 MeetDemand[2021] 14
RHS1 MeetDemand[2022] 18
RHS1 MeetDemand[2023] 22
RHS1 MeetDemand[2024] 26
BOUNDS
LO BND1 Capacity[gas,2020] 5
LO BND1 Capacity[gas,2021] 5
LO BND1 Capacity[gas,2022] 5
LO BND1 Capacity[gas,2023] 5
LO BND1 Capacity[gas,2024] 5
UP BND1 Capacity[gas,2020] 1000
UP BND1 Capacity[gas,2021] 1000
UP BND1 Capacity[gas,2022] 1000
UP BND1 Capacity[gas,2023] 1000
UP BND1 Capacity[gas,2024] 1000
UP BND1 Capacity[solar,2020] 500
UP BND1 Capacity[solar,2021] 500
UP BND1 Capacity[solar,2022] 500
UP BND1 Capacity[solar,2023] 500
UP BND1 Capacity[solar,2024] 500
UP BND1 NewCap[gas,2020] 8
UP BND1 NewCap[gas,2021] 8.8
UP BND1 NewCap[gas,2022] 9.68
UP BND1 NewCap[gas,2023] 10.648
UP BND1 NewCap[gas,2024] 11.7128
UP BND1 NewCap[solar,2020] 6
UP BND1 NewCap[solar,2021] 6.6
UP BND1 NewCap[solar,2022] 7.26
UP BND1 NewCap[solar,2023] 7.986
UP BND1 NewCap[solar,2024] 8.7846
ENDATA
