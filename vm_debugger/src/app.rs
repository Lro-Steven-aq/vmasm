use log::error;

use vm_runtime::{
    error::ResultIgnoringOk,
    program::{self, Program},
};

pub struct Debugger {
    code: String,
    vm: program::Program,
}

impl Debugger {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        Self {
            code: String::from("Please Write Your VmASM Code Here"),
            vm: Program::new(Vec::new()),
        }
    }
}

impl eframe::App for Debugger {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.update(ui, frame);
        });
    }
}

impl Debugger {
    fn update(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        /*总体布局：竖直 */
        ui.vertical(|ui| {
            ui.label("Input(VMASM): ");
            if ui.add_sized([500.0, 300.0], egui::TextEdit::multiline(&mut self.code)).changed() {
                self.update_vm().unwrap_or_else(|e| error!("{e}"));
            };

            ui.separator();
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    self.add_control_panel(ui, frame);
                });
                ui.vertical(|ui| {
                    self.add_memory_view(ui, frame);
                });
            });
        });
        /*竖直布局结束.  */
    }

    fn add_control_panel(&mut self, ui: &mut egui::Ui, __frame: &mut eframe::Frame) {
        if ui.button("Run").clicked() {
            match self.vm_run() {
                Ok(_) => {}
                Err(e) => error!("{e}"),
            };
        }
        if ui.button("Step").clicked() {
            match self.vm_step() {
                Ok(_) => {}
                Err(e) => error!("{e}"),
            }
        }
        if ui.button("Reset").clicked() {
            match self.vm_reset() {
                Ok(_) => {}
                Err(e) => error!("{e}"),
            }
        }
    }

    fn add_memory_view(&mut self, ui: &mut egui::Ui, __frame: &mut eframe::Frame) {
        ui.label("Stack Memory");
        ui.add_sized(
            [100.0, 50.0],
            egui::Label::new(format!("{:?}", self.vm.current_memory().stack)),
        );
        ui.label("Heap Memory");
        ui.add_sized(
            [100.0, 50.0],
            egui::Label::new(format!("{:?}", self.vm.current_memory().heap)),
        );
    }

    fn update_vm(&mut self) -> ResultIgnoringOk {
        if !self.vm.is_empty() {
            return Ok(());
        }
        self.vm = Program::new(vm_runtime::parser::parse(&self.code)?);
        // self.vm.filter_none();
        Ok(())
    }

    fn vm_run(&mut self) -> ResultIgnoringOk {
        self.update_vm()?;
        self.vm.execute()?;
        self.vm.current_memory_mut().clear()?;
        self.vm_reset()?;
        Ok(())
    }

    fn vm_step(&mut self) -> ResultIgnoringOk {
        self.update_vm()?;
        self.vm.step()?;
        Ok(())
    }

    fn vm_reset(&mut self) -> ResultIgnoringOk {
        self.vm.reset_pc();
        Ok(())
    }
}
