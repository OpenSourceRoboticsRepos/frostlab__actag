package april.tag;

/** Tag family with 16 distinct codes.
    bits: 24,  minimum hamming: 10

    Max bits corrected       False positive rate
            0                  0.00009537 %
            1                  0.00238419 %
            2                  0.02870560 %
            3                  0.22172928 %
            4                  1.23510361 %

    Generation time: 5.265000 s

    Hamming distance between pairs of codes (accounting for rotation):

       0  0
       1  0
       2  0
       3  0
       4  0
       5  0
       6  0
       7  0
       8  0
       9  0
      10  86
      11  14
      12  18
      13  1
      14  1
      15  0
      16  0
      17  0
      18  0
      19  0
      20  0
      21  0
      22  0
      23  0
      24  0
**/
public class TagCustom24h10 extends TagFamily
{
        private static class ConstructCodes0 {
                private static long[] constructCodes() {
                        return new long[] { 0x35f18bL, 0xe302daL, 0xae1fb3L, 0xd35f2aL, 0xeef308L, 0x504993L, 0x452f0dL, 0x3a50eaL, 0xa063b6L, 0xedb297L, 0x561344L, 0x4c5e75L, 0x329291L, 0x8d4688L, 0xd4ffc1L, 0x196e26L };//0xd907f7L };
                }
        }

        private static long[] constructCodes() {
                long[] codes = new long[16];
                System.arraycopy(ConstructCodes0.constructCodes(), 0, codes, 0, 16);
                return codes;
        }

        public TagCustom24h10()
        {
                super(ImageLayout.Factory.createFromString("Custom", "ddddddddbbbbbddbwwwbddbwwwbddbwwwbddbbbbbdddddddd"), 10, constructCodes());
        }
}