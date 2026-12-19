pub const OFFICIAL: &str = "official";

pub struct Source {
    pub name: &'static str,
    pub registry: &'static str,
}

pub const SOURCES: &[Source] = &[
    Source {
        name: "rsproxy",
        registry: "sparse+https://rsproxy.cn/index/",
    },
    Source {
        name: "aliyun",
        registry: "sparse+https://mirrors.aliyun.com/crates.io-index/",
    },
    Source {
        name: "ustc",
        registry: "sparse+https://mirrors.ustc.edu.cn/crates.io-index/",
    },
    Source {
        name: "tuna",
        registry: "sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/",
    },
    Source {
        name: "sjtu",
        registry: "sparse+https://mirrors.sjtug.sjtu.edu.cn/crates.io-index/",
    },
];
