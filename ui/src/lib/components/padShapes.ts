// The controllers of today's consoles as they are from the front, a DualSense
// and the Xbox one of the Series, drawn for avalon in millimetres (160 by 114).
// The small sign (PadSign) and the large picture (PadPicture) are the same
// drawing, the picture with more of it.

export type PadKind = "playstation" | "xbox";

type Spot = readonly [x: number, y: number];

interface PadShape {
  /** All around it. */
  body: string;
  /** What looks out from behind it at the top. */
  bumpers: string;
  /** The touchpad, open where the body's own edge closes it. */
  touchpad?: string;
  /** Where the white of a DualSense meets the black, down to the ends of the grips. */
  seams?: string;
  sticks: readonly Spot[];
  /** The four buttons on the right. */
  face: readonly Spot[];
  /** The middle of the cross. */
  cross: Spot;
  /** The main button. */
  main: Spot;
}

const around = ([x, y]: Spot, far: number): Spot[] => [
  [x, y - far],
  [x + far, y],
  [x, y + far],
  [x - far, y],
];

export const PADS: Record<PadKind, PadShape> = {
  playstation: {
    body: "M80 7C66 7 56 8 46 9.4C36 10.8 27 12.2 20.4 13.4C17.4 14 15.6 15.8 14 18.8C7.2 31.6 3.4 50 1.4 67C-0.4 82 -0.2 94 2.2 101C4.6 107.8 9.4 110.8 15.4 112C21.4 113.2 23.6 112 25 107.4C28 97 31.6 87.6 36.2 81C39.6 76.2 43.4 74.8 48 74.8C52 74.8 54.6 75.6 59 75.6L80 75.6L101 75.6C105.4 75.6 108 74.8 112 74.8C116.6 74.8 120.4 76.2 123.8 81C128.4 87.6 132 97 135 107.4C136.4 112 138.6 113.2 144.6 112C150.6 110.8 155.4 107.8 157.8 101C160.2 94 160.4 82 158.6 67C156.6 50 152.8 31.6 146 18.8C144.4 15.8 142.6 14 139.6 13.4C133 12.2 124 10.8 114 9.4C104 8 94 7 80 7z",
    bumpers: "M20.6 13.2C20.6 10.4 24.6 6.4 32.4 5.2C36 4.7 39.4 4.8 40.2 5.6C40.9 6.4 41 8 41 9.8M139.4 13.2C139.4 10.4 135.4 6.4 127.6 5.2C124 4.7 120.6 4.8 119.8 5.6C119.1 6.4 119 8 119 9.8",
    touchpad: "M48.2 9.200L52 33.6C53 39.8 56 42.4 61.4 42.4H98.600C104 42.4 107 39.8 108 33.6L111.8 9.2",
    seams: "M51.6 34C52.2 40.5 49.6 44.2 45.4 48.6C34.5 60 27.6 76.5 22.2 92.5C19.4 100.8 17.6 107.5 14.6 111.2M108.4 34C107.8 40.5 110.4 44.2 114.6 48.6C125.5 60 132.4 76.5 137.8 92.5C140.6 100.8 142.4 107.5 145.4 111.2",
    sticks: [
      [55, 58.8],
      [105, 58.8],
    ],
    face: around([129.4, 36.8], 10.4),
    cross: [30.6, 36.8],
    main: [80, 58.8],
  },
  xbox: {
    body: "M80 10.6C64 10.6 52 10.8 42 12.8C32 14.8 27 17.6 24.2 22.8C18.6 33.6 13.6 48.6 9.4 64C5 79.6 2.8 90 3.8 99.4C4.6 107 9.6 112.6 18.2 113.6C22 114 24 111.4 26.6 108.2C32 101.6 37 94 42.2 88.6C46.2 84.6 50 83 55.4 83L80 83L104.6 83C110 83 113.8 84.6 117.8 88.6C123 94 128 101.6 133.4 108.2C136 111.4 138 114 141.8 113.6C150.4 112.6 155.4 107 156.2 99.4C157.2 90 155 79.6 150.6 64C146.4 48.6 141.4 33.6 135.8 22.8C133 17.6 128 14.8 118 12.8C108 10.8 96 10.6 80 10.6z",
    bumpers: "M27.4 18.6C30.4 12.4 38 7.4 46 6.8C49.6 6.6 52.4 6.8 53.6 8C54.4 8.8 55 10 56 11M132.6 18.6C129.6 12.4 122 7.4 114 6.8C110.4 6.6 107.6 6.8 106.4 8C105.6 8.8 105 10 104 11",
    sticks: [
      [41, 36.8],
      [99.8, 59.2],
    ],
    face: around([119, 36.8], 10.2),
    cross: [60.2, 59.2],
    main: [80, 23],
  },
};
