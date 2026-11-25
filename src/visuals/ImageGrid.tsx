import { useEffect, useRef } from "react";

interface Img {
  label: string;
  width: number;
  height: number;
  pixels: number[]; // grayscale 0..255, row-major
}

function GrayCanvas({ img }: { img: Img }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const ctx = ref.current?.getContext("2d");
    if (!ctx) return;
    const data = ctx.createImageData(img.width, img.height);
    for (let i = 0; i < img.width * img.height; i++) {
      const v = Math.max(0, Math.min(255, img.pixels[i] ?? 0));
      data.data.set([v, v, v, 255], i * 4);
    }
    ctx.putImageData(data, 0, 0);
  }, [img]);
  return <canvas ref={ref} width={img.width} height={img.height} className="gray" />;
}

/** Side-by-side grayscale images (e.g. before / after a pixel operation). */
export default function ImageGrid({ title, images }: { title?: string; images: Img[] }) {
  return (
    <div className="images">
      {title && <div className="visual-title">{title}</div>}
      <div className="image-row">
        {images.map((im) => (
          <figure key={im.label}>
            <GrayCanvas img={im} />
            <figcaption>{im.label}</figcaption>
          </figure>
        ))}
      </div>
    </div>
  );
}
