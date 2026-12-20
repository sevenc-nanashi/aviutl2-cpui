use aviutl2::generic::{GenericPlugin, GenericPluginTable, HostAppHandle};
use aviutl2_cpui::{CpuiWindow, cpui};

const NAME: &str = "CPUI Counter";

#[aviutl2::plugin(GenericPlugin)]
struct Plugin {
    window: CpuiWindow,
}

impl GenericPlugin for Plugin {
    fn new(_: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
        Ok(Self {
            window: CpuiWindow::new(NAME, Counter::default)?,
        })
    }

    fn plugin_info(&self) -> GenericPluginTable {
        GenericPluginTable {
            name: NAME.into(),
            information: "aviutl2-cpui / Counter".into(),
        }
    }

    fn register(&mut self, registry: &mut HostAppHandle) {
        registry.register_window_client(NAME, &self.window).unwrap();
    }
}

#[derive(Default)]
struct Counter {
    count: u64,
    text: String,
}

impl cpui::App for Counter {
    fn ui(&mut self, ui: &mut cpui::Ui<'_>) {
        ui.container(cpui::Style::column().p(16).gap(8))
            .children(|ui| {
                ui.heading(format_args!("{}", self.count));
                if ui.button("+1").clicked() {
                    self.count += 1;
                }
                ui.text_input(&mut self.text);
            });
    }
}

aviutl2::register_generic_plugin!(Plugin);
