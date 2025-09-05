// src/main.rs

mod data;
mod trie;

use crate::data::SITELEN_PONA_TRIE;
use arboard::{Clipboard, Error as ArboardError};
use eframe::{
    egui::{
        self,
        text::{CCursorRange, CursorRange, TextCursorState}, // Import necessary text types
        text_edit::TextEditState,
        Align, ScrollArea, TextEdit, Widget, Id, Context,
    },
    App,
};
use once_cell::sync::Lazy;
use std::sync::Mutex;

// Initialisierung der Zwischenablage-Instanz mit einem Mutex, um sie sicher zu teilen
static CLIPBOARD: Lazy<Mutex<Result<Clipboard, ArboardError>>> =
    Lazy::new(|| Mutex::new(Clipboard::new()));

#[derive(Default)]
pub struct TokiPonaConverterApp {
    // input_text is no longer directly stored here, it's managed by TextEditState
    text_edit_state: TextEditState,
    suggestions: Vec<(String, char)>,
    selected_suggestion_index: usize,
}

impl App for TokiPonaConverterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Toki Pona Unicode Converter");

            // Textfeld für die Eingabe
            let mut text_edit = TextEdit::multiline(&mut self.input_text) // This should be `&mut self.text_edit_state.text` in older egui, but now `TextEdit` takes a `&mut str`
                .code_editor()
                .desired_width(ui.available_width());

            // Load the state for the text edit.
            // The state now includes the text content itself.
            let text_id = ui.make_unique_id("toki_pona_input");
            let mut current_text = self.text_edit_state.text.clone(); // Clone the text to modify it

            let response = text_edit.text_edit_state(&mut self.text_edit_state)
                .ui(ui);

            // Access the text content directly from the state
            let current_text_content = self.text_edit_state.text.clone();

            // Holen der Cursorposition, um das aktuelle Wort zu finden
            // Use the primary cursor's index from the state
            let cursor_pos = self.text_edit_state.cursor.primary.index;

            // Finde das aktuelle Wort, an dem der Benutzer arbeitet
            let (last_word_start, last_word) = self.find_last_word(cursor_pos);
            let current_word_part = last_word.to_string();

            // Aktualisiere die Vorschläge, wenn sich das Wort ändert oder der Fokus verloren geht
            if response.changed() || response.lost_focus() {
                self.suggestions = SITELEN_PONA_TRIE.get_all_suggestions(&current_word_part);
                self.selected_suggestion_index = 0;
            }

            // Tastaturereignisse für die Navigation in den Vorschlägen
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                if !self.suggestions.is_empty() {
                    self.selected_suggestion_index =
                        (self.selected_suggestion_index + 1) % self.suggestions.len();
                }
            } else if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                if !self.suggestions.is_empty() {
                    self.selected_suggestion_index =
                        (self.selected_suggestion_index + self.suggestions.len() - 1)
                            % self.suggestions.len();
                }
            } else if ctx.input(|i| i.key_pressed(egui::Key::Enter)) && !self.suggestions.is_empty() {
                // Ersetze das Wort, wenn Enter gedrückt wird
                let (suggestion_word, symbol) = self.suggestions[self.selected_suggestion_index].clone();
                self.replace_last_word(last_word_start, &suggestion_word, symbol);
                self.suggestions.clear();
            }

            // Kopiere in die Zwischenablage bei Strg + Enter
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter)) {
                self.copy_to_clipboard();
            }

            // Anzeige der Vorschläge
            if !self.suggestions.is_empty() {
                ui.separator();
                ui.label("Vorschläge:");
                ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
                    ui.with_layout(egui::Layout::left_to_right(Align::LEFT).with_main_wrap(true), |ui| {
                        for (i, (word, symbol)) in self.suggestions.clone().into_iter().enumerate() {
                            let is_selected = i == self.selected_suggestion_index;
                            let button = ui.selectable_label(
                                is_selected,
                                format!("{} {}", symbol, word),
                            );

                            if button.clicked() {
                                self.replace_last_word(last_word_start, &word, symbol);
                                self.suggestions.clear();
                            }
                        }
                    });
                });
            }
        });
    }
}

// Hilfsfunktionen für die App-Logik
impl TokiPonaConverterApp {
    // Findet das letzte Wort in der Eingabe
    fn find_last_word(&self, cursor_pos: usize) -> (usize, &str) {
        let current_text = &self.text_edit_state.text;
        if current_text.is_empty() {
            return (0, "");
        }
        let end_index = cursor_pos;
        let start_index = current_text[..end_index]
            .rfind(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .map(|i| i + 1)
            .unwrap_or(0);

        (start_index, &current_text[start_index..end_index])
    }

    // Ersetzt das letzte Wort durch das Symbol
    fn replace_last_word(&mut self, start_index: usize, word: &str, symbol: char) {
        let replacement = format!("{} ", symbol);
        let end_index = start_index + word.len();

        // Manipulate the text directly through the state's text field
        self.text_edit_state.text.replace_range(start_index..end_index, &replacement);

        // Update the cursor position after replacement
        self.text_edit_state.cursor.primary.index = start_index + replacement.len();
    }

    // Kopiert den gesamten Text in die Zwischenablage
    fn copy_to_clipboard(&self) {
        let mut clipboard_ctx = CLIPBOARD.lock().unwrap();
        if let Ok(ref mut cb) = *clipboard_ctx {
            cb.set_text(self.text_edit_state.text.clone()).unwrap();
        }
    }
}

fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Toki Pona Converter",
        native_options,
        Box::new(|cc| Ok(Box::new(TokiPonaConverterApp::default()))),
    )
    .unwrap();
}
