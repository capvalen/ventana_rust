use eframe::egui;
use winit::dpi::LogicalPosition;
#[cfg(target_os = "linux")]
use winit::platform::x11::EventLoopBuilderExtX11 as _;

const MARGEN_TEXTO: i8 = 8;

fn cargar_icono() -> egui::IconData {
	eframe::icon_data::from_png_bytes(include_bytes!("../assets/cut-fondo.png"))
		.expect("PNG de ícono inválido")
}

fn main() -> eframe::Result {
	let mut options = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default()
			.with_inner_size([350.0, 210.0])
			.with_min_inner_size([260.0, 160.0])
			.with_decorations(false)
			.with_transparent(true)
			.with_resizable(true)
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
		"Nota auxiliar",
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

struct App {
	nombre: String,
	seleccion: Option<egui::text::CCursorRange>,
	foco_pendiente: bool,
	lineas: usize,
	alto_pie: f32,
}

impl Default for App {
	fn default() -> Self {
		Self {
			nombre: String::new(),
			seleccion: None,
			foco_pendiente: true,
			lineas: 1,
			alto_pie: 0.0,
		}
	}
}

impl eframe::App for App {
	fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
		[0.0, 0.0, 0.0, 0.0]
	}

	fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
		if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
			ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
		}
		egui::CentralPanel::default()
			.frame(
				egui::Frame::central_panel(ui.style())
					.inner_margin(egui::Margin::same(12))
					.corner_radius(egui::CornerRadius::same(8)),
			)
			.show(ui, |ui| {
				// Barra de título propia con solo el botón de cerrar.
				let lado_cerrar = 28.0;
				let (rect_barra, _) = ui.allocate_exact_size(
					egui::vec2(ui.available_width(), lado_cerrar),
					egui::Sense::hover(),
				);
				let rect_cerrar = egui::Rect::from_min_size(
					egui::pos2(rect_barra.right() - lado_cerrar, rect_barra.top()),
					egui::vec2(lado_cerrar, lado_cerrar),
				);
				let rect_arrastre = egui::Rect::from_min_max(
					rect_barra.min,
					egui::pos2(rect_cerrar.left(), rect_barra.bottom()),
				);
				let resp_arrastre = ui.interact(
					rect_arrastre,
					ui.scope_id().with("arrastre_ventana"),
					egui::Sense::click_and_drag(),
				);
				if resp_arrastre.drag_started() {
					ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
				}
				ui.painter().text(
					egui::pos2(rect_arrastre.left() + 2.0, rect_arrastre.center().y),
					egui::Align2::LEFT_CENTER,
					"Nota auxiliar",
					egui::FontId::proportional(13.0),
					ui.visuals().text_color(),
				);
				let resp_cerrar =
					ui.interact(rect_cerrar, ui.scope_id().with("cerrar"), egui::Sense::click());
				let hover_cerrar = resp_cerrar.hovered();
				if hover_cerrar {
					ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
					ui.painter().circle_filled(
						rect_cerrar.center(),
						11.0,
						egui::Color32::from_rgb(220, 53, 69),
					);
				}
				let color_x = if hover_cerrar {
					egui::Color32::WHITE
				} else {
					ui.visuals().text_color()
				};
				let centro = rect_cerrar.center();
				let radio = 5.0;
				let trazo = egui::Stroke::new(1.5, color_x);
				ui.painter().line_segment(
					[
						centro + egui::vec2(-radio, -radio),
						centro + egui::vec2(radio, radio),
					],
					trazo,
				);
				ui.painter().line_segment(
					[
						centro + egui::vec2(-radio, radio),
						centro + egui::vec2(radio, -radio),
					],
					trazo,
				);
				if resp_cerrar.clicked() {
					ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
				}

				ui.add_space(6.0);
				ui.label(egui::RichText::new("¡Nota rápida!").strong());
				ui.add_space(2.0);

				let espacio_pie = ui.spacing().item_spacing.y;
				let alto_pie_estimado = if self.alto_pie > 0.0 {
					self.alto_pie
				} else {
					ui.spacing().interact_size.y * 2.0 + espacio_pie * 2.0 + 10.0
				};
				let altura_campo =
					(ui.available_height() - espacio_pie - alto_pie_estimado).max(1.0);
				let ancho_campo = ui.available_width();
				let area = ui.allocate_ui_with_layout(
					egui::vec2(ancho_campo, altura_campo),
					egui::Layout::top_down(egui::Align::Min),
					|ui| {
						egui::ScrollArea::vertical()
							.auto_shrink([false, false])
							.min_scrolled_height(0.0)
							.max_height(altura_campo)
							.show(ui, |ui| {
								egui::TextEdit::multiline(&mut self.nombre)
									.hint_text("Contenido de la nota")
									.desired_width(f32::INFINITY)
									.desired_rows(1)
									.frame(egui::Frame::NONE.inner_margin(egui::Margin::same(
										MARGEN_TEXTO,
									)))
									.show(ui)
							})
							.inner
					},
				);
				let salida = area.inner;
				let rect_campo = area.response.rect;
				let id_multilinea = salida.response.id;

				if self.foco_pendiente {
					salida.response.request_focus();
					self.foco_pendiente = false;
					ui.ctx().request_repaint();
				}

				let enfocado = ui.memory(|mem| mem.has_focus(id_multilinea));
				if enfocado {
					self.seleccion = salida.state.cursor.char_range().filter(|r| !r.is_empty());
				} else {
					self.seleccion = None;
				}

				// Borde redondeado de 1px alrededor del área de texto.
				ui.painter().rect_stroke(
					rect_campo,
					egui::CornerRadius::same(6),
					egui::Stroke::new(1.0, egui::Color32::from_rgb(0xf7, 0xdf, 0x6a)),
					egui::StrokeKind::Inside,
				);

				// Si el texto crece con Enter, la ventana crece hacia abajo.
				let lineas = self.nombre.split('\n').count();
				if lineas > self.lineas {
					let alto_contenido =
						salida.galley.size().y + 2.0 * f32::from(MARGEN_TEXTO);
					if alto_contenido > rect_campo.height() {
						let extra = (alto_contenido - rect_campo.height()).ceil();
						let tam_ventana = ui.ctx().viewport_rect().size();
						ui.ctx()
							.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
								tam_ventana.x,
								tam_ventana.y + extra,
							)));
					}
				}
				self.lineas = lineas;

				let inicio_pie = ui.cursor().min.y;
				ui.add_space(6.0);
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
						if let Some(mut estado) =
							egui::widgets::text_edit::TextEditState::load(ui.ctx(), id_multilinea)
						{
							estado.cursor.set_char_range(Some(egui::text::CCursorRange::one(
								cursor,
							)));
							estado.store(ui.ctx(), id_multilinea);
						}
						ui.memory_mut(|mem| mem.request_focus(id_multilinea));
					}
				});
				ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
					ui.label("Desarrollado por: Carlos @ infocat");
				});
				let nuevo_alto_pie = (ui.cursor().min.y - inicio_pie).max(0.0);
				if (nuevo_alto_pie - self.alto_pie).abs() > 0.5 {
					self.alto_pie = nuevo_alto_pie;
					ui.ctx().request_repaint();
				}
			});

		bordes_redimensionado(ui);
	}
}

fn zona_redimensionado(
	ui: &mut egui::Ui,
	id: &'static str,
	rect: egui::Rect,
	direccion: egui::viewport::ResizeDirection,
	cursor: egui::CursorIcon,
) {
	let resp = ui.interact(rect, ui.scope_id().with(id), egui::Sense::click_and_drag());
	if resp.hovered() || resp.dragged() {
		ui.ctx().set_cursor_icon(cursor);
	}
	if resp.drag_started() {
		ui.ctx()
			.send_viewport_cmd(egui::ViewportCommand::BeginResize(direccion));
	}
}

fn bordes_redimensionado(ui: &mut egui::Ui) {
	use egui::viewport::ResizeDirection as D;
	let r = ui.max_rect();
	let g = 5.0;
	let esq = 12.0;
	let x0 = r.left();
	let x1 = r.right();
	let y0 = r.top();
	let y1 = r.bottom();

	zona_redimensionado(
		ui,
		"rz_norte",
		egui::Rect::from_min_max(egui::pos2(x0 + esq, y0), egui::pos2(x1 - esq, y0 + g)),
		D::North,
		egui::CursorIcon::ResizeVertical,
	);
	zona_redimensionado(
		ui,
		"rz_sur",
		egui::Rect::from_min_max(egui::pos2(x0 + esq, y1 - g), egui::pos2(x1 - esq, y1)),
		D::South,
		egui::CursorIcon::ResizeVertical,
	);
	zona_redimensionado(
		ui,
		"rz_oeste",
		egui::Rect::from_min_max(egui::pos2(x0, y0 + esq), egui::pos2(x0 + g, y1 - esq)),
		D::West,
		egui::CursorIcon::ResizeHorizontal,
	);
	zona_redimensionado(
		ui,
		"rz_este",
		egui::Rect::from_min_max(egui::pos2(x1 - g, y0 + esq), egui::pos2(x1, y1 - esq)),
		D::East,
		egui::CursorIcon::ResizeHorizontal,
	);
	zona_redimensionado(
		ui,
		"rz_no",
		egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x0 + esq, y0 + esq)),
		D::NorthWest,
		egui::CursorIcon::ResizeNwSe,
	);
	zona_redimensionado(
		ui,
		"rz_ne",
		egui::Rect::from_min_max(egui::pos2(x1 - esq, y0), egui::pos2(x1, y0 + esq)),
		D::NorthEast,
		egui::CursorIcon::ResizeNeSw,
	);
	zona_redimensionado(
		ui,
		"rz_so",
		egui::Rect::from_min_max(egui::pos2(x0, y1 - esq), egui::pos2(x0 + esq, y1)),
		D::SouthWest,
		egui::CursorIcon::ResizeNeSw,
	);
	zona_redimensionado(
		ui,
		"rz_se",
		egui::Rect::from_min_max(egui::pos2(x1 - esq, y1 - esq), egui::pos2(x1, y1)),
		D::SouthEast,
		egui::CursorIcon::ResizeNwSe,
	);
}
