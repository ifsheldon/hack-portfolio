//! Everything the page says. Edit this file to make the page yours.
//!
//! Every list can be any length. An empty list hides its section and its link in the bar.

use crate::data::*;

/// The browser tab, search results and shared links.
pub const PAGE: Page = Page {
    title: t("Shelly · 神经渲染、图形学与 Rust", "Shelly · Neural rendering, graphics and Rust"),
    description: t(
        "Shelly 让神经网络和图形学待在一起，也用 Rust 写渲染器。",
        "Shelly puts neural networks and graphics together, and writes renderers in Rust.",
    ),
    url: Some("https://hack-portfolio.reify.ing"),
};

pub const GREETING: Greeting = Greeting {
    intro: t(
        "你好，我是 Shelly，\n一个不太情愿的捉虫人。\n我喜欢让神经网络和图形学待在一起，\n也喜欢用 Rust 写渲染器。",
        "Hi, I'm Shelly, a not-wanna-be bug sweeper. I like putting neural networks and graphics together, and writing renderers in Rust.",
    ),
    photo: Some("images/portrait.jpg"),
    photo_alt: t("Shelly 的头像", "Portrait of Shelly"),
};

pub const SOCIALS: &[Social] = &[
    Social { name: same("GitHub"), url: "https://github.com/ifsheldon", icon: Icon::GitHub },
    Social { name: same("LinkedIn"), url: "https://www.linkedin.com/", icon: Icon::LinkedIn },
    Social { name: t("邮箱", "Email"), url: "mailto:hi@reify.ing", icon: Icon::Email },
];

pub const DIRECTIONS: &[Direction] = &[
    Direction {
        title: t("教机器看", "Teaching machines to see"),
        description: t(
            "研究计算机视觉与图形学的交叉方向，把神经网络放进图形系统，也带过 CV 项目。",
            "Working where vision meets graphics, putting neural networks into graphics systems, and managing CV projects.",
        ),
        tools: "PyTorch, Python",
    },
    Direction {
        title: t("教机器画", "Teaching machines to draw"),
        description: t(
            "做神经渲染、基于 WebGPU 的渲染器与可视化，以及可微渲染的应用。",
            "Neural rendering, WebGPU renderers and visualization, and applications of differentiable rendering.",
        ),
        tools: "Rust, OpenGL, CUDA",
    },
];

/// Newest first. The page shows three and folds the rest. These are fictional examples.
pub const NEWS: &[News] = &[
    News {
        date: t("2045 年 7 月", "Jul 2045"),
        text: t(
            "完成了 [Example Design Academy](https://example.org/) 的轨道导视工作坊。",
            "Finished the orbital wayfinding workshop at [Example Design Academy](https://example.org/).",
        ),
    },
    News {
        date: t("2045 年 3 月", "Mar 2045"),
        text: t("[Publication 1](#pub) 被 Top Conference 接收。", "[Publication 1](#pub) was accepted to Top Conference."),
    },
    News {
        date: t("2044 年 6 月", "Jun 2044"),
        text: t(
            "从 Example University 毕业，拿到月球制图学学士学位。",
            "Graduated from Example University with a BA in Lunar Cartography.",
        ),
    },
    News {
        date: t("2043 年 9 月", "Sep 2043"),
        text: t("口袋月球地图集开始试印。", "Started test prints of the pocket lunar atlas."),
    },
    News {
        date: t("2042 年 5 月", "May 2042"),
        text: t("拿到地图字体设计证书。", "Earned a certificate in map lettering."),
    },
];

/// The first is the biggest. The page shows six and folds the rest.
pub const PROJECTS: &[Project] = &[
    Project {
        name: "Wenderer",
        url: "https://github.com/nanovis/Wenderer",
        description: t("基于 WebGPU 的直接体渲染器", "WebGPU-based DVR renderer"),
        cover: Cover::Volume,
    },
    Project {
        name: "Differender",
        url: "https://github.com/nanovis/Differender",
        description: t(
            "面向 PyTorch 的可微科学可视化渲染器，基于 Taichi",
            "Taichi-based differentiable SciVis renderer for PyTorch",
        ),
        cover: Cover::Dots,
    },
    Project {
        name: "transprompt",
        url: "https://github.com/ifsheldon/transprompt",
        description: t("提示词优先的 Rust 大模型框架", "Prompt-centric LLM apps in Rust"),
        cover: Cover::Bars,
    },
    Project {
        name: "stannum",
        url: "https://github.com/ifsheldon/stannum",
        description: t("把 Taichi 接进 PyTorch", "Fusing Taichi into PyTorch"),
        cover: Cover::Fuse,
    },
    Project {
        name: "MPL_Lightning",
        url: "https://github.com/ifsheldon/MPL_Lightning",
        description: t("Meta Pseudo Label 的 Lightning 实现", "Lightning implementation of Meta Pseudo Label"),
        cover: Cover::Waves,
    },
    Project {
        name: "RustyOOPatterns",
        url: "https://github.com/ifsheldon/RustyOOPatterns",
        description: t("面向对象设计模式的 Rust 实现", "OO pattern implementations in Rust"),
        cover: Cover::Tiles,
    },
];

/// The first gets a picture; the rest follow as a list.
pub const PUBLICATIONS: &[Publication] = &[Publication {
    title: same("Publication 1"),
    url: None,
    authors: "Author 1, Author 2, Author 3",
    venue: same("Top Conference"),
    summary: Some(same("Publication 1")),
    cover: Cover::Fuse,
}];

/// Newest first. With more than five, the page shows four and folds the rest.
pub const WORK: &[Entry] = &[
    Entry {
        title: t("技术负责人", "Tech Lead"),
        place: same("Example"),
        place_url: Some("https://www.example.com/"),
        location: Some(t("地球", "Earth")),
        dates: t("2000 年 2 月 – 2019 年 2 月", "Feb 2000 – Feb 2019"),
        description: Some(same("Example")),
    },
    Entry {
        title: t("技术实习生", "Tech Intern"),
        place: same("Example"),
        place_url: Some("https://www.example.com/"),
        location: Some(t("地球", "Earth")),
        dates: t("2000 年 7 月 – 2019 年 8 月", "Jul 2000 – Aug 2019"),
        description: Some(same("Example")),
    },
];

/// Fictional examples.
pub const EDUCATION: &[Entry] = &[
    Entry {
        title: t("月球制图学学士", "BA in Lunar Cartography"),
        place: same("Example University"),
        place_url: Some("https://example.com/"),
        location: None,
        dates: same("2040 – 2044"),
        description: Some(t(
            "根据勘测影像绘制月球环形山地形图，并为探索月球背面的车队设计口袋地图集。",
            "Drew relief maps of lunar craters from survey images, and designed a pocket atlas for rover crews exploring the far side.",
        )),
    },
    Entry {
        title: t("轨道导视工作坊", "Workshop in Orbital Wayfinding"),
        place: same("Example Design Academy"),
        place_url: Some("https://example.org/"),
        location: None,
        dates: t("2045 年 7 月", "July 2045"),
        description: Some(t(
            "为在轨道上换乘航天飞机的乘客测试导视标识。",
            "Tested navigation signs for passengers changing shuttles in orbit.",
        )),
    },
];

pub const CERTIFICATES: &[Certificate] = &[Certificate {
    title: t("地图字体设计", "Map Lettering"),
    issuer: same("Example Map Guild"),
    url: "https://example.net/",
}];

pub const CONTACT: Contact = Contact {
    title: t("有 AR/MR、CG 或 CV 的\n好点子？说来听听。", "Got an idea in AR/MR, CG or CV? Tell me about it."),
    button: t("打个招呼", "Say hello"),
    email: "hi@reify.ing",
    notes: &[
        ContactNote {
            text: t("想法和胡言乱语都记在这里", "Logs for my ideas and nonsense"),
            link: t("去看博客", "Visit the blog"),
            url: "https://github.com/ifsheldon",
        },
        ContactNote {
            text: t("沙特阿拉伯，图瓦尔", "Thuwal, Saudi Arabia"),
            link: t("在地图中查看", "View on Google Maps"),
            url: "https://goo.gl/maps/",
        },
    ],
};
