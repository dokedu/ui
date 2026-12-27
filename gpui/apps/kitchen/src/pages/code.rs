use crate::scaffold::{Group, PageInfo, Section, page};
use dokedu_ui::prelude::*;
use gpui_kit::{AppContext as _, Context, IntoElement, ParentElement as _, Render, Window, px};

pub const INFO: PageInfo = PageInfo {
    slug: "code",
    title: "Code",
    group: Group::Components,
    description: "Monospace text.",
    build: |_, cx| cx.new(|_| CodePage).into(),
};
struct CodePage;
const CONFIG: &str = r#"{
  "name": "workspace",
  "region": "eu-central",
  "replicas": 2
}"#;
const OUTPUT: &str = "$ npm run build
> build
> nuxt build

✔ Client built in 4.2s
✔ Server built in 1.8s
✔ You can preview this build with npm run preview, or deploy the .output directory to any host that runs Node.js";

impl Render for CodePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let group = || Stack::column().w_full().max_w(px(448.)).gap(Space::S3);
        let inline = Stack::row()
            .wrap()
            .gap(Space::S1)
            .child(Text::new("Run").color(Fg::Subtle))
            .child(Code::new("dev", "mise run dev").inline())
            .child(Text::new("to start the kitchen, then open").color(Fg::Subtle))
            .child(
                Stack::row()
                    .child(Code::new("host", "localhost:3000").inline())
                    .child(Text::new(".").color(Fg::Subtle)),
            );
        let highlighted = |id| Code::new(id, CONFIG).line_numbers().highlight([2, 3]);
        let sections = vec![
            Section::example().child(group().child(Code::new("install", "npm install @dokedu/ui").copyable())),
            Section::new("Inline").child(inline),
            Section::new("Block").child(group().child(Code::new("config", CONFIG))),
            Section::new("Line numbers").child(group().child(Code::new("numbered", CONFIG).line_numbers())),
            Section::new("Highlight").child(
                group()
                    .child(Code::new("region", CONFIG).line_numbers().highlight([3]))
                    .child(Code::new("preview", OUTPUT).highlight([7]).copyable()),
            ),
            Section::new("Highlight tones").child(
                group()
                    .child(highlighted("accent"))
                    .children(Tone::ALL.map(|tone| highlighted(tone.name()).highlight_tone(tone))),
            ),
            Section::new("Long lines").child(
                group()
                    .child(Code::new("long", OUTPUT).copyable())
                    .child(Code::new("wrapped", OUTPUT).copyable().wrap()),
            ),
            Section::new("Height")
                .child(group().child(Code::new("limited", format!("{OUTPUT}\n{OUTPUT}")).copyable().max_h(px(128.)))),
        ];
        page(&INFO, sections, window, cx)
    }
}
