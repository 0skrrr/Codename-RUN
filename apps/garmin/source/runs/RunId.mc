import Toybox.Cryptography;
import Toybox.Lang;
import Toybox.StringUtil;

module RunId {
    const UUID_BYTES = 16;
    const VERSION_BYTE = 6;
    const VARIANT_BYTE = 8;

    function random() as String {
        var bytes = Cryptography.randomBytes(UUID_BYTES);
        bytes[VERSION_BYTE] = (bytes[VERSION_BYTE] & 0x0f) | 0x40;
        bytes[VARIANT_BYTE] = (bytes[VARIANT_BYTE] & 0x3f) | 0x80;
        var hex =
            StringUtil.convertEncodedString(bytes, {
                :fromRepresentation => StringUtil.REPRESENTATION_BYTE_ARRAY,
                :toRepresentation => StringUtil.REPRESENTATION_STRING_HEX,
            }) as String;
        return Lang.format("$1$-$2$-$3$-$4$-$5$", [
            hex.substring(0, 8),
            hex.substring(8, 12),
            hex.substring(12, 16),
            hex.substring(16, 20),
            hex.substring(20, 32),
        ]);
    }
}
