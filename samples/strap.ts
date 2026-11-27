type Material = "leather" | "steel" | "fabric";

interface Strap {
  readonly width: number;
  material: Material;
  color?: string;
}

function logged(target: unknown, key: string) {
  console.log(`decorated ${key}`);
}

export class Fitting<T extends Strap = Strap> {
  private static readonly LUG_WIDTH = 22;

  constructor(private strap: T) {}

  @logged
  fits(): boolean {
    return this.strap.width === Fitting.LUG_WIDTH;
  }

  async describe(): Promise<string> {
    const { material, color = "burgundy" } = this.strap;
    return /^s/.test(material) ? `${material} bracelet` : `${color} ${material}`;
  }
}

const strap = new Fitting({ width: 22, material: "fabric" });
