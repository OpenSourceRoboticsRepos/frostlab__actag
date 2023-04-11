package april.tag;

public class TagSonar24h10 extends TagFamily
{
        private static class ConstructCodes0 {
                private static long[] constructCodes() {
                        return new long[] { 0xd35f2aL, 0x6264efL, 0x9714ffL, 0x3d9e3eL, 0x11acecL, 0x0cab28L, 0x03b65aL };
                }
        }

        private static long[] constructCodes() {
                long[] codes = new long[7];
                System.arraycopy(ConstructCodes0.constructCodes(), 0, codes, 0, 7);
                return codes;
        }

        public TagSonar24h10()
        {
                super(ImageLayout.Factory.createFromString("Sonar", "ddddddddbbbbbddbwwwbddbwwwbddbwwwbddbbbbbdddddddd"), 10, constructCodes());
        }
}