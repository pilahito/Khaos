use eframe::egui::{self, Color32, RichText};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{io::Write,os::unix::fs::{DirBuilderExt,OpenOptionsExt,PermissionsExt}};

const MAX_STEPS:usize=32;
const MAX_REPEATS:u8=20;
const KEYS:[&str;15]=["A","D","E","Q","S","W","Espacio","Intro","Tab","Escape","↑","↓","←","→","F5"];

#[derive(Clone,Debug,PartialEq)]
enum Step { Click(u8), Move(i32,i32), Wait(u32), Key(usize) }
impl Step {
    fn label(&self)->String {
        match *self {
            Self::Click(n)=>format!("Clic {}",["izquierdo","derecho","central"][n as usize]),
            Self::Move(x,y)=>format!("Mover X {x:+} / Y {y:+}"),
            Self::Wait(ms)=>format!("Esperar {ms} ms"),
            Self::Key(k)=>format!("Tecla {}",KEYS[k]),
        }
    }
    fn json(&self)->Value {
        match *self {
            Self::Click(n)=>json!({"accion":"clic","boton":n}),
            Self::Move(x,y)=>json!({"accion":"mover","x":x,"y":y}),
            Self::Wait(n)=>json!({"accion":"esperar","ms":n}),
            Self::Key(k)=>json!({"accion":"tecla","tecla":KEYS[k]}),
        }
    }
    fn from(v:&Value)->Option<Self> {
        let n=|s|v.get(s)?.as_i64();
        match v.get("accion")?.as_str()? {
            "clic"=>n("boton").filter(|x|(0..=2).contains(x)).map(|k|Self::Click(k as u8)),
            "mover"=>{let x=n("x")?;let y=n("y")?;((-500..=500).contains(&x)&&(-500..=500).contains(&y)).then_some(Self::Move(x as i32,y as i32))},
            "esperar"=>n("ms").filter(|x|(5..=5000).contains(x)).map(|ms|Self::Wait(ms as u32)),
            "tecla"=>KEYS.iter().position(|k|v["tecla"].as_str()==Some(k)).map(Self::Key),
            _=>None,
        }
    }
}

struct Preset {
    name: &'static str,
    description: &'static str,
    steps: &'static [Step],
    repeat: u8,
}

// Datos integrados: no se descargan ni se ejecutan comandos ni entradas del sistema.
const PRESETS: [Preset; 3] = [
    Preset {
        name: "Clic cada 50 ms",
        description: "Diez clics izquierdos con una pausa de 50 ms.",
        steps: &[Step::Click(0), Step::Wait(50)],
        repeat: 10,
    },
    Preset {
        name: "Ida y vuelta",
        description: "Desplaza el puntero de prueba, pausa y vuelve al origen.",
        steps: &[Step::Move(60, 0), Step::Wait(350), Step::Move(-60, 0)],
        repeat: 1,
    },
    Preset {
        name: "Teclas con pausa",
        description: "Tab, pausa de 200 ms e Intro, simulados en KHOS.",
        steps: &[Step::Key(8), Step::Wait(200), Step::Key(7)],
        repeat: 1,
    },
];

#[derive(Debug, PartialEq)]
struct Draft {
    name: String,
    steps: Vec<Step>,
    repeat: u8,
}

struct Preview { pos:egui::Vec2, clicks:u16, last:String, cursor:usize, round:u8, next:Instant, flash:Option<Instant> }

pub struct Editor {
    name:String, steps:Vec<Step>, repeat:u8, kind:u8, mouse:u8,
    x:i32,y:i32, ms:u32, key:usize, preview:Option<Preview>, notice:String,
    pending_preset: Option<usize>, previous_draft: Option<Draft>,
}
impl Default for Editor {
    fn default()->Self { Self{name:"Mi secuencia".into(),steps:vec![],repeat:1,kind:0,mouse:0,x:20,y:0,ms:50,key:0,preview:None,notice:String::new(),pending_preset:None,previous_draft:None} }
}

fn path()->Result<PathBuf,String> {
    let root=std::env::var_os("XDG_CONFIG_HOME").filter(|p|Path::new(p).is_absolute()).map(PathBuf::from)
        .or_else(||std::env::var_os("HOME").filter(|p|Path::new(p).is_absolute()).map(|p|Path::new(&p).join(".config")))
        .ok_or("Falta la carpeta de configuración")?;
    Ok(root.join("khos-rust/secuencia-raton-teclado.json"))
}
fn decode(s:&str)->Result<(String,u8,Vec<Step>),String> {
    let v:Value=serde_json::from_str(s).map_err(|_|"Formato no válido")?;
    let name=v["nombre"].as_str().filter(|n|!n.trim().is_empty() && n.chars().count()<=45 && !n.chars().any(|c|c.is_control())).ok_or("Nombre no válido")?;
    let count=v["repeticiones"].as_u64().filter(|n|(1..=MAX_REPEATS as u64).contains(n)).ok_or("Número de repeticiones no válido")? as u8;
    let a=v["pasos"].as_array().filter(|a|(1..=MAX_STEPS).contains(&a.len())).ok_or("Número de pasos no válido")?;
    let steps=a.iter().map(Step::from).collect::<Option<Vec<_>>>().ok_or("Hay un paso no reconocido")?;
    Ok((name.into(),count,steps))
}
impl Editor {
    fn save(&self)->Result<(),String> {
        let data=json!({"nombre": self.name.trim(), "repeticiones":self.repeat,"pasos":self.steps.iter().map(Step::json).collect::<Vec<_>>()}).to_string();
        decode(&data)?;
        let p=path()?;
        let root=p.parent().ok_or("Falta la ruta de configuración")?;
        fs::DirBuilder::new().recursive(true).mode(0o700).create(root).map_err(|e|e.to_string())?;
        let meta=fs::symlink_metadata(root).map_err(|e|e.to_string())?;
        if !meta.is_dir() || meta.permissions().mode()&0o077!=0 {return Err("La carpeta de KHOS debe ser privada".into());}
        let tmp=root.join(format!(".secuencia-{}.tmp",std::process::id()));
        let mut f=fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&tmp).map_err(|e|e.to_string())?;
        let result=f.write_all(data.as_bytes()).and_then(|_|f.sync_all()).and_then(|_|fs::rename(&tmp,&p));
        if result.is_err(){let _=fs::remove_file(tmp);}
        result.map_err(|e|e.to_string())
    }
    pub fn from_disk()->Self {
        let mut e=Self::default();
        if let Ok(p)=path() {
            if let Ok(m)=fs::symlink_metadata(&p) {
                if m.is_file() && m.len()<=16_384 {
                    match fs::read_to_string(p).map_err(|e|e.to_string()).and_then(|s|decode(&s)) {
                        Ok((n,r,s))=>{e.name=n;e.repeat=r;e.steps=s;},
                        Err(err)=>e.notice=err,
                    }
                }
            }
        }
        e
    }
    fn request_preset(&mut self, index: usize) {
        if self.preview.is_some() || index >= PRESETS.len() {
            return;
        }
        let has_draft = !self.steps.is_empty() || self.repeat != 1 || self.name != "Mi secuencia";
        if has_draft {
            self.pending_preset = Some(index);
        } else {
            self.apply_preset(index, false);
        }
    }

    fn apply_preset(&mut self, index: usize, keep_draft: bool) {
        let Some(preset) = PRESETS.get(index) else { return };
        if self.preview.is_some() {
            return;
        }
        if keep_draft && self.previous_draft.is_none() {
            self.previous_draft = Some(Draft {
                name: self.name.clone(),
                steps: self.steps.clone(),
                repeat: self.repeat,
            });
        }
        self.name = preset.name.into();
        self.steps = preset.steps.to_vec();
        self.repeat = preset.repeat;
        self.pending_preset = None;
        self.notice = "Copia lista para editar. Todavía no se ha guardado ni ejecutado.".into();
    }

    fn restore_draft(&mut self) {
        if self.preview.is_some() {
            return;
        }
        let Some(draft) = self.previous_draft.take() else { return };
        self.name = draft.name;
        self.steps = draft.steps;
        self.repeat = draft.repeat;
        self.pending_preset = None;
        self.notice = "Borrador anterior recuperado en el editor.".into();
    }

    fn catalogue(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new(RichText::new("Catálogo local de macros").strong())
            .id_salt("timeline_catalogue")
            .default_open(true)
            .show(ui, |ui| {
                ui.label("Aplica una plantilla para editar una copia. No requiere cuenta ni descargas.");
                for (i, preset) in PRESETS.iter().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(preset.name).strong());
                            ui.small(format!("{} pasos · {} ×", preset.steps.len(), preset.repeat));
                            if ui
                                .add_enabled(
                                    self.preview.is_none() && self.pending_preset.is_none(),
                                    egui::Button::new("Aplicar"),
                                )
                                .clicked()
                            {
                                self.request_preset(i);
                            }
                        });
                        ui.small(preset.description);
                    });
                }
                if let Some(i) = self.pending_preset {
                    ui.group(|ui| {
                        ui.label(format!(
                            "Ya tienes un borrador. ¿Abrir una copia de «{}»?",
                            PRESETS[i].name
                        ));
                        ui.small(if self.previous_draft.is_some() {
                            "Se mantiene recuperable el primer borrador anterior."
                        } else {
                            "Podrás recuperar el borrador anterior desde este panel."
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(self.preview.is_none(), egui::Button::new("Abrir la copia"))
                                .clicked()
                            {
                                self.apply_preset(i, true);
                            }
                            if ui.button("Cancelar").clicked() {
                                self.pending_preset = None;
                            }
                        });
                    });
                }
                if self.previous_draft.is_some() && self.pending_preset.is_none()
                    && ui.add_enabled(self.preview.is_none(), egui::Button::new("Recuperar borrador anterior")).clicked()
                {
                    self.restore_draft();
                }
            });
        ui.separator();
    }

    pub fn panel(&mut self, ui:&mut egui::Ui, ctx:&egui::Context) {
        self.catalogue(ui);
        ui.heading("Editor de ratón y teclado");
        ui.label("Añade y ordena pasos; la vista previa no toca otras ventanas ni envía teclas a programas.");
        ui.add(egui::TextEdit::singleline(&mut self.name).char_limit(45).hint_text("Nombre de la secuencia"));
        let kinds=["Clic","Mover puntero","Esperar","Tecla"];
        ui.horizontal_wrapped(|ui|{
            egui::ComboBox::from_id_salt("timeline_kind").selected_text(kinds[self.kind as usize]).show_ui(ui,|ui|{
                for (i,k) in kinds.iter().enumerate(){ui.selectable_value(&mut self.kind,i as u8,*k);}
            });
            match self.kind {
                0=>{let b=["Izquierdo","Derecho","Central"];egui::ComboBox::from_id_salt("timeline_mouse").selected_text(b[self.mouse as usize]).show_ui(ui,|ui|{
                    for (i, label) in b.iter().enumerate(){ui.selectable_value(&mut self.mouse,i as u8,*label);}
                });},
                1=>{ui.add(egui::DragValue::new(&mut self.x).prefix("X ").range(-500..=500));ui.add(egui::DragValue::new(&mut self.y).prefix("Y ").range(-500..=500));},
                2=>{ui.add(egui::DragValue::new(&mut self.ms).range(5..=5000).suffix(" ms"));},
                _=>{egui::ComboBox::from_id_salt("timeline_key").selected_text(KEYS[self.key]).show_ui(ui,|ui|{
                    for (i, k) in KEYS.iter().enumerate(){ui.selectable_value(&mut self.key,i,*k);}
                });},
            }
            if ui.add_enabled(self.preview.is_none()&&self.steps.len()<MAX_STEPS,egui::Button::new("Añadir")).clicked() {
                self.steps.push(match self.kind {0=>Step::Click(self.mouse),1=>Step::Move(self.x,self.y),2=>Step::Wait(self.ms),_=>Step::Key(self.key)});
            }
        });
        let mut swap=None;
        let mut rm=None;
        for (i,step) in self.steps.iter().enumerate() {
            ui.horizontal_wrapped(|ui|{
                ui.label(format!("{} · {}",i+1,step.label()));
                if ui.add_enabled(self.preview.is_none()&&i>0,egui::Button::new("↑")).clicked(){swap=Some((i,i-1));}
                if ui.add_enabled(self.preview.is_none()&&i+1<self.steps.len(),egui::Button::new("↓")).clicked(){swap=Some((i,i+1));}
                if ui.add_enabled(self.preview.is_none(),egui::Button::new("Quitar")).clicked(){rm=Some(i);}
            });
        }
        if let Some((a,b))=swap { self.steps.swap(a,b); }
        if let Some(i)=rm { self.steps.remove(i); }
        ui.horizontal_wrapped(|ui|{
            ui.add_enabled(self.preview.is_none(),egui::DragValue::new(&mut self.repeat).range(1..=MAX_REPEATS).prefix("Repeticiones: "));
            if ui.add_enabled(self.preview.is_none()&&!self.steps.is_empty(),egui::Button::new("Guardar")).clicked(){
                self.notice=match self.save(){Ok(())=>"Secuencia guardada de forma local.".into(),Err(e)=>e};
            }
            if self.preview.is_some() {
                if ui.button("Parar vista previa").clicked(){self.preview=None;self.notice="Vista previa detenida.".into();}
            } else if ui.add_enabled(!self.steps.is_empty(),egui::Button::new("Probar en el recuadro")).clicked(){
                self.preview=Some(Preview{pos:egui::Vec2::ZERO, clicks:0,last:"Preparado".into(),cursor:0,round:0,next:Instant::now(),flash:None});
            }
        });
        let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),118.0),egui::Sense::hover());
        let p=ui.painter_at(rect);
        p.rect_filled(rect,7.0,Color32::from_rgb(15,26,34));
        let mut done=None;
        if let Some(f)=&mut self.preview {
            let now=Instant::now();
            let mut work=0;
            while now>=f.next && f.round<self.repeat && work<16 {
                let step=&self.steps[f.cursor];
                f.last=step.label();
                match *step {
                    Step::Click(_)=>{f.clicks+=1;f.flash=Some(now+Duration::from_millis(100));},
                    Step::Move(x,y)=>f.pos+=egui::vec2(x as f32,y as f32),
                    Step::Wait(ms)=>f.next=now+Duration::from_millis(ms as u64),
                    Step::Key(_)=>{},
                }
                f.cursor+=1; work+=1;
                if f.cursor==self.steps.len(){f.cursor=0;f.round+=1;}
            }
            let point=(rect.center()+f.pos).clamp(rect.min+egui::vec2(12.,32.),rect.max-egui::vec2(12.,12.));
            p.circle_filled(point,if f.flash.is_some_and(|t|t>now){10.0}else{5.0},Color32::LIGHT_GREEN);
            p.text(rect.left_top()+egui::vec2(6.,6.),egui::Align2::LEFT_TOP,format!("{} · {} clics simulados",f.last,f.clicks),egui::FontId::proportional(13.),Color32::WHITE);
            if f.round>=self.repeat{done=Some(f.clicks);}
            ctx.request_repaint_after(Duration::from_millis(12));
        } else {
            p.text(rect.center(),egui::Align2::CENTER_CENTER,"Aquí se simulan los pasos. No se toca el ratón real.",egui::FontId::proportional(13.),Color32::LIGHT_BLUE);
        }
        if let Some(n)=done {self.preview=None;self.notice=format!("Vista previa terminada: {n} clics simulados.");}
        if !self.notice.is_empty(){ui.label(RichText::new(&self.notice).color(Color32::LIGHT_GREEN));}
        ui.small("La asignación a botones físicos todavía no está verificada.");
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn all_catalogue_templates_round_trip() {
        for p in &PRESETS {
            let json = json!({"nombre": p.name, "repeticiones":p.repeat,
                "pasos":p.steps.iter().map(Step::json).collect::<Vec<_>>()});
            let (name, repeat, steps) = decode(&json.to_string()).unwrap();
            assert_eq!(name, p.name);
            assert_eq!(repeat, p.repeat);
            assert_eq!(steps, p.steps);
        }
    }
    #[test] fn a_catalogue_copy_is_editable_without_modifying_template() {
        let mut editor = Editor::default();
        editor.request_preset(0);
        editor.steps[1] = Step::Wait(125);
        assert_eq!(editor.name, PRESETS[0].name);
        assert_eq!(PRESETS[0].steps[1], Step::Wait(50));
        assert!(editor.notice.contains("no se ha guardado"));
    }
    #[test] fn a_custom_draft_is_confirmed_and_can_be_recovered() {
        let mut editor = Editor::default();
        editor.name = "Mi borrador".into();
        editor.steps = vec![Step::Wait(91)];
        editor.repeat = 3;
        editor.request_preset(1);
        assert_eq!(editor.pending_preset, Some(1));
        assert_eq!(editor.steps, vec![Step::Wait(91)]);
        editor.apply_preset(1, true);
        assert_eq!(editor.pending_preset, None);
        assert_eq!(editor.steps, PRESETS[1].steps);
        editor.restore_draft();
        assert_eq!(editor.name, "Mi borrador");
        assert_eq!(editor.repeat, 3);
        assert_eq!(editor.steps, vec![Step::Wait(91)]);
    }
    #[test] fn cannot_swap_drafts_during_a_preview() {
        let mut editor = Editor::default();
        editor.request_preset(0);
        editor.preview=Some(Preview{pos:egui::Vec2::ZERO, clicks:0,last:String::new(),
            cursor:0,round:0,next:Instant::now(),flash:None});
        editor.request_preset(1);
        editor.apply_preset(1, true);
        assert_eq!(editor.steps, PRESETS[0].steps);
        assert!(editor.pending_preset.is_none());
    }
    #[test] fn loads_click_at_exact_fifty_millis(){
        let (_,n,s)=decode(r#"{"nombre":"Clic","repeticiones":10,"pasos":[{"accion":"clic","boton":0},{"accion":"esperar","ms":50}]}"#).unwrap();
        assert_eq!(n,10);
        assert_eq!(s,[Step::Click(0),Step::Wait(50)]);
    }
    #[test] fn rejects_unbounded_and_unknown_input(){
        assert!(Step::from(&json!({"accion":"clic","boton":4})).is_none());
        assert!(Step::from(&json!({"accion":"mover","x":700,"y":10})).is_none());
        assert!(decode(r#"{"nombre":"Infinito","repeticiones":999,"pasos":[{"accion":"tecla","tecla":"W"}]}"#).is_err());
    }
}
