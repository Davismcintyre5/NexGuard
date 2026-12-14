const sharp = require('sharp');
const fs = require('fs');
const path = require('path');
const { execSync } = require('child_process');

const SVG_PATH = path.join(__dirname, '../icon.svg');
const ICONS_DIR = path.join(__dirname, '../ui/src-tauri/icons');

// Ensure the output directory exists
if (!fs.existsSync(ICONS_DIR)) {
    fs.mkdirSync(ICONS_DIR, { recursive: true });
}

// The sizes Tauri requires
const SIZES = [32, 128, 128, 256, 512];

async function generatePngs() {
    console.log('Generating PNGs...');
    for (const size of SIZES) {
        const outputPath = path.join(ICONS_DIR, `${size}x${size}.png`);
        await sharp(SVG_PATH)
            .resize(size, size)
            .png()
            .toFile(outputPath);
        console.log(`Created ${size}x${size}.png`);
    }

    // Generate standard Tauri icon.png
    await sharp(SVG_PATH).resize(512, 512).png().toFile(path.join(ICONS_DIR, 'icon.png'));
    
    // Generate 128x128@2x.png (for retina displays)
    await sharp(SVG_PATH).resize(256, 256).png().toFile(path.join(ICONS_DIR, '128x128@2x.png'));
    
    console.log('PNGs generated successfully.');
}

async function generateIco() {
    console.log('Generating ICO...');
    // Sharp doesn't natively support .ico, so we use a quick script or CLI
    // Since we have the pngs, we can use a simple tool. 
    // For a pure JS approach without external binaries:
    const { default: pngToIco } = await import('png-to-ico');
    const pngPaths = SIZES.filter(s => s <= 256).map(size => path.join(ICONS_DIR, `${size}x${size}.png`));
    
    const buf = await pngToIco(pngPaths);
    fs.writeFileSync(path.join(ICONS_DIR, 'icon.ico'), buf);
    console.log('ICO generated successfully.');
}

async function generateIcns() {
    console.log('Generating ICNS...');
    // For Mac, Tauri expects an icon.icns file.
    // We can use a package like 'png2icons' or just rely on Tauri's default if on Windows.
    // For a cross-platform script, we use the 'png2icons' library.
    const png2icons = require('png2icons');
    const input = fs.readFileSync(path.join(ICONS_DIR, '512x512.png'));
    const output = png2icons.createICNS(input, png2icons.BICUBIC, 0);
    if (output) {
        fs.writeFileSync(path.join(ICONS_DIR, 'icon.icns'), output);
        console.log('ICNS generated successfully.');
    }
}

async function main() {
    try {
        await generatePngs();
        await generateIco();
        await generateIcns();
        console.log('All assets generated successfully!');
    } catch (err) {
        console.error('Error generating assets:', err);
    }
}

main();