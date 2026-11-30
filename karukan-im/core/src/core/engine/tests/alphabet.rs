use super::*;

// --- Alphabet Mode Tests ---

#[test]
fn test_shift_alone_does_not_toggle_mode() {
    let mut engine = InputMethodEngine::new();
    assert!(engine.mode.current() != InputMode::Alphabet);

    // Shift press alone should NOT toggle mode
    let result = engine.process_key(&press_key(Keysym::SHIFT_L));
    assert!(!result.consumed);
    assert!(engine.mode.current() != InputMode::Alphabet);

    // Shift release is a no-op
    let result = engine.process_key(&release_key(Keysym::SHIFT_L));
    assert!(!result.consumed);
    assert!(engine.mode.current() != InputMode::Alphabet);
}

#[test]
fn shifted_letters_start_kana_chunks_in_both_keysym_encodings() {
    for key in [press_shift('a'), press_shift('A'), press('A')] {
        let mut engine = InputMethodEngine::new();
        engine.process_key(&key);
        assert_eq!(engine.input_buf.display(), "あ");
        assert!(engine.chunk_breaks.is_empty());
        type_keys(&mut engine, "kan");
        engine.process_key(&key);
        assert_eq!(engine.input_buf.display(), "あかんあ");
        assert_eq!(engine.chunk_breaks, [3]);
        assert!(!engine.is_alphabet_mode());
    }
}

#[test]
fn test_shift_symbol_stays_in_hiragana_mode() {
    // Shift+symbol should NOT enter alphabet mode
    let mut engine = InputMethodEngine::new();
    assert!(engine.mode.current() != InputMode::Alphabet);

    // '!' with shift modifier → stays in hiragana mode
    let event = KeyEvent::new(
        Keysym(0x0021), // '!'
        KeyModifiers::new().with_shift(true),
        true,
    );
    engine.process_key(&event);
    assert!(engine.mode.current() != InputMode::Alphabet);
}

#[test]
fn test_shift_digit_stays_in_hiragana_mode() {
    // Shift+digit should NOT enter alphabet mode
    let mut engine = InputMethodEngine::new();
    assert!(engine.mode.current() != InputMode::Alphabet);

    // '2' with shift modifier → stays in hiragana mode
    let event = KeyEvent::new(
        Keysym(0x0032), // '2'
        KeyModifiers::new().with_shift(true),
        true,
    );
    engine.process_key(&event);
    assert!(engine.mode.current() != InputMode::Alphabet);
}

#[test]
fn test_alphabet_mode_uppercase_with_shift() {
    let mut engine = InputMethodEngine::new();

    type_keys(&mut engine, "1lA");
    assert!(engine.mode.current() == InputMode::Alphabet);

    // Type lowercase 'a' → should be 'a'
    engine.process_key(&press('a'));
    assert_eq!(engine.preedit().unwrap().text(), "1Aa");

    // Shift+a → uppercase 'A' (still in alphabet mode)
    let event = KeyEvent::new(
        Keysym(0x0061), // lowercase keysym
        KeyModifiers::new().with_shift(true),
        true,
    );
    engine.process_key(&event);
    assert!(engine.mode.current() == InputMode::Alphabet);
    assert_eq!(engine.preedit().unwrap().text(), "1AaA");
}

#[test]
fn test_alphabet_mode_direct_input() {
    let mut engine = InputMethodEngine::new();

    type_keys(&mut engine, "1lA");
    assert!(engine.mode.current() == InputMode::Alphabet);
    assert!(matches!(engine.state(), InputState::Composing { .. }));
    assert_eq!(engine.preedit().unwrap().text(), "1A");

    // Type 'b' → should be '1Ab' (still in alphabet mode)
    engine.process_key(&press('b'));
    assert_eq!(engine.preedit().unwrap().text(), "1Ab");

    // Type 'c' → should be '1Abc'
    engine.process_key(&press('c'));
    assert_eq!(engine.preedit().unwrap().text(), "1Abc");
}

#[test]
fn test_mixed_hiragana_alphabet_input() {
    let mut engine = InputMethodEngine::new();

    // Type hiragana first: "わたしは"
    engine.process_key(&press('w'));
    engine.process_key(&press('a'));
    engine.process_key(&press('t'));
    engine.process_key(&press('a'));
    engine.process_key(&press('s'));
    engine.process_key(&press('i'));
    engine.process_key(&press('h'));
    engine.process_key(&press('a'));
    assert_eq!(engine.preedit().unwrap().text(), "わたしは");
    assert!(engine.mode.current() != InputMode::Alphabet);

    engine.process_key(&press('l'));
    // Shift+L in alphabet mode inputs 'L'
    // fcitx5 sends lowercase keysym with shift flag
    let event = KeyEvent::new(
        Keysym(0x006c), // lowercase 'l'
        KeyModifiers::new().with_shift(true),
        true,
    );
    engine.process_key(&event);
    assert!(engine.mode.current() == InputMode::Alphabet);
    assert_eq!(engine.preedit().unwrap().text(), "わたしはL");

    // Continue typing in alphabet mode (without shift → lowercase)
    engine.process_key(&press('i'));
    engine.process_key(&press('n'));
    engine.process_key(&press('u'));
    engine.process_key(&press('x'));
    assert_eq!(engine.preedit().unwrap().text(), "わたしはLinux");
}

#[test]
fn alphabet_survives_composition_end() {
    for end in [
        press_key(Keysym::RETURN),
        press_ctrl(Keysym::KEY_M),
        press_key(Keysym::BACKSPACE),
        press_key(Keysym::ESCAPE),
    ] {
        let mut engine = InputMethodEngine::new();
        type_keys(&mut engine, "1l");
        engine.process_key(&end);
        assert!(engine.state().is_empty());
        assert!(engine.is_alphabet_mode());
        assert!(!engine.process_key(&press('a')).consumed);
    }
}

#[test]
fn empty_alphabet_passes_keys_directly_to_application() {
    let mut engine = InputMethodEngine::new();
    let switch = engine.process_key(&press('l'));
    assert!(switch.consumed);
    assert!(
        switch
            .actions
            .iter()
            .all(|a| matches!(a, EngineAction::HideAuxText | EngineAction::HideCandidates))
    );
    for key in "karukanl".chars().map(press).chain([
        press_key(Keysym::SPACE),
        press_key(Keysym::RETURN),
        press_ctrl(Keysym::KEY_M),
        press_ctrl(Keysym::KEY_A),
        press_ctrl_shift(Keysym::KEY_L),
        press_key(Keysym::SUPER_R),
        press_alt(Keysym::ALT_R),
        press_shift('L'),
    ]) {
        let result = engine.process_key(&key);
        assert!(!result.consumed && result.actions.is_empty());
        assert!(engine.state().is_empty());
    }
    assert!(engine.process_key(&press_ctrl(Keysym::KEY_J)).consumed);
    assert!(!engine.is_alphabet_mode());
}

#[test]
fn mixed_input_commits_as_one_composition() {
    let mut engine = InputMethodEngine::new();
    type_keys(&mut engine, "watashihalLinux");
    assert_eq!(engine.input_buf.display(), "わたしはLinux");
    assert!(engine.process_key(&press_ctrl(Keysym::KEY_J)).consumed);
    assert!(engine.chunk_breaks.is_empty());
    type_keys(&mut engine, "wotsukau");
    let result = engine.process_key(&press_ctrl(Keysym::KEY_M));
    assert!(
        result
            .actions
            .iter()
            .any(|a| matches!(a, EngineAction::Commit(t) if t == "わたしはLinuxをつかう"))
    );
}

#[test]
fn l_respects_romaji_rules_and_settles_pending() {
    for (keys, text, alphabet) in [
        ("zl", "→", false),
        ("xaxtuxya", "ぁっゃ", false),
        ("nl", "ん", true),
        ("kyl", "ky", true),
    ] {
        let mut engine = InputMethodEngine::new();
        type_keys(&mut engine, keys);
        assert_eq!(engine.input_buf.display(), text);
        assert!(engine.input_buf.pending().is_empty());
        assert_eq!(engine.is_alphabet_mode(), alphabet);
    }
}

#[test]
fn mode_switch_preserves_caret_and_manual_breaks() {
    let mut engine = InputMethodEngine::new();
    type_keys(&mut engine, "ai");
    engine.process_key(&press(';'));
    type_keys(&mut engine, "ue");
    engine.process_key(&press_key(Keysym::LEFT));
    for key in [press('l'), press_ctrl(Keysym::KEY_J)] {
        assert!(engine.process_key(&key).consumed);
        assert_eq!(engine.input_buf.cursor(), 3);
        assert_eq!(engine.chunk_breaks, [2]);
    }
    engine.process_key(&press(';'));
    assert_eq!(engine.chunk_breaks, [2, 3]);
}

#[test]
fn test_alphabet_mode_aux_text() {
    let mut engine = InputMethodEngine::new();

    // In hiragana mode, aux should show [あ]
    engine.process_key(&press('a'));
    let aux_hiragana = engine.format_aux_composing();
    assert!(aux_hiragana.starts_with("[あ]"));

    engine.process_key(&press_key(Keysym::ESCAPE));

    engine.process_key(&press('l'));

    let aux_alpha = engine.format_aux_composing();
    assert!(aux_alpha.starts_with("[A]"));
}

#[test]
fn test_shift_right_alone_does_not_toggle() {
    let mut engine = InputMethodEngine::new();
    assert!(engine.mode.current() != InputMode::Alphabet);

    // Right Shift alone should NOT toggle alphabet mode
    engine.process_key(&press_key(Keysym::SHIFT_R));
    assert!(engine.mode.current() != InputMode::Alphabet);
}

#[test]
fn test_reset_clears_alphabet_mode() {
    let mut engine = InputMethodEngine::new();

    engine.process_key(&press('l'));
    assert!(engine.mode.current() == InputMode::Alphabet);

    engine.reset();
    assert!(engine.mode.current() != InputMode::Alphabet);
}

#[test]
fn custom_romaji_table_can_continue_with_l() {
    let table = karukan_engine::ChainTable::parse_tsv("d\tｄ\nｄla\tか\n");
    let mut engine = InputMethodEngine::with_config(EngineConfig {
        romaji_table: Some(std::sync::Arc::new(table)),
        ..EngineConfig::default()
    });
    type_keys(&mut engine, "dla");
    assert_eq!(engine.input_buf.display(), "か");
    assert!(!engine.is_alphabet_mode());
}

#[test]
fn alphabet_space_edits_an_open_conversion() {
    let mut engine = InputMethodEngine::new();
    type_keys(&mut engine, "ai");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press('l'));
    assert!(matches!(engine.state(), InputState::Conversion { .. }));
    engine.process_key(&press_key(Keysym::SPACE));
    assert_eq!(engine.input_buf.display(), "あい ");
    assert!(engine.is_alphabet_mode());
}

#[test]
fn ctrl_j_in_empty_kana_is_consumed_without_starting_a_chunk() {
    let mut engine = InputMethodEngine::new();
    let result = engine.process_key(&press_ctrl(Keysym::KEY_J));
    assert!(result.consumed && result.actions.is_empty());
    assert!(engine.state().is_empty() && engine.chunk_breaks.is_empty());
    assert!(!engine.is_alphabet_mode());
    assert!(
        !engine
            .process_key(&press_ctrl_shift(Keysym::KEY_J))
            .consumed
    );
}
