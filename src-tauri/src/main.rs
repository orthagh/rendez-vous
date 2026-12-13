// Pas de console supplémentaire sous Windows en release : NE PAS SUPPRIMER.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    rendez_vous_lib::run();
}
