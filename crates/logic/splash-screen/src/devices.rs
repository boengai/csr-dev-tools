//! The iOS devices Splash Screen Generator makes a splash screen for, in the
//! order `main` lists them (`constants/splash-screen.ts`).

/// Which family a device is of: `main`'s `category`, which the output's tabs
/// are made by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Iphone,
    Ipad,
}

/// One device, `main`'s `SplashScreenDevice`: its screen in portrait, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Device {
    pub category: Category,
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    pub scale_factor: u32,
}

/// `main`'s `IOS_DEVICES`: twenty iPhones, then five iPads.
pub const IOS_DEVICES: [Device; 25] = [
    Device {
        category: Category::Iphone,
        name: "iPhone 17 Pro Max",
        width: 1320,
        height: 2868,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 17 Pro",
        width: 1206,
        height: 2622,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 17",
        width: 1290,
        height: 2796,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 17 Air",
        width: 1290,
        height: 2796,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 16 Pro Max",
        width: 1320,
        height: 2796,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 16 Pro",
        width: 1206,
        height: 2622,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 16",
        width: 1290,
        height: 2796,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 16 Plus",
        width: 1284,
        height: 2778,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 15 Pro Max",
        width: 1290,
        height: 2796,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 15 Pro",
        width: 1179,
        height: 2556,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 15",
        width: 1170,
        height: 2532,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 14 Pro Max",
        width: 1290,
        height: 2796,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 14 Pro",
        width: 1179,
        height: 2556,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 14",
        width: 1170,
        height: 2532,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone SE 4th gen",
        width: 1290,
        height: 2796,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 13 mini",
        width: 1080,
        height: 2340,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 12 mini",
        width: 1080,
        height: 2340,
        scale_factor: 3,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 8",
        width: 750,
        height: 1334,
        scale_factor: 2,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone SE",
        width: 750,
        height: 1334,
        scale_factor: 2,
    },
    Device {
        category: Category::Iphone,
        name: "iPhone 8 Plus",
        width: 1242,
        height: 2208,
        scale_factor: 3,
    },
    Device {
        category: Category::Ipad,
        name: "iPad Pro 12.9\"",
        width: 2048,
        height: 2732,
        scale_factor: 2,
    },
    Device {
        category: Category::Ipad,
        name: "iPad Pro 11\"",
        width: 1668,
        height: 2388,
        scale_factor: 2,
    },
    Device {
        category: Category::Ipad,
        name: "iPad Air 10.9\"",
        width: 1640,
        height: 2360,
        scale_factor: 2,
    },
    Device {
        category: Category::Ipad,
        name: "iPad 10.2\"",
        width: 1620,
        height: 2160,
        scale_factor: 2,
    },
    Device {
        category: Category::Ipad,
        name: "iPad mini 8.3\"",
        width: 1488,
        height: 2266,
        scale_factor: 2,
    },
];
