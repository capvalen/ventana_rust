use eframe::egui;
use winit::dpi::LogicalPosition;
#[cfg(target_os = "linux")]
use winit::platform::x11::EventLoopBuilderExtX11 as _;

fn cargar_icono() -> egui::IconData {
	eframe::icon_data::from_png_bytes(include_bytes!("../assets/cut-fondo.png"))
		.expect("PNG de ícono inválido")
}

fn main() -> eframe::Result {
	let mut options = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default()
			.with_inner_size([350.0, 210.0])
			.with_icon(cargar_icono()),
		..Default::default()
	};
	// En Wayland los clientes no pueden posicionar su propia ventana.
	// Forzamos X11 (XWayland) en Linux para que se respete la posición.
	#[cfg(target_os = "linux")]
	{
		options.event_loop_builder = Some(Box::new(|builder| {
			builder.with_x11();
		}));
	}
	eframe::run_native(
		"Ventana auxiliar",
		options,
		Box::new(|cc| {
			if let Some(window) = cc.winit_window()
				&& let Some(monitor) = window.current_monitor().or_else(|| window.primary_monitor())
			{
				let scale = monitor.scale_factor();
				let pantalla = monitor.size().to_logical::<f32>(scale);
				let ventana = window.outer_size().to_logical::<f32>(scale);
				let x = 200.0;
				let y = pantalla.height - 150.0 - ventana.height;
				window.set_outer_position(LogicalPosition::new(x, y));
			}
			egui_extras::install_image_loaders(&cc.egui_ctx);
			Ok(Box::new(App::default()))
		})
	)
}

#[derive(Default)]
struct App {
		nombre: String,
		seleccion: Option<egui::text::CCursorRange>,
}

impl eframe::App for App {
	fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
		if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
			ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
		}
		egui::CentralPanel::default()
			.frame(egui::Frame::central_panel(ui.style()).inner_margin(egui::Margin::same(14)))
			.show(ui, |ui| {
				ui.horizontal(|ui| {
					ui.label("Texto auxiliar:");
				});
				let mut id_multilinea = None;
				ui.horizontal(|ui| {
					let salida = egui::TextEdit::multiline(&mut self.nombre)
						.desired_width(f32::INFINITY)
						.desired_rows(5)
						.margin(egui::Margin::same(8))
						.show(ui);
					let id = salida.response.id;
					if ui.memory(|mem| mem.has_focus(id)) {
						self.seleccion = salida.state.cursor.char_range().filter(|r| !r.is_empty());
					}
					id_multilinea = Some(id);
				});
				let id_multilinea = id_multilinea.unwrap();

				ui.add_space(10.0);
				ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
					let icono = egui::Image::new(egui::include_image!("../assets/cut.svg"))
						.fit_to_exact_size(egui::vec2(18.0, 18.0));
					if ui.add(egui::Button::image_and_text(icono, "Cortar")).clicked() {
						use egui::TextBuffer as _;
						let rango = self.seleccion.take().unwrap_or_else(|| {
							egui::text::CCursorRange::select_all_str(self.nombre.as_str())
						});
						let recortado = rango.slice_str(self.nombre.as_str()).to_owned();
						let cursor = self.nombre.delete_selected(&rango);
						if !recortado.is_empty() {
							ui.ctx().copy_text(recortado);
						}
						if let Some(mut estado) = egui::widgets::text_edit::TextEditState::load(ui.ctx(), id_multilinea) {
							estado.cursor.set_char_range(Some(egui::text::CCursorRange::one(cursor)));
							estado.store(ui.ctx(), id_multilinea);
						}
						ui.memory_mut(|mem| mem.request_focus(id_multilinea));
					}
				});
				ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
					ui.label("Desarrollado por: Carlos @ infocat");
				});
				if !ui.memory(|mem| mem.has_focus(id_multilinea)) {
					self.seleccion = None;
				}
			});
	}
}
