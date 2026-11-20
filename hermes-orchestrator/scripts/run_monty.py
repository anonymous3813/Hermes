from pydantic_monty import Monty

code = """
kcal = nutrition('chocolate bar')['kcal']
hours = kcal * 4184 / (bulb_watts * 3600)
print(f'a chocolate bar powers a {bulb_watts} W bulb for {hours:.1f} hours')
"""

with Monty() as pool, pool.checkout() as session:
    session.feed_run(
        code,
        inputs={'bulb_watts': 10},
        external_lookup={'nutrition': lambda food: {'kcal': 230}},
    )
        #> a chocolate bar powers a 10 W bulb for 26.7 hours