Add one `.toml` file per city Consumer Confidence Report (CCR) in this folder.
Example: `data/cities/oklahoma_city.toml`

id = "oklahoma_city"
name = "Oklahoma City"
utility = "City Water Utility"
pwsid = "OK0000000"
population = 100000
source_water = "Surface water / groundwater"
year = 2025
source = "https://example.gov/ccr-2025.pdf"

[[reading]]
standard = "lead"
value = 2.0
unit = "ppb"
basis = "90th percentile"
