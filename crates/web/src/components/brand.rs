//! 뉴오리진(NewOrigin) 브랜드 요소: 공식 워드마크(에스프레소 다크·흰색)와 N 심볼.
//! 파일 출처: https://neworigin.co.kr (assets/brand/). 원본 185×40 (비율 4.625:1).
//! 심볼·파비콘은 워드마크의 첫 글자 N을 뉴오리진 포레스트 그린(#1F6B4F) 라운드 사각형 위에 올려 만들었다.

use dioxus::prelude::*;

pub const LOGO: Asset = asset!("/assets/brand/neworigin-logo.png");
pub const LOGO_WHITE: Asset = asset!("/assets/brand/neworigin-logo-white.png");
pub const SYMBOL: Asset = asset!("/assets/brand/neworigin-symbol.png");
pub const FAVICON: Asset = asset!("/assets/brand/favicon.png");

/// 사이드바 상단 브랜드: 에스프레소 워드마크 + 제품명. 워드마크 비율 185:40 = 4.625:1.
#[component]
pub fn BrandLogo() -> Element {
    rsx! {
        div { class: "brand",
            img { class: "brand-wordmark", src: LOGO, alt: "NewOrigin", width: "148", height: "32" }
            span { class: "brand-product", "Analytics" }
        }
    }
}

/// 로그인 화면 브랜드 패널(포레스트 그린 배경)의 흰색 워드마크.
#[component]
pub fn LoginWordmark() -> Element {
    rsx! {
        img { class: "brand-wordmark login-wordmark", src: LOGO_WHITE, alt: "NewOrigin", width: "185", height: "40" }
    }
}

/// N 심볼 (로그인 카드·로딩 화면 등 작은 자리).
#[component]
pub fn BrandSymbol(#[props(default = 32)] size: u32) -> Element {
    rsx! {
        img { class: "brand-symbol", src: SYMBOL, alt: "NewOrigin", width: "{size}", height: "{size}" }
    }
}
