package april.tag;

public class TagSonar24h8 extends TagFamily
{
        private static class ConstructCodes0 {
                private static long[] constructCodes() {
                        return new long[] { 0xd35f2aL, 0x6264efL, 0xda9317L, 0xffd28eL, 0xd95741L, 0x685d06L, 0x6f90f3L, 0x14327fL, 0x1a2a96L, 0x469dfaL, 0x73115eL, 0xb3e4b3L, 0x41aea2L, 0x212b6cL, 0x5396e7L, 0xac4a98L, 0x8bc762L, 0xaf97ecL, 0xcd705fL, 0xd47135L, 0x588f8bL, 0xc49a6eL, 0x9f6d8fL, 0x4e905cL, 0x9ed44aL, 0x778ca1L, 0x2ec24fL, 0xbe6aa5L, 0xed3536L, 0xb8773fL, 0x4bc9e1L, 0x819548L, 0x4a2342L, 0xc0a65cL, 0xd280baL, 0x47b089L, 0x2831e5L, 0x7a9564L, 0x25a38aL, 0x2cd83dL, 0x8f8b49L, 0x9df5e3L, 0xf175d7L, 0x41f70dL, 0xce12e5L };
                }
        }

        private static long[] constructCodes() {
                long[] codes = new long[45];
                System.arraycopy(ConstructCodes0.constructCodes(), 0, codes, 0, 45);
                return codes;
        }

        public TagSonar24h8()
        {
                super(ImageLayout.Factory.createFromString("Sonar", "ddddddddbbbbbddbwwwbddbwwwbddbwwwbddbbbbbdddddddd"), 8, constructCodes());
        }
}