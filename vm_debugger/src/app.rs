use vm_runtime::{error::ResultIgnoringOk, program::{self, Program}};

pub struct Debugger {
    code: String,
    vm: Option<program::Program>,
}

impl Debugger {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        Self {
            code: String::from("Please Write Your VmASM Code Here"),
            vm: None,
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
    fn update(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        /*总体布局：竖直 */
        ui.vertical(|ui| {
            ui.label("Input(VMASM): ");
            ui.add_sized(
                [500.0, 300.0],
                egui::TextEdit::multiline(&mut self.code),
            );
            if ui.button("Run").clicked() {
                match self.vm_build_and_run() {
                    Ok(_) => {},
                    Err(e) => {
                        eprintln!("{e}");
                    },
                };
            }
        });
        /*竖直布局结束.  */
    }




    fn vm_build_and_run(&mut self) -> ResultIgnoringOk {
        /*
            VM 核心给 program 加入": 
                reset_pc, 
                set_pc, 
                current_pc, 
                current_memory, 
                step(单步，也就是__execute方法)
            这几个方法。
         */
        self.vm = Some(Program::new(vm_runtime::parser::parse(&self.code)?));
        
        self.vm.take().unwrap().execute()?;

        Ok(())
    }
}
