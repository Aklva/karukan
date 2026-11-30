use super::*;

// --- Mode toggle key tests (one-way: alphabet → hiragana) ---

#[test]
fn test_mode_toggle_key_switches_alphabet_to_hiragana() {
    let mut engine = InputMethodEngine::new();

    // Enter alphabet mode mid-composition
    type_keys(&mut engine, "al");
    assert!(engine.mode.current() == InputMode::Alphabet);

    // Alt_R press → switch to hiragana mode mid-composition.
    let result = engine.process_key(&press_key(Keysym::ALT_R));
    assert!(result.consumed);
    assert!(engine.mode.current() != InputMode::Alphabet);

    // Clear the composition, then type 'a' → should be 'あ' (hiragana mode)
    engine.process_key(&press_key(Keysym::RETURN));
    engine.process_key(&press('a'));
    assert_eq!(engine.preedit().unwrap().text(), "あ");
}

#[test]
fn test_mode_toggle_key_noop_in_hiragana() {
    let mut engine = InputMethodEngine::new();
    assert!(engine.mode.current() != InputMode::Alphabet);

    // Alt_R press in hiragana mode → not consumed, no mode change
    let result = engine.process_key(&press_key(Keysym::ALT_R));
    assert!(!result.consumed);
    assert!(engine.mode.current() != InputMode::Alphabet);

    // Type 'a' → still hiragana
    engine.process_key(&press('a'));
    assert_eq!(engine.preedit().unwrap().text(), "あ");
}

#[test]
fn test_mode_toggle_key_during_alphabet_input() {
    let mut engine = InputMethodEngine::new();

    // Start a mixed composition and type b in alphabet mode
    type_keys(&mut engine, "al");
    engine.process_key(&press('b'));
    assert_eq!(engine.preedit().unwrap().text(), "あb");
    assert!(engine.mode.current() == InputMode::Alphabet);

    // Alt_R → switch to hiragana
    let result = engine.process_key(&press_key(Keysym::ALT_R));
    assert!(result.consumed);
    assert!(engine.mode.current() != InputMode::Alphabet);

    // Continue typing → hiragana
    engine.process_key(&press('k'));
    engine.process_key(&press('a'));
    assert_eq!(engine.preedit().unwrap().text(), "あbか");
}

#[test]
fn test_super_r_also_switches_alphabet_to_hiragana() {
    let mut engine = InputMethodEngine::new();

    // Enter alphabet mode mid-composition
    type_keys(&mut engine, "al");
    assert!(engine.mode.current() == InputMode::Alphabet);

    // Super_R press → switch to hiragana (one-way)
    let result = engine.process_key(&press_key(Keysym::SUPER_R));
    assert!(result.consumed);
    assert!(engine.mode.current() != InputMode::Alphabet);
}

#[test]
fn test_meta_r_also_switches_alphabet_to_hiragana() {
    let mut engine = InputMethodEngine::new();

    // Enter alphabet mode mid-composition
    type_keys(&mut engine, "al");
    assert!(engine.mode.current() == InputMode::Alphabet);

    // Meta_R press → switch to hiragana (one-way)
    let result = engine.process_key(&press_key(Keysym::META_R));
    assert!(result.consumed);
    assert!(engine.mode.current() != InputMode::Alphabet);
}

#[test]
fn test_henkan_switches_alphabet_to_hiragana() {
    // JIS 変換 key: the dedicated hiragana-return key for Japanese
    // keyboards, so JIS users aren't forced onto the right-modifier
    // gesture (issue #33).
    let mut engine = InputMethodEngine::new();

    // Enter alphabet mode mid-composition
    type_keys(&mut engine, "al");
    assert!(engine.mode.current() == InputMode::Alphabet);

    // 変換 press → switch to hiragana (one-way)
    let result = engine.process_key(&press_key(Keysym::HENKAN));
    assert!(result.consumed);
    assert!(engine.mode.current() == InputMode::Hiragana);

    // Clear the composition, then type 'a' → should be 'あ' (hiragana mode)
    engine.process_key(&press_key(Keysym::RETURN));
    engine.process_key(&press('a'));
    assert_eq!(engine.preedit().unwrap().text(), "あ");
}

#[test]
fn test_henkan_noop_in_hiragana_passes_through() {
    let mut engine = InputMethodEngine::new();
    assert!(engine.mode.current() == InputMode::Hiragana);

    // 変換 in hiragana mode → not consumed, no mode change (same policy
    // as the right-modifier toggle keys)
    let result = engine.process_key(&press_key(Keysym::HENKAN));
    assert!(!result.consumed);
    assert!(engine.mode.current() == InputMode::Hiragana);
}

#[test]
fn test_henkan_release_is_not_consumed() {
    let mut engine = InputMethodEngine::new();
    type_keys(&mut engine, "al");
    assert!(engine.mode.current() == InputMode::Alphabet);

    // A release event must pass through and not switch the mode
    let result = engine.process_key(&release_key(Keysym::HENKAN));
    assert!(!result.consumed);
    assert!(engine.mode.current() == InputMode::Alphabet);
}

#[test]
fn test_modified_henkan_chord_is_not_hijacked() {
    // Ctrl+変換 may be an app or fcitx5 shortcut: only the bare press
    // toggles. The chord must not be consumed and must not switch modes.
    let mut engine = InputMethodEngine::new();
    type_keys(&mut engine, "al");
    assert!(engine.mode.current() == InputMode::Alphabet);

    let result = engine.process_key(&press_ctrl(Keysym::HENKAN));
    assert!(!result.consumed);
    assert!(engine.mode.current() == InputMode::Alphabet);
}

#[test]
fn test_toggle_key_exits_alphabet_during_conversion() {
    // Mode switches also work inside a source-filtered window.
    let mut engine = InputMethodEngine::new();
    engine.process_key(&press('a'));
    engine.process_key(&press('i'));
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_ctrl(Keysym::KEY_I));
    assert!(matches!(engine.state(), InputState::Conversion { .. }));

    engine.process_key(&press('l'));
    assert!(engine.mode.current() == InputMode::Alphabet);
    assert!(matches!(engine.state(), InputState::Conversion { .. }));

    // Alt_R → hiragana, without leaving the window
    let result = engine.process_key(&press_key(Keysym::ALT_R));
    assert!(result.consumed);
    assert!(engine.mode.current() == InputMode::Hiragana);
    assert!(matches!(engine.state(), InputState::Conversion { .. }));
    // The window keeps its own line, source filter and all, instead of
    // being replaced by a composing one.
    let aux = last_aux_text(&result).expect("aux text action");
    assert!(aux.contains("[変換:🤖]"), "aux was: {aux}");

    // The next keystrokes are romaji again
    engine.process_key(&press('k'));
    engine.process_key(&press('a'));
    assert_eq!(engine.input_buf.reading(), "あいか");
}
