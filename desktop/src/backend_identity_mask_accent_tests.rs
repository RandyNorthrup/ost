// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A hidden name written without its accents, or with others
//! (backend_identity_mask.rs, TASK-0928). Every name and message here is
//! made up.

use super::*;
use serde_json::json;

const ME: &str = "8:orgid:00000000-0000-0000-0000-0000000000f1";
const SPEAKER: &str = "8:orgid:00000000-0000-0000-0000-0000000000f2";
const MEETING: &str = "19:meeting_accents@thread.v2";

/// What an attendee's view of a meeting takes out: the names of `hidden`,
/// not those of `shown`.
pub(super) fn meeting(hidden: &[&str], shown: &[&str]) -> Mask {
    let mut roster = vec![
        json!({ "id": ME, "name": "Mia Self", "role": "attendee" }),
        json!({ "id": SPEAKER, "name": "Pat Presenter", "role": "presenter" }),
    ];
    for (i, name) in hidden.iter().chain(shown).enumerate() {
        let id = format!("8:orgid:00000000-0000-0000-0000-{:012x}", i + 0x100);
        roster.push(if i < hidden.len() {
            json!({ "id": id, "name": name, "role": "attendee", "identity_masked": true })
        } else {
            json!({ "id": id, "name": name, "role": "presenter" })
        });
    }
    mask_of(true, &roster, ME, MEETING, "Attendee", "Attendee (%1)")
}

/// `body` of a message as `m` shows it.
pub(super) fn seen(m: &Mask, body: &str) -> String {
    let mut v = json!([{ "sender_mri": SPEAKER, "body": body }]);
    m.scrub(&mut v, false);
    v[0]["body"].as_str().unwrap_or_default().to_string()
}

/// `text` as `m` shows it: the same as plain text and in HTML.
pub(super) fn seen_both(m: &Mask, text: &str) -> String {
    let plain = seen(m, text);
    let html = seen(m, &format!("<p>{text}</p>"));
    assert_eq!(html, format!("<p>{plain}</p>"), "{text:?}");
    plain
}

/// However the accents are written, in the roster or in the text: none, one
/// character or a letter and a mark, other ones, capitals; in plain text, in
/// HTML, across its tags, as character references, in a mention and between
/// a "<" and a ">". The marks go with their letter.
#[test]
fn a_hidden_name_is_masked_however_its_accents_are_written() {
    for name in ["Zoë Lee", "Zoe\u{308} Lee", "Zoe Lee"] {
        let m = meeting(&[name], &[]);
        for written in [
            "Zoe Lee",
            "Zoë Lee",
            "Zoe\u{308} Lee",
            "Zoé Lee",
            "Zoe\u{301}\u{323} Lee",
            "ZOE LEE",
            "ZOË LEE",
        ] {
            let text = format!("Hi {written}, all!");
            assert_eq!(
                seen_both(&m, &text),
                "Hi Attendee, all!",
                "{name:?} {written:?}"
            );
        }
        for (html, masked) in [
            ("<p>Hi <b>Zoe</b> Lee!</p>", "<p>Hi <b>Attendee</b>!</p>"),
            (
                "<p>Hi <b>Zo</b>e\u{308} Lee!</p>",
                "<p>Hi <b>Attendee</b>!</p>",
            ),
            ("<p>Hi Zo&euml; Lee!</p>", "<p>Hi Attendee!</p>"),
            ("<p>Hi Zoe&#776; Lee!</p>", "<p>Hi Attendee!</p>"),
            (
                "<p>Hi <span class=\"mention\">Zoé Lee</span>!</p>",
                "<p>Hi <span class=\"mention\">Attendee</span>!</p>",
            ),
            ("x <Zoé Lee> hi", "x <Attendee> hi"),
        ] {
            assert_eq!(seen(&m, html), masked, "{name:?} {html:?}");
        }
    }
    let m = meeting(&["René"], &[]);
    assert_eq!(seen_both(&m, "Hi Rene\u{301}!"), "Hi Attendee!");
    assert_eq!(
        seen(&m, "<p>Hi Ren<b>e</b>\u{301}!</p>"),
        "<p>Hi Attendee<b></b>!</p>"
    );
}

/// Both of TASK-0903's readings leave the accents out, with look-alike
/// letters and spaced-out ones among them.
#[test]
fn both_readings_leave_accents_out() {
    for name in ["Zoë Lee", "Zoe\u{308} Lee", "Zoé Lee", "ZOË LEE"] {
        assert_eq!(looks(name), "zoe lee", "{name:?}");
        assert_eq!(looks_cased(name), "zoe lee", "{name:?}");
    }
    let m = meeting(&["Níck Ívan", "Rémy Lee"], &[]);
    // (A Greek capital nu and a Cyrillic capital i.)
    for (text, masked) in [
        ("Hi \u{39d}ick \u{406}van!", "Hi Attendee!"),
        ("Hi \u{39d}\u{301}ick \u{406}\u{301}van!", "Hi Attendee!"),
        ("Hi R.e.m.y L.e.e!", "Hi Attendee!"),
        ("Hi R e\u{300} m y L e e!", "Hi Attendee!"),
    ] {
        assert_eq!(seen_both(&m, text), masked, "{text:?}");
    }
}

/// Letters whose mark makes another letter in some language, each decided:
/// people type the plain one where their keyboard lacks it, so Å is A, Ø O,
/// Ł L, Đ and Ð D, and both Turkish i's I. ß is "ss", as its capital and as
/// it is written without it, not an "s" or a "b". Hebrew and Arabic points
/// and a Hindi letter's dot are left out as often.
#[test]
fn letters_a_mark_makes_are_read_as_the_plain_letter() {
    for (name, plain, read) in [
        ("Åsa Holm", "Asa Holm", "asa holm"),
        ("Søren Øberg", "Soren Oberg", "soren oberg"),
        ("Łukasz Pawełek", "Lukasz Pawelek", "lukasz pawelek"),
        ("Đỗ Minh Đức", "Do Minh Duc", "do minh duc"),
        ("Đorđe Kovač", "Dorde Kovac", "dorde kovac"),
        ("Sigurður Ðal", "Sigurdur Dal", "sigurdur dal"),
        ("Yılmaz İpek", "Yilmaz Ipek", "yilmaz ipek"),
        ("Yılmaz İpek", "YILMAZ IPEK", "yilmaz ipek"),
        ("Fiona Groß", "Fiona Gross", "fiona gross"),
        ("Fiona Groß", "FIONA GROẞ", "fiona gross"),
    ] {
        for reading in [looks, looks_cased] {
            assert_eq!(reading(name), read);
            assert_eq!(reading(plain), read);
        }
        for (hidden, written) in [(name, plain), (plain, name)] {
            assert_eq!(
                seen_both(&meeting(&[hidden], &[]), &format!("Hi {written}!")),
                "Hi Attendee!",
                "{hidden:?} {written:?}"
            );
        }
    }
    let m = meeting(&["Fiona Groß"], &[]);
    for kept in ["Hi Fiona Gros!", "Hi Fiona Grob!"] {
        assert_eq!(seen_both(&m, kept), kept);
    }
    let m = meeting(&["फ़ातिमा शेख़"], &[]);
    assert_eq!(seen_both(&m, "फातिमा शेख!"), "Attendee!");
}

/// A mark that makes another letter and is always written stays: a Japanese
/// kana's voicing, a Thai vowel or tone, an Indic nasal, an Indic letter that
/// only looks like another with a dot, the dots of an Arabic letter.
#[test]
fn marks_that_are_letters_of_their_own_are_kept() {
    for (name, others) in [
        ("たか", "だが、たが"),
        ("はな", "ばな ぱな"),
        ("ปา", "ป่า ป้า ปำ"),
        ("हस राज", "हंस राज"),
        ("బరత్ రావు", "భరత్ రావు"),
        ("سامي", "شامي"),
    ] {
        let m = meeting(&[name], &[]);
        assert_eq!(seen_both(&m, others), others, "{name}");
        assert_eq!(seen_both(&m, &format!("({name})")), "(Attendee)");
        assert_ne!(looks(name), looks(others));
    }
}

/// A name of one letter is taken only with its accent: without it it is any
/// "e" or "o" of a text.
#[test]
fn a_name_of_one_accented_letter_is_taken_as_it_is_written() {
    for (name, text, masked) in [
        ("É", "E e é É e\u{301}", "E e Attendee Attendee Attendee"),
        ("E\u{301}", "E e é É", "E e Attendee Attendee"),
        ("Ø", "O o ø Ø", "O o Attendee Attendee"),
        ("Ð", "D d ð Ð", "D d Attendee Attendee"),
        ("ð", "D d ð Ð", "D d Attendee Attendee"),
    ] {
        let m = meeting(&[name], &[]);
        assert_eq!(seen_both(&m, text), masked, "{name:?}");
        // A mention of it too (Codex).
        let mention = |c: &str| format!("<p>x<span class=\"mention\">{c}</span>y</p>");
        for (c, shown) in text.split(' ').zip(masked.split(' ')) {
            assert_eq!(seen(&m, &mention(c)), mention(shown), "{name:?} {c:?}");
        }
    }
}

/// A letter with a hundred thousand marks is read once, not again from each
/// mark (Codex): that took minutes here, this a moment.
#[test]
fn a_long_run_of_marks_is_read_once() {
    let m = meeting(&["Zoë Lee"], &[]);
    let marked = format!("e{}", "\u{301}".repeat(100_000));
    let started = std::time::Instant::now();
    let text = seen(&m, &format!("<p>{marked} Zoe Lee</p>"));
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
    assert!(text == format!("<p>{marked} Attendee</p>"));
}

/// Only whole words, however the accents beside them are written.
#[test]
fn a_name_without_its_accents_is_not_taken_inside_a_word() {
    let m = meeting(&["Åsa"], &[]);
    for text in [
        "casa asado Nasa Asas",
        "Åsas A\u{30a}sas",
        "cafe\u{301}asa caféasa",
        "asa@contoso.com asa_1",
    ] {
        assert_eq!(seen_both(&m, text), text);
    }
    assert_eq!(
        seen_both(&m, "casa, Asa, ÅSA; asa"),
        "casa, Attendee, Attendee; Attendee"
    );
}

/// The longer of two hidden names goes first, without the accents too.
#[test]
fn the_longer_name_counts_without_its_accents() {
    let m = meeting(&["Zoe", "Zoë Lee"], &[]);
    assert_eq!(
        seen_both(&m, "Hi Zoe Lee and Zoë"),
        "Hi Attendee and Attendee"
    );
}

/// A longer shown name keeps the hidden one inside it only where it is
/// written as it is, but for case and how an accent is encoded: with other
/// accents, or another script's letters, it may be the hidden person with a
/// word after them (Codex security review). In plain text, in HTML, across
/// its tags, as character references and between a "<" and a ">".
#[test]
fn a_longer_shown_name_keeps_only_what_is_written_as_it_is() {
    for hidden in ["Zoë Lee", "Zoe Lee"] {
        for (shown, stays, goes) in [
            (
                "Zoe Lee Smith",
                ["Zoe Lee Smith", "ZOE LEE SMITH", "zoe lee smith"],
                ["Zoë Lee Smith", "Zoe\u{308} Lee Smith", "Zoé Lee Smith"],
            ),
            (
                "Zoë Lee Smith",
                ["Zoë Lee Smith", "Zoe\u{308} Lee Smith", "ZOË LEE SMITH"],
                ["Zoe Lee Smith", "Zoé Lee Smith", "Z\u{43e}ë Lee Smith"],
            ),
        ] {
            let m = meeting(&[hidden], &[shown]);
            for text in stays {
                assert_eq!(
                    seen_both(&m, &format!("It is {text}.")),
                    format!("It is {text}.")
                );
                for html in [
                    text.replacen(' ', "&nbsp;", 1),
                    text.replacen(' ', "</b> <b>", 1),
                ] {
                    let html = format!("<p><b>{html}</b></p>");
                    assert_eq!(seen(&m, &html), html, "{hidden} beside {shown}");
                }
            }
            for text in goes {
                assert_eq!(
                    seen_both(&m, &format!("It is {text}.")),
                    "It is Attendee Smith.",
                    "{hidden} beside {shown}: {text:?}"
                );
                for (html, masked) in [
                    (text.replacen(' ', "&nbsp;", 1), "<p>Attendee Smith</p>"),
                    (
                        text.replace("Lee", "<b>Lee</b>"),
                        "<p>Attendee<b></b> Smith</p>",
                    ),
                    (text.replace('ë', "&euml;"), "<p>Attendee Smith</p>"),
                ] {
                    assert_eq!(
                        seen(&m, &format!("<p>{html}</p>")),
                        masked,
                        "{hidden} beside {shown}: {html:?}"
                    );
                }
                assert_eq!(seen(&m, &format!("x <{text}> hi")), "x <Attendee Smith> hi");
            }
        }
    }
}

/// A shown name that is a hidden one but for its accents doesn't keep that
/// one in a text. A name with no text around it is shown only as the roster
/// has it.
#[test]
fn a_shown_name_with_other_accents_keeps_no_hidden_one() {
    for (hidden, shown) in [("Zoë Lee", "Zoe Lee"), ("Zoe Lee", "Zoë Lee")] {
        let m = meeting(&[hidden], &[shown]);
        assert_eq!(seen_both(&m, "Zoe Lee, Zoë Lee"), "Attendee, Attendee");
        assert_eq!(
            seen(&m, "<p>Hi <b>Zoë</b> Lee!</p>"),
            "<p>Hi <b>Attendee</b>!</p>"
        );
        for (name, bare) in [(hidden, "Attendee"), (shown, shown)] {
            let mut v = json!({ "speaker": name });
            m.bare_name(&mut v, "speaker");
            assert_eq!(v["speaker"], bare);
        }
    }
}

/// Nor in a mention, whatever is written around it.
#[test]
fn a_shown_name_with_other_accents_keeps_no_hidden_mention() {
    let m = meeting(&["Zoë"], &["Zoe"]);
    for name in ["Zoë", "Zo&euml;"] {
        assert_eq!(
            seen(
                &m,
                &format!("<p>x<span class=\"mention\">{name}</span>y</p>")
            ),
            "<p>x<span class=\"mention\">Attendee</span>y</p>",
            "{name}"
        );
    }
}

/// Hidden people's names, each with how it is written without its accents.
const PEOPLE: [(&str, &str); 24] = [
    ("Zoë Mercier", "Zoe Mercier"),
    ("René Moreau", "Rene Moreau"),
    ("Chloé Lefèvre", "Chloe Lefevre"),
    ("José Álvarez", "Jose Alvarez"),
    ("Sofía Núñez", "Sofia Nunez"),
    ("Jürgen Schröder", "Jurgen Schroder"),
    ("Bärbel Weiß", "Barbel Weiss"),
    ("Åsa Holm", "Asa Holm"),
    ("Håkan Ångström", "Hakan Angstrom"),
    ("Søren Møller", "Soren Moller"),
    ("Bjørn Løvlie", "Bjorn Lovlie"),
    ("Łukasz Kowalczyk", "Lukasz Kowalczyk"),
    ("Paweł Wiśniewski", "Pawel Wisniewski"),
    ("Đỗ Minh Đức", "Do Minh Duc"),
    ("Nguyễn Thảo Vy", "Nguyen Thao Vy"),
    ("Yılmaz Kaya", "Yilmaz Kaya"),
    ("İpek Şahin", "Ipek Sahin"),
    ("Jiří Dvořák", "Jiri Dvorak"),
    ("Đorđe Kovač", "Dorde Kovac"),
    ("Артём Фёдоров", "Артем Федоров"),
    ("Νίκος Παππάς", "Νικος Παππας"),
    ("أَحْمَد السَّالِم", "احمد السالم"),
    ("דָּוִד כֹּהֵן", "דוד כהן"),
    ("たなか はな", "たなか はな"),
];

/// Ordinary messages that name none of them.
pub(super) const MESSAGES: [&str; 60] = [
    // English
    "Please send the updated resume and the French résumé before noon.",
    "Can we do a quick pass for the release notes and check if all tests are green?",
    "We should cafe-test the naive build and review the facade changes tomorrow.",
    "Let us keep the agenda short so everyone has time for questions.",
    "The logs show two timeouts on the staging cluster after the deploy.",
    // French
    "Bonjour à tous, merci pour le résumé de la réunion d'hier.",
    "Dès que la tâche est terminée, on peut passer à côté ou attendre.",
    "Où est le fichier du marché et la cote du projet pour l'équipe ?",
    "Le modèle sera prêt après la pause, même sans les dernières chiffres.",
    "C'est sûr qu'on doit relire la note avant l'envoi au client.",
    // Spanish
    "Hola equipo, ¿está listo el resumen de la reunión del año pasado?",
    "Sí, pero si necesitamos más tiempo, mas vale avisar hoy.",
    "El diseño público se publicó ayer y él revisó cada número.",
    "Esta versión funciona bien; está pendiente solo la documentación.",
    "Gracias por compartir las notas y los próximos pasos del proyecto.",
    // German
    "Hallo zusammen, können wir die Änderungen für morgen schon prüfen?",
    "Das sieht schön aus, aber wir müssen die Maße und die Masse trennen.",
    "Die neue Straße neben dem Büro ist ab Montag wieder frei.",
    "Bitte schickt das Protokoll über den Kanal, sobald es fertig ist.",
    "Vielen Dank für die schnelle Rückmeldung zur Auswertung.",
    // Swedish
    "Hej alla, vi ses på mötet i morgon och går igenom årets förslag.",
    "Det är redan klart för i år, så vi kan skicka översikten nu.",
    // Norwegian
    "Kan vi ta en prat før møtet for å gå gjennom tallene og lønn?",
    "Takk for oppsummeringen; døren til rommet er åpen fra klokken ni.",
    // Danish
    "Vi mødes på kontoret for at gennemgå planen før fredag.",
    // Polish
    "Cześć wszystkim, proszę sprawdzić załącznik przed spotkaniem.",
    "Raport był gotowy wczoraj, mały błąd został już poprawiony.",
    "Zespół dał dobre źródło danych na ten miesiąc i kolejny dzień.",
    "Dziękuję za szybkie uwagi do nowej wersji dokumentu.",
    "Czy możemy przenieść rozmowę o pół godziny później?",
    // Vietnamese
    "Chào mọi người, cuộc họp hôm nay sẽ bắt đầu lúc chín giờ.",
    "Báo cáo đã cập nhật, vui lòng kiểm tra tài liệu trước khi gửi.",
    "Chúng ta cần đi qua kế hoạch quý ba và phần ngân sách mới.",
    "Cảm ơn cả nhóm đã hỗ trợ bản phát hành tuần này.",
    "Nếu có câu hỏi nào thì nhắn vào kênh chung nhé.",
    // Turkish
    "Merhaba ekip, yarınkı toplantı için rapor güncellendi mi?",
    "Teşekkürler, çalışma planını ve sık sorulan soruları paylaştım.",
    "Işık ve ses ayarlarını sunumdan önce kontrol edelim.",
    "Yeni sürüm notları akşam saat beşte hazır olacak.",
    "Herhangi bir sorun görürseniz lütfen bu kanaldan yazın.",
    // Czech
    "Ahoj všichni, posílám přílohu ze včerejší schůzky.",
    "Musíme ještě vyřešit čísla za říjen, děkuji za pomoc.",
    // Croatian
    "Pozdrav svima, sastanak počinje za deset minuta u glavnoj sobi.",
    "Provjerili smo izvještaj i sve promjene su spremne za objavu.",
    "Hvala na brzim komentarima, nastavimo s planom sutra ujutro.",
    // Russian
    "Привет всем! Ещё раз проверили отчёт, всё готово.",
    "Мои заметки и мой план на май уже в общей папке.",
    "Если есть вопросы, напишите сюда до конца дня.",
    // Greek
    "Καλημέρα σε όλους, πώς πάει η ενημέρωση του προγράμματος;",
    "Ευχαριστώ για τις σημειώσεις, θα το ελέγξουμε σήμερα.",
    "Στείλτε το τελικό αρχείο πριν από τη συνάντηση.",
    // Arabic
    "مرحبا بالجميع، هل ملخص الاجتماع جاهز للمراجعة؟",
    "شكرا على تحديث الجدول وإرسال الملفات في الوقت المحدد.",
    "سنبدأ المكالمة بعد خمس دقائق إن شاء الله.",
    // Hebrew
    "שלום לכולם, האם הסיכום של הפגישה כבר מוכן?",
    "תודה על העדכון, נעבור על הנתונים מחר בבוקר.",
    "בבקשה לשלוח את הקובץ לפני סוף היום.",
    // Japanese
    "おはようございます、だが、今日の会議は午後に変更です。",
    "ありがとうございます、だなが ばな の資料を確認しました。",
    "来週の予定と議事録をチャンネルに共有します。",
];

/// What reading names without accents finds and costs, on the sample: each
/// hidden name written without them is found, and none in the messages. A
/// name that is one everyday word in all but its accents is found in that
/// word too: that is the price (a name shown is worse than a word masked),
/// and the count of the sample's words that read like another says how high.
#[test]
fn a_sample_of_chat_in_many_languages() {
    let names: Vec<&str> = PEOPLE.iter().map(|(name, _)| *name).collect();
    let m = meeting(&names, &[]);
    for (name, plain) in PEOPLE {
        for written in [name, plain] {
            assert_eq!(
                seen_both(&m, &format!("Note: {written} shared the draft.")),
                "Note: Attendee shared the draft."
            );
        }
        assert_eq!(
            seen(&m, &format!("<p>Note: <b>{plain}</b>, thanks</p>")),
            "<p>Note: <b>Attendee</b>, thanks</p>"
        );
    }
    for text in MESSAGES {
        assert_eq!(seen_both(&m, text), text);
    }
    // The words of the messages, by how they read without accents.
    let mut words: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();
    for word in MESSAGES
        .iter()
        .flat_map(|t| t.split(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
    {
        words.entry(looks(word)).or_default().insert(fold(word));
    }
    let all: usize = words.values().map(|w| w.len()).sum();
    let alike: usize = words.values().map(|w| w.len()).filter(|n| *n > 1).sum();
    println!("ACCENTS words={all} alike={alike}");
    assert_eq!(words["cote"].len(), 2, "cote, côté");
    assert!(alike * 10 < all, "{alike} of {all} words read like another");
    for (name, text, masked) in [
        ("Côté", "la cote du projet", "la Attendee du projet"),
        ("Đỗ", "please do this", "please Attendee this"),
        ("Schön", "das ist schon fertig", "das ist Attendee fertig"),
    ] {
        assert_eq!(seen_both(&meeting(&[name], &[]), text), masked);
    }
}
