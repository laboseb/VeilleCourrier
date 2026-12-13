import asyncio, glob, os
from playwright.async_api import async_playwright
async def main():
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path='/usr/bin/google-chrome', args=['--no-sandbox'])
        pg = await b.new_page(device_scale_factor=2, viewport={'width':1200,'height':900})
        for f in sorted(glob.glob('/home/claude/vues/*.html')):
            await pg.goto('file://'+f); await pg.wait_for_timeout(150)
            el = await pg.query_selector('#s'); await el.screenshot(path=f[:-5]+'.png', omit_background=True)
        await b.close()
asyncio.run(main())
