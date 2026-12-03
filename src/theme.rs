//! Warna dua tema: Pure Flat (putih, lime, sian) dan Gelap (ungu).

#[derive(Clone, Copy)]
pub struct Theme {
    pub island: [u8; 3],
    pub capsule: [u8; 3],
    pub led: [u8; 3],
    pub node: [u8; 3],
    pub node_ring: [u8; 3],
    pub node_icon: [u8; 3],
    pub hot: [u8; 3],
    pub hot_icon: [u8; 3],
    pub tip_bg: [u8; 3],
    pub tip_bd: [u8; 3],
    pub tip_tx: [u8; 3],
    pub tip_sub: [u8; 3],
    pub panel_bg: [u8; 3],
    pub panel_bd: [u8; 3],
    pub head_bg: [u8; 3],
    pub head_tx: [u8; 3],
    pub tx: [u8; 3],
    pub sub: [u8; 3],
    pub accent: [u8; 3],
    pub red: [u8; 3],
    pub btn: [u8; 3],
    pub btn_hover: [u8; 3],
    pub btn_bd: [u8; 3],
    pub on_bg: [u8; 3],
    pub on_tx: [u8; 3],
}

pub fn rgba(c: [u8; 3], a: u8) -> [u8; 4] {
    [c[0], c[1], c[2], a]
}

const FLAT: Theme = Theme {
    island: [9, 9, 11],
    capsule: [9, 9, 11],
    led: [34, 211, 238],
    node: [229, 231, 235],
    node_ring: [9, 9, 11],
    node_icon: [9, 9, 11],
    hot: [190, 242, 100],
    hot_icon: [9, 9, 11],
    tip_bg: [255, 255, 255],
    tip_bd: [9, 9, 11],
    tip_tx: [9, 9, 11],
    tip_sub: [82, 82, 91],
    panel_bg: [255, 255, 255],
    panel_bd: [9, 9, 11],
    head_bg: [9, 9, 11],
    head_tx: [255, 255, 255],
    tx: [9, 9, 11],
    sub: [82, 82, 91],
    accent: [14, 116, 144],
    red: [220, 38, 38],
    btn: [244, 244, 245],
    btn_hover: [228, 228, 231],
    btn_bd: [9, 9, 11],
    on_bg: [190, 242, 100],
    on_tx: [9, 9, 11],
};

const DARK: Theme = Theme {
    island: [27, 27, 36],
    capsule: [11, 11, 15],
    led: [139, 92, 246],
    node: [35, 35, 45],
    node_ring: [139, 92, 246],
    node_icon: [212, 212, 216],
    hot: [139, 92, 246],
    hot_icon: [255, 255, 255],
    tip_bg: [22, 22, 28],
    tip_bd: [139, 92, 246],
    tip_tx: [244, 244, 245],
    tip_sub: [161, 161, 170],
    panel_bg: [16, 16, 21],
    panel_bd: [139, 92, 246],
    head_bg: [27, 27, 36],
    head_tx: [244, 244, 245],
    tx: [244, 244, 245],
    sub: [161, 161, 170],
    accent: [167, 139, 250],
    red: [248, 113, 113],
    btn: [27, 27, 36],
    btn_hover: [39, 39, 51],
    btn_bd: [63, 63, 74],
    on_bg: [139, 92, 246],
    on_tx: [255, 255, 255],
};

pub fn theme_for(i: u8) -> Theme {
    if i == 1 {
        DARK
    } else {
        FLAT
    }
}
