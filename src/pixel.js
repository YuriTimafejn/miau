// Pixel style: the same vector art, drawn small and shown large.
// One art source means a designer edits only the SVG.

const SOLID_ALPHA = 128;

export async function drawPixelated(svg, canvas) {
  const image = new Image();
  const source = new XMLSerializer().serializeToString(svg);
  image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(source)}`;
  await image.decode();

  const context = canvas.getContext("2d", { willReadFrequently: true });
  context.clearRect(0, 0, canvas.width, canvas.height);
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  hardenEdges(context, canvas);
}

// Removes half-transparent border pixels, which look blurry when enlarged.
function hardenEdges(context, canvas) {
  const frame = context.getImageData(0, 0, canvas.width, canvas.height);
  for (let alpha = 3; alpha < frame.data.length; alpha += 4) {
    frame.data[alpha] = frame.data[alpha] < SOLID_ALPHA ? 0 : 255;
  }
  context.putImageData(frame, 0, 0);
}
