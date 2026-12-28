//! Atelier: our own strings in the languages of India, whose other translations come only from
//! craft-i18n (`shared`). The shared catalogs are keyed by GridCraft's English, so the strings the
//! brand layer renamed would show in English there; these rows are looked up first. Written from
//! the meaning of the English (`docs/brand.md`).

use super::Language;

/// The translation of one of our brand strings in `language`, if it is one of the languages of India.
pub(super) fn translate(language: Language, text: &str) -> Option<&'static str> {
    let row: [&'static str; 4] = match language {
        Language::Hi => ["Atelier Ledger के बारे में", "Atelier Ledger\nके बारे में", "एजेंट Atelier Ledger को कैसे चलाते हैं (MCP / कंट्रोल चैनल)", "नेशन से जुड़ें"],
        Language::Bn => ["Atelier Ledger সম্পর্কে", "Atelier Ledger\nসম্পর্কে", "এজেন্টরা কীভাবে Atelier Ledger চালায় (MCP / কন্ট্রোল চ্যানেল)", "নেশনে যোগ দিন"],
        Language::Mr => ["Atelier Ledger विषयी", "Atelier Ledger\nविषयी", "एजंट Atelier Ledger कसे चालवतात (MCP / कंट्रोल चॅनेल)", "नेशनमध्ये सामील व्हा"],
        Language::Te => ["Atelier Ledger గురించి", "Atelier Ledger\nగురించి", "ఏజెంట్లు Atelier Ledgerను ఎలా నడుపుతాయి (MCP / కంట్రోల్ ఛానల్)", "నేషన్‌లో చేరండి"],
        Language::Ta => {
            ["Atelier Ledger பற்றி", "Atelier Ledger\nபற்றி", "முகவர்கள் Atelier Ledger-ஐ எவ்வாறு இயக்குகின்றன (MCP / கட்டுப்பாட்டு சேனல்)", "தேசத்தில் இணையுங்கள்"]
        }
        Language::Gu => ["Atelier Ledger વિશે", "Atelier Ledger\nવિશે", "એજન્ટ Atelier Ledger કેવી રીતે ચલાવે છે (MCP / કંટ્રોલ ચેનલ)", "નેશન સાથે જોડાઓ"],
        Language::Kn => ["Atelier Ledger ಕುರಿತು", "Atelier Ledger\nಕುರಿತು", "ಏಜೆಂಟ್‌ಗಳು Atelier Ledger ಅನ್ನು ಹೇಗೆ ನಡೆಸುತ್ತವೆ (MCP / ನಿಯಂತ್ರಣ ಚಾನೆಲ್)", "ನೇಷನ್‌ಗೆ ಸೇರಿ"],
        Language::Ml => {
            ["Atelier Ledger-നെക്കുറിച്ച്", "Atelier Ledger\nവിവരങ്ങൾ", "ഏജന്റുകൾ Atelier Ledger എങ്ങനെ പ്രവർത്തിപ്പിക്കുന്നു (MCP / കൺട്രോൾ ചാനൽ)", "നേഷനിൽ ചേരുക"]
        }
        Language::Or => ["Atelier Ledger ବିଷୟରେ", "Atelier Ledger\nବିଷୟରେ", "ଏଜେଣ୍ଟମାନେ Atelier Ledger କିପରି ଚଳାନ୍ତି (MCP / କଣ୍ଟ୍ରୋଲ ଚ୍ୟାନେଲ)", "ନେସନରେ ଯୋଗ ଦିଅନ୍ତୁ"],
        Language::Pa => ["Atelier Ledger ਬਾਰੇ", "Atelier Ledger\nਬਾਰੇ", "ਏਜੰਟ Atelier Ledger ਨੂੰ ਕਿਵੇਂ ਚਲਾਉਂਦੇ ਹਨ (MCP / ਕੰਟਰੋਲ ਚੈਨਲ)", "ਨੇਸ਼ਨ ਨਾਲ ਜੁੜੋ"],
        _ => return None,
    };
    KEYS.iter().position(|key| *key == text).map(|i| row[i])
}

/// Our keys, in the order of each language's row.
const KEYS: [&str; 4] =
    ["About Atelier Ledger", "About\nAtelier Ledger", "How agents drive Atelier Ledger (MCP / control channel)", "Join the Nation"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_of_india_names_our_app_and_keeps_the_key_shape() {
        for language in Language::INDIAN {
            for key in KEYS {
                let shown = translate(language, key).unwrap_or_else(|| panic!("{language:?}: no row for {key:?}"));
                assert!(!shown.contains("GridCraft"), "{language:?}: {shown:?}");
                assert_eq!(key.contains("Atelier Ledger"), shown.contains("Atelier Ledger"), "{language:?}: {shown:?}");
                assert_eq!(key.contains('\n'), shown.contains('\n'), "{language:?}: {shown:?}");
            }
        }
        assert_eq!(translate(Language::De, KEYS[0]), None);
    }
}
