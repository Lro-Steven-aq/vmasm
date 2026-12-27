//! The builders of the app

use log::error;

use vm_core::{
    error::ResultIgnoringOk, memory::HeapMemory, value::Value,
};
use vm_runtime::program::{self, Program};

pub struct Debugger {
    code: String,
    vm: program::Program,

    changed: bool
}

impl Debugger {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        Self {
            code: String::from("Please Write Your VmASM Code Here"),
            vm: Program::new(Vec::new(), Default::default()),

            changed: false,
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
                self.changed = true;
                // self.update_vm().unwrap_or_else(|e| error!("{e}"));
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
        if ui.button("Clear memory").clicked() {
            match self.vm.current_memory_mut().clear() {
                Ok(_) => {},
                Err(e) => error!("Error: {e}"),
            }
        }
    }

    fn add_memory_view(&mut self, ui: &mut egui::Ui, __frame: &mut eframe::Frame) {
        ui.label("Stack Memory");
        ui.add_sized(
            [500.0, 40.0],
            egui::Label::new(show_stack(&self.vm.current_memory().stack)),
        );
        ui.label("Heap Memory");
        ui.add_sized(
            [500.0, 70.0],
            egui::Label::new(show_heap(&self.vm.current_memory().heap)),
        );
    }

    fn update_vm(&mut self) -> ResultIgnoringOk {
        if !self.changed {
            return Ok(());
        }
        let (instructions, constant_pool) = vm_runtime::parser::parse(&self.code)?;
        self.vm = Program::new(instructions, constant_pool);
        // self.vm.filter_none();
        Ok(())
    }

    fn vm_run(&mut self) -> ResultIgnoringOk {
        self.update_vm()?;
        self.vm.execute()?;
        // self.vm.current_memory_mut().clear()?;
        self.vm_reset()?;
        self.changed = false;
        Ok(())
    }

    fn vm_step(&mut self) -> ResultIgnoringOk {
        // self.update_vm()?;
        self.vm.step()?;
        self.changed = false;
        if self.vm.current_pc() >= self.vm.instructions_length() {
            self.vm_reset()?;
            self.vm.current_memory_mut().clear()?;
        }
        Ok(())
    }

    fn vm_reset(&mut self) -> ResultIgnoringOk {
        self.vm.reset_pc();
        self.changed = false;
        Ok(())
    }
}


fn show_stack(stack: &Vec<Value>) -> String {
    let mut result = String::default();
    result.push('[');
    for i in stack {
        result.push_str(&i.to_string());
        result.push_str(", ");
    }
    result.push(']');
    result
}

fn show_heap(__heap: &HeapMemory) -> String {
    let result = String::default();
    // result.push('{');
    // for (index, value) in heap.iter() {
    //     result.push_str(&format!("{index}: {value:?}"));
    //     result.push_str(", ");
    // }
    // result.push('}');
    result
}
