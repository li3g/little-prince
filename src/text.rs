//! Bilingual interface strings and rayui text on the game's 640×480 canvas.

use raylib_sys::Color;
use rayui::paint::Painter;
use rayui::platform::fonts::{Fonts as SharedFonts, Weight as SharedWeight};
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Zh,
    En,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum T {
    Title,
    Subtitle,
    PressStart,
    Credit,
    CreditUrl,
    Book,
    TestNote,
    CreditShort,
    B612,
    B612Hint,
    Lamp,
    LampHint,
    Desert,
    DesertHint,
    Sprouts,
    Sunsets,
    Tamed,
    Jump,
    Travel,
    Camera,
    RStick,
    Effects,
    Autoplay,
    Warping,
    FxHigh,
    FxMid,
    FxLow,
    Proc,
    Mem,
    Free,
    Menu,
    Statistics,
    Settings,
    Journeys,
    Journey,
    NewJourney,
    Visited,
    Choose,
    GoBack,
    Delete,
    ConfirmDelete,
    Paused,
    Resume,
    SaveQuit,
    SaveFailed,
    Language,
    LangName,
    Performance,
    Volume,
    Invert,
    On,
    Off,
    Change,
    PlayTime,
    Distance,
    Metres,
    Jumps,
    SunsetsSeen,
    SproutsPulled,
    Flights,
    DeleteFailed,
    Unreadable,
    Rose,
    Keeper,
    Fox,
    RoseIntro1,
    RoseIntro2,
    RoseDone1,
    RoseDone2,
    RoseIdle,
    KeeperIntro1,
    KeeperIntro2,
    KeeperDone1,
    KeeperDone2,
    KeeperIdle,
    FoxIntro1,
    FoxIntro2,
    FoxDone1,
    FoxDone2,
    FoxIdle,
    StarMap,
    Here,
    TaskDone,
    OpenRoute,
    Locked,
    Talk,
    FlyThere,
    TasksDone,
    Next,
    TitleFr,
    BookTitle,
    BookSub,
    ChartSub,
    Chapter1,
    Chapter2,
    Chapter3,
    Story1,
    Story2,
    Story3,
    OpenChapter,
    CloseBook,
    BackToChart,
    LockedWhy,
    Task,
    StayHere,
    Unvisited,
    TurnPage,
    Volcanoes,
    Caterpillars,
    Stardust,
    Troubles,
    Moths,
    PlaneParts,
    Journal,
    JournalSub,
    NoteB612,
    NoteLamp,
    NoteDesert,
    NoteWaiting,
    Achievements,
    AchievementGot,
    AchSprout,
    AchSproutHint,
    AchRose,
    AchRoseHint,
    AchWatch,
    AchWatchHint,
    AchFox,
    AchFoxHint,
    AchAviator,
    AchAviatorHint,
    AchHome,
    AchHomeHint,
    AchSunsets,
    AchSunsetsHint,
    AchStardust,
    AchStardustHint,
    AchFlights,
    AchFlightsHint,
    AchTroubles,
    AchTroublesHint,
    AchWalker,
    AchWalkerHint,
    AchJumps,
    AchJumpsHint,
    RoseEnd1,
    RoseEnd2,
    End1,
    End2,
    End3,
    End4,
    FreePlay,
}

const ALL: [T; 152] = [
    T::Title,
    T::Subtitle,
    T::PressStart,
    T::Credit,
    T::CreditUrl,
    T::Book,
    T::TestNote,
    T::CreditShort,
    T::B612,
    T::B612Hint,
    T::Lamp,
    T::LampHint,
    T::Desert,
    T::DesertHint,
    T::Sprouts,
    T::Sunsets,
    T::Tamed,
    T::Jump,
    T::Travel,
    T::Camera,
    T::RStick,
    T::Effects,
    T::Autoplay,
    T::Warping,
    T::FxHigh,
    T::FxMid,
    T::FxLow,
    T::Proc,
    T::Mem,
    T::Free,
    T::Menu,
    T::Statistics,
    T::Settings,
    T::Journeys,
    T::Journey,
    T::NewJourney,
    T::Visited,
    T::Choose,
    T::GoBack,
    T::Delete,
    T::ConfirmDelete,
    T::Paused,
    T::Resume,
    T::SaveQuit,
    T::SaveFailed,
    T::Language,
    T::LangName,
    T::Performance,
    T::Volume,
    T::Invert,
    T::On,
    T::Off,
    T::Change,
    T::PlayTime,
    T::Distance,
    T::Metres,
    T::Jumps,
    T::SunsetsSeen,
    T::SproutsPulled,
    T::Flights,
    T::DeleteFailed,
    T::Unreadable,
    T::Rose,
    T::Keeper,
    T::Fox,
    T::RoseIntro1,
    T::RoseIntro2,
    T::RoseDone1,
    T::RoseDone2,
    T::RoseIdle,
    T::KeeperIntro1,
    T::KeeperIntro2,
    T::KeeperDone1,
    T::KeeperDone2,
    T::KeeperIdle,
    T::FoxIntro1,
    T::FoxIntro2,
    T::FoxDone1,
    T::FoxDone2,
    T::FoxIdle,
    T::StarMap,
    T::Here,
    T::TaskDone,
    T::OpenRoute,
    T::Locked,
    T::Talk,
    T::FlyThere,
    T::TasksDone,
    T::Next,
    T::TitleFr,
    T::BookTitle,
    T::BookSub,
    T::ChartSub,
    T::Chapter1,
    T::Chapter2,
    T::Chapter3,
    T::Story1,
    T::Story2,
    T::Story3,
    T::OpenChapter,
    T::CloseBook,
    T::BackToChart,
    T::LockedWhy,
    T::Task,
    T::StayHere,
    T::Unvisited,
    T::TurnPage,
    T::Volcanoes,
    T::Caterpillars,
    T::Stardust,
    T::Troubles,
    T::Moths,
    T::PlaneParts,
    T::Journal,
    T::JournalSub,
    T::NoteB612,
    T::NoteLamp,
    T::NoteDesert,
    T::NoteWaiting,
    T::Achievements,
    T::AchievementGot,
    T::AchSprout,
    T::AchSproutHint,
    T::AchRose,
    T::AchRoseHint,
    T::AchWatch,
    T::AchWatchHint,
    T::AchFox,
    T::AchFoxHint,
    T::AchAviator,
    T::AchAviatorHint,
    T::AchHome,
    T::AchHomeHint,
    T::AchSunsets,
    T::AchSunsetsHint,
    T::AchStardust,
    T::AchStardustHint,
    T::AchFlights,
    T::AchFlightsHint,
    T::AchTroubles,
    T::AchTroublesHint,
    T::AchWalker,
    T::AchWalkerHint,
    T::AchJumps,
    T::AchJumpsHint,
    T::RoseEnd1,
    T::RoseEnd2,
    T::End1,
    T::End2,
    T::End3,
    T::End4,
    T::FreePlay,
];

pub fn s(t: T, l: Lang) -> &'static str {
    let (zh, en) = match t {
        T::Title => ("小王子", "The Little Prince"),
        T::Subtitle => ("星球漫游 · Gizlet OS 上的 3D 游戏", "A planet walk · a 3D game for Gizlet OS"),
        T::PressStart => ("按 A 翻开书", "Press A to open the book"),
        T::Credit => ("小王子模型由我们制作，以 CC0 免费开放", "The prince is our own model, released under CC0"),
        T::CreditUrl => ("github.com/gizlet/little-prince", "github.com/gizlet/little-prince"),
        T::Book => ("原著：安托万·德·圣-埃克苏佩里《小王子》（1943）", "After Antoine de Saint-Exupéry's The Little Prince (1943)"),
        T::TestNote => ("Gizlet OS 上用 Rust + raylib 从零编写的 3D 游戏，其余模型与特效均由代码生成", "A 3D game for Gizlet OS written from scratch in Rust + raylib; every other model and effect is made in code"),
        T::CreditShort => ("角色：gizlet/little-prince", "Hero: gizlet/little-prince"),
        T::B612 => ("B612 · 小王子的星球", "B612 · The Prince's Planet"),
        T::B612Hint => ("拔掉蔓延的幼苗，扫扫火山，跳到毛毛虫身上让它变成蝴蝶，再去看看玫瑰", "Pull up the spreading sprouts, sweep the volcanoes, jump on the caterpillars to make butterflies of them, then visit the rose"),
        T::Lamp => ("点灯人的星球", "The Lamplighter's Planet"),
        T::LampHint => ("陪点灯人看三次日落，夜里赶走扑灯的熄灯虫", "Watch three sunsets with the lamplighter, and keep the snuffer moths from his lamp at night"),
        T::Desert => ("地球 · 沙漠", "Earth · The Desert"),
        T::DesertHint => ("安静地等狐狸走近，再在沙暴之间找回四个飞机零件", "Let the fox come closer, then find the four lost aeroplane parts between sandstorms"),
        T::Sprouts => ("幼苗", "Sprouts"),
        T::Sunsets => ("日落", "Sunsets"),
        T::Tamed => ("驯服", "Tamed"),
        T::Jump => ("跳跃", "Jump"),
        T::Travel => ("星图", "Star map"),
        T::Camera => ("视角", "Camera"),
        T::RStick => ("右摇杆", "R-stick"),
        T::Effects => ("特效", "Effects"),
        T::Autoplay => ("自动游玩中 · 按任意键接管", "Autoplay · press any button to play"),
        T::Warping => ("候鸟带他飞向下一颗星球", "Migrating birds carry him to the next planet"),
        T::FxHigh => ("高", "High"),
        T::FxMid => ("中", "Mid"),
        T::FxLow => ("低", "Low"),
        T::Proc => ("本程序", "App"),
        T::Mem => ("内存", "RAM"),
        T::Free => ("可用", "free"),
        T::Menu => ("菜单", "Menu"),
        T::Statistics => ("统计", "Statistics"),
        T::Settings => ("设置", "Settings"),
        T::Journeys => ("选择旅程", "Choose a journey"),
        T::Journey => ("旅程", "Journey"),
        T::NewJourney => ("开始新的旅程", "Start a new journey"),
        T::Visited => ("去过的星球", "Planets visited"),
        T::Choose => ("选择", "Choose"),
        T::GoBack => ("返回", "Back"),
        T::Delete => ("删除", "Delete"),
        T::ConfirmDelete => ("再按 X 删除这段旅程", "Press X again to delete this journey"),
        T::Paused => ("暂停", "Paused"),
        T::Resume => ("继续", "Resume"),
        T::SaveQuit => ("存档并回到标题", "Save and return to the title"),
        T::SaveFailed => ("存档失败，进度没有写入", "Could not save: progress was not written"),
        T::Language => ("语言", "Language"),
        T::LangName => ("中文", "English"),
        T::Performance => ("性能面板", "Performance panel"),
        T::Volume => ("音量", "Volume"),
        T::Invert => ("镜头上下反转", "Invert camera"),
        T::On => ("开", "On"),
        T::Off => ("关", "Off"),
        T::Change => ("调整", "Change"),
        T::PlayTime => ("游戏时间", "Time played"),
        T::Distance => ("走过的路", "Distance walked"),
        T::Metres => ("米", "m"),
        T::Jumps => ("跳跃", "Jumps"),
        T::SunsetsSeen => ("看过的日落", "Sunsets watched"),
        T::SproutsPulled => ("拔掉的幼苗", "Sprouts pulled"),
        T::Flights => ("飞行", "Flights"),
        T::DeleteFailed => ("删除失败，这段旅程还在", "Could not delete: the journey is still there"),
        T::Unreadable => ("存档无法读取：按两次 X 移开它", "Cannot read this save: press X twice to move it aside"),
        T::Rose => ("玫瑰", "The rose"),
        T::Keeper => ("点灯人", "The lamplighter"),
        T::Fox => ("狐狸", "The fox"),
        T::RoseIntro1 => ("你回来了。猴面包树苗又冒出来了，再长下去会把星球撑裂的。", "You're back. The baobab sprouts are coming up again, and they could split the planet apart."),
        T::RoseIntro2 => ("火山也该扫了，不然会往外喷火星。还有毛毛虫，总往我这儿爬。", "The volcanoes need sweeping too, or they spit cinders. And the caterpillars keep crawling over to me."),
        T::RoseDone1 => ("星球干净了。谢谢你，我一直知道你会照顾我。", "The planet is clear. Thank you. I always knew you would look after me."),
        T::RoseDone2 => ("去看看别的星星吧。候鸟会带你去点灯人那里。", "Go and see the other stars. The birds will take you to the lamplighter."),
        T::RoseIdle => ("别担心我，我有四根刺呢。", "Don't worry about me. I have my four thorns."),
        T::KeeperIntro1 => ("早上好……晚上好。这里转得太快，灯刚点上又该熄了。", "Good morning... good evening. This planet turns so fast, the lamp is barely lit before it must go out."),
        T::KeeperIntro2 => ("陪我看三次日落吧。夜里熄灯虫会来扑灯，跳到它们旁边就能把它们吓跑。", "Watch three sunsets with me. At night the snuffer moths come for the lamp; jump beside them and they fly off."),
        T::KeeperDone1 => ("三次日落，你一点也不嫌烦。你是第一个。", "Three sunsets, and you never once grew tired. You're the first."),
        T::KeeperDone2 => ("听说地球很大，那里的沙漠里住着一只狐狸。", "They say Earth is very big, and a fox lives in its desert."),
        T::KeeperIdle => ("该点灯了。再见……不，晚上好。", "Time to light the lamp. Goodbye... no, good evening."),
        T::FoxIntro1 => ("我还不能和你玩，我还没有被驯养。", "I can't play with you yet. I haven't been tamed."),
        T::FoxIntro2 => ("每次都坐得近一点，什么也别说。等我认得你了，我带你去找沙子里埋着的东西。", "Sit a little closer each time, and say nothing. Once I know you, I'll show you what the sand is hiding."),
        T::FoxDone1 => ("你找回了飞行员的零件。现在，在所有人里，我只认得你的脚步声了。", "You found the aviator's parts. And of everyone, yours are now the only footsteps I know."),
        T::FoxDone2 => ("我跟你走。以后看见麦田，我就会想起你。", "I'll come with you. From now on, the wheat will remind me of you."),
        T::FoxIdle => ("走吧，我就在你身后。", "Go on. I'm right behind you."),
        T::StarMap => ("星图", "Star map"),
        T::Here => ("你在这里", "You are here"),
        T::TaskDone => ("任务完成", "Task done"),
        T::OpenRoute => ("可以前往", "Open"),
        T::Locked => ("还没有航线", "No route yet"),
        T::Talk => ("交谈", "Talk"),
        T::FlyThere => ("飞往", "Fly there"),
        T::TasksDone => ("完成的任务", "Tasks done"),
        T::Next => ("下一句", "Next"),
        T::TitleFr => ("LE PETIT PRINCE", "LE PETIT PRINCE"),
        T::BookTitle => ("小王子的旅程", "The Little Prince's Journeys"),
        T::BookSub => ("每一段旅程都夹着一枚书签", "Each journey keeps its own bookmark"),
        T::ChartSub => ("候鸟的航线连起三颗星星", "The birds' routes join three stars"),
        T::Chapter1 => ("第一章", "Chapter One"),
        T::Chapter2 => ("第二章", "Chapter Two"),
        T::Chapter3 => ("第三章", "Chapter Three"),
        T::Story1 => ("一颗小小的星球，三座火山，一朵骄傲的玫瑰，还有总也拔不完的树苗。", "A small planet, three volcanoes, a proud rose, and sprouts that never stop coming."),
        T::Story2 => ("这里的一天只有十四秒。点灯人点亮了灯，又熄灭它，从来没有歇过。", "Here a day lasts fourteen seconds. The lamplighter lights his lamp and puts it out again, and never rests."),
        T::Story3 => ("沙漠里停着一架坏了的飞机，麦田边有一只狐狸，在等一个愿意慢慢来的人。", "A broken aeroplane rests in the desert, and by the wheat a fox waits for someone who will take their time."),
        T::OpenChapter => ("翻开这一章", "Open the chapter"),
        T::CloseBook => ("合上书", "Close the book"),
        T::BackToChart => ("回到星图", "Back to the chart"),
        T::LockedWhy => ("完成上一颗星球的任务，航线就会打开", "The route opens once the planet before is done"),
        T::Task => ("任务", "Task"),
        T::StayHere => ("留在这里", "Stay here"),
        T::Unvisited => ("还没去过", "Not visited yet"),
        T::TurnPage => ("翻页", "Turn the page"),
        T::Volcanoes => ("火山", "Volcanoes"),
        T::Caterpillars => ("毛毛虫", "Caterpillars"),
        T::Stardust => ("星尘", "Stardust"),
        T::Troubles => ("处理的麻烦", "Troubles seen to"),
        T::Moths => ("熄灯虫", "Snuffer moths"),
        T::PlaneParts => ("飞机零件", "Aeroplane parts"),
        T::Journal => ("游记", "Journal"),
        T::JournalSub => ("像地理学家那样，把看到的都记下来", "Written down, as a geographer would"),
        T::NoteB612 => ("玫瑰不再孤单。树苗拔干净了，火山也安静了。", "The rose is no longer alone. The sprouts are gone and the volcanoes are quiet."),
        T::NoteLamp => ("点灯人还守着他的灯，这一回有人陪他看日落。", "The lamplighter still keeps his lamp, and this time someone watched the sunsets with him."),
        T::NoteDesert => ("狐狸被驯养了，飞行员的飞机又能飞了。", "The fox is tamed, and the aviator's aeroplane can fly again."),
        T::NoteWaiting => ("这里还有事情等着你。", "Something here is still waiting for you."),
        T::Achievements => ("成就", "Achievements"),
        T::AchievementGot => ("获得成就", "Achievement"),
        T::AchSprout => ("第一棵幼苗", "The first sprout"),
        T::AchSproutHint => ("拔掉一棵猴面包树苗", "Pull up a baobab sprout"),
        T::AchRose => ("玫瑰的守护者", "Keeper of the rose"),
        T::AchRoseHint => ("完成 B612 的任务", "Finish B612's task"),
        T::AchWatch => ("守夜", "The night watch"),
        T::AchWatchHint => ("完成点灯人星球的任务", "Finish the lamplighter's task"),
        T::AchFox => ("驯养", "Tamed"),
        T::AchFoxHint => ("让狐狸信任你", "Win the fox's trust"),
        T::AchAviator => ("飞行员的零件", "The aviator's parts"),
        T::AchAviatorHint => ("找回全部四个飞机零件", "Find all four aeroplane parts"),
        T::AchHome => ("回家", "Home"),
        T::AchHomeHint => ("回到 B612，和玫瑰一起看日落", "Watch a sunset with the rose at home"),
        T::AchSunsets => ("四十四次日落", "Forty-four sunsets"),
        T::AchSunsetsHint => ("一共看过 44 次日落", "Watch 44 sunsets"),
        T::AchStardust => ("满手星尘", "Pockets of stardust"),
        T::AchStardustHint => ("身上带着 50 颗星尘", "Carry 50 stardust"),
        T::AchFlights => ("候鸟的朋友", "Friend of the birds"),
        T::AchFlightsHint => ("飞行 10 次", "Fly 10 times"),
        T::AchTroubles => ("细心的人", "Careful hands"),
        T::AchTroublesHint => ("处理 20 个麻烦", "See to 20 troubles"),
        T::AchWalker => ("远行", "A long walk"),
        T::AchWalkerHint => ("走过 1000 米", "Walk 1,000 metres"),
        T::AchJumps => ("脚步轻快", "Light on his feet"),
        T::AchJumpsHint => ("跳 100 次", "Jump 100 times"),
        T::RoseEnd1 => ("你回来了。走了那么远的路，就是为了回到这里吗？", "You've come back. Did you walk all that way just to come home?"),
        T::RoseEnd2 => ("坐下吧。太阳快落山了，我想和你一起看。", "Sit with me. The sun is about to set, and I'd like to watch it with you."),
        T::End1 => ("三颗星球，每一颗上都有人在等你。", "Three planets, and on each of them someone was waiting for you."),
        T::End2 => ("灯还亮着，狐狸记得你的脚步，飞行员的飞机又能起飞了。", "The lamp is still lit, the fox knows your footsteps, and the aviator's aeroplane flies again."),
        T::End3 => ("而在这里，有一朵你一直放不下的玫瑰。", "And here is a rose you never stopped thinking of."),
        T::End4 => ("旅程结束了。星星都还在，想去哪里都可以。", "The journey is over. The stars are all still there; go wherever you like."),
        T::FreePlay => ("自由漫游 · 所有航线都已开放", "Free play · every route is open"),
    };
    match l {
        Lang::Zh => zh,
        Lang::En => en,
    }
}

/// Characters the HUD draws outside the tables above.
const EXTRA: &str = "·×°%/:.-+→←…（）《》：，、“”éÉ ";

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Text,
    Display,
}

impl From<Weight> for SharedWeight {
    fn from(weight: Weight) -> Self {
        match weight {
            Weight::Text => Self::Regular,
            Weight::Display => Self::Display,
        }
    }
}

pub struct Fonts {
    painter: RefCell<Painter>,
}

fn seed_labels() -> impl Iterator<Item = &'static str> {
    ALL.into_iter().flat_map(|key| [s(key, Lang::Zh), s(key, Lang::En)]).chain([EXTRA])
}

impl Fonts {
    fn target_dpi(zoom: f32) -> f32 {
        // Quantize to 0.1 steps so 1024×768 (1.6×) rasterizes glyphs at exact
        // physical pixel size instead of rounding up to 2.0× (which inflates
        // CJK atlases to 2048×2048 on Mali-G31).
        (zoom.max(1.0) * 10.0).round() / 10.0
    }

    pub fn new(zoom: f32) -> Fonts {
        let mut painter = Painter::new(SharedFonts::new(seed_labels()), Default::default());
        painter.scale = 1.0;
        painter.dpi = Self::target_dpi(zoom);
        Fonts { painter: RefCell::new(painter) }
    }

    /// Pre-rasterizes the common HUD sizes at startup so the first frames on
    /// the handheld never stall building CJK font atlases.
    pub fn prewarm(&self) {
        let mut painter = self.painter.borrow_mut();
        for (size, weight) in [
            (11.0, Weight::Text),
            (15.0, Weight::Text),
            (16.0, Weight::Text),
            (17.0, Weight::Text),
            (18.0, Weight::Text),
            (20.0, Weight::Text),
            (28.0, Weight::Display),
            (40.0, Weight::Display),
        ] {
            let _ = painter.measure("0", size, weight.into());
        }
    }

    pub fn begin_frame(&mut self, zoom: f32) {
        let dpi = Self::target_dpi(zoom);
        if (self.painter.get_mut().dpi - dpi).abs() > 0.01 {
            *self = Self::new(zoom);
        }
        self.painter.get_mut().begin_frame();
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        self.painter.borrow().rect(x, y, w, h, r, c);
    }

    pub fn outline(&self, x: f32, y: f32, w: f32, h: f32, r: f32, thick: f32, c: Color) {
        self.painter.borrow().outline(x, y, w, h, r, thick, c);
    }

    pub fn circle(&self, cx: f32, cy: f32, r: f32, c: Color) {
        self.painter.borrow().circle(cx, cy, r, c);
    }

    pub fn circle_gradient(&self, cx: f32, cy: f32, r: f32, inner: Color, outer: Color) {
        self.painter.borrow().circle_gradient(cx, cy, r, inner, outer);
    }

    pub fn ring(&self, cx: f32, cy: f32, inner: f32, outer: f32, c: Color) {
        self.painter.borrow().ring(cx, cy, inner, outer, 0.0, 360.0, c);
    }

    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, c: Color) {
        self.painter.borrow().line(x1, y1, x2, y2, thick, c);
    }

    pub fn triangle(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) {
        self.painter.borrow().triangle(a, b, c, col);
    }

    pub fn dpi_key(&self) -> u32 {
        (self.painter.borrow().dpi * 10.0).round() as u32
    }

    pub fn measure(&self, s: &str, size: f32, w: Weight) -> f32 {
        self.painter.borrow_mut().measure(s, size, w.into())
    }

    fn align_x(x: f32, width: f32, align: Align) -> f32 {
        match align {
            Align::Left => x,
            Align::Center => x - width / 2.0,
            Align::Right => x - width,
        }
    }

    pub fn draw(&self, s: &str, x: f32, y: f32, size: f32, color: Color, align: Align, w: Weight) -> f32 {
        let mut painter = self.painter.borrow_mut();
        let width = painter.measure(s, size, w.into());
        painter.text(s, Self::align_x(x, width, align), y, size, w.into(), color);
        width
    }

    #[allow(clippy::too_many_arguments)]
    pub fn middle(&self, s: &str, x: f32, cy: f32, size: f32, color: Color, align: Align, w: Weight) -> f32 {
        let mut painter = self.painter.borrow_mut();
        match align {
            Align::Left => painter.text_mid(s, x, cy, size, w.into(), color),
            Align::Center => painter.text_center(s, x, cy, size, w.into(), color),
            Align::Right => painter.text_right(s, x, cy, size, w.into(), color),
        }
    }

    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, color: Color, align: Align) -> f32 {
        self.draw(s, x, y, size, color, align, Weight::Text)
    }

    /// Text with a soft dark shadow, for words over the moving scene.
    pub fn shadowed(&self, s: &str, x: f32, y: f32, size: f32, color: Color, align: Align, w: Weight) -> f32 {
        let sh = Color { r: 6, g: 8, b: 22, a: (color.a as f32 * 0.55) as u8 };
        self.draw(s, x + 1.0, y + 1.5, size, sh, align, w);
        self.draw(s, x, y, size, color, align, w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_has_both_languages() {
        for t in ALL {
            assert!(!s(t, Lang::Zh).is_empty() && !s(t, Lang::En).is_empty(), "{t:?}");
        }
    }

    #[test]
    fn the_credit_names_the_source() {
        assert_eq!(s(T::CreditUrl, Lang::Zh), "github.com/gizlet/little-prince");
    }

    #[test]
    fn seed_covers_all_ui_strings_without_atlas_rebuild() {
        let mut fonts = SharedFonts::new(seed_labels());
        for t in ALL {
            assert!(!fonts.ensure(s(t, Lang::Zh)), "missing zh glyph in {t:?}");
            assert!(!fonts.ensure(s(t, Lang::En)), "missing en glyph in {t:?}");
        }
        assert!(!fonts.ensure(EXTRA), "missing glyph in EXTRA");
    }
}
