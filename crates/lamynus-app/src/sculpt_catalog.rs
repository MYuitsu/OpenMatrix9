// SPDX-License-Identifier: LGPL-2.1-or-later
//! Blender 5.3 Essentials names. A reference entry never dispatches without
//! an Lamynus evaluator. Lamynus's original action names remain stable in history.
use lamynus_scene::sculpt::Brush;

#[derive(Clone, Copy)]
pub struct Preset {
    pub group: &'static str,
    pub name: &'static str,
    pub keywords: &'static str,
    pub action: Option<(&'static str, Brush)>,
}

macro_rules! active {
    ($group:literal, $name:literal, $vi:literal, $command:literal, $brush:ident) => {
        Preset {
            group: $group,
            name: $name,
            keywords: $vi,
            action: Some((concat!("Sculpt ", $command), Brush::$brush)),
        }
    };
}
macro_rules! pending {
    ($group:literal, $name:literal, $vi:literal) => {
        Preset {
            group: $group,
            name: $name,
            keywords: $vi,
            action: None,
        }
    };
}

#[rustfmt::skip]
pub static PRESETS: &[Preset] = &[
    active!("Form", "Draw", "đắp nổi", "Brush", Draw),
    active!("Form", "Draw Sharp", "đắp nét sắc", "Draw Sharp", DrawSharp),
    active!("Form", "Clay", "đắp đất", "Clay", Clay),
    active!("Form", "Clay Strips", "đắp dải đất", "Clay Strips", ClayStrips),
    active!("Form", "Clay Thumb", "miết đất", "Clay Thumb", ClayThumb),
    active!("Form", "Layer", "đắp lớp", "Layer", Layer),
    active!("Form", "Inflate/Deflate", "làm phồng co", "Inflate", Inflate),
    active!("Form", "Blob", "tạo bướu", "Blob", Blob),
    active!("Form", "Crease Polish", "khắc rãnh", "Crease", Crease),
    active!("Form", "Crease Sharp", "khắc rãnh sắc", "Crease Sharp", CreaseSharp),
    active!("Surface", "Smooth", "làm mịn", "Smooth", Smooth),
    active!("Surface", "Flatten/Contrast", "làm phẳng tương phản", "Flatten", Flatten),
    active!("Surface", "Plateau", "mặt phẳng cố định", "Plateau", Plateau),
    active!("Surface", "Fill/Deepen", "lấp sâu", "Fill", Fill),
    active!("Surface", "Scrape/Fill", "gọt lấp", "Scrape", Scrape),
    active!("Surface", "Trim", "gọt theo hướng", "Trim", Trim),
    active!("Surface", "Scrape Multiplane", "gọt hai mặt", "Scrape Multiplane", ScrapeMultiplane),
    active!("Transform", "Pinch/Magnify", "bóp cạnh", "Pinch", Pinch),
    active!("Transform", "Grab", "kéo hình", "Drag", Drag),
    active!("Transform", "Grab 2D", "kéo theo hình chiếu", "Grab 2D", Grab2D),
    active!("Transform", "Grab Silhouette", "kéo biên dạng", "Grab Silhouette", GrabSilhouette),
    active!("Transform", "Elastic Grab", "kéo đàn hồi", "Elastic Grab", ElasticGrab),
    active!("Transform", "Elastic Snake Hook", "móc đàn hồi", "Elastic Snake Hook", ElasticSnakeHook),
    pending!("Transform", "Scene Project", "chiếu lên vật thể"),
    active!("Transform", "Snake Hook", "kéo gai", "Snake Hook", SnakeHook),
    active!("Transform", "Pull", "kéo mềm", "Pull", Pull),
    active!("Transform", "Thumb", "trượt bề mặt", "Thumb", Thumb),
    pending!("Transform", "Pose", "tạo dáng"),
    active!("Transform", "Nudge", "đẩy dọc mặt", "Nudge", Nudge),
    active!("Transform", "Twist", "xoắn", "Twist", Twist),
    active!("Transform", "Relax Slide", "trượt lưới", "Relax Slide", RelaxSlide),
    active!("Transform", "Relax Pinch", "dồn lưới", "Relax Pinch", RelaxPinch),
    pending!("Transform", "Boundary", "biến dạng biên"),
    pending!("Utility", "Density", "mật độ"),
    active!("Utility", "Mask", "che vùng mặt nạ bảo vệ", "Mask", Mask),
    active!("Utility", "Face Set Paint", "vẽ tô nhóm mặt draw face sets", "Face Set Paint", FaceSetPaint),
    pending!("Utility", "Erase Multires Displacement", "xóa dịch chuyển"),
    pending!("Utility", "Smear Multires Displacement", "miết dịch chuyển"),
    pending!("Paint", "Airbrush", "phun màu"),
    pending!("Paint", "Blend Hard", "trộn cứng"),
    pending!("Paint", "Blend Soft", "trộn mềm"),
    pending!("Paint", "Blend Square", "trộn vuông"),
    pending!("Paint", "Blur", "làm mờ"),
    pending!("Paint", "Paint Blend", "tô trộn"),
    pending!("Paint", "Paint Hard", "tô cứng"),
    pending!("Paint", "Paint Hard Pressure", "tô cứng theo lực"),
    pending!("Paint", "Paint Soft", "tô mềm"),
    pending!("Paint", "Paint Soft Pressure", "tô mềm theo lực"),
    pending!("Paint", "Paint Square", "tô vuông"),
    pending!("Paint", "Sharpen", "tăng nét"),
    pending!("Paint", "Smear", "miết màu"),
    pending!("Cloth", "Drag Cloth", "kéo vải"),
    pending!("Cloth", "Push Cloth", "đẩy vải"),
    pending!("Cloth", "Grab Cloth", "nắm vải"),
    pending!("Cloth", "Grab Planar Cloth", "nắm dải vải"),
    pending!("Cloth", "Grab Random Cloth", "nắm vải ngẫu nhiên"),
    pending!("Cloth", "Inflate Cloth", "phồng vải"),
    pending!("Cloth", "Expand/Contract Cloth", "giãn co vải"),
    pending!("Cloth", "Pinch Point Cloth", "gom vải"),
    pending!("Cloth", "Pinch Folds Cloth", "xếp nếp"),
    pending!("Cloth", "Bend/Twist Cloth", "gập xoắn vải"),
    pending!("Cloth", "Stretch/Move Cloth", "căng dời vải"),
    pending!("Cloth", "Bend Boundary Cloth", "gập mép"),
    pending!("Cloth", "Twist Boundary Cloth", "xoắn mép"),
    pending!("Curves", "Select", "chọn sợi"),
    pending!("Curves", "Add", "thêm sợi"),
    pending!("Curves", "Delete", "xóa sợi"),
    pending!("Curves", "Cut", "cắt sợi"),
    pending!("Curves", "Density", "mật độ sợi"),
    pending!("Curves", "Comb", "chải râu tóc"),
    pending!("Curves", "Pull Tips", "kéo ngọn snake hook"),
    pending!("Curves", "Grow/Shrink", "tăng giảm chiều dài"),
    pending!("Curves", "Pinch", "gom sợi"),
    pending!("Curves", "Puff", "dựng sợi"),
    pending!("Curves", "Smooth", "làm mượt sợi"),
    pending!("Curves", "Slide", "trượt gốc"),
    pending!("Grease Pencil", "Smooth", "làm mịn nét"),
    pending!("Grease Pencil", "Thickness", "độ dày nét"),
    pending!("Grease Pencil", "Strength", "độ đậm nét"),
    pending!("Grease Pencil", "Randomize", "ngẫu nhiên"),
    pending!("Grease Pencil", "Grab", "kéo nét"),
    pending!("Grease Pencil", "Pull", "đẩy nét"),
    pending!("Grease Pencil", "Twist", "xoắn nét"),
    pending!("Grease Pencil", "Pinch", "bóp nét"),
    pending!("Grease Pencil", "Clone", "sao chép nét"),
];

pub fn enabled() -> impl Iterator<Item = (&'static str, Brush)> {
    PRESETS.iter().filter_map(|p| p.action)
}

pub fn command(input: &str) -> Option<(&'static str, Brush)> {
    let input = input.trim().trim_start_matches('_');
    if !input.get(..6)?.eq_ignore_ascii_case("sculpt") {
        return None;
    }
    let key = normalize(&input[6..]);
    if key == "drawfacesets" { return Some(("Sculpt Face Set Paint",Brush::FaceSetPaint)); }
    if key.is_empty() {
        return None;
    }
    PRESETS.iter().find_map(|p| {
        let (name, brush) = p.action?;
        (normalize(&name[7..]) == key || normalize(p.name) == key).then_some((name, brush))
    })
}

pub fn normalize(input: &str) -> String {
    input
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| {
            Some(match c {
                'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ'
                | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' => 'a',
                'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => {
                    'e'
                }
                'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
                'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ'
                | 'ớ' | 'ở' | 'ỡ' | 'ợ' => 'o',
                'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => {
                    'u'
                }
                'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
                'đ' => 'd',
                _ if c.is_whitespace() || matches!(c, '/' | '-' | '_' | '\u{300}'..='\u{36f}') => {
                    return None;
                }
                _ => c,
            })
        })
        .collect()
}

impl Preset {
    pub fn matches(&self, key: &str) -> bool {
        key.is_empty()
            || [
                self.name,
                self.group,
                self.keywords,
                self.action.map_or("", |a| a.0),
            ]
            .iter()
            .any(|s| normalize(s).contains(key))
    }
}
