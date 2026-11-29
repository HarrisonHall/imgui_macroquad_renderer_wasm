use dear_imgui_rs as imgui;
use imgui_macroquad_renderer_wasm::ImguiMacroquadRenderer;
use macroquad::{color, shapes, window};

#[macroquad::main("Imgui Macroquad example")]
async fn main() {
    // Make a new imgui_macroquad_renderer.
    let mut imgui_macroquad_render = ImguiMacroquadRenderer::new();
    // Turn off auto context ini saving for this example.
    imgui_macroquad_render
        .imgui
        .set_ini_filename::<std::path::PathBuf>(None)
        .ok();

    loop {
        window::clear_background(color::RED);

        shapes::draw_line(40.0, 40.0, 100.0, 200.0, 15.0, color::BLUE);

        // Use the renderer to draw imgui ui somewhere in your draw loop
        // ImguiMacroquadRenderer::draw automatically flushes the current drawing
        // so that you can layer imgui however you'd like, if you don't want it
        // to flush automatically you can use ImguiMacroquadRenderer::draw_no_flush.
        imgui_macroquad_render.draw(|ui: &mut imgui::Ui| {
            ui.show_demo_window(&mut true);
        });

        window::next_frame().await
    }
}
