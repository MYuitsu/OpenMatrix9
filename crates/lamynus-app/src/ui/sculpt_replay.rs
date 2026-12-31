// SPDX-License-Identifier: LGPL-2.1-or-later
//! Opt-in native fixture replay used by the Sculpt recording.
use super::*;
pub(super) mod bench;
use serde_json::{Value, json};
use std::{cell::RefCell, io::Write};
thread_local! {static RECORD:RefCell<Option<Record>>=const{RefCell::new(None)};}
struct Record {
    dir: PathBuf,
    steps: Vec<Value>,
    next: usize,
    waiting: bool,
    before: Vec<[f64; 3]>,
    original: Vec<[f64; 3]>,
}
pub(super) fn frame(app: &mut MatrixApp, ctx: &egui::Context, raw: &mut egui::RawInput) {
    raw.focused = true;
    // This isolated audit replays one recorded pointer stream through egui.
    raw.events
        .retain(|e| matches!(e, egui::Event::Screenshot { .. }));
    if let Some(v) = raw.viewports.get_mut(&raw.viewport_id) {
        v.focused = Some(true);
    }
    RECORD.with_borrow_mut(|slot|{
 let rec=slot.get_or_insert_with(||{
   let dir=PathBuf::from(std::env::var_os("LAMYNUS_RECORD_MIRROR").unwrap());
   let steps=serde_json::from_slice(&std::fs::read(dir.join("steps.json")).unwrap()).unwrap();
   std::fs::File::create(dir.join("states.jsonl")).unwrap();
   let camera=&mut app.controller.workspace.views.get_mut(&ViewId::Perspective).unwrap().camera;
   camera.eye=[0.,-43.,0.];camera.target=[0.;3];camera.up=[0.,0.,1.];camera.revision+=1;
   app.open_sculpt("Sculpt");
   Record{dir,steps,next:0,waiting:false,before:vec![],original:vec![]}
 });
 if rec.waiting {
   for event in &raw.events{
    let egui::Event::Screenshot{user_data,image,..}=event else{continue};
    if user_data.data.as_ref().and_then(|d|d.downcast_ref::<usize>())!=Some(&rec.next){continue;}
    let mut out=std::io::BufWriter::new(std::fs::File::create(rec.dir.join(format!("frame-{:04}.bmp",rec.next))).unwrap());
    let rgb=image.pixels.iter().flat_map(|p|[p.r(),p.g(),p.b()]).collect::<Vec<_>>();
    image::codecs::bmp::BmpEncoder::new(&mut out).encode(&rgb,image.size[0] as u32,image.size[1] as u32,image::ExtendedColorType::Rgb8).unwrap();
    if let Some(check)=rec.steps[rec.next]["check"].as_str() {
     let ent=app.controller.document().entities.values().next().unwrap();
     let lamynus_core::geometry::Geometry::Mesh(m)=&ent.geometry else{panic!()};
     if rec.original.is_empty(){rec.original=m.vertices.clone(); rec.before=m.vertices.clone();}
     let mut sides=[0usize;2];let mut max=0.0f64;let mut symmetry_error=0.0f64;
     let key=|p:[f64;3]|p.map(|v|(v*1e8).round() as i64);
     let paired=rec.original.iter().enumerate().map(|(i,&p)|(key(p),i)).collect::<std::collections::BTreeMap<_,_>>();
     for(i,&p)in m.vertices.iter().enumerate(){
       let d=(0..3).map(|a|(p[a]-rec.before[i][a]).powi(2)).sum::<f64>().sqrt();
       if d>1e-8{sides[usize::from(rec.original[i][0]>0.)]+=1;max=max.max(d);}
       let [x,y,z]=rec.original[i];let j=paired[&key([-x,y,z])];
       let mirror=[-p[0],p[1],p[2]];symmetry_error=symmetry_error.max((0..3).map(|a|(m.vertices[j][a]-mirror[a]).powi(2)).sum::<f64>().sqrt());
     }
     let undo=app.controller.coordinator().undo_len();
     let range=m.vertices.iter().map(|p|p.iter().map(|v|v*v).sum::<f64>().sqrt()).fold([f64::INFINITY,0f64],|a,r|[a[0].min(r),a[1].max(r)]);
     let receipt=json!({"frame":rec.next,"step":check,"brush":app.sculpt.as_ref().map(|s|s.brush),"mirror":app.sculpt.as_ref().map(|s|s.mirror_axes[0]),"vertices":m.vertices.len(),"faces":m.faces.len(),"radius_range":range,"left":sides[0],"right":sides[1],"max_mm":max,"pair_error_mm":symmetry_error,"undo":undo});
     let mut log=std::fs::OpenOptions::new().create(true).append(true).open(rec.dir.join("states.jsonl")).unwrap();
     writeln!(log,"{}",receipt).unwrap();
     rec.before.clone_from(&m.vertices);
    }
    rec.next+=1;rec.waiting=false;break;
   }
   if rec.waiting{ctx.request_repaint();return;}
 }
 if rec.next>=rec.steps.len(){if rec.next==rec.steps.len(){app.controller.save_archive_for_batch(&rec.dir.join("Mirror-X-8.lamx")).unwrap();rec.next+=1;}
 app.audit_window_close(ctx);return;}
 // Wait until the clean sphere has reached the viewport before taking its baseline.
 if rec.next==0 && (app.passes<18 || !app.gpu_drawn_views.contains(&ViewId::Perspective)){ctx.request_repaint();return;}
 let s=&rec.steps[rec.next];
 let pos=if let Some(label)=s["slider"].as_str(){
   let rect=ctx.data_mut(|d|d.get_temp::<egui::Rect>(egui::Id::new(("sculpt-film-slider",label)))).unwrap();
   rect.lerp_inside(egui::vec2(s["fraction"].as_f64().unwrap() as f32,0.5))
 }else if let Some(l)=s["widget"].as_str(){ctx.data_mut(|d|d.get_temp::<egui::Pos2>(egui::Id::new(("sculpt-film",l)))).unwrap()}
 else{app.view_rects[&ViewId::Perspective].center()+egui::vec2(s["x"].as_f64().unwrap_or(0.) as f32,s["y"].as_f64().unwrap_or(0.) as f32)};
 match s["event"].as_str().unwrap(){ "move"=>raw.events.push(egui::Event::PointerMoved(pos)),e@("up"|"down"|"orbit_down"|"orbit_up")=>raw.events.push(egui::Event::PointerButton{pos,button:if e.starts_with("orbit"){egui::PointerButton::Secondary}else{egui::PointerButton::Primary},pressed:e.ends_with("down"),modifiers:Modifiers::NONE}),_=>{}}
 ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(rec.next)));rec.waiting=true;ctx.request_repaint();
 });
}
