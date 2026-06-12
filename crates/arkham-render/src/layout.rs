//! 虚拟文本框布局引擎：逐行移植旧引擎 rich_text_render/VirtualTextBox.py。
//!
//! 纯几何逻辑：对象宽高由调用方预先计算传入，本模块不触碰字体。
//! 行为契约以 fixtures/layout/cases.json 为准。保真要点：
//! - Python round() 为银行家舍入（round-half-to-even），见 py_round；
//! - flex 高度分配为 int() 截断除法；
//! - get_render_list 的 flex 平移会原地修改共享渲染项（旧实现的浅拷贝
//!   副作用），调用两次会二次平移——按调用一次的管线语义忠实复刻；
//! - 行首禁则标点回拉上一行末对象、行尾禁则标点悬挂推到下一行；
//! - 多边形行边界为密集采样取最保守区间，含水平边/端点容差等怪癖。

/// Python round()：银行家舍入（round-half-to-even），返回整数值
pub fn py_round(v: f64) -> i64 {
    let floor = v.floor();
    let diff = v - floor;
    if diff > 0.5 {
        floor as i64 + 1
    } else if diff < 0.5 {
        floor as i64
    } else if (floor as i64) % 2 == 0 {
        floor as i64
    } else {
        floor as i64 + 1
    }
}

/// 文本对象（布局阶段只用 text/width/height，其余字段透传给渲染阶段）
#[derive(Debug, Clone, PartialEq)]
pub struct TextObject {
    pub text: String,
    pub font_name: String,
    pub font_size: f64,
    pub height: i64,
    pub width: i64,
    /// 十六进制颜色字符串（构造时由 convert_color 归一化）
    pub color: String,
    pub border_width: i64,
    pub border_color: String,
    pub offset_x: i64,
    pub offset_y: i64,
    pub opacity: i64,
    pub effects: Option<Vec<serde_json::Value>>,
    /// 渲染阶段字体句柄（FontManager 缓存索引）；布局不消费，仅透传。
    /// Python 版 TextObject 直接持有 PIL font 对象，Rust 版以索引解耦。
    pub font_ref: usize,
}

impl TextObject {
    pub fn new(text: impl Into<String>, font_name: impl Into<String>, font_size: f64,
               height: i64, width: i64, color: impl Into<String>) -> Self {
        TextObject {
            text: text.into(),
            font_name: font_name.into(),
            font_size,
            height,
            width,
            color: color.into(),
            border_width: 0,
            border_color: "#000000".into(),
            offset_x: 0,
            offset_y: 0,
            opacity: 100,
            effects: None,
            font_ref: 0,
        }
    }
}

/// 颜色归一化：RGB 元组转十六进制字符串（对应 TextObject._convert_color）
pub fn convert_color_rgb(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// 颜色归一化：RGBA 元组转十六进制字符串
pub fn convert_color_rgba(r: u8, g: u8, b: u8, a: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
}

/// 图片对象（image 数据由渲染阶段持有，布局只需要尺寸与偏移）
#[derive(Debug, Clone, PartialEq)]
pub struct ImageObject {
    /// 渲染阶段图像的索引/句柄（布局不关心内容）
    pub image_ref: usize,
    pub height: i64,
    pub width: i64,
    pub offset_x: i64,
    pub offset_y: i64,
}

/// 布局对象
#[derive(Debug, Clone, PartialEq)]
pub enum DrawObject {
    Text(TextObject),
    Image(ImageObject),
}

impl DrawObject {
    pub fn width(&self) -> i64 {
        match self {
            DrawObject::Text(t) => t.width,
            DrawObject::Image(i) => i.width,
        }
    }
    pub fn height(&self) -> i64 {
        match self {
            DrawObject::Text(t) => t.height,
            DrawObject::Image(i) => i.height,
        }
    }
    fn as_text(&self) -> Option<&TextObject> {
        match self {
            DrawObject::Text(t) => Some(t),
            DrawObject::Image(_) => None,
        }
    }
}

/// 渲染项：对象 + 左上角坐标
#[derive(Debug, Clone, PartialEq)]
pub struct RenderItem {
    pub obj: DrawObject,
    pub x: i64,
    pub y: i64,
}

/// flex 占位（y 在 get_render_list 时参与平移计算）
#[derive(Debug, Clone)]
struct FlexObject {
    y: i64,
}

/// 线段 ((x1,y1),(x2,y2))
pub type Segment = ((i64, i64), (i64, i64));

/// 分栏布局状态
#[derive(Debug, Clone)]
struct ColumnState {
    column_widths: Vec<i64>,
    current_column: usize,
    column_starts_x: Vec<i64>,
    column_max_y: Vec<i64>,
    original_line_left: i64,
    original_line_right: i64,
    start_y: i64,
}

/// 行首禁则（不能出现在行首的标点）
fn cannot_be_line_start(text: &str) -> bool {
    matches!(
        text,
        "。" | "，" | "！" | "？" | "；" | "：" | ":" | ")" | "）" | "、" | "}" | "】" | ">"
            | "》" | "." | "!" | "?" | "," | "”"
    )
}

/// 行尾禁则（不能出现在行尾的标点）
fn cannot_be_line_end(text: &str) -> bool {
    matches!(text, "(" | "（" | "{" | "【" | "<" | "《" | "“")
}

/// 虚拟文本框：多边形区域内的流式布局
pub struct VirtualTextBox {
    pub polygon_vertices: Vec<(f64, f64)>,
    pub default_line_spacing: i64,
    pub padding: i64,
    pub paragraph_spacing: i64,

    /// 与旧栈 VirtualTextBox 字段逐位对应保留（当前算法路径未读取）
    #[allow(dead_code)]
    min_y: i64,
    max_y: i64,

    pub cursor_y: i64,
    pub cursor_x: i64,
    render_list: Vec<RenderItem>,
    flex_list: Vec<FlexObject>,
    drawn_lines: Vec<Segment>,

    pub current_line_left: i64,
    pub current_line_right: i64,
    pub current_line_height: i64,

    is_line_centering_enabled: bool,
    is_line_right_alignment_enabled: bool,

    guide_lines_active: bool,
    guide_line_segments: Vec<Segment>,

    line_padding: i64,
    use_line_padding: bool,

    hanging_indent: i64,
    hanging_indent_active: bool,
    is_first_line_of_indent: bool,

    column_state: Option<ColumnState>,
}

impl VirtualTextBox {
    pub fn new(
        polygon_vertices: Vec<(f64, f64)>,
        default_line_spacing: i64,
        padding: i64,
        paragraph_spacing: Option<i64>,
    ) -> Self {
        let paragraph_spacing = paragraph_spacing.unwrap_or(default_line_spacing / 3);
        // 旧实现 min()/max() 作用于整数顶点；此处顶点统一为 f64，取整数值
        let min_y = polygon_vertices
            .iter()
            .map(|v| v.1)
            .fold(f64::INFINITY, f64::min) as i64;
        let max_y = polygon_vertices
            .iter()
            .map(|v| v.1)
            .fold(f64::NEG_INFINITY, f64::max) as i64;

        let mut box_ = VirtualTextBox {
            polygon_vertices,
            default_line_spacing,
            padding,
            paragraph_spacing,
            min_y,
            max_y,
            cursor_y: min_y + padding,
            cursor_x: 0,
            render_list: vec![],
            flex_list: vec![],
            drawn_lines: vec![],
            current_line_left: 0,
            current_line_right: 0,
            current_line_height: 0,
            is_line_centering_enabled: false,
            is_line_right_alignment_enabled: false,
            guide_lines_active: false,
            guide_line_segments: vec![],
            line_padding: 0,
            use_line_padding: false,
            hanging_indent: 0,
            hanging_indent_active: false,
            is_first_line_of_indent: true,
            column_state: None,
        };
        box_.update_line_bounds();
        box_.cursor_x = box_.current_line_left;
        box_
    }

    // --- 行居中 / 右对齐 ---

    pub fn set_line_center(&mut self) {
        self.is_line_right_alignment_enabled = false;
        self.is_line_centering_enabled = true;
    }

    pub fn set_line_right(&mut self) {
        self.is_line_centering_enabled = false;
        self.is_line_right_alignment_enabled = true;
    }

    pub fn cancel_line_center(&mut self) {
        if self.is_line_centering_enabled {
            self.align_current_line("center");
        }
        self.is_line_centering_enabled = false;
    }

    pub fn cancel_line_right(&mut self) {
        if self.is_line_right_alignment_enabled {
            self.align_current_line("right");
        }
        self.is_line_right_alignment_enabled = false;
    }

    // --- 辅助线 ---

    fn add_guide_segment_for_line(&mut self, line_y: i64, line_left: i64, line_height: i64) {
        let line_height_for_calc = line_height.max(self.default_line_spacing);
        let vertical_extension = 0;
        let guide_x = line_left - 18;

        self.guide_line_segments.push((
            (guide_x, line_y - vertical_extension),
            (guide_x, line_y + line_height_for_calc + vertical_extension),
        ));
        self.guide_line_segments.push((
            (guide_x + 6, line_y - vertical_extension),
            (guide_x + 6, line_y + line_height_for_calc + vertical_extension),
        ));
    }

    pub fn set_guide_lines(&mut self) {
        self.guide_lines_active = true;
    }

    pub fn cancel_guide_lines(&mut self) {
        if self.guide_lines_active {
            self.add_guide_segment_for_line(
                self.cursor_y,
                self.current_line_left,
                self.current_line_height,
            );
        }
        self.guide_lines_active = false;
    }

    pub fn get_guide_line_segments(&self) -> &[Segment] {
        &self.guide_line_segments
    }

    pub fn get_drawn_lines(&self) -> &[Segment] {
        &self.drawn_lines
    }

    // --- 行对齐核心 ---

    fn align_current_line(&mut self, alignment: &str) {
        if self.render_list.is_empty() {
            return;
        }
        let line_y = self.cursor_y;

        // 自后向前收集当前行（保持原序）
        let mut start_idx = self.render_list.len();
        for i in (0..self.render_list.len()).rev() {
            if self.render_list[i].y == line_y {
                start_idx = i;
            } else {
                break;
            }
        }
        if start_idx == self.render_list.len() {
            return; // 当前行没有对象
        }

        let total_content_width: i64 = self.render_list[start_idx..]
            .iter()
            .map(|it| it.obj.width())
            .sum();
        let available_width = self.current_line_right - self.current_line_left;

        let mut current_x: f64 = if alignment == "center" {
            if available_width > total_content_width {
                let offset = (available_width - total_content_width) as f64 / 2.0;
                self.current_line_left as f64 + offset
            } else {
                self.current_line_left as f64
            }
        } else if alignment == "right" {
            if available_width > total_content_width {
                (self.current_line_right - total_content_width) as f64
            } else {
                self.current_line_left as f64
            }
        } else {
            self.current_line_left as f64
        };

        for it in &mut self.render_list[start_idx..] {
            it.x = py_round(current_x);
            current_x += it.obj.width() as f64;
        }
        self.cursor_x = py_round(current_x);
    }

    // --- 行边界 ---

    fn update_line_bounds(&mut self) {
        if self.cursor_y >= self.max_y - self.padding {
            self.current_line_left = 0;
            self.current_line_right = 0;
            return;
        }

        let line_height = self.current_line_height.max(self.default_line_spacing);

        let (base_left, base_right) = calculate_horizontal_bounds(
            &self.polygon_vertices,
            self.cursor_y as f64,
            (self.cursor_y + line_height) as f64,
            self.padding,
        );

        if self.use_line_padding {
            let final_left = base_left + self.line_padding;
            let final_right = base_right - self.line_padding;
            if final_left >= final_right {
                self.current_line_left = base_left;
                self.current_line_right = base_right;
            } else {
                self.current_line_left = final_left;
                self.current_line_right = final_right;
            }
        } else {
            self.current_line_left = base_left;
            self.current_line_right = base_right;
        }

        // 分栏模式：行边界与列边界取交集
        if let Some(cs) = &self.column_state {
            let col_idx = cs.current_column;
            let col_start_x = cs.column_starts_x[col_idx];
            let col_end_x = col_start_x + cs.column_widths[col_idx];
            self.current_line_left = self.current_line_left.max(col_start_x);
            self.current_line_right = self.current_line_right.min(col_end_x);
        }

        // 悬挂缩进仅对非首行生效
        if self.hanging_indent_active && !self.is_first_line_of_indent {
            self.current_line_left += self.hanging_indent;
        }
    }

    fn move_to_next_line(&mut self, obj_height: i64, extra_spacing: i64) -> bool {
        // 离开当前行前的对齐处理
        if self.is_line_centering_enabled {
            self.align_current_line("center");
        } else if self.is_line_right_alignment_enabled {
            self.align_current_line("right");
        }

        // 辅助线记录（含额外间距）
        if self.guide_lines_active {
            let base_line_height = self.current_line_height.max(self.default_line_spacing);
            let total_line_height = base_line_height + extra_spacing;
            self.add_guide_segment_for_line(
                self.cursor_y,
                self.current_line_left,
                total_line_height,
            );
        }

        let base_y_jump = self.current_line_height.max(self.default_line_spacing);
        let total_y_jump = base_y_jump + extra_spacing;
        let next_y = self.cursor_y + total_y_jump;
        let next_line_height = obj_height.max(self.default_line_spacing);

        if next_y + next_line_height > self.max_y - self.padding {
            return false;
        }

        self.cursor_y = next_y;
        self.current_line_height = 0;

        if self.hanging_indent_active {
            self.is_first_line_of_indent = false;
        }

        self.update_line_bounds();
        self.cursor_x = self.current_line_left;
        true
    }

    pub fn set_line_padding(&mut self, padding: i64) -> bool {
        if padding < 0 {
            return false;
        }
        self.line_padding = padding;
        self.use_line_padding = true;
        self.update_line_bounds();
        if self.current_line_left >= self.current_line_right {
            self.use_line_padding = false;
            self.line_padding = 0;
            self.update_line_bounds();
            return false;
        }
        if self.cursor_x < self.current_line_left {
            self.cursor_x = self.current_line_left;
        }
        true
    }

    pub fn cancel_line_padding(&mut self) {
        self.use_line_padding = false;
        self.line_padding = 0;
    }

    // --- 悬挂缩进 ---

    pub fn set_hanging_indent(&mut self, width: i64) {
        self.hanging_indent = width;
        self.hanging_indent_active = true;
        self.is_first_line_of_indent = true;
    }

    pub fn cancel_hanging_indent(&mut self) {
        self.hanging_indent = 0;
        self.hanging_indent_active = false;
        self.is_first_line_of_indent = true;
        self.update_line_bounds();
    }

    // --- 分栏布局 ---

    pub fn start_column_layout(&mut self, column_weights: &[i64], gap: i64) -> bool {
        if column_weights.is_empty() {
            return false;
        }
        let num_columns = column_weights.len();
        let total_weight: i64 = column_weights.iter().sum();
        if total_weight <= 0 {
            return false;
        }

        let available_width =
            self.current_line_right - self.current_line_left - gap * (num_columns as i64 - 1);
        if available_width <= 0 {
            return false;
        }

        // 按权重比例分配宽度，最后一列吃余数（int 截断除法照抄）
        let mut column_widths = vec![];
        let mut remaining_width = available_width;
        for (i, &weight) in column_weights.iter().enumerate() {
            let col_width = if i == num_columns - 1 {
                remaining_width
            } else {
                let w = (available_width as f64 * weight as f64 / total_weight as f64) as i64;
                remaining_width -= w;
                w
            };
            column_widths.push(col_width);
        }
        if column_widths.iter().any(|&w| w <= 0) {
            return false;
        }

        let mut column_starts_x = vec![];
        let mut current_x = self.current_line_left;
        for &width in &column_widths {
            column_starts_x.push(current_x);
            current_x += width + gap;
        }

        self.column_state = Some(ColumnState {
            column_widths: column_widths.clone(),
            current_column: 0,
            column_starts_x: column_starts_x.clone(),
            column_max_y: vec![self.cursor_y; num_columns],
            original_line_left: self.current_line_left,
            original_line_right: self.current_line_right,
            start_y: self.cursor_y,
        });

        self.current_line_left = column_starts_x[0];
        self.current_line_right = column_starts_x[0] + column_widths[0];
        self.cursor_x = self.current_line_left;
        true
    }

    pub fn switch_to_next_column(&mut self) -> bool {
        if self.column_state.is_none() {
            return false;
        }
        {
            let cursor_bottom = self.cursor_y + self.current_line_height;
            let cs = self.column_state.as_mut().unwrap();
            let cur = cs.current_column;
            cs.column_max_y[cur] = cursor_bottom.max(cs.column_max_y[cur]);
        }

        // 重置对齐状态
        if self.is_line_centering_enabled {
            self.cancel_line_center();
        }
        if self.is_line_right_alignment_enabled {
            self.cancel_line_right();
        }
        if self.hanging_indent_active {
            self.cancel_hanging_indent();
        }

        let cs = self.column_state.as_mut().unwrap();
        let next_col = cs.current_column + 1;
        if next_col >= cs.column_widths.len() {
            return false;
        }
        cs.current_column = next_col;
        let start_y = cs.start_y;
        let col_start_x = cs.column_starts_x[next_col];
        let col_width = cs.column_widths[next_col];

        self.cursor_y = start_y;
        self.current_line_height = 0;
        self.current_line_left = col_start_x;
        self.current_line_right = col_start_x + col_width;
        self.cursor_x = self.current_line_left;
        true
    }

    pub fn finalize_column_layout(&mut self) -> bool {
        if self.column_state.is_none() {
            return false;
        }
        {
            let cursor_bottom = self.cursor_y + self.current_line_height;
            let cs = self.column_state.as_mut().unwrap();
            let cur = cs.current_column;
            cs.column_max_y[cur] = cursor_bottom.max(cs.column_max_y[cur]);
        }

        if self.is_line_centering_enabled {
            self.cancel_line_center();
        }
        if self.is_line_right_alignment_enabled {
            self.cancel_line_right();
        }
        if self.hanging_indent_active {
            self.cancel_hanging_indent();
        }

        let cs = self.column_state.take().unwrap();
        let overall_max_y = *cs.column_max_y.iter().max().unwrap();

        self.current_line_left = cs.original_line_left;
        self.current_line_right = cs.original_line_right;
        self.cursor_y = overall_max_y + self.paragraph_spacing;
        self.cursor_x = self.current_line_left;
        self.current_line_height = 0;
        true
    }

    pub fn add_horizontal_space(&mut self, width: i64) -> bool {
        if width <= 0 {
            return true;
        }
        if self.cursor_x + width > self.current_line_right {
            return false;
        }
        self.cursor_x += width;
        true
    }

    fn can_fit_in_current_line(&self, obj_width: i64) -> bool {
        self.cursor_x + obj_width <= self.current_line_right
    }

    fn can_fit_vertically(&self, obj_height: i64) -> bool {
        self.cursor_y + obj_height <= self.max_y - self.padding
    }

    fn can_fit_next_line(&self, obj_height: i64) -> bool {
        let next_line_height = obj_height.max(self.default_line_spacing);
        let next_y = self.cursor_y + self.current_line_height.max(self.default_line_spacing);
        next_y + next_line_height <= self.max_y - self.padding
    }

    pub fn newline(&mut self) -> bool {
        self.move_to_next_line(0, 0)
    }

    pub fn new_paragraph(&mut self, spacing: Option<i64>) -> bool {
        let para_spacing = spacing.unwrap_or(self.paragraph_spacing);
        self.move_to_next_line(0, para_spacing)
    }

    pub fn draw_line_to_end(&mut self, v_align: &str) -> bool {
        let start_x = self.cursor_x;
        let end_x = self.current_line_right;
        if start_x >= end_x {
            return false;
        }

        let line_box_height = if self.current_line_height != 0 {
            self.current_line_height
        } else {
            self.default_line_spacing
        };

        let y_pos = match v_align {
            "top" => self.cursor_y as f64,
            "bottom" => (self.cursor_y + line_box_height) as f64,
            _ => self.cursor_y as f64 + line_box_height as f64 / 2.0,
        };
        let y_pos = py_round(y_pos);

        self.drawn_lines.push(((start_x, y_pos), (end_x, y_pos)));
        self.cursor_x = end_x;
        true
    }

    // --- 标点禁则 ---

    fn handle_line_start_punctuation(&mut self, obj: DrawObject) -> bool {
        if self.render_list.is_empty() {
            return false;
        }
        let mut items_to_move: Vec<DrawObject> = vec![];
        let last_line_y = self.render_list.last().unwrap().y;
        // 自后向前弹出上一行末尾的文本对象，直到弹出一个非行尾禁则对象为止
        loop {
            let Some(item) = self.render_list.last() else { break };
            if item.y != last_line_y {
                break;
            }
            let Some(text_obj) = item.obj.as_text() else { break };
            let stop_after = !cannot_be_line_end(&text_obj.text);
            let popped = self.render_list.pop().unwrap();
            items_to_move.insert(0, popped.obj);
            if stop_after {
                break;
            }
        }
        if items_to_move.is_empty() {
            return false;
        }
        items_to_move.push(obj);
        for item_obj in items_to_move {
            if !self.push(item_obj) {
                return false;
            }
        }
        true
    }

    // --- 推入 ---

    pub fn push(&mut self, obj: DrawObject) -> bool {
        self.push_single(obj)
    }

    fn push_single(&mut self, obj: DrawObject) -> bool {
        if !self.can_fit_vertically(obj.height()) {
            return false;
        }

        self.current_line_height = self.current_line_height.max(obj.height());

        if !self.can_fit_in_current_line(obj.width()) {
            let dangling_objects = self.pop_dangling_punctuation_from_line_end();
            if !self.can_fit_next_line(obj.height()) {
                return false;
            }
            if !self.move_to_next_line(obj.height(), 0) {
                return false;
            }
            let mut new_line_height = obj.height();
            for d_obj in &dangling_objects {
                new_line_height = new_line_height.max(d_obj.height());
            }
            self.current_line_height = self.current_line_height.max(new_line_height);
            for d_obj in dangling_objects {
                if !self.push_single(d_obj) {
                    return false;
                }
            }
        }

        // 行首纯空格直接跳过
        if let Some(t) = obj.as_text() {
            if self.cursor_x == self.current_line_left && t.text.trim().is_empty() {
                return true;
            }
        }

        // 行首禁则标点：回拉上一行末对象
        if let Some(t) = obj.as_text() {
            if cannot_be_line_start(&t.text) && self.cursor_x == self.current_line_left {
                let obj_clone = obj.clone();
                if self.handle_line_start_punctuation(obj_clone) {
                    return true;
                }
            }
        }

        if !self.can_fit_vertically(obj.height()) {
            return false;
        }

        let width = obj.width();
        self.render_list.push(RenderItem {
            obj,
            x: self.cursor_x,
            y: self.cursor_y,
        });
        self.cursor_x += width;
        true
    }

    /// 推入对象数组：作为整体排版（要么全在当前行，要么整体换行）
    pub fn push_array(&mut self, objects: Vec<DrawObject>) -> bool {
        if objects.is_empty() {
            return true;
        }

        let total_width: i64 = objects.iter().map(|o| o.width()).sum();
        let max_height: i64 = objects.iter().map(|o| o.height()).max().unwrap();

        if !self.can_fit_vertically(max_height) {
            return false;
        }

        let can_fit_current = self.can_fit_in_current_line(total_width);
        if !can_fit_current {
            let dangling_objects = self.pop_dangling_punctuation_from_line_end();
            if !self.can_fit_next_line(max_height) {
                return false;
            }
            if !self.move_to_next_line(max_height, 0) {
                return false;
            }
            for d_obj in dangling_objects {
                if !self.push_single(d_obj) {
                    return false;
                }
            }
            let next_line_available_width = self.current_line_right - self.cursor_x;
            if total_width > next_line_available_width {
                return false;
            }
        }

        for obj in objects {
            // 行首纯空格跳过
            if let Some(t) = obj.as_text() {
                if self.cursor_x == self.current_line_left && t.text.trim().is_empty() {
                    continue;
                }
            }
            self.current_line_height = self.current_line_height.max(obj.height());
            let width = obj.width();
            self.render_list.push(RenderItem {
                obj,
                x: self.cursor_x,
                y: self.cursor_y,
            });
            self.cursor_x += width;
        }
        true
    }

    fn pop_dangling_punctuation_from_line_end(&mut self) -> Vec<DrawObject> {
        if self.render_list.is_empty() {
            return vec![];
        }
        let last_item_y = self.render_list.last().unwrap().y;
        if self.cursor_y != last_item_y {
            return vec![];
        }
        let mut objects_to_move: Vec<DrawObject> = vec![];
        loop {
            let Some(item) = self.render_list.last() else { break };
            if item.y != self.cursor_y {
                break;
            }
            let is_dangling = item
                .obj
                .as_text()
                .is_some_and(|t| cannot_be_line_end(&t.text));
            if !is_dangling {
                break;
            }
            let popped = self.render_list.pop().unwrap();
            self.cursor_x -= popped.obj.width();
            objects_to_move.insert(0, popped.obj);
        }
        objects_to_move
    }

    /// 获取渲染列表。注意：忠实复刻旧实现的副作用——flex 平移会
    /// 原地修改内部渲染项，重复调用会叠加平移；管线语义为只调用一次。
    pub fn get_render_list(&mut self) -> Vec<RenderItem> {
        let remaining_vertical_distance = self.get_remaining_vertical_distance();
        if !self.flex_list.is_empty() && remaining_vertical_distance > 0 {
            // int() 截断除法照抄
            let flex_height =
                (remaining_vertical_distance as f64 / (self.flex_list.len() + 1) as f64) as i64;
            let flex_ys: Vec<i64> = self.flex_list.iter().map(|f| f.y).collect();
            for flex_y in flex_ys {
                for item in &mut self.render_list {
                    if item.y >= flex_y {
                        item.y += flex_height;
                    }
                }
            }
        }
        self.render_list.clone()
    }

    /// 最后一行底部到底部边界的剩余距离（最低为 0）
    pub fn get_remaining_vertical_distance(&self) -> i64 {
        let box_bottom_boundary = self.max_y - self.padding;

        if self.render_list.is_empty() {
            let remaining_space = box_bottom_boundary - self.cursor_y;
            return remaining_space.max(0);
        }

        let last_line_y = self.render_list.last().unwrap().y;
        let mut max_height_on_last_line = 0;
        for item in self.render_list.iter().rev() {
            if item.y == last_line_y {
                max_height_on_last_line = max_height_on_last_line.max(item.obj.height());
            } else {
                break;
            }
        }
        let last_line_bottom = last_line_y + max_height_on_last_line;
        (box_bottom_boundary - last_line_bottom).max(0)
    }

    pub fn add_flex(&mut self) {
        // 光标不在行首则立即换行
        if self.cursor_x != self.current_line_left {
            self.newline();
        }
        let flex_y = self.cursor_y;
        self.flex_list.insert(0, FlexObject { y: flex_y });
    }
}

/// 计算多边形在指定 y 范围内的保守水平边界（密集采样，怪癖照抄）
fn calculate_horizontal_bounds(
    vertices: &[(f64, f64)],
    start_y: f64,
    end_y: f64,
    padding: i64,
) -> (i64, i64) {
    let y_min = start_y.min(end_y);
    let y_max = start_y.max(end_y);

    let mut max_left = f64::NEG_INFINITY;
    let mut min_right = f64::INFINITY;

    let vertex_count = vertices.len();
    // 至少 20 个采样点；int() 截断照抄
    let num_samples = (((y_max - y_min) as i64) / 2).max(20);

    for sample_idx in 0..num_samples {
        let y = if num_samples > 1 {
            y_min + (y_max - y_min) * sample_idx as f64 / (num_samples - 1) as f64
        } else {
            y_min
        };

        let mut intersections: Vec<f64> = vec![];
        for i in 0..vertex_count {
            let (x1, y1) = vertices[i];
            let (x2, y2) = vertices[(i + 1) % vertex_count];

            // 近似水平边
            if (y2 - y1).abs() < 0.001 {
                if (y - y1).abs() < 1.0 {
                    intersections.push(x1);
                    intersections.push(x2);
                }
                continue;
            }

            let edge_y_min = y1.min(y2);
            let edge_y_max = y1.max(y2);
            if edge_y_min - 0.1 <= y && y <= edge_y_max + 0.1 {
                let t = ((y - y1) / (y2 - y1)).clamp(0.0, 1.0);
                intersections.push(x1 + t * (x2 - x1));
            }
        }

        if intersections.len() >= 2 {
            intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());
            max_left = max_left.max(intersections[0]);
            min_right = min_right.min(*intersections.last().unwrap());
        }
    }

    // 备用方案
    if max_left == f64::NEG_INFINITY || min_right == f64::INFINITY || max_left >= min_right {
        let bounds_at_start = get_bounds_at_y(vertices, start_y);
        let bounds_at_end = get_bounds_at_y(vertices, end_y);
        match (bounds_at_start, bounds_at_end) {
            (Some(s), Some(e)) => {
                max_left = s.0.max(e.0);
                min_right = s.1.min(e.1);
            }
            (Some(s), None) => {
                max_left = s.0;
                min_right = s.1;
            }
            (None, Some(e)) => {
                max_left = e.0;
                min_right = e.1;
            }
            (None, None) => {
                max_left = vertices.iter().map(|v| v.0).fold(f64::INFINITY, f64::min);
                min_right = vertices
                    .iter()
                    .map(|v| v.0)
                    .fold(f64::NEG_INFINITY, f64::max);
            }
        }
    }

    let final_left = max_left + padding as f64;
    let final_right = min_right - padding as f64;

    if final_left >= final_right {
        let center = (max_left + min_right) / 2.0;
        return (py_round(center - 1.0), py_round(center + 1.0));
    }

    (py_round(final_left), py_round(final_right))
}

/// 特定 y 坐标处的水平边界
fn get_bounds_at_y(vertices: &[(f64, f64)], y: f64) -> Option<(f64, f64)> {
    let mut intersections: Vec<f64> = vec![];
    let vertex_count = vertices.len();

    for i in 0..vertex_count {
        let (x1, y1) = vertices[i];
        let (x2, y2) = vertices[(i + 1) % vertex_count];

        if (y2 - y1).abs() < 0.001 {
            if (y - y1).abs() < 1.0 {
                intersections.push(x1);
                intersections.push(x2);
            }
            continue;
        }

        let edge_y_min = y1.min(y2);
        let edge_y_max = y1.max(y2);
        if edge_y_min <= y && y <= edge_y_max {
            let t = ((y - y1) / (y2 - y1)).clamp(0.0, 1.0);
            intersections.push(x1 + t * (x2 - x1));
        }
    }

    if intersections.len() >= 2 {
        intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());
        Some((intersections[0], *intersections.last().unwrap()))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(text: &str, w: i64, h: i64) -> DrawObject {
        DrawObject::Text(TextObject::new(text, "f", 20.0, h, w, "#000000"))
    }

    fn img(w: i64, h: i64) -> DrawObject {
        DrawObject::Image(ImageObject {
            image_ref: 0,
            height: h,
            width: w,
            offset_x: 0,
            offset_y: 0,
        })
    }

    const RECT: [(f64, f64); 4] = [(50.0, 40.0), (450.0, 40.0), (450.0, 640.0), (50.0, 640.0)];
    const TRAPEZOID: [(f64, f64); 4] =
        [(100.0, 50.0), (400.0, 50.0), (470.0, 600.0), (30.0, 600.0)];

    /// 与 gen_layout_probe.py 中 dump_box 等价的状态快照
    fn dump(box_: &mut VirtualTextBox) -> serde_json::Value {
        let render_list: Vec<serde_json::Value> = box_
            .get_render_list()
            .iter()
            .map(|it| {
                let (kind, text, w, h) = match &it.obj {
                    DrawObject::Text(t) => {
                        ("text", serde_json::json!(t.text.clone()), t.width, t.height)
                    }
                    DrawObject::Image(i) => ("image", serde_json::Value::Null, i.width, i.height),
                };
                serde_json::json!({
                    "kind": kind, "text": text, "w": w, "h": h, "x": it.x, "y": it.y,
                })
            })
            .collect();
        let seg = |s: &Segment| serde_json::json!([[s.0 .0, s.0 .1], [s.1 .0, s.1 .1]]);
        serde_json::json!({
            "render_list": render_list,
            "guide_lines": box_.get_guide_line_segments().iter().map(seg).collect::<Vec<_>>(),
            "drawn_lines": box_.get_drawn_lines().iter().map(seg).collect::<Vec<_>>(),
            "cursor": [box_.cursor_x, box_.cursor_y],
            "line_bounds": [box_.current_line_left, box_.current_line_right],
            "line_height": box_.current_line_height,
            "remaining": box_.get_remaining_vertical_distance(),
        })
    }

    fn fixture() -> serde_json::Value {
        let data = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/layout/cases.json"
        ))
        .expect("读取布局夹具失败");
        serde_json::from_str(&data).unwrap()
    }

    fn case_state<'a>(fix: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
        fix.as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name && c.get("state").is_some())
            .unwrap_or_else(|| panic!("夹具缺少 case: {name}"))
            .get("state")
            .unwrap()
    }

    fn case_ops(fix: &serde_json::Value, name: &str) -> Vec<bool> {
        fix.as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name && c.get("ops").is_some())
            .unwrap_or_else(|| panic!("夹具缺少 ops case: {name}"))["ops"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_bool().unwrap())
            .collect()
    }

    fn assert_state(box_: &mut VirtualTextBox, fix: &serde_json::Value, name: &str) {
        let got = dump(box_);
        let expected = case_state(fix, name);
        assert_eq!(&got, expected, "case {name} 状态不一致");
    }

    #[test]
    fn 基本换行与溢出() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 36, 10, None);
        let mut ops = vec![];
        for i in 0..30 {
            ops.push(b.push(t(&format!("字{i}"), 38, 36)));
        }
        assert_eq!(ops, case_ops(&fix, "basic_wrap_ops"), "basic_wrap push 返回值");
        assert_state(&mut b, &fix, "basic_wrap");

        let mut b = VirtualTextBox::new(
            vec![(0.0, 0.0), (200.0, 0.0), (200.0, 100.0), (0.0, 100.0)],
            40,
            0,
            None,
        );
        let mut ops = vec![];
        for _ in 0..8 {
            ops.push(b.push(t("满", 60, 40)));
        }
        assert_eq!(ops, case_ops(&fix, "overflow_ops"), "overflow push 返回值");
        assert_state(&mut b, &fix, "overflow");
    }

    #[test]
    fn 混合尺寸与图片() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 30, 0, None);
        for i in 0..8 {
            if i % 3 == 0 {
                b.push(t("大", 52, 48));
            } else {
                b.push(t("小", 24, 26));
            }
        }
        b.newline();
        b.push(img(60, 60));
        b.push(t("后", 30, 30));
        assert_state(&mut b, &fix, "mixed_sizes");
    }

    #[test]
    fn 标点禁则() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(
            vec![(0.0, 0.0), (200.0, 0.0), (200.0, 400.0), (0.0, 400.0)],
            30,
            0,
            None,
        );
        for (ch, w) in [("甲", 60), ("乙", 60), ("丙", 60), ("。", 30), ("丁", 60)] {
            b.push(t(ch, w, 30));
        }
        b.newline();
        for (ch, w) in [("一", 60), ("二", 60), ("（", 60), ("三", 60)] {
            b.push(t(ch, w, 30));
        }
        assert_state(&mut b, &fix, "punctuation");
    }

    #[test]
    fn 居中与右对齐() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 32, 0, None);
        b.set_line_center();
        for i in 0..5 {
            b.push(t(&format!("中{i}"), 40, 32));
        }
        b.cancel_line_center();
        b.newline();
        b.set_line_right();
        for i in 0..4 {
            b.push(t(&format!("右{i}"), 36, 32));
        }
        b.cancel_line_right();
        assert_state(&mut b, &fix, "center_right");

        let mut b = VirtualTextBox::new(
            vec![(0.0, 0.0), (300.0, 0.0), (300.0, 500.0), (0.0, 500.0)],
            32,
            0,
            None,
        );
        b.set_line_center();
        for _ in 0..20 {
            b.push(t("块", 45, 32));
        }
        b.cancel_line_center();
        assert_state(&mut b, &fix, "center_autowrap");
    }

    #[test]
    fn 悬挂缩进与辅助线() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 30, 0, None);
        b.push(t("图标", 40, 40));
        b.set_hanging_indent(46);
        for _ in 0..25 {
            b.push(t("文", 36, 30));
        }
        b.cancel_hanging_indent();
        b.push(t("尾", 36, 30));
        assert_state(&mut b, &fix, "hanging_indent");

        let mut b = VirtualTextBox::new(RECT.to_vec(), 30, 0, None);
        b.set_guide_lines();
        for _ in 0..15 {
            b.push(t("引", 40, 30));
        }
        b.cancel_guide_lines();
        b.push(t("后", 40, 30));
        assert_state(&mut b, &fix, "guide_lines");
    }

    #[test]
    fn 行内边距() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 30, 0, None);
        let ok1 = b.set_line_padding(25);
        for _ in 0..10 {
            b.push(t("缩", 40, 30));
        }
        b.cancel_line_padding();
        b.newline();
        b.push(t("原", 40, 30));
        assert_eq!(vec![ok1], case_ops(&fix, "line_padding_ok"));
        assert_state(&mut b, &fix, "line_padding");
    }

    #[test]
    fn 段落与flex() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 36, 0, None);
        for _ in 0..4 {
            b.push(t("一", 36, 36));
        }
        b.new_paragraph(None);
        b.push(t("二", 36, 36));
        b.add_flex();
        b.push(t("三", 36, 36));
        b.new_paragraph(Some(20));
        b.push(t("四", 36, 36));
        assert_state(&mut b, &fix, "paragraph_flex");
    }

    #[test]
    fn 分栏布局() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 30, 0, None);
        b.push(t("头", 40, 30));
        b.newline();
        let ok = b.start_column_layout(&[2, 3], 12);
        for _ in 0..6 {
            b.push(t("左", 36, 30));
        }
        b.switch_to_next_column();
        for _ in 0..10 {
            b.push(t("右", 36, 30));
        }
        b.finalize_column_layout();
        b.push(t("尾", 40, 30));
        assert_eq!(vec![ok], case_ops(&fix, "columns_ok"));
        assert_state(&mut b, &fix, "columns");
    }

    #[test]
    fn 梯形多边形采样() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(TRAPEZOID.to_vec(), 34, 8, None);
        for _ in 0..40 {
            b.push(t("梯", 36, 34));
        }
        assert_state(&mut b, &fix, "trapezoid");
    }

    #[test]
    fn 数组整体排版() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(
            vec![(0.0, 0.0), (260.0, 0.0), (260.0, 400.0), (0.0, 400.0)],
            30,
            0,
            None,
        );
        b.push(t("先", 50, 30));
        let ok = b.push_array(vec![t("A", 60, 30), t("B", 60, 30), t("C", 60, 30)]);
        assert_eq!(vec![ok], case_ops(&fix, "array_push_ok"));
        b.push_array(vec![t("D", 40, 36), t(" ", 20, 30)]);
        assert_state(&mut b, &fix, "array_push");
    }

    #[test]
    fn 水平间距与装饰线与行首空格() {
        let fix = fixture();
        let mut b = VirtualTextBox::new(RECT.to_vec(), 30, 0, None);
        b.push(t("甲", 40, 30));
        let ok1 = b.add_horizontal_space(50);
        b.push(t("乙", 40, 30));
        let ok2 = b.draw_line_to_end("center");
        b.newline();
        b.push(t("丙", 40, 30));
        assert_eq!(vec![ok1, ok2], case_ops(&fix, "hspace_ok"));
        assert_state(&mut b, &fix, "hspace_drawline");

        let mut b = VirtualTextBox::new(RECT.to_vec(), 30, 0, None);
        b.push(t(" ", 15, 30));
        b.push(t("实", 40, 30));
        b.newline();
        b.push(t(" ", 15, 30));
        b.push(t(" ", 15, 30));
        b.push(t("字", 40, 30));
        assert_state(&mut b, &fix, "leading_space_skip");
    }

    #[test]
    fn 银行家舍入() {
        assert_eq!(py_round(0.5), 0);
        assert_eq!(py_round(1.5), 2);
        assert_eq!(py_round(2.5), 2);
        assert_eq!(py_round(-0.5), 0);
        assert_eq!(py_round(-1.5), -2);
        assert_eq!(py_round(-2.5), -2);
        assert_eq!(py_round(2.4), 2);
        assert_eq!(py_round(2.6), 3);
    }
}
