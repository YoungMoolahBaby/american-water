Add one `.toml` file per city Consumer Confidence Report (CCR) in this folder.
Example: `data/cities/des_moines.toml`

id = "des_moines"
name = "Des Moines"
utility = "City Water Utility"
pwsid = "IA0000000"
population = 100000
source_water = "Surface water / groundwater"
year = 2025
source = "https://example.gov/ccr-2025.pdf"

[[reading]]
standard = "lead"
value = 2.0
unit = "ppb"
basis = "90th percentile"
