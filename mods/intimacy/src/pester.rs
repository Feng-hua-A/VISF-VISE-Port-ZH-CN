//! **Pester** — 100% Native in-game Canon Dating App (`app_dating` / `UiDatingApp`) for VISF.
//!
//! Coexists cleanly alongside **Fappages** (`app_news`) and **Mandy Bootycall** (`WhatUp!`):
//! - Injects a native `"Pester"` app tile onto Jason's smartphone home screen
//!   (`UiHomeScreenApp._homeScreenDynamicAppList` -> `app_tile`, `_cellphoneAppId = CI_JOAAT("PESTER")`,
//!   custom Tinder-style flame icon `0x59F8_0CD8_5776_D231` packed into unused `APP_ICON_CRYPTO`
//!   slot in `ttdb_ui.ttpf`).
//! - Uses the game's actual canon `app_dating` (`to_app_dating = 0xC1B3_C5BE`) flow:
//!   - `SCRN_App_Dating_Main` (`UiDatingApp`): full-screen vertical swipe card with custom AI-generated
//!     Vice City `512×1024` profile photo (`_profileTiledTextureId`), name/age (`_profileNameText`),
//!     gym/beach occupation (`_occupationText`), bio (`_bioText`), and native **Like** (`LIKE`) /
//!     **Dislike** (`DISLIKE`) / **Back** (`EXIT`) hotkeys across KB+M & Controller.
//!   - Pressing **Dislike** cycles smoothly through all 20 curated Vice City Gym & Beach women.
//!   - Pressing **Like** transitions via `to_dating_app_match` (`0x2540_5B31`) into the game's native
//!     **"IT'S A MATCH!"** screen (`SCRN_App_Dating_Match`) displaying Jason's avatar (`CONTACT_JASON`)
//!     alongside her matched profile photo, with a native **`CUiPrompt`** (`"Message <Name> on WhatUp!"`)
//!     that hops straight into VISF's live-verified **WhatUp!** chatroom (`rate_usd = 0`, free meetup!)
//!     and dispatches her real in-game 3D ped (`model_key` + `outfit_id`) at her real the Xbox title Vice City gym
//!     or Ocean Beach pickup spot (or straight up to Jason's crib if nearby), complete with exact
//!     skin-tone-matched nipples, areolas, and whitelisted `FEM_GENITALS`!

use std::cell::UnsafeCell;
use std::ffi::CStr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, Ordering};

use crate::bootycall::CompanionSpec;
use crate::math::Vec3;
use crate::men_photos::or_stock;
use crate::rva::{
    ActiveProtagonist, RVA_CREATE_PAR_DATAMODEL_NODE, RVA_PAR_ATTR_BINDING_RW, RVA_PAR_ATTR_BINDING_RW_VTABLE,
    RVA_PAR_DATAMODEL_BIND, RVA_PAR_MANAGER_PTR, RVA_PAR_REGISTER_STATIC, RVA_UI_DATAMODEL_BUILD_PATH,
    RVA_UI_DATAMODEL_MGR_PTR, RVA_UI_DATAMODEL_NOTIFY_PROP, RVA_UI_DATAMODEL_REGISTER_ROOT,
    RVA_UI_ITEM_CREATOR_CREATE_ITEM, RVA_UI_PATH_DATA_CONTEXT_VTABLE, active_protagonist, base, is_cellphone_active,
    is_on_mission, is_ped_live, is_valid_ptr, local_player_ped, rd, request_cellphone_transition,
};
use crate::undress::{
    FemaleNudeProfile, ITEM_GENITALS_DEEP_BROWN, ITEM_GENITALS_FAIR_ASIAN, ITEM_GENITALS_LIGHT_CAU,
    ITEM_GENITALS_OLIVE_LATINA, ITEM_GENITALS_VICKI_TAN, MaleNudeProfile,
};

// =================================================================================================
// Verified the Xbox title Vice City Gym & Ocean Beach Coordinates (`common.rpf/7a4b597030b89851.xml`)
// =================================================================================================

/// Ajax Gym (North Vice Beach) — `LOCATION_AJAX_NAME` (`NB24_GYM_2_GFA_BESPOKE`).
pub const GYM_AJAX_POS: Vec3 = Vec3::new(1407.91, 1776.23, 7.40);
/// Venus Fitness (South Beach / Ocean Beach) — `LOCATION_VENUSFITNESS_NAME` (`SB21_GYM_1_GFA`).
pub const GYM_VENUS_POS: Vec3 = Vec3::new(1599.93, 365.84, 4.30);
/// Zenith Gym (Downtown South) — `LOCATION_ZENITH_NAME` (`DN32C_GYM_1_GFA`).
pub const GYM_ZENITH_POS: Vec3 = Vec3::new(-817.72, -566.52, 4.92);
/// Dynamix Fitness (Crosstown North) — `LOCATION_DYNAMIX_FITNESS_NAME` (`NM09_GYM_1_GFA`).
pub const GYM_DYNAMIX_POS: Vec3 = Vec3::new(-367.27, 1510.53, 5.42);
/// Ocean Beach Sixth & Harper Promenade — `LOCATION_OCEAN_BEACH_SIXTH_HARPER_NAME`.
pub const SPOT_OCEAN_BEACH_POS: Vec3 = Vec3::new(1564.53, 216.90, 3.10);
/// Rico Huxley Hotel (Day Release `bil_fun`) — `LOCATION_RICO_HUXLEY_HOTELS_NAME`.
pub const SPOT_RICO_HUXLEY_POS: Vec3 = Vec3::new(-569.27, -608.78, 3.10);
/// The Vault Nightclub (Downtown Vice City) — `LOCATION_THE_VAULT_NAME`.
pub const CLUB_THE_VAULT_POS: Vec3 = Vec3::new(-785.20, 489.36, 3.00);
/// Doigt d'Or / VYB Club (Vice Beach) — `LOCATION_DOIGT_DOR_NAME`.
pub const CLUB_DOIGT_DOR_POS: Vec3 = Vec3::new(1969.84, 1121.94, 7.20);

// =================================================================================================
// Verified Native TiledTextureId Hashes (`ttdb_ui.ttpf`, MurmurHash3_x64 seed=0)
// =================================================================================================

/// Custom 128×128 Pester Tinder-style coral/pink flame icon packed into unused `APP_ICON_CRYPTO`
/// slot (`0x59F8_0CD8_5776_D231`) in `ttdb_ui.ttpf`.
pub(crate) const TEX_APP_ICON_DATING: u64 = 0x59F8_0CD8_5776_D231;
/// Jason's contact avatar (`CONTACT_JASON`, 128×128) for Match screen rear avatar.
const TEX_CONTACT_JASON: u64 = 0x5D6B_EE33_AE68_1F21;
/// Lucia's contact avatar (`CONTACT_LUCIA`, 128×128, chunk 2559 in stock `ttdb_ui.ttpf`) for Match screen rear avatar.
const TEX_CONTACT_LUCIA: u64 = 0x36EE_9397_EF89_C669;

// 20 dedicated 512×1024 BC1_64K slots patched with our AI-generated Vice City Pester portraits
// (`GRID_SML_P_CARD_ANTH_S1_C01_BACK` .. `GRID_SML_P_CARD_BASEB_T1_C08_V01_BACK`).
const PHOTO_VALERIA: u64 = 0xD89C_EA28_CDE7_8996;
const PHOTO_IMANI: u64 = 0xE420_B45D_ECA6_6029;
const PHOTO_KIRA: u64 = 0x5808_51F8_DC99_DBC6;
const PHOTO_CHLOE: u64 = 0x7B4B_5D72_D4B7_AABB;
const PHOTO_BRIANNA: u64 = 0x6C67_3BEB_519B_2C94;
const PHOTO_CAMILA: u64 = 0x5529_89EC_0CD7_B4E1;
const PHOTO_BAILEY: u64 = 0x8EDB_D76D_D2D8_E9B1;
const PHOTO_ANDY: u64 = 0x344C_26D6_0C4D_D8C4;
const PHOTO_PRIYA: u64 = 0x6154_01C9_5FF4_1D95;
const PHOTO_MEI: u64 = 0xB069_D4A0_4439_FDCC;
const PHOTO_ELENA: u64 = 0xA948_5BBC_AA19_490C;
const PHOTO_NIA: u64 = 0xB34B_5315_DA67_8F4F;
const PHOTO_SOFIA: u64 = 0xCA24_6EE9_29D8_9486;
const PHOTO_GABRIELA: u64 = 0x1561_9556_266A_4D66;
const PHOTO_SKYLAR: u64 = 0x2E04_10DC_39D4_3C86;
const PHOTO_TASHA: u64 = 0x53DB_CCF2_E741_743B;
const PHOTO_ZOE: u64 = 0x39EF_4D2F_DFF9_80E8;
const PHOTO_MONIQUE: u64 = 0x18CA_296F_941C_DE1A;
const PHOTO_AANYA: u64 = 0x2BAA_4EE4_A7F5_D3AA;

// 30 additional dedicated 512×1024 BC1_64K slots patched with Day Release & Club AI Pester portraits
// (`GRID_SML_P_CARD_BASEB_T1_C09_BACK` .. `GRID_SML_P_CARD_FOOTB_T1_C04_BACK`).
const PHOTO_NICKY: u64 = 0xA5C5_7DDB_6B93_653A; // grid_sml_p_card_baseb_t1_c09_back
const PHOTO_TESSA: u64 = 0xFE23_0230_39B2_87AF; // grid_sml_p_card_baseb_t1_c10_back
const PHOTO_MARISOL: u64 = 0x864E_55B3_63A2_1B40; // grid_sml_p_card_baseb_t1_c11_back
const PHOTO_LOLA: u64 = 0x4B9F_1525_99F6_C578; // grid_sml_p_card_baseb_t1_c12_back
const PHOTO_SIENNA: u64 = 0x492C_D223_C8B9_14B4; // grid_sml_p_card_baseb_t2_c01_back
const PHOTO_AMARA: u64 = 0x183C_6E1B_9941_2E0E; // grid_sml_p_card_baseb_t2_c02_back
const PHOTO_HAILEY: u64 = 0x9C7B_08E8_1A42_4BC8; // grid_sml_p_card_baseb_t2_c03_back
const PHOTO_NAOMI: u64 = 0xDFDB_E0B3_4ED8_2619; // grid_sml_p_card_baseb_t2_c04_back
const PHOTO_YUKI: u64 = 0xA078_6BB7_95BE_096F; // grid_sml_p_card_baseb_t2_c05_back
const PHOTO_CARMEN: u64 = 0xCC95_4C68_C41C_4573; // grid_sml_p_card_baseb_t2_c06_back
const PHOTO_ISABELLA: u64 = 0x4492_873F_90DF_2AD7; // grid_sml_p_card_baseb_t2_c07_back
const PHOTO_HANNAH: u64 = 0x22EE_5F01_355D_6A04; // grid_sml_p_card_baseb_t2_c08_back
const PHOTO_HANA: u64 = 0x3AD0_CA8C_C3AD_8758; // grid_sml_p_card_baseb_t2_c09_back
const PHOTO_MINA: u64 = 0x0DC7_813B_3F12_36F5; // grid_sml_p_card_baseb_t2_c10_back
const PHOTO_ROXY: u64 = 0x9458_C059_98BA_23C1; // grid_sml_p_card_baseb_t2_c11_back
const PHOTO_BAE_LUXE: u64 = 0xE363_13D0_B55D_918E; // grid_sml_p_card_baseb_t2_c12_back
const PHOTO_CERISE: u64 = 0x5D8D_3658_6AED_D93F; // grid_sml_p_card_baseb_t3_c02_back
const PHOTO_GISELLE: u64 = 0xDC31_6F1A_0A3E_2764; // grid_sml_p_card_baseb_t3_c04_back
const PHOTO_SORA: u64 = 0x2171_8CEE_7B3D_A135; // grid_sml_p_card_baseb_t3_c05_back
const PHOTO_BIANCA: u64 = 0x15BF_35EE_B355_5009; // grid_sml_p_card_baseb_t3_c06_back
const PHOTO_AMBER: u64 = 0xCEC4_215B_E84D_A143; // grid_sml_p_card_baseb_t3_c07_back
const PHOTO_SIMONE: u64 = 0xD3A4_05A9_FEC7_11E7; // grid_sml_p_card_baseb_t3_c08_back
const PHOTO_RAVEN: u64 = 0xB235_3DC9_9CB7_8C43; // grid_sml_p_card_baseb_t3_c09_back
const PHOTO_JADE: u64 = 0xB39F_FA78_96C6_49F2; // grid_sml_p_card_baseb_t3_c10_back
const PHOTO_KENDRA: u64 = 0x5AB1_6AA8_654E_D423; // grid_sml_p_card_baseb_t3_c11_back
const PHOTO_NYLA: u64 = 0xAC61_F672_2B2E_4959; // grid_sml_p_card_baseb_t3_c12_back
const PHOTO_PALOMA: u64 = 0x400F_5BD8_7E4B_FD1F; // grid_sml_p_card_footb_t1_c01_back
const PHOTO_CELESTE: u64 = 0x5D22_FC3D_1621_2FF3; // grid_sml_p_card_footb_t1_c02_back
const PHOTO_CHANEL: u64 = 0x8CE8_ECB8_3589_EF2F; // grid_sml_p_card_footb_t1_c03_back
const PHOTO_AUDREY: u64 = 0x9E1C_A69D_BE12_7EC8; // grid_sml_p_card_footb_t1_c04_back

// Verified `BODYNIPPLES` / `AREOLAS` / `STAGE_SKIN` item hashes from `packs.rpf`:
const NIP_LIGHT_CAU: u32 = 0x768F_20FB;
const NIP_VICKI: u32 = 0xC4F3_ABEA;
const NIP_DEEP_BROWN: u32 = 0x42D6_759A;
const NIP_OLIVE_LATINA: u32 = 0xC132_81A0;
const NIP_FAIR_ASIAN: u32 = 0x1E03_60B1;

const AREO_LIGHT: u32 = 0x5B0D_65BE;
const AREO_TAN: u32 = 0xB6EB_5CA8;
const AREO_DEEP_A: u32 = 0xB3AC_D627;
const AREO_DEEP_B: u32 = 0xB333_9615;
const AREO_WARM: u32 = 0x7998_A2D4;

// =================================================================================================
// Curated 50-Woman Vice City Gym, Beach, Day Release & Club Pester Roster (Zero Duplicates)
// =================================================================================================

pub const PROFILE_COUNT: usize = 50;

#[derive(Clone, Copy)]
pub struct PesterProfile {
    pub display_name: &'static str,
    pub display_name_cstr: &'static CStr,
    pub card_name_cstr: &'static CStr,
    pub occupation_cstr: &'static CStr,
    pub bio_cstr: &'static CStr,
    pub matched_cstr: &'static CStr,
    pub model_key: u64,
    pub outfit_id: Option<u32>,
    pub portrait_tex_id: u64,
    pub pickup_pos: Vec3,
    pub pickup_area_name: &'static str,
    pub nude_profile: FemaleNudeProfile,
    pub chat_opening_cstr: &'static CStr,
    pub chat_resp_cstr: &'static CStr,
    pub chat_reply_crib_cstr: &'static CStr,
    pub chat_reply_spot_cstr: &'static CStr,
}

impl PesterProfile {
    /// Row in the label tables. Saved strangers have rows of their own, by photo slot, so a name on
    /// screen never changes when the app list does.
    fn label_row(&self, idx: usize) -> u32 {
        crate::strangers::slot_of_tex(self.portrait_tex_id).map_or(idx as u32, |s| STRANGER_LABEL_ROW + s as u32)
    }

    pub fn name_label_hash(&self, idx: usize) -> u32 {
        TXT_PESTER_NAME_BASE + self.label_row(idx)
    }

    pub fn to_companion_spec(&self, idx: usize) -> CompanionSpec {
        CompanionSpec {
            display_name: self.display_name,
            model_key: self.model_key,
            outfit_id: self.outfit_id,
            prompt_name_hash: self.name_label_hash(idx),
            pickup_pos: self.pickup_pos,
            pickup_area_name: self.pickup_area_name,
            portrait_tex_id: self.portrait_tex_id,
            requires_pipework: false,
            is_mandy_bootycall: false,
            rate_usd: 0, // Free Pester dating match!
            nude_profile: self.nude_profile,
            male_nude_profile: None,
            is_paying_client: false,
            client_request_kind: None,
        }
    }
}

pub const PESTER_PROFILES: [PesterProfile; PROFILE_COUNT] = [
    // [0] Valeria — Latina, Ajax Gym (blue sports bra + turquoise leggings + visor)
    PesterProfile {
        display_name: "Valeria",
        display_name_cstr: c"Valeria",
        card_name_cstr: c"Valeria, 24",
        occupation_cstr: c"健身教练  |  阿贾克斯健身房（罪恶海滩）",
        bio_cstr: c"练腿日绝不偷懒。想找个罪恶都市的猛男，白天护我深蹲，入夜陪我做有氧。",
        matched_cstr: c"你和 Valeria 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x34AC_974D_6DDD_663E,
        outfit_id: Some(0x4727_7F21),
        portrait_tex_id: PHOTO_VALERIA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩的阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 看到咱俩在 Pester 配对成功啦！刚在阿贾克斯健身房练完腿——你来接我，还是我直接去你家？",
        chat_resp_cstr: c"约 Valeria 见面！",
        chat_reply_crib_cstr: c"懂了帅哥 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"没问题 ;) 我就在罪恶海滩阿贾克斯健身房门口——快来接我！",
    },
    // [1] Imani — Black, Venus Fitness (grey halter sports bra + glossy black leggings + glasses)
    PesterProfile {
        display_name: "Imani",
        display_name_cstr: c"Imani",
        card_name_cstr: c"Imani, 25",
        occupation_cstr: c"普拉提与蜜桃臀教练  |  维纳斯健身中心",
        bio_cstr: c"眼镜不摘，烦恼走开。如果你车技够猛，又懂得宠爱辣妹，那就右滑吧。",
        matched_cstr: c"你和 Imani 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xD02D_DECB_51E0_265D,
        outfit_id: Some(0x3E27_7AEC),
        portrait_tex_id: PHOTO_IMANI,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩的维纳斯健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Imani！刚在维纳斯健身中心收工——今晚要不要约一下？",
        chat_resp_cstr: c"约 Imani 见面！",
        chat_reply_crib_cstr: c"噢，不多说了，马上到你家楼下 ;)",
        chat_reply_spot_cstr: c"来海洋海滩维纳斯健身中心门口接我——我都准备好啦！",
    },
    // [2] Kira — Asian, Zenith Gym (pink/purple tie-dye set + glasses)
    PesterProfile {
        display_name: "Kira",
        display_name_cstr: c"Kira",
        card_name_cstr: c"Kira, 23",
        occupation_cstr: c"私人教练  |  顶点健身房",
        bio_cstr: c"扎染运动服、冰抹茶，不爱客套废话。省去尴尬的喝咖啡环节，直接进入正题吧。",
        matched_cstr: c"你和 Kira 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0x8EAA_AB96),
        portrait_tex_id: PHOTO_KIRA,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "罪恶都市市中心的顶点健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨小可爱 ;) 我是 Pester 上的 Kira！刚从顶点健身房下班——现在有空吗？",
        chat_resp_cstr: c"约 Kira 见面！",
        chat_reply_crib_cstr: c"耶！这就直接去你家找你 ;)",
        chat_reply_spot_cstr: c"车开到市中心顶点健身房门口——我直接上车！",
    },
    // [3] Chloe — Caucasian, Ocean Beach (hot-pink cross-strap bikini)
    PesterProfile {
        display_name: "Chloe",
        display_name_cstr: c"Chloe",
        card_name_cstr: c"Chloe, 22",
        occupation_cstr: c"泳装模特  |  海洋海滩",
        bio_cstr: c"阳光、海水，还有在罪恶都市做出的疯狂决定。如果你家空调够凉、手劲够大，就右滑吧。",
        matched_cstr: c"你和 Chloe 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xAC4B_AF73_C30F_4990,
        outfit_id: Some(0x2656_DF1A),
        portrait_tex_id: PHOTO_CHLOE,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩木栈道",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Chloe！还穿着比基尼在海洋海滩呢——想一起玩吗？",
        chat_resp_cstr: c"约 Chloe 见面！",
        chat_reply_crib_cstr: c"嗯哼，求之不得！这就赶去你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩第六街与哈珀大道接我——待会儿见！",
    },
    // [4] Brianna — Black, Ocean Beach (cream bikini + gold body chain)
    PesterProfile {
        display_name: "Brianna",
        display_name_cstr: c"Brianna",
        card_name_cstr: c"Brianna, 25",
        occupation_cstr: c"泳池派对推广  |  罪恶海滩",
        bio_cstr: c"金色身体链配日落氛围。该丰满的地方一点不含糊，绝不找网上干聊的笔友。",
        matched_cstr: c"你和 Brianna 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x21B7_0666_A251_1C22,
        outfit_id: Some(0x327B_71AD),
        portrait_tex_id: PHOTO_BRIANNA,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "罪恶海滩的海洋海滩",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"帅哥近来可好 ;) 我是 Pester 上的 Brianna。刚离开泳池派对——要不要见个面？",
        chat_resp_cstr: c"约 Brianna 见面！",
        chat_reply_crib_cstr: c"宝贝，我现在就去你家，门别锁哦 ;)",
        chat_reply_spot_cstr: c"来海洋海滩第六街与哈珀大道见我——我就在正门口！",
    },
    // [5] Camila — Latina, Ocean Beach (ivory cutout bikini + floral thigh tattoo)
    PesterProfile {
        display_name: "Camila",
        display_name_cstr: c"Camila",
        card_name_cstr: c"Camila, 26",
        occupation_cstr: c"游艇女招待  |  罪恶码头",
        bio_cstr: c"提前下船，专找刺激。前凸后翘、满身纹身、说话直爽——扛得住就来私信我。",
        matched_cstr: c"你和 Camila 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x21B7_0666_A251_1C22,
        outfit_id: Some(0xCA18_20E8),
        portrait_tex_id: PHOTO_CAMILA,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨大帅哥 ;) 我是 Pester 上的 Camila！准备好今晚让我玩得尽兴了吗？",
        chat_resp_cstr: c"约 Camila 见面！",
        chat_reply_crib_cstr: c"好的宝贝 ;) 我这就直奔你家！",
        chat_reply_spot_cstr: c"来海洋海滩接我——等你哦！",
    },
    // [6] Bailey — Caucasian, Venus Fitness (`cs_bailey`, white halter + teal marble leggings)
    PesterProfile {
        display_name: "Bailey",
        display_name_cstr: c"Bailey",
        card_name_cstr: c"Bailey, 24",
        occupation_cstr: c"瑜伽与健康教练  |  维纳斯健身中心",
        bio_cstr: c"满满正能量，身体超柔软，心里有点坏念头。练完随时乐意去你家放松一下。",
        matched_cstr: c"你和 Bailey 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x34E7_08A2_3009_DDB6,
        outfit_id: Some(0x3D54_1106),
        portrait_tex_id: PHOTO_BAILEY,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩的维纳斯健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨！我是 Pester 上的 Bailey ;) 刚在维纳斯健身中心上完瑜伽课——想出来玩吗？",
        chat_resp_cstr: c"约 Bailey 见面！",
        chat_reply_crib_cstr: c"太棒了，我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"来维纳斯健身中心门口接我——我正在门外拉伸呢！",
    },
    // [7] Fork: left empty on purpose. The game marks this model as a child's, so `adult.rs` refuses it and
    // the deck passes the row over. Only the refused key and a texture slot of the game stay, to keep the
    // other rows in their places.
    PesterProfile {
        display_name: "",
        display_name_cstr: c"",
        card_name_cstr: c"",
        occupation_cstr: c"",
        bio_cstr: c"",
        matched_cstr: c"",
        model_key: 0xC109_B0FC_FA93_4AE2,
        outfit_id: Some(0),
        portrait_tex_id: 0x7C89_B210_A118_526F, // the game's own card back
        pickup_pos: Vec3::ZERO,
        pickup_area_name: "",
        nude_profile: FemaleNudeProfile {
            nipples: 0,
            areolas: 0,
            stage_skin: 0,
            genitals: 0,
            genitals_variant: 0,
            pubic_hair: 0,
            is_mandy: false,
        },
        chat_opening_cstr: c"",
        chat_resp_cstr: c"",
        chat_reply_crib_cstr: c"",
        chat_reply_spot_cstr: c"",
    },
    // [8] Andy — Asian, Dynamix Fitness (`cs_andy`, tattooed bob + white halter + sage leggings)
    PesterProfile {
        display_name: "Andy",
        display_name_cstr: c"Andy",
        card_name_cstr: c"Andy, 23",
        occupation_cstr: c"综合体能训练  |  动力健身中心",
        bio_cstr: c"纹身、大重量硬拉，还有穿梭罪恶都市的深夜兜风。来试试你举铁举不举得过我。",
        matched_cstr: c"你和 Andy 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF2E1_4BD4_FCEB_B54F,
        outfit_id: Some(0x052B_863A),
        portrait_tex_id: PHOTO_ANDY,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区的动力健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"哟 ;) 我是 Pester 上的 Andy！刚在动力健身中心练完——要不要一起放松下？",
        chat_resp_cstr: c"约 Andy 见面！",
        chat_reply_crib_cstr: c"酷，这就直接去你家！",
        chat_reply_spot_cstr: c"我在跨城区动力健身中心门口——开过来吧！",
    },
    // [9] Priya — South Asian, Dynamix Fitness (thick curves + plunging black halter + leopard leggings)
    PesterProfile {
        display_name: "Priya",
        display_name_cstr: c"Priya",
        card_name_cstr: c"Priya, 27",
        occupation_cstr: c"有氧舞蹈教练  |  动力健身中心",
        bio_cstr: c"豹纹穿搭、丰腴曲线，自带罪恶都市夜生活气场。想找个懂得欣赏丰满身材的真男人。",
        matched_cstr: c"你和 Priya 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x2916_A0D4_8994_052D,
        outfit_id: Some(0x5B3B_9255),
        portrait_tex_id: PHOTO_PRIYA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区的动力健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Priya！准备好在罪恶都市过个狂野之夜了吗？",
        chat_resp_cstr: c"约 Priya 见面！",
        chat_reply_crib_cstr: c"嗯哼，宝贝，我现在就去你家 ;)",
        chat_reply_spot_cstr: c"来跨城区动力健身中心门口接我吧！",
    },
    // [10] Mei — Asian, Zenith Gym (burgundy visor + AirPods + grey bra + black leggings)
    PesterProfile {
        display_name: "Mei",
        display_name_cstr: c"Mei",
        card_name_cstr: c"Mei, 24",
        occupation_cstr: c"力量教练  |  顶点健身房",
        bio_cstr: c"在健身房里安安静静，关上门可绝不矜持。不浪费时间的话就右滑吧。",
        matched_cstr: c"你和 Mei 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x5398_651F_C7A6_673A,
        outfit_id: Some(0xAEBB_37D0),
        portrait_tex_id: PHOTO_MEI,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "罪恶都市市中心的顶点健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Mei！刚在顶点健身房练完——要不要见一面？",
        chat_resp_cstr: c"约 Mei 见面！",
        chat_reply_crib_cstr: c"这就直接去你家 ;)",
        chat_reply_spot_cstr: c"来市中心顶点健身房门口接我！",
    },
    // [11] Elena — Latina, Ajax Gym (turquoise matching gym set + gold chain + neon nails)
    PesterProfile {
        display_name: "Elena",
        display_name_cstr: c"Elena",
        card_name_cstr: c"Elena, 24",
        occupation_cstr: c"高强度间歇训练师  |  阿贾克斯健身房（罪恶海滩）",
        bio_cstr: c"土生土长的罪恶海滩女孩。成套运动装、大金耳环，体力好到能把你榨干两次。",
        matched_cstr: c"你和 Elena 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x9958_2C97_4D63_C7FF,
        outfit_id: Some(0x6A27_3432),
        portrait_tex_id: PHOTO_ELENA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩的阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨宝贝 ;) 我是 Pester 上的 Elena！刚在阿贾克斯健身房收工——要不要约？",
        chat_resp_cstr: c"约 Elena 见面！",
        chat_reply_crib_cstr: c"爽快！我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"开到罪恶海滩阿贾克斯健身房门口——我就在外头！",
    },
    // [12] Nia — Black, Venus Fitness (long braids + baby-blue matching gym set)
    PesterProfile {
        display_name: "Nia",
        display_name_cstr: c"Nia",
        card_name_cstr: c"Nia, 23",
        occupation_cstr: c"运动模特  |  维纳斯健身中心",
        bio_cstr: c"蜜桃大腿最致命。刚从维纳斯健身中心出来，想找个懂得怎么好好放松的男生。",
        matched_cstr: c"你和 Nia 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0xDF92_C984),
        portrait_tex_id: PHOTO_NIA,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩的维纳斯健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Nia！还穿着运动服在维纳斯健身中心呢——要一起玩吗？",
        chat_resp_cstr: c"约 Nia 见面！",
        chat_reply_crib_cstr: c"噢，成交 ;) 这就去你家！",
        chat_reply_spot_cstr: c"来海洋海滩维纳斯健身中心门口接我！",
    },
    // [13] Sofia — Latina, Ajax Gym (white cap + glasses + white sports bra + burgundy leggings)
    PesterProfile {
        display_name: "Sofia",
        display_name_cstr: c"Sofia",
        card_name_cstr: c"Sofia, 25",
        occupation_cstr: c"练腿常客  |  阿贾克斯健身房（罪恶海滩）",
        bio_cstr: c"练完汗光满满，从不搞狗血戏码。家里有冰饮和舒服大床就来私信我。",
        matched_cstr: c"你和 Sofia 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0x776B_7E8C),
        portrait_tex_id: PHOTO_SOFIA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩的阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Sofia！刚在阿贾克斯健身房练完——有空吗？",
        chat_resp_cstr: c"约 Sofia 见面！",
        chat_reply_crib_cstr: c"宝贝，我现在就直接过去你家 ;)",
        chat_reply_spot_cstr: c"来罪恶海滩阿贾克斯健身房门口见我——随时都能走！",
    },
    // [14] Gabriela — Latina, Venus Fitness (curly brunette + hot-pink cross-strap matching set)
    PesterProfile {
        display_name: "Gabriela",
        display_name_cstr: c"Gabriela",
        card_name_cstr: c"Gabriela, 24",
        occupation_cstr: c"尊巴与塑形教练  |  维纳斯健身中心",
        bio_cstr: c"火辣丰满，最爱荧光粉穿搭。回你家来第二场运动怎么样？",
        matched_cstr: c"你和 Gabriela 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x4693_EC1A_4F1D_EA29,
        outfit_id: Some(0x01DC_9805),
        portrait_tex_id: PHOTO_GABRIELA,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩的维纳斯健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Gabriela！准备好来一场私人有氧课了吗？",
        chat_resp_cstr: c"约 Gabriela 见面！",
        chat_reply_crib_cstr: c"太好了！！一分钟就到你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩维纳斯健身中心门口接我！",
    },
    // [15] Skylar — Caucasian, Ocean Beach (pastel pink hair + boho yoga leggings)
    PesterProfile {
        display_name: "Skylar",
        display_name_cstr: c"Skylar",
        card_name_cstr: c"Skylar, 23",
        occupation_cstr: c"海滩瑜伽教练  |  海洋海滩",
        bio_cstr: c"粉色长发、习习海风，还有超乎想象的柔韧度。今晚想找个随性爱玩的人。",
        matched_cstr: c"你和 Skylar 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x2018_23EA_D37C_AABA,
        outfit_id: Some(0x5D79_8C88),
        portrait_tex_id: PHOTO_SKYLAR,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩木栈道",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Skylar！刚结束海滩瑜伽——想一起玩吗？",
        chat_resp_cstr: c"约 Skylar 见面！",
        chat_reply_crib_cstr: c"噢耶！我现在就去你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩第六街与哈珀大道接我！",
    },
    // [16] Tasha — Black, Dynamix Fitness (honey curls + coral frames + hot-pink gym set)
    PesterProfile {
        display_name: "Tasha",
        display_name_cstr: c"Tasha",
        card_name_cstr: c"Tasha, 24",
        occupation_cstr: c"特训营教练  |  动力健身中心",
        bio_cstr: c"卷发皇冠、珍珠项圈，身材曲线绝杀。跟得上真正的罪恶都市辣妹就右滑。",
        matched_cstr: c"你和 Tasha 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x2018_23EA_D37C_AABA,
        outfit_id: Some(0x4A27_24E1),
        portrait_tex_id: PHOTO_TASHA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区的动力健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Tasha！在动力健身中心带完课了——要不要约一下？",
        chat_resp_cstr: c"约 Tasha 见面！",
        chat_reply_crib_cstr: c"不多说了宝贝，这就赶去你家 ;)",
        chat_reply_spot_cstr: c"开到跨城区动力健身中心门口——我就在外面等你！",
    },
    // [17] Zoe — Black, Ajax Gym (red curls + septum ring + black sports bra + streetwear cargos)
    PesterProfile {
        display_name: "Zoe",
        display_name_cstr: c"Zoe",
        card_name_cstr: c"Zoe, 23",
        occupation_cstr: c"潮牌与健身达人  |  阿贾克斯健身房",
        bio_cstr: c"红色卷发、大金耳环，绝不循规蹈矩。在罪恶都市兜风，还是直接回你家，我都奉陪。",
        matched_cstr: c"你和 Zoe 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x3E2B_31C1_5C7B_D04D,
        outfit_id: Some(0x8003_9B09),
        portrait_tex_id: PHOTO_ZOE,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩的阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"哟帅哥 ;) 我是 Pester 上的 Zoe。正在阿贾克斯健身房门口闲逛——打算怎么安排？",
        chat_resp_cstr: c"约 Zoe 见面！",
        chat_reply_crib_cstr: c"搞定 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"来罪恶海滩阿贾克斯健身房门口接我——出发吧！",
    },
    // [18] Monique — Black, Dynamix Fitness (thick curvy + purple cropped tank + black leggings)
    PesterProfile {
        display_name: "Monique",
        display_name_cstr: c"Monique",
        card_name_cstr: c"Monique, 26",
        occupation_cstr: c"力量举选手  |  动力健身中心",
        bio_cstr: c"大重量深蹲、丰满翘臀，还有甜美笑容。想找个懂得欣赏曲线、爱玩夜生活的实在人。",
        matched_cstr: c"你和 Monique 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x5813_0CFE_9073_CD8A,
        outfit_id: Some(0x79B9_6817),
        portrait_tex_id: PHOTO_MONIQUE,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区的动力健身中心",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨宝贝 ;) 我是 Pester 上的 Monique！刚在动力健身中心举完铁——要一起玩吗？",
        chat_resp_cstr: c"约 Monique 见面！",
        chat_reply_crib_cstr: c"嗯哼，我现在就去你家 ;)",
        chat_reply_spot_cstr: c"来跨城区动力健身中心门口接我！",
    },
    // [19] Aanya — South Asian, Zenith Gym (long dark hair + electric royal-blue matching set)
    PesterProfile {
        display_name: "Aanya",
        display_name_cstr: c"Aanya",
        card_name_cstr: c"Aanya, 24",
        occupation_cstr: c"理疗与普拉提师  |  顶点健身房",
        bio_cstr: c"我手艺很棒，下班后的陪伴更让人难忘。想释放一下压力的话，就右滑吧。",
        matched_cstr: c"你和 Aanya 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x5398_651F_C7A6_673A,
        outfit_id: Some(0xD214_FE83),
        portrait_tex_id: PHOTO_AANYA,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "罪恶都市市中心的顶点健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Aanya！刚在顶点健身房收工——要不要见个面？",
        chat_resp_cstr: c"约 Aanya 见面！",
        chat_reply_crib_cstr: c"这就直接去你家找你 ;)",
        chat_reply_spot_cstr: c"来市中心顶点健身房门口接我——一会儿见！",
    },
    // [20] Nicky — Asian, Rico Huxley Hotel (`cs_nicole`, pants cargo, tanktop casual)
    PesterProfile {
        display_name: "Nicky",
        display_name_cstr: c"Nicky",
        card_name_cstr: c"Nicky, 25",
        occupation_cstr: c"VIP 协调员  |  里科·赫胥黎酒店",
        bio_cstr: c"整天在里科·赫胥黎酒店管着贵宾名单，想找个值得我翘班偷溜出去的罪恶都市帅哥。",
        matched_cstr: c"你和 Nicky 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x2D01_873C_887F_0976,
        outfit_id: Some(0x91FC_CFA0),
        portrait_tex_id: PHOTO_NICKY,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Nicky！刚结束里科·赫胥黎酒店的贵宾班次——想带我离开这儿吗？",
        chat_resp_cstr: c"约 Nicky 见面！",
        chat_reply_crib_cstr: c"懂了 ;) 我这就从后门溜出来，直奔你家！",
        chat_reply_spot_cstr: c"车开到里科·赫胥黎酒店门口——我直接上车！",
    },
    // [21] Tessa — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies gstring)
    PesterProfile {
        display_name: "Tessa",
        display_name_cstr: c"Tessa",
        card_name_cstr: c"Tessa, 26",
        occupation_cstr: c"VIP 女招待  |  里科·赫胥黎顶层套房",
        bio_cstr: c"过膝长靴、香槟小酌，对无聊的客套毫无兴趣。跟得上节奏就右滑。",
        matched_cstr: c"你和 Tessa 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0x2DF7_A80A),
        portrait_tex_id: PHOTO_TESSA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Tessa！刚结束里科·赫胥黎顶层套房的派对——你还没睡吧？",
        chat_resp_cstr: c"约 Tessa 见面！",
        chat_reply_crib_cstr: c"嗯哼，正合我意 ;) 这就直接去你家！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店正门口见我——高跟鞋我都穿好啦！",
    },
    // [22] Marisol — Latina, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Marisol",
        display_name_cstr: c"Marisol",
        card_name_cstr: c"Marisol, 24",
        occupation_cstr: c"泳池模特  |  里科·赫胥黎酒店",
        bio_cstr: c"戴上遮阳帽，放飞所有束缚。今晚想找个强壮的罪恶都市本地郎，带我逃离这座凉亭。",
        matched_cstr: c"你和 Marisol 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0xEF76_E397),
        portrait_tex_id: PHOTO_MARISOL,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨大帅哥 ;) 我是 Pester 上的 Marisol！还在里科·赫胥黎泳池边躺着呢——要来接我吗？",
        chat_resp_cstr: c"约 Marisol 见面！",
        chat_reply_crib_cstr: c"好的宝贝 ;) 拎上包这就去你家！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我——我就在代客泊车处！",
    },
    // [23] Lola — Latina, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Lola",
        display_name_cstr: c"Lola",
        card_name_cstr: c"Lola, 23",
        occupation_cstr: c"泳池酒吧调酒师  |  里科·赫胥黎酒店",
        bio_cstr: c"黄色比基尼、俏皮眼镜，还有罪恶都市的烈性朗姆潘趣酒。想享受 VIP 待遇就来私信我。",
        matched_cstr: c"你和 Lola 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0x2C67_EBB2),
        portrait_tex_id: PHOTO_LOLA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Lola！刚从里科·赫胥黎泳池酒吧下班——今晚有空吗？",
        chat_resp_cstr: c"约 Lola 见面！",
        chat_reply_crib_cstr: c"成交 ;) 我这就直接过去你家——门别锁哦！",
        chat_reply_spot_cstr: c"开到里科·赫胥黎酒店门口——我在外面等你！",
    },
    // [24] Sienna — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies swimming, dress mini)
    PesterProfile {
        display_name: "Sienna",
        display_name_cstr: c"Sienna",
        card_name_cstr: c"Sienna, 25",
        occupation_cstr: c"天台派对推广  |  里科·赫胥黎酒店",
        bio_cstr: c"金色大波浪、透视连衣裙，还有罪恶都市的深夜兜风。省了晚餐预约，直接来接我吧。",
        matched_cstr: c"你和 Sienna 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xEF8E_1690),
        portrait_tex_id: PHOTO_SIENNA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"嗨坏家伙 ;) 我是 Pester 上的 Sienna！刚忙完里科·赫胥黎的天台派对——想一起玩吗？",
        chat_resp_cstr: c"约 Sienna 见面！",
        chat_reply_crib_cstr: c"噢，不多说了 ;) 这就直接去你家！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我——一会儿见！",
    },
    // [25] Amara — Black, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Amara",
        display_name_cstr: c"Amara",
        card_name_cstr: c"Amara, 24",
        occupation_cstr: c"日场派对 DJ  |  里科·赫胥黎泳池",
        bio_cstr: c"整个下午都在无边泳池边打浩室电音。演出结束，想找个帅气的家伙让我分分心。",
        matched_cstr: c"你和 Amara 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0xDEDF_59D1),
        portrait_tex_id: PHOTO_AMARA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Amara！刚在里科·赫胥黎泳池放完歌——你有空吗？",
        chat_resp_cstr: c"约 Amara 见面！",
        chat_reply_crib_cstr: c"懂了宝贝 ;) 我这就往你家赶！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我——我都准备好了！",
    },
    // [26] Hailey — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies gstring, bra bikini)
    PesterProfile {
        display_name: "Hailey",
        display_name_cstr: c"Hailey",
        card_name_cstr: c"Hailey, 22",
        occupation_cstr: c"游艇船员  |  里科·赫胥黎码头",
        bio_cstr: c"荧光泳装、海风微卷的长发，说话从不藏着掖着。懂得怎么让金发辣妹疯玩一夜就右滑。",
        matched_cstr: c"你和 Hailey 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0x2063_70EE),
        portrait_tex_id: PHOTO_HAILEY,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Hailey！刚在里科·赫胥黎附近下了游艇——要不要约一下？",
        chat_resp_cstr: c"约 Hailey 见面！",
        chat_reply_crib_cstr: c"太棒了 ;) 我这就直奔你家！",
        chat_reply_spot_cstr: c"车停在里科·赫胥黎酒店外头——我就在正门口！",
    },
    // [27] Naomi — Black, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies swimming)
    PesterProfile {
        display_name: "Naomi",
        display_name_cstr: c"Naomi",
        card_name_cstr: c"Naomi, 26",
        occupation_cstr: c"VIP 瓶酒女招待  |  里科·赫胥黎酒店",
        bio_cstr: c"金色首饰、阳光亲吻过的深邃肌肤，配上一袭白色比基尼。想找个自信、不磨叽的男人。",
        matched_cstr: c"你和 Naomi 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xF858_25E4),
        portrait_tex_id: PHOTO_NAOMI,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"帅哥怎么样 ;) 我是 Pester 上的 Naomi。刚离开里科·赫胥黎的池畔凉亭——想出来玩吗？",
        chat_resp_cstr: c"约 Naomi 见面！",
        chat_reply_crib_cstr: c"宝贝，我现在就去你家 ;) 记得把空调打开！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口见我——别迟到哦！",
    },
    // [28] Yuki — Asian, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Yuki",
        display_name_cstr: c"Yuki",
        card_name_cstr: c"Yuki, 23",
        occupation_cstr: c"泳装造型师  |  里科·赫胥黎酒店",
        bio_cstr: c"忙了一上午泳池大片造型，现在无聊透顶。快来把我从游客堆里救走，直接带回家吧。",
        matched_cstr: c"你和 Yuki 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0x7571_8503),
        portrait_tex_id: PHOTO_YUKI,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨小可爱 ;) 我是 Pester 上的 Yuki！刚在里科·赫胥黎泳池拍完片——现在有空吗？",
        chat_resp_cstr: c"约 Yuki 见面！",
        chat_reply_crib_cstr: c"耶！这就直接去你家 ;)",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我——等着你呢！",
    },
    // [29] Carmen — Latina, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Carmen",
        display_name_cstr: c"Carmen",
        card_name_cstr: c"Carmen, 25",
        occupation_cstr: c"泳池女招待  |  里科·赫胥黎酒店",
        bio_cstr: c"晒痕、白色蕾丝泳衣，还有罪恶都市的滚烫热浪。手劲够大、车速够快的话就右滑吧。",
        matched_cstr: c"你和 Carmen 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xE15D_6B24),
        portrait_tex_id: PHOTO_CARMEN,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Carmen！刚离开里科·赫胥黎的泳池甲板——要不要见一面？",
        chat_resp_cstr: c"约 Carmen 见面！",
        chat_reply_crib_cstr: c"好的 ;) 帅哥，我这就直接去你家！",
        chat_reply_spot_cstr: c"开到里科·赫胥黎酒店门口——我会认出你的车！",
    },
    // [30] Isabella — Latina, Rico Huxley Hotel (`ped_0x7e5c4925`, undies swimming, bra bikini)
    PesterProfile {
        display_name: "Isabella",
        display_name_cstr: c"Isabella",
        card_name_cstr: c"Isabella, 26",
        occupation_cstr: c"包船女招待  |  里科·赫胥黎酒店",
        bio_cstr: c"在船上戴着遮阳帽，下了船就是个小妖精。甩开码头的人群，回你家去吧。",
        matched_cstr: c"你和 Isabella 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xE81F_045C_EE87_19B0,
        outfit_id: Some(0x1CFC_0749),
        portrait_tex_id: PHOTO_ISABELLA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Isabella！刚在里科·赫胥黎附近靠岸——需要人陪吗？",
        chat_resp_cstr: c"约 Isabella 见面！",
        chat_reply_crib_cstr: c"嗯哼，当然 ;) 我这就直接过去你家！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我——我都准备好了！",
    },
    // [31] Hannah — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, swimsuit plunge)
    PesterProfile {
        display_name: "Hannah",
        display_name_cstr: c"Hannah",
        card_name_cstr: c"Hannah, 24",
        occupation_cstr: c"奢华礼宾专员  |  里科·赫胥黎酒店",
        bio_cstr: c"戴上眼镜斯文干练，摘下眼镜风情万种。想找个熟知罪恶都市每间套房的女孩就右滑。",
        matched_cstr: c"你和 Hannah 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xBBF9_3053),
        portrait_tex_id: PHOTO_HANNAH,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Hannah！刚在里科·赫胥黎酒店下班——想一起偷溜出去吗？",
        chat_resp_cstr: c"约 Hannah 见面！",
        chat_reply_crib_cstr: c"太好了，我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口见我——一会儿见！",
    },
    // [32] Hana — Asian, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Hana",
        display_name_cstr: c"Hana",
        card_name_cstr: c"Hana, 22",
        occupation_cstr: c"网红博主  |  里科·赫胥黎天台",
        bio_cstr: c"荧光粉比基尼、零滤镜直拍，绝不找网上干聊的笔友。告诉我什么时候过去就行。",
        matched_cstr: c"你和 Hana 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xB77B_22D7),
        portrait_tex_id: PHOTO_HANA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Hana！还在里科·赫胥黎天台泳池发呆呢——要不要约一下？",
        chat_resp_cstr: c"约 Hana 见面！",
        chat_reply_crib_cstr: c"小可爱，我这就赶去你家 ;)",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店正门口接我吧！",
    },
    // [33] Mina — Asian, Rico Huxley Hotel (`ped_0xbc84385f`, skirt tube, undies swimming, tanktop cropped)
    PesterProfile {
        display_name: "Mina",
        display_name_cstr: c"Mina",
        card_name_cstr: c"Mina, 24",
        occupation_cstr: c"活动制作人  |  里科·赫胥黎酒店",
        bio_cstr: c"办了一整周私人 VIP 派对——现在只想来一场两个人的私密续摊。先发消息给我吧。",
        matched_cstr: c"你和 Mina 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xAD1E_0CA1),
        portrait_tex_id: PHOTO_MINA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Mina！刚在里科·赫胥黎酒店办完活动——你有空吗？",
        chat_resp_cstr: c"约 Mina 见面！",
        chat_reply_crib_cstr: c"完美 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"开到里科·赫胥黎酒店门口——我直接上车！",
    },
    // [34] Roxy — Black, The Jack of Hearts (`cs_nastydimez_roxyrashad`, pants cargo, undies gstring, bra bikini, basetops tights)
    PesterProfile {
        display_name: "Roxy",
        display_name_cstr: c"Roxy",
        card_name_cstr: c"Roxy, 25",
        occupation_cstr: c"Real Dimez 组合  |  红心杰克 VIP",
        bio_cstr: c"震耳低音、火辣身材，跨城区的 VIP 卡座常客。接得住真正的罪恶都市气场就右滑。",
        matched_cstr: c"你和 Roxy 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x607D_06DA_3E30_8A2C,
        outfit_id: Some(0x0646_CDD4),
        portrait_tex_id: PHOTO_ROXY,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"哟帅哥 ;) 我是 Pester 上的 Roxy！正在红心杰克 VIP 区放松呢——想带我溜出去吗？",
        chat_resp_cstr: c"约 Roxy 见面！",
        chat_reply_crib_cstr: c"懂了 ;) 宝贝，我这就直接去你家！",
        chat_reply_spot_cstr: c"开到跨城区红心杰克门口——我这就走出来！",
    },
    // [35] Bae-Luxe — Black, NINE1NINE Nightclub (`cs_nastydimez_baelux`, undies gstring, basebottoms tights, dress mini)
    PesterProfile {
        display_name: "Bae-Luxe",
        display_name_cstr: c"Bae-Luxe",
        card_name_cstr: c"Bae-Luxe, 24",
        occupation_cstr: c"Real Dimez 组合  |  NINE1NINE 夜店 VIP",
        bio_cstr: c"金属质感短裙、过膝长靴，全场焦点都在我身上。想找个真男人，散场后好好宠我。",
        matched_cstr: c"你和 Bae-Luxe 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x83B2_F7D6_6155_D398,
        outfit_id: Some(0x184A_4384),
        portrait_tex_id: PHOTO_BAE_LUXE,
        pickup_pos: crate::fappages::CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE 夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Bae-Luxe！在 NINE1NINE 差不多玩完了——要不要约一下？",
        chat_resp_cstr: c"约 Bae-Luxe 见面！",
        chat_reply_crib_cstr: c"噢成交 ;) 这就赶去你家！",
        chat_reply_spot_cstr: c"来 NINE1NINE 门口接我——我就在丝绒隔离带旁边！",
    },
    // [36] Cerise — Black, The Vault Nightclub (`cs_cerise`, undies gstring, dress mini)
    PesterProfile {
        display_name: "Cerise",
        display_name_cstr: c"Cerise",
        card_name_cstr: c"Cerise, 26",
        occupation_cstr: c"VIP 接待  |  金库夜店",
        bio_cstr: c"长脏辫、修身牛仔，从不搞是非。离开金库夜店震耳欲聋的低音，找个安静点的地方吧。",
        matched_cstr: c"你和 Cerise 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x7D47_5B71_31A0_25B2,
        outfit_id: Some(0x4580_13A6),
        portrait_tex_id: PHOTO_CERISE,
        pickup_pos: CLUB_THE_VAULT_POS,
        pickup_area_name: "金库夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Cerise！刚在金库夜店歇了一会儿——今晚想出来玩吗？",
        chat_resp_cstr: c"约 Cerise 见面！",
        chat_reply_crib_cstr: c"不多说了 ;) 我这就直接过去你家！",
        chat_reply_spot_cstr: c"开到金库夜店门口——我在路边等你！",
    },
    // [37] Giselle — Latina, Doigt d'Or (VYB Club) (`cs_camila_fuentes`, swimsuit longsleeve)
    PesterProfile {
        display_name: "Giselle",
        display_name_cstr: c"Giselle",
        card_name_cstr: c"Giselle, 25",
        occupation_cstr: c"酒水侍应  |  金指夜店（VYB）",
        bio_cstr: c"一身纯白穿搭、过膝长靴，还有罪恶海滩的夜生活。懂得怎么侍奉女王就右滑。",
        matched_cstr: c"你和 Giselle 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xEBC2_6226_A6AC_6C9E,
        outfit_id: Some(0x745D_96BE),
        portrait_tex_id: PHOTO_GISELLE,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB 俱乐部）",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨大帅哥 ;) 我是 Pester 上的 Giselle！忙完金指夜店的 VIP 桌了——要来接我吗？",
        chat_resp_cstr: c"约 Giselle 见面！",
        chat_reply_crib_cstr: c"好的宝贝 ;) 我这就直奔你家！",
        chat_reply_spot_cstr: c"来罪恶海滩的金指夜店门口接我——等你哦！",
    },
    // [38] Sora — Asian, Shore Club (`cs_party_exassist`, undies swimming, dress cocktail)
    PesterProfile {
        display_name: "Sora",
        display_name_cstr: c"Sora",
        card_name_cstr: c"Sora, 24",
        occupation_cstr: c"VIP 礼宾  |  海岸俱乐部",
        bio_cstr: c"红色皮裙、俏皮眼镜，午夜过后坏心思藏不住。还没睡的话就来私信我。",
        matched_cstr: c"你和 Sora 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x6E4E_EF2F_33F4_1EEB,
        outfit_id: Some(0x775C_458B),
        portrait_tex_id: PHOTO_SORA,
        pickup_pos: crate::fappages::CLUB_SHORE_CLUB_POS,
        pickup_area_name: "海岸俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨小可爱 ;) 我是 Pester 上的 Sora！刚在海岸俱乐部忙完——要不要回你家？",
        chat_resp_cstr: c"约 Sora 见面！",
        chat_reply_crib_cstr: c"嗯哼，当然 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"来海岸俱乐部正门口接我——我直接上车！",
    },
    // [39] Bianca — Latina, Delights Cabaret (`ped_0x778938c0`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Bianca",
        display_name_cstr: c"Bianca",
        card_name_cstr: c"Bianca, 23",
        occupation_cstr: c"VIP 舞者  |  欢愉歌舞厅",
        bio_cstr: c"祖母绿蕾丝、拉丁风情曲线，还有欢愉歌舞厅的午夜班次。随时乐意来一场私密续摊。",
        matched_cstr: c"你和 Bianca 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x2519_027D),
        portrait_tex_id: PHOTO_BIANCA,
        pickup_pos: crate::fappages::CLUB_DELIGHTS_POS,
        pickup_area_name: "欢愉歌舞厅",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Bianca！刚在欢愉歌舞厅跳完这一场——想一起玩吗？",
        chat_resp_cstr: c"约 Bianca 见面！",
        chat_reply_crib_cstr: c"噢太棒了 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"来欢愉歌舞厅门口接我——我随时可以闪人！",
    },
    // [40] Amber — Caucasian, Delights Cabaret (`ped_0x778938c0`, bra bikini, undies gstring, basebottoms tights)
    PesterProfile {
        display_name: "Amber",
        display_name_cstr: c"Amber",
        card_name_cstr: c"Amber, 24",
        occupation_cstr: c"VIP 演艺女郎  |  欢愉歌舞厅",
        bio_cstr: c"草莓金大波浪、荧光青套装，字典里没有害羞两个字。想过一个难忘的夜晚就右滑。",
        matched_cstr: c"你和 Amber 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x125F_61F6),
        portrait_tex_id: PHOTO_AMBER,
        pickup_pos: crate::fappages::CLUB_DELIGHTS_POS,
        pickup_area_name: "欢愉歌舞厅",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Amber！在欢愉歌舞厅提前下台了——现在有空吗？",
        chat_resp_cstr: c"约 Amber 见面！",
        chat_reply_crib_cstr: c"太棒了 ;) 我这就赶去你家！",
        chat_reply_spot_cstr: c"开到欢愉歌舞厅门口——我就在正门口等你！",
    },
    // [41] Simone — Black, The Jack of Hearts (`ped_0x778938c0`, bra balcony, undies gstring)
    PesterProfile {
        display_name: "Simone",
        display_name_cstr: c"Simone",
        card_name_cstr: c"Simone, 25",
        occupation_cstr: c"VIP 女招待  |  红心杰克俱乐部",
        bio_cstr: c"白色过膝袜、丝绒卡座，还有跨城区的深夜时光。准备好开玩了就来私信我。",
        matched_cstr: c"你和 Simone 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0xDEDC_FAEE),
        portrait_tex_id: PHOTO_SIMONE,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Simone！在红心杰克快收工了——想带我回家吗？",
        chat_resp_cstr: c"约 Simone 见面！",
        chat_reply_crib_cstr: c"懂了宝贝 ;) 我这就直接过去你家！",
        chat_reply_spot_cstr: c"来跨城区红心杰克门口接我吧！",
    },
    // [42] Raven — Latina, The Vault Nightclub (`ped_0x778938c0`, bra balcony, undies gstring, basebottoms tights)
    PesterProfile {
        display_name: "Raven",
        display_name_cstr: c"Raven",
        card_name_cstr: c"Raven, 24",
        occupation_cstr: c"深夜接待  |  金库夜店",
        bio_cstr: c"乌黑长发、渔网袜，穿梭在暗夜霓虹之中。想找个危险的罪恶都市男人陪我彻夜不眠。",
        matched_cstr: c"你和 Raven 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x0192_46EF),
        portrait_tex_id: PHOTO_RAVEN,
        pickup_pos: CLUB_THE_VAULT_POS,
        pickup_area_name: "金库夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨坏家伙 ;) 我是 Pester 上的 Raven！刚从金库夜店下班——还醒着吗？",
        chat_resp_cstr: c"约 Raven 见面！",
        chat_reply_crib_cstr: c"嗯哼成交 ;) 这就直接去你家！",
        chat_reply_spot_cstr: c"来金库夜店外头见我——我正从侧门出来！",
    },
    // [43] Jade — Asian, NINE1NINE Nightclub (`a_f_x_aa_tourist_nightlife_mixed_mid_00`, dress mini, undies gstring)
    PesterProfile {
        display_name: "Jade",
        display_name_cstr: c"Jade",
        card_name_cstr: c"Jade, 25",
        occupation_cstr: c"夜生活造型师  |  NINE1NINE 夜店",
        bio_cstr: c"缎面迷你裙、大腿纹身，戴着 VIP 手环。离开拥挤的舞池，去创造属于咱俩的乐子吧。",
        matched_cstr: c"你和 Jade 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xD4CB_29AF_7A2C_9401,
        outfit_id: Some(0xC00A_13BA),
        portrait_tex_id: PHOTO_JADE,
        pickup_pos: crate::fappages::CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE 夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Jade！现在就在 NINE1NINE——要来把我偷走吗？",
        chat_resp_cstr: c"约 Jade 见面！",
        chat_reply_crib_cstr: c"求之不得 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"开到 NINE1NINE 门口——我就在正门口！",
    },
    // [44] Kendra — Black, Shore Club (`a_f_x_aa_tourist_nightlife_mixed_mid_00`, dress mini, undies swimming)
    PesterProfile {
        display_name: "Kendra",
        display_name_cstr: c"Kendra",
        card_name_cstr: c"Kendra, 26",
        occupation_cstr: c"夜店推广  |  海岸俱乐部",
        bio_cstr: c"亮面黑色皮裙配丰满曲线。懂得怎么哄罪恶都市辣妹开心的话，就右滑吧。",
        matched_cstr: c"你和 Kendra 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xD4CB_29AF_7A2C_9401,
        outfit_id: Some(0xD4C0_5EAD),
        portrait_tex_id: PHOTO_KENDRA,
        pickup_pos: crate::fappages::CLUB_SHORE_CLUB_POS,
        pickup_area_name: "海岸俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"帅哥怎么样 ;) 我是 Pester 上的 Kendra！在海岸俱乐部差不多忙完了——要不要约？",
        chat_resp_cstr: c"约 Kendra 见面！",
        chat_reply_crib_cstr: c"宝贝，我这就赶去你家 ;)",
        chat_reply_spot_cstr: c"来海岸俱乐部门口接我——我都准备好了！",
    },
    // [45] Nyla — Black, The Jack of Hearts (`a_f_x_aa_hiphop_nightlife_mixed_mid_00`, undies swimming, dress mini)
    PesterProfile {
        display_name: "Nyla",
        display_name_cstr: c"Nyla",
        card_name_cstr: c"Nyla, 23",
        occupation_cstr: c"VIP 派对女孩  |  红心杰克俱乐部",
        bio_cstr: c"火辣橘色波浪卷、炸裂音乐，说话百无禁忌。来跨城区接我，今晚咱们放肆一把。",
        matched_cstr: c"你和 Nyla 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0xD7BE_F0BF_9AED_C957,
        outfit_id: Some(0x8AF0_8A54),
        portrait_tex_id: PHOTO_NYLA,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的 Nyla！刚从红心杰克舞池下来——你有空吗？",
        chat_resp_cstr: c"约 Nyla 见面！",
        chat_reply_crib_cstr: c"成交 ;) 我这就直奔你家！",
        chat_reply_spot_cstr: c"来跨城区红心杰克门口接我！",
    },
    // [46] Paloma — Latina, The Jack of Hearts (`ped_0xfff7eaf4`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "Paloma",
        display_name_cstr: c"Paloma",
        card_name_cstr: c"Paloma, 25",
        occupation_cstr: c"VIP 舞者  |  红心杰克俱乐部",
        bio_cstr: c"过膝长靴、纹身曲线，还有罪恶都市的滚烫热情。想体验打烊后的特别节目就右滑。",
        matched_cstr: c"你和 Paloma 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x355C_5AF5_D2E8_76C4,
        outfit_id: Some(0xAE54_EED9),
        portrait_tex_id: PHOTO_PALOMA,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Paloma！刚在红心杰克下班——想一起放松下吗？",
        chat_resp_cstr: c"约 Paloma 见面！",
        chat_reply_crib_cstr: c"好呀 ;) 宝贝，我这就直接去你家！",
        chat_reply_spot_cstr: c"开到跨城区红心杰克门口——等你哦！",
    },
    // [47] Celeste — Latina, Doigt d'Or (VYB Club) (`ped_0xfff7eaf4`, swimsuit halter, basebottoms tights)
    PesterProfile {
        display_name: "Celeste",
        display_name_cstr: c"Celeste",
        card_name_cstr: c"Celeste, 24",
        occupation_cstr: c"热舞女郎  |  金指夜店（VYB）",
        bio_cstr: c"绯红过膝长靴、渔网袜，从不知收敛为何物。凌晨三点以后还扛得住就来私信我。",
        matched_cstr: c"你和 Celeste 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x355C_5AF5_D2E8_76C4,
        outfit_id: Some(0x4254_241F),
        portrait_tex_id: PHOTO_CELESTE,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB 俱乐部）",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 上的 Celeste！刚在金指夜店跳完舞——想带我回家吗？",
        chat_resp_cstr: c"约 Celeste 见面！",
        chat_reply_crib_cstr: c"嗯哼，当然 ;) 我这就直接过去你家！",
        chat_reply_spot_cstr: c"来罪恶海滩金指夜店门口接我！",
    },
    // [48] Chanel — Black, Doigt d'Or (VYB Club) (`ped_0x29847b11`, bra bikini, undies swimming)
    PesterProfile {
        display_name: "Chanel",
        display_name_cstr: c"Chanel",
        card_name_cstr: c"Chanel, 26",
        occupation_cstr: c"VIP 瓶酒女郎  |  金指夜店（VYB）",
        bio_cstr: c"金色项圈、丰腴身材，罪恶海滩的瓶酒服务担当。随时准备为真男人翘掉这班夜场。",
        matched_cstr: c"你和 Chanel 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x88A5_307E_98ED_8A22,
        outfit_id: Some(0x45A7_DDC1),
        portrait_tex_id: PHOTO_CHANEL,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB 俱乐部）",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨性感帅哥 ;) 我是 Pester 上的 Chanel！刚从金指夜店下班——今晚想一起玩吗？",
        chat_resp_cstr: c"约 Chanel 见面！",
        chat_reply_crib_cstr: c"懂了 ;) 我这就直接赶去你家！",
        chat_reply_spot_cstr: c"来罪恶海滩金指夜店正门口见我！",
    },
    // [49] Audrey — Caucasian, Doigt d'Or (VYB Club) (`ped_0x29847b11`, skirt pencil, undies swimming, bra bikini)
    PesterProfile {
        display_name: "Audrey",
        display_name_cstr: c"Audrey",
        card_name_cstr: c"Audrey, 24",
        occupation_cstr: c"酒廊女招待  |  金指夜店（VYB）",
        bio_cstr: c"拿着宾客名单时优雅端庄，关上门后可就坏透了。想直接插队进场就右滑吧。",
        matched_cstr: c"你和 Audrey 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给她发消息！",
        model_key: 0x88A5_307E_98ED_8A22,
        outfit_id: Some(0x20E8_151A),
        portrait_tex_id: PHOTO_AUDREY,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB 俱乐部）",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Audrey！刚在金指夜店核完宾客名单——今晚有空吗？",
        chat_resp_cstr: c"约 Audrey 见面！",
        chat_reply_crib_cstr: c"太棒了 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"开到罪恶海滩金指夜店门口——待会儿见！",
    },
];

// =================================================================================================
// Lucia's 12-Man Vice City Gym & Ocean Beach Pester Roster (Real `a_m_x_*` `mr1` Models)
// =================================================================================================

pub const MALE_PROFILE_COUNT: usize = 12;

// Verified stock male `CONTACT_*` portraits in `ttdb_ui.ttpf` (`mm3_64` seed=0):
const TEX_PESTER_M_MATEO: u64 = 0xC19C_356A_95CF_B8EC; // contact_cesar
const TEX_PESTER_M_DEVON: u64 = 0x8A7E_BB31_A66F_5013; // contact_kordell
const TEX_PESTER_M_LUKE: u64 = 0x0D99_3CE6_8188_A297; // contact_danny
const TEX_PESTER_M_RAFA: u64 = 0xD182_B8F6_821F_BE9B; // contact_yago
const TEX_PESTER_M_DARIUS: u64 = 0x9C05_25B9_1669_3BEA; // contact_tyrone
const TEX_PESTER_M_KENJI: u64 = 0x7E42_37A6_EA01_B407; // contact_kai
const TEX_PESTER_M_COLE: u64 = 0x4A8E_76C1_7338_CF83; // contact_zach
const TEX_PESTER_M_SANTI: u64 = 0x6A59_47F1_F51D_2737; // contact_santino
const TEX_PESTER_M_MARCUS: u64 = 0x8354_75D2_46C0_D639; // contact_jalen
const TEX_PESTER_M_NICO: u64 = 0xA626_B444_5A94_76A5; // contact_mattia
const TEX_PESTER_M_TARIQ: u64 = 0x23B6_670B_CC44_84D0; // contact_karim
const TEX_PESTER_M_DYLAN: u64 = 0xD5D1_4631_0BE1_155C; // contact_levi

pub const PESTER_MALE_PROFILES: [PesterProfile; MALE_PROFILE_COUNT] = [
    // [0] Mateo — Latino, Ocean Beach Swim (`a_m_x_aa_local_swim_mixed_high_00`, outfit 0x78E36BA3)
    PesterProfile {
        display_name: "Mateo",
        display_name_cstr: c"Mateo",
        card_name_cstr: c"Mateo, 26",
        occupation_cstr: c"冲浪教练  |  海洋海滩",
        bio_cstr: c"晨间冲浪、日落小酌，还有深夜陪伴。不介意满身海水和有力大手的话，就右滑吧。",
        matched_cstr: c"你和 Mateo 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x7138_15A9_15DB_4A0A, // a_m_x_aa_local_swim_mixed_high_00
        outfit_id: Some(0x78E3_6BA3),
        portrait_tex_id: TEX_PESTER_M_MATEO,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨大美女 ;) 我是 Pester 上的 Mateo！刚在海洋海滩冲完浪——要不要见个面？",
        chat_resp_cstr: c"约 Mateo 见面！",
        chat_reply_crib_cstr: c"拿条毛巾就直奔你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩海滨大道接我——我就在木栈道旁边！",
    },
    // [1] Devon — Black, Ajax Gym (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0x1F9D7095)
    PesterProfile {
        display_name: "Devon",
        display_name_cstr: c"Devon",
        card_name_cstr: c"Devon, 27",
        occupation_cstr: c"私人教练  |  阿贾克斯健身房",
        bio_cstr: c"身高 188 的罪恶海滩教练。白天在健身房带你突破极限，晚上让你彻夜难眠。",
        matched_cstr: c"你和 Devon 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x4554_DD75_44D4_916D, // a_m_x_aa_activewear_sport_mixed_mid_00
        outfit_id: Some(0x1F9D_7095),
        portrait_tex_id: TEX_PESTER_M_DEVON,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩的阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨大美女 ;) 我是 Pester 上的 Devon。刚在阿贾克斯健身房带完最后一节课——今晚有空吗？",
        chat_resp_cstr: c"约 Devon 见面！",
        chat_reply_crib_cstr: c"宝贝，我现在就赶去你家 ;)",
        chat_reply_spot_cstr: c"开到罪恶海滩阿贾克斯健身房门口——我直接上车。",
    },
    // [2] Luke — Caucasian, Venus Fitness (`a_m_x_aa_tourist_swim_mixed_high_00`, outfit 0xF5A157D8)
    PesterProfile {
        display_name: "Luke",
        display_name_cstr: c"Luke",
        card_name_cstr: c"Luke, 25",
        occupation_cstr: c"救生员  |  南海滩",
        bio_cstr: c"古铜肤色、性格随和，日落就下班。想找个火辣的罪恶都市本地女孩带我到处转转。",
        matched_cstr: c"你和 Luke 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x6711_F5AB_D530_E273, // a_m_x_aa_tourist_swim_mixed_high_00
        outfit_id: Some(0xF5A1_57D8),
        portrait_tex_id: TEX_PESTER_M_LUKE,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "南海滩的维纳斯健身中心",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Luke！刚在维纳斯健身中心附近忙完——需要人陪吗？",
        chat_resp_cstr: c"约 Luke 见面！",
        chat_reply_crib_cstr: c"这就去你家 ;)",
        chat_reply_spot_cstr: c"我在南海滩维纳斯健身中心正门口——快来接我！",
    },
    // [3] Rafa — Latino, Dynamix Fitness (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0xA2A7F6AC)
    PesterProfile {
        display_name: "Rafa",
        display_name_cstr: c"Rafa",
        card_name_cstr: c"Rafa, 28",
        occupation_cstr: c"拳击教练  |  动力健身中心",
        bio_cstr: c"跨城区拳击手，重拳出击，唯独对火辣的拉丁美人毫无抵抗力。省去客套话吧。",
        matched_cstr: c"你和 Rafa 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0xA2A7_F6AC),
        portrait_tex_id: TEX_PESTER_M_RAFA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区的动力健身中心",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"近来如何啊美女 ;) 我是 Pester 上的 Rafa。刚在动力健身中心打完实战——要不要约一下？",
        chat_resp_cstr: c"约 Rafa 见面！",
        chat_reply_crib_cstr: c"这就直奔你家门口 ;)",
        chat_reply_spot_cstr: c"开到跨城区动力健身中心门口——等着你呢。",
    },
    // [4] Darius — Black, Hip-Hop Nightlife (`a_m_x_aa_hiphop_nightlife_mixed_mid_00`, outfit 0xCEAA4480)
    PesterProfile {
        display_name: "Darius",
        display_name_cstr: c"Darius",
        card_name_cstr: c"Darius, 29",
        occupation_cstr: c"音乐制作人  |  市中心",
        bio_cstr: c"深夜录音棚、超跑飙车，从不惹狗血是非。想找个真正懂得取悦你的男人就右滑。",
        matched_cstr: c"你和 Darius 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x5811_C765_9F82_FBAB, // a_m_x_aa_hiphop_nightlife_mixed_mid_00
        outfit_id: Some(0xCEAA_4480),
        portrait_tex_id: TEX_PESTER_M_DARIUS,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "罪恶都市市中心的顶点健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨性感美人 ;) 我是 Pester 上的 Darius。刚离开市中心的录音棚——想一起放松吗？",
        chat_resp_cstr: c"约 Darius 见面！",
        chat_reply_crib_cstr: c"我这就溜达去你家 ;)",
        chat_reply_spot_cstr: c"我在市中心顶点健身房正门口等你。",
    },
    // [5] Kenji — Asian, Local Swim (`a_m_x_aa_local_swim_mixed_high_00`, outfit 0x239FC11D)
    PesterProfile {
        display_name: "Kenji",
        display_name_cstr: c"Kenji",
        card_name_cstr: c"Kenji, 26",
        occupation_cstr: c"游艇船长  |  罪恶海滩",
        bio_cstr: c"在海湾上飘了一整天，现在想找个人共度良宵。只图开心自在。",
        matched_cstr: c"你和 Kenji 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: Some(0x239F_C11D),
        portrait_tex_id: TEX_PESTER_M_KENJI,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Kenji！刚在海洋海滩附近靠岸——想出来玩吗？",
        chat_resp_cstr: c"约 Kenji 见面！",
        chat_reply_crib_cstr: c"我这就走去你家 ;)",
        chat_reply_spot_cstr: c"我就在海洋海滩海滨大道上——开过来吧！",
    },
    // [6] Cole — Caucasian, Local Swim Mid (`a_m_x_aa_local_swim_mixed_mid_00`, outfit 0x95D25BB2)
    PesterProfile {
        display_name: "Cole",
        display_name_cstr: c"Cole",
        card_name_cstr: c"Cole, 27",
        occupation_cstr: c"摩托艇向导  |  南海滩",
        bio_cstr: c"阳光、肾上腺素，绝不拖泥带水。告诉我见面地点，随叫随到。",
        matched_cstr: c"你和 Cole 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x0054_1A38_2367_6E19, // a_m_x_aa_local_swim_mixed_mid_00
        outfit_id: Some(0x95D2_5BB2),
        portrait_tex_id: TEX_PESTER_M_COLE,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "南海滩的维纳斯健身中心",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨大美女 ;) 我是 Pester 上的 Cole。今天提前上岸了——要不要见一面？",
        chat_resp_cstr: c"约 Cole 见面！",
        chat_reply_crib_cstr: c"我现在就去你家 ;)",
        chat_reply_spot_cstr: c"来南海滩维纳斯健身中心门口接我吧。",
    },
    // [7] Santi — Latino, Tourist Nightlife (`a_m_x_aa_tourist_nightlife_mixed_mid_00`, outfit 0xD5933EE5)
    PesterProfile {
        display_name: "Santi",
        display_name_cstr: c"Santi",
        card_name_cstr: c"Santi, 30",
        occupation_cstr: c"夜店推广  |  罪恶海滩",
        bio_cstr: c"通宵 VIP 卡座，私密续摊嗨到日出。咱们一起干点疯狂的事吧。",
        matched_cstr: c"你和 Santi 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x91D8_F38C_8213_4E06, // a_m_x_aa_tourist_nightlife_mixed_mid_00
        outfit_id: Some(0xD593_3EE5),
        portrait_tex_id: TEX_PESTER_M_SANTI,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩的阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨美人儿 ;) 我是 Pester 上的 Santi。准备好甩开人群、回你家去了吗？",
        chat_resp_cstr: c"约 Santi 见面！",
        chat_reply_crib_cstr: c"这就直接去你家 ;)",
        chat_reply_spot_cstr: c"来罪恶海滩阿贾克斯健身房正门口见我。",
    },
    // [8] Marcus — Black, Hip-Hop Nightlife (`a_m_x_aa_hiphop_nightlife_mixed_mid_00`, outfit 0xDCF8E11D)
    PesterProfile {
        display_name: "Marcus",
        display_name_cstr: c"Marcus",
        card_name_cstr: c"Marcus, 28",
        occupation_cstr: c"调酒师  |  跨城区",
        bio_cstr: c"烈酒管够，从不失手。今晚想被好好宠爱就右滑。",
        matched_cstr: c"你和 Marcus 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x5811_C765_9F82_FBAB,
        outfit_id: Some(0xDCF8_E11D),
        portrait_tex_id: TEX_PESTER_M_MARCUS,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区的动力健身中心",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"美女近来可好 ;) 我是 Pester 上的 Marcus。刚下班——要不要见个面？",
        chat_resp_cstr: c"约 Marcus 见面！",
        chat_reply_crib_cstr: c"这就到你家门口 ;)",
        chat_reply_spot_cstr: c"开到跨城区动力健身中心门口吧。",
    },
    // [9] Nico — Caucasian/Med, Tourist Nightlife (`a_m_x_aa_tourist_nightlife_mixed_mid_00`, outfit 0xA3C15B42)
    PesterProfile {
        display_name: "Nico",
        display_name_cstr: c"Nico",
        card_name_cstr: c"Nico, 29",
        occupation_cstr: c"模特与摄影师  |  海洋海滩",
        bio_cstr: c"这周来罪恶都市小住，想找位大美女让我忙得不可开交。",
        matched_cstr: c"你和 Nico 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: Some(0xA3C1_5B42),
        portrait_tex_id: TEX_PESTER_M_NICO,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Nico！正在海洋海滩散步呢——想见个面吗？",
        chat_resp_cstr: c"约 Nico 见面！",
        chat_reply_crib_cstr: c"我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩海滨大道接我吧。",
    },
    // [10] Tariq — Middle Eastern/Tan, Activewear (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0x7C45A9E8)
    PesterProfile {
        display_name: "Tariq",
        display_name_cstr: c"Tariq",
        card_name_cstr: c"Tariq, 31",
        occupation_cstr: c"建筑师  |  市中心",
        bio_cstr: c"拼命工作、大重量举铁、玩得更疯。一起喝一杯，或者直接回你家吧。",
        matched_cstr: c"你和 Tariq 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0x7C45_A9E8),
        portrait_tex_id: TEX_PESTER_M_TARIQ,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "罪恶都市市中心的顶点健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨惊艳美女 ;) 我是 Pester 上的 Tariq。刚在顶点健身房练完——现在有空吗？",
        chat_resp_cstr: c"约 Tariq 见面！",
        chat_reply_crib_cstr: c"这就直接赶去你家 ;)",
        chat_reply_spot_cstr: c"开到市中心顶点健身房门口——我直接出来。",
    },
    // [11] Dylan — Caucasian, Tourist Swim (`a_m_x_aa_tourist_swim_mixed_high_00`, outfit 0x23DD344F)
    PesterProfile {
        display_name: "Dylan",
        display_name_cstr: c"Dylan",
        card_name_cstr: c"Dylan, 24",
        occupation_cstr: c"职业尾波滑水手  |  罪恶海滩",
        bio_cstr: c"体力无穷无尽，随时准备来一场说走就走的狂欢夜。先发消息给我哦 ;)",
        matched_cstr: c"你和 Dylan 在 Pester 上配对成功！按 X / A / Enter 键前往 WhatUp! 给他发消息！",
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: Some(0x23DD_344F),
        portrait_tex_id: TEX_PESTER_M_DYLAN,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩的阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的 Dylan！刚离开海滩——今晚想一起过吗？",
        chat_resp_cstr: c"约 Dylan 见面！",
        chat_reply_crib_cstr: c"我现在就去你家 ;)",
        chat_reply_spot_cstr: c"来罪恶海滩阿贾克斯健身房门口接我吧！",
    },
];

const PESTER_MALE_NUDE_PROFILES: [MaleNudeProfile; MALE_PROFILE_COUNT] = [
    MaleNudeProfile::tan_latino(),  // [0] Mateo
    MaleNudeProfile::deep_brown(),  // [1] Devon
    MaleNudeProfile::caucasian(),   // [2] Luke
    MaleNudeProfile::tan_latino(),  // [3] Rafa
    MaleNudeProfile::deep_brown(),  // [4] Darius
    MaleNudeProfile::fair_asian(),  // [5] Kenji
    MaleNudeProfile::caucasian(),   // [6] Cole
    MaleNudeProfile::tan_latino(),  // [7] Santi
    MaleNudeProfile::deep_brown(),  // [8] Marcus
    MaleNudeProfile::caucasian(),   // [9] Nico
    MaleNudeProfile::tan_latino(),  // [10] Tariq
    MaleNudeProfile::caucasian(),   // [11] Dylan
];

static LUCIA_MODE: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn is_lucia_mode() -> bool {
    LUCIA_MODE.load(Ordering::Acquire)
}

#[inline]
pub fn active_profiles() -> std::sync::Arc<[PesterProfile]> {
    standard_profiles()
}

pub fn standard_profiles() -> std::sync::Arc<[PesterProfile]> {
    use std::sync::{Arc, OnceLock};
    static MEN: OnceLock<Arc<[PesterProfile]>> = OnceLock::new();
    static WOMEN: OnceLock<Arc<[PesterProfile]>> = OnceLock::new();
    if is_lucia_mode() {
        MEN.get_or_init(|| Arc::from(PESTER_MALE_PROFILES)).clone()
    } else {
        WOMEN.get_or_init(|| Arc::from(PESTER_PROFILES)).clone()
    }
}

pub fn active_profile_to_companion_spec(idx: usize) -> CompanionSpec {
    let lucia = is_lucia_mode();
    let list = standard_profiles();
    let i = idx.min(list.len() - 1);
    let mut spec = list[i].to_companion_spec(i);
    if lucia {
        spec.male_nude_profile = Some(PESTER_MALE_NUDE_PROFILES[i]);
    }
    spec
}

// =================================================================================================
// DataModel Hashes & Transitions (Verified Against `data.rpf/7586dd004de05e68.rpf`)
// =================================================================================================

// Native `UiDatingApp` DataModel hashes (`3e82adb79cb1e9d6.zmt` & `28ae7611505eb49f.zmt`)
pub const HASH_UI_DATING_APP: u32 = 0x22B1_C328; // CS_JOAAT("UiDatingApp")
const HASH_BACK_PROMPT_TEXT_LABEL: u32 = 0x4B77_7F51; // CS_JOAAT("_backPromptTextLabel")
const HASH_PROFILE_NAME_TEXT: u32 = 0xA6DD_A3CB; // CS_JOAAT("_profileNameText")
const HASH_OCCUPATION_TEXT: u32 = 0xEDA8_58F3; // CS_JOAAT("_occupationText")
const HASH_BIO_TEXT: u32 = 0x47E9_4F01; // CS_JOAAT("_bioText")
const HASH_MATCHED_TEXT: u32 = 0xF480_14C6; // CS_JOAAT("_matchedText")
const HASH_PROFILE_TILED_TEX_ID: u32 = 0xFD5B_009D; // CS_JOAAT("_profileTiledTextureId")
const HASH_FRONT_PROFILE_TILED_TEX_ID: u32 = 0x857E_791E; // CS_JOAAT("_frontProfileTiledTextureId")
const HASH_REAR_PROFILE_TILED_TEX_ID: u32 = 0x319A_7625; // CS_JOAAT("_rearProfileTiledTextureId")

// Native `app_tile` fields
const HASH_CELLPHONE_APP_ID: u32 = 0x6F05_0917; // CS_JOAAT("_cellphoneAppId")
const HASH_APP_TILED_TEX_ID: u32 = 0xB650_AEA9; // CS_JOAAT("_appTiledTextureId")
const HASH_IS_APP_ENABLED: u32 = 0xEA35_08CA; // CS_JOAAT("_isAppEnabled")
const HASH_NOTIFICATION_VISIBLE: u32 = 0xF43E_B017; // CS_JOAAT("_notificationVisible")
const HASH_TRIGGER_PULSE_ANIM: u32 = 0x5FEF_3696; // CS_JOAAT("_triggerPulseAnimation")

// Our registered DataModel root & embedded `PAR_TYPE_STRUCT` children
pub const HASH_ROOT_PESTER: u32 = 0x37EE_DA44; // CS_JOAAT("PesterRoot")
const HASH_STRUCT_PESTER_TILE: u32 = 0x3CCC_0232; // CS_JOAAT("PesterHomeTile")
const HASH_STRUCT_PESTER_DATING: u32 = 0x9A36_E4DF; // CS_JOAAT("PesterDatingApp")
pub const HASH_FIELD_PESTER_TILE: u32 = 0xB9ED_868A; // CS_JOAAT("_pesterTile")
const HASH_FIELD_DATING: u32 = 0x1AA6_B381; // CS_JOAAT("_dating")

/// Unique app ID for Pester's home screen tile (`CI_JOAAT("PESTER") = 0xD6DF_6B4A`), disjoint from
/// Fappages (`0x8E8B_4A97`) and all stock home screen apps.
pub const PESTER_APP_ID: u32 = 0xD6DF_6B4A;
const STRANGER_LABEL_ROW: u32 = 128;

// Cellphone `UIScriptEvent` & transition hashes (verified in `d24831fcada6f813.zmt` & `3e82adb79cb1e9d6.zmt`)
const EV_TYPE_ITEM_FOCUSED: u32 = 0x9847_50E7;
const EV_TYPE_ITEM_SELECTED: u32 = 0xB841_988C;
const EV_LAUNCH_FOCUSED_CI: u32 = 0xE15D_E0A1; // CI_JOAAT("LaunchFocusedApp")
const EV_LAUNCH_FOCUSED_CS: u32 = 0x9C7D_AD63; // CS_JOAAT("LaunchFocusedApp")
const EV_LIKE_CI: u32 = 0xAA1C_8D48; // CI_JOAAT("LIKE")
const EV_LIKE_CS: u32 = 0x2AE6_3171; // CS_JOAAT("LIKE")
const EV_DISLIKE_CI: u32 = 0xE23D_65CC; // CI_JOAAT("DISLIKE")
const EV_DISLIKE_CS: u32 = 0xBC28_44A5; // CS_JOAAT("DISLIKE")
const EV_EXIT_CI: u32 = 0x728E_4B44;
const EV_EXIT_CS: u32 = 0xBF6F_79CF;
const EV_TEMP_EXIT_CI: u32 = 0xDE4D_21CB;
const EV_TEMP_EXIT_CS: u32 = 0x15CA_731E;

const TRANS_TO_APP_DATING: u32 = 0xC1B3_C5BE; // CI_JOAAT("to_app_dating")
const TRANS_TO_DATING_APP_MATCH: u32 = 0x2540_5B31; // CI_JOAAT("to_dating_app_match")
const TRANS_EXIT_APP: u32 = 0xF3D4_D121; // CI_JOAAT("exit_app")

// Disjoint custom label hash ranges (`0xBEBE_5400..5401` app UI + `0xBEBE_6000..64FF` 256-slot per-profile stride)
pub const TXT_PESTER_APP_NAME: u32 = 0xBEBE_5400;
const TXT_PESTER_BACK: u32 = 0xBEBE_5401;
const TXT_PESTER_NAME_BASE: u32 = 0xBEBE_6000; // +0..255 (WhatUp! / prompt display name)
const TXT_PESTER_CARD_NAME_BASE: u32 = 0xBEBE_6100; // +0..255 ("Valeria, 24")
const TXT_PESTER_OCC_BASE: u32 = 0xBEBE_6200; // +0..255
const TXT_PESTER_BIO_BASE: u32 = 0xBEBE_6300; // +0..255
const TXT_PESTER_MATCHED_BASE: u32 = 0xBEBE_6400; // +0..255

const PAR_TYPE_BOOL: u8 = 0x00;
const PAR_TYPE_INT32: u8 = 0x05;
const PAR_TYPE_STRING: u8 = 0x0B;
const PAR_TYPE_STRUCT: u8 = 0x0C;
const PAR_STR_SUBTYPE_HASH32: u8 = 0x07;
const PAR_STR_SUBTYPE_HASH64: u8 = 0x0E;
const PAR_STRUCT_SUBTYPE_EMBEDDED: u8 = 0x00;

// =================================================================================================
// Runtime State
// =================================================================================================

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PesterView {
    Closed = 0,
    Swiping = 1,
    Matched = 2,
}

static ENABLED: AtomicBool = AtomicBool::new(true);
static UNLOCKED_CACHED: AtomicBool = AtomicBool::new(false);
static REGISTERED: AtomicBool = AtomicBool::new(false);
static REGISTERING: AtomicBool = AtomicBool::new(false);
static LOGGED_REG_FAIL: AtomicBool = AtomicBool::new(false);

static TILE_FOCUSED: AtomicBool = AtomicBool::new(false);
static VIEW_STATE: AtomicU8 = AtomicU8::new(PesterView::Closed as u8);
static ACTIVE_PROFILE_IDX: AtomicI32 = AtomicI32::new(0);
static PENDING_CARD_NOTIFY: AtomicBool = AtomicBool::new(false);
static PENDING_MATCH_NOTIFY: AtomicBool = AtomicBool::new(false);
static PESTER_PROMPT_SHOWN: AtomicBool = AtomicBool::new(false);
static MATCH_OPENED_AT_MS: AtomicU64 = AtomicU64::new(0);
static SWIPE_RETURNED_AT_MS: AtomicU64 = AtomicU64::new(0);
static MSG_INPUT_ARMED: AtomicBool = AtomicBool::new(false);
static LOGGED_REDIRECTS: AtomicU32 = AtomicU32::new(0);
static LOGGED_UNHANDLED: AtomicU32 = AtomicU32::new(0);

// =================================================================================================
// `rage::parStructure` ABI (Identical to Live-Verified `fappages.rs`)
// =================================================================================================

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberSimpleData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    init_value: f64,
}

impl ParMemberSimpleData {
    const fn new(name_hash: u32, par_type: u8, init_value: f64) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type,
            par_subtype: 0,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            init_value,
        }
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStringData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    max_len: u32,
}

impl ParMemberStringData {
    const fn new(name_hash: u32, par_subtype: u8, extra_flags: u16) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRING,
            par_subtype,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags,
            max_len: 0,
        }
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStructData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    structure_ptr: u64,
    _reserved: [u8; 20],
}

impl ParMemberStructData {
    const fn new_embedded(name_hash: u32) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRUCT,
            par_subtype: PAR_STRUCT_SUBTYPE_EMBEDDED,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            structure_ptr: 0,
            _reserved: [0u8; 20],
        }
    }
}

#[repr(C, packed)]
struct ParStructureStaticData<const N: usize> {
    par_struct: usize,
    blob_ptr: usize,
    struct_name_hash: u32,
    struct_size: u32,
    flags: u16,
    member_offsets: [u32; N],
}

#[repr(C, align(8))]
struct UiDataModelPathBuf {
    span_ptr: usize,
    span_len: usize,
    hashes: [u32; 48],
    count: i32,
    _pad: i32,
}

impl UiDataModelPathBuf {
    fn pair(h0: u32, h1: u32) -> Self {
        let mut hashes = [0u32; 48];
        hashes[0] = h0;
        hashes[1] = h1;
        Self {
            span_ptr: 0,
            span_len: 2,
            hashes,
            count: 2,
            _pad: 0,
        }
    }

    #[inline]
    fn fix_span_ptr(&mut self) {
        self.span_ptr = self.hashes.as_ptr() as usize;
    }
}

#[repr(C, align(8))]
struct PathDataContext {
    vtable: usize,
    refcount: u32,
    _pad: u32,
    path: UiDataModelPathBuf,
}

#[repr(C, align(8))]
struct UiItemDesc {
    _unused: [usize; 3],
    data_context: usize,
    template_hash: u32,
    _pad: u32,
    is_selected: u8,
    _pad2: [u8; 7],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct SharedPtr16 {
    ptr: usize,
    ctrl: usize,
}

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    const fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }
    #[inline]
    fn get(&self) -> *mut T {
        self.0.get()
    }
}

// --- DataModel C++ structs ---

#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct HomeTileData {
    cellphone_app_id: u32,
    is_app_enabled: i32,
    app_tiled_tex_id: u64,
    notification_visible: u8,
    trigger_pulse_anim: u8,
    _pad: [u8; 6],
}

#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct DatingAppData {
    back_prompt_text_label: u32,
    profile_name_text: u32,
    occupation_text: u32,
    bio_text: u32,
    matched_text: u32,
    _pad: u32,
    profile_tiled_tex_id: u64,
    front_profile_tiled_tex_id: u64,
    rear_profile_tiled_tex_id: u64,
}

#[repr(C, align(8))]
struct PesterRootData {
    home_tile: HomeTileData,
    dating: DatingAppData,
}

// --- Packed `parStructure` member blobs ---

#[repr(C, packed)]
struct HomeTileBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 5],
    m_app_id: ParMemberStringData,
    m_tex_id: ParMemberStringData,
    m_enabled: ParMemberSimpleData,
    m_notif: ParMemberSimpleData,
    m_pulse: ParMemberSimpleData,
}

impl HomeTileBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 5,
            rel_offsets: [
                core::mem::offset_of!(Self, m_app_id) as u16,
                core::mem::offset_of!(Self, m_tex_id) as u16,
                core::mem::offset_of!(Self, m_enabled) as u16,
                core::mem::offset_of!(Self, m_notif) as u16,
                core::mem::offset_of!(Self, m_pulse) as u16,
            ],
            m_app_id: ParMemberStringData::new(HASH_CELLPHONE_APP_ID, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_tex_id: ParMemberStringData::new(HASH_APP_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
            m_enabled: ParMemberSimpleData::new(HASH_IS_APP_ENABLED, PAR_TYPE_INT32, 1.0),
            m_notif: ParMemberSimpleData::new(HASH_NOTIFICATION_VISIBLE, PAR_TYPE_BOOL, 0.0),
            m_pulse: ParMemberSimpleData::new(HASH_TRIGGER_PULSE_ANIM, PAR_TYPE_BOOL, 0.0),
        }
    }
}

#[repr(C, packed)]
struct DatingAppBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 8],
    m_back_prompt: ParMemberStringData,
    m_profile_name: ParMemberStringData,
    m_occupation: ParMemberStringData,
    m_bio: ParMemberStringData,
    m_matched: ParMemberStringData,
    m_profile_tex: ParMemberStringData,
    m_front_tex: ParMemberStringData,
    m_rear_tex: ParMemberStringData,
}

impl DatingAppBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 8,
            rel_offsets: [
                core::mem::offset_of!(Self, m_back_prompt) as u16,
                core::mem::offset_of!(Self, m_profile_name) as u16,
                core::mem::offset_of!(Self, m_occupation) as u16,
                core::mem::offset_of!(Self, m_bio) as u16,
                core::mem::offset_of!(Self, m_matched) as u16,
                core::mem::offset_of!(Self, m_profile_tex) as u16,
                core::mem::offset_of!(Self, m_front_tex) as u16,
                core::mem::offset_of!(Self, m_rear_tex) as u16,
            ],
            m_back_prompt: ParMemberStringData::new(HASH_BACK_PROMPT_TEXT_LABEL, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_profile_name: ParMemberStringData::new(HASH_PROFILE_NAME_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_occupation: ParMemberStringData::new(HASH_OCCUPATION_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_bio: ParMemberStringData::new(HASH_BIO_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_matched: ParMemberStringData::new(HASH_MATCHED_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_profile_tex: ParMemberStringData::new(HASH_PROFILE_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
            m_front_tex: ParMemberStringData::new(HASH_FRONT_PROFILE_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
            m_rear_tex: ParMemberStringData::new(HASH_REAR_PROFILE_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
        }
    }
}

#[repr(C, packed)]
struct PesterRootBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 2],
    m_home_tile: ParMemberStructData,
    m_dating: ParMemberStructData,
}

impl PesterRootBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 2,
            rel_offsets: [
                core::mem::offset_of!(Self, m_home_tile) as u16,
                core::mem::offset_of!(Self, m_dating) as u16,
            ],
            m_home_tile: ParMemberStructData::new_embedded(HASH_FIELD_PESTER_TILE),
            m_dating: ParMemberStructData::new_embedded(HASH_FIELD_DATING),
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<ParMemberSimpleData>() == 44);
    assert!(core::mem::size_of::<ParMemberStringData>() == 40);
    assert!(core::mem::size_of::<ParMemberStructData>() == 64);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, hashes) == 0x10);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, count) == 0xD0);
    assert!(core::mem::offset_of!(PathDataContext, path) == 0x10);
    assert!(core::mem::offset_of!(UiItemDesc, data_context) == 0x18);
    assert!(core::mem::offset_of!(UiItemDesc, template_hash) == 0x20);
};

// --- Static instances ---

static ROOT_DATA: SyncCell<PesterRootData> = SyncCell::new(PesterRootData {
    home_tile: HomeTileData {
        cellphone_app_id: PESTER_APP_ID,
        is_app_enabled: 1,
        app_tiled_tex_id: TEX_APP_ICON_DATING,
        notification_visible: 1,
        trigger_pulse_anim: 0,
        _pad: [0; 6],
    },
    dating: DatingAppData {
        back_prompt_text_label: TXT_PESTER_BACK,
        profile_name_text: TXT_PESTER_CARD_NAME_BASE,
        occupation_text: TXT_PESTER_OCC_BASE,
        bio_text: TXT_PESTER_BIO_BASE,
        matched_text: TXT_PESTER_MATCHED_BASE,
        _pad: 0,
        profile_tiled_tex_id: PHOTO_VALERIA,
        front_profile_tiled_tex_id: PHOTO_VALERIA,
        rear_profile_tiled_tex_id: TEX_CONTACT_JASON,
    },
});

static HOME_TILE_BLOB: SyncCell<HomeTileBlob> = SyncCell::new(HomeTileBlob::new());
static DATING_APP_BLOB: SyncCell<DatingAppBlob> = SyncCell::new(DatingAppBlob::new());
static ROOT_BLOB: SyncCell<PesterRootBlob> = SyncCell::new(PesterRootBlob::new());

static HOME_TILE_STATIC: SyncCell<ParStructureStaticData<5>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_PESTER_TILE,
    struct_size: core::mem::size_of::<HomeTileData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(HomeTileData, cellphone_app_id) as u32,
        core::mem::offset_of!(HomeTileData, app_tiled_tex_id) as u32,
        core::mem::offset_of!(HomeTileData, is_app_enabled) as u32,
        core::mem::offset_of!(HomeTileData, notification_visible) as u32,
        core::mem::offset_of!(HomeTileData, trigger_pulse_anim) as u32,
    ],
});

static DATING_APP_STATIC: SyncCell<ParStructureStaticData<8>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_PESTER_DATING,
    struct_size: core::mem::size_of::<DatingAppData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(DatingAppData, back_prompt_text_label) as u32,
        core::mem::offset_of!(DatingAppData, profile_name_text) as u32,
        core::mem::offset_of!(DatingAppData, occupation_text) as u32,
        core::mem::offset_of!(DatingAppData, bio_text) as u32,
        core::mem::offset_of!(DatingAppData, matched_text) as u32,
        core::mem::offset_of!(DatingAppData, profile_tiled_tex_id) as u32,
        core::mem::offset_of!(DatingAppData, front_profile_tiled_tex_id) as u32,
        core::mem::offset_of!(DatingAppData, rear_profile_tiled_tex_id) as u32,
    ],
});

static ROOT_STATIC: SyncCell<ParStructureStaticData<2>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_ROOT_PESTER,
    struct_size: core::mem::size_of::<PesterRootData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(PesterRootData, home_tile) as u32,
        core::mem::offset_of!(PesterRootData, dating) as u32,
    ],
});

static OWN_ROOT_SP: SyncCell<SharedPtr16> = SyncCell::new(SharedPtr16 { ptr: 0, ctrl: 0 });

// =================================================================================================
// Public Lifecycle & Labels
// =================================================================================================

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Release);
    if !on {
        close_pester_state();
    }
}

#[inline]
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Acquire) && crate::is_enabled()
}

#[inline]
pub fn should_expose_pester() -> bool {
    is_enabled() && UNLOCKED_CACHED.load(Ordering::Acquire)
}

#[inline]
pub fn clear_tile_focus() {
    TILE_FOCUSED.store(false, Ordering::Release);
}

#[inline]
pub fn is_open() -> bool {
    VIEW_STATE.load(Ordering::Acquire) != PesterView::Closed as u8
}

#[inline]
pub fn wants_match_message_prompt() -> bool {
    VIEW_STATE.load(Ordering::Acquire) == PesterView::Matched as u8 && is_cellphone_active()
}

#[inline]
pub fn has_prompt_work() -> bool {
    wants_match_message_prompt() || PESTER_PROMPT_SHOWN.load(Ordering::Acquire) || crate::remove_prompt::has_work()
}

pub fn active_match_prompt_label() -> Option<String> {
    if !wants_match_message_prompt() {
        return None;
    }
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
    let p = &list[idx];
    Some(format!("在 WhatUp! 上私信 {}", p.display_name))
}

/// Runs safely on the game's script thread under `RVA_NATIVES_LOCK` (`undress.rs::hook_unlock`) to
/// show/hide the native `"Message <Name> on WhatUp!"` `CUiPrompt` on `SCRN_App_Dating_Match`.
pub fn pump_prompt_script_thread_locked() {
    crate::remove_prompt::pump_locked();
    if let Some(lbl) = active_match_prompt_label() {
        crate::prompt::set_phone_book_prompt(Some(&lbl));
        PESTER_PROMPT_SHOWN.store(true, Ordering::Release);
    } else if PESTER_PROMPT_SHOWN.swap(false, Ordering::AcqRel) {
        if !crate::fappages::wants_book_prompt() {
            crate::prompt::set_phone_book_prompt(None);
        }
    }
}

/// Release-armed latch for messaging a match on `SCRN_App_Dating_Match` (KB+M & Controller).
pub fn step_match_message_input(now_ms: u64, any_held: bool, any_pressed: bool, prompt_triggered: bool) -> bool {
    if !wants_match_message_prompt() {
        MSG_INPUT_ARMED.store(false, Ordering::Release);
        return false;
    }
    let opened_at = MATCH_OPENED_AT_MS.load(Ordering::Acquire);
    if now_ms.saturating_sub(opened_at) < 260 {
        return false;
    }
    if !MSG_INPUT_ARMED.load(Ordering::Acquire) {
        if !any_held {
            MSG_INPUT_ARMED.store(true, Ordering::Release);
        }
        return false;
    }
    if any_pressed || prompt_triggered {
        MSG_INPUT_ARMED.store(false, Ordering::Release);
        return true;
    }
    false
}

fn sync_roster_for_protagonist(is_lucia: bool) {
    LUCIA_MODE.store(is_lucia, Ordering::Release);
    ACTIVE_PROFILE_IDX.store(0, Ordering::Release);
    register_profile_labels(if is_lucia { &PESTER_MALE_PROFILES[..] } else { &PESTER_PROFILES[..] });
    load_profile_into_card(0);
}

pub fn register_profile_labels(list: &[PesterProfile]) {
    for (i, p) in list.iter().enumerate() {
        let idx = p.label_row(i);
        bbc_mods::pause_entries::set_label(TXT_PESTER_NAME_BASE + idx, Some(p.display_name_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_CARD_NAME_BASE + idx, Some(p.card_name_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_OCC_BASE + idx, Some(p.occupation_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_BIO_BASE + idx, Some(p.bio_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_MATCHED_BASE + idx, Some(p.matched_cstr));
    }
}

/// Registers all static Pester profile labels via `bbc_mods::pause_entries`.
pub fn register_labels() {
    bbc_mods::pause_entries::set_label(TXT_PESTER_APP_NAME, Some(c"Pester"));
    bbc_mods::pause_entries::set_label(TXT_PESTER_BACK, Some(c"返回"));
    sync_roster_for_protagonist(is_lucia_mode());
}

fn close_pester_state() {
    let was_open = VIEW_STATE.swap(PesterView::Closed as u8, Ordering::AcqRel) != PesterView::Closed as u8;
    PENDING_CARD_NOTIFY.store(false, Ordering::Release);
    PENDING_MATCH_NOTIFY.store(false, Ordering::Release);
    MSG_INPUT_ARMED.store(false, Ordering::Release);
    if was_open {
        tracing::info!("intimacy/pester: closed Pester app cleanly");
    }
}

// =================================================================================================
// DataModel Registration (Runs Once on the Xbox title UI Thread)
// =================================================================================================

fn get_ui_datamodel_mgr(b: usize) -> Option<usize> {
    let mgr = unsafe { rd::<usize>(b + RVA_UI_DATAMODEL_MGR_PTR)? };
    if !is_valid_ptr(mgr) {
        return None;
    }
    if unsafe { rd::<u8>(mgr + 0x82B10) } != Some(1) {
        return None;
    }
    Some(mgr)
}

unsafe fn register_par_structure<const N: usize>(
    b: usize,
    static_data: *mut ParStructureStaticData<N>,
    blob_ptr: *mut u8,
    rw_attr_ptr: usize,
) -> Option<usize> {
    unsafe {
        let count = core::ptr::read_unaligned(blob_ptr.add(1) as *const u16) as usize;
        debug_assert_eq!(count, N);
        for i in 0..count {
            let rel_off = core::ptr::read_unaligned(blob_ptr.add(3 + i * 2) as *const u16) as usize;
            core::ptr::write_unaligned(blob_ptr.add(rel_off) as *mut u64, rw_attr_ptr as u64);
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*static_data).blob_ptr), blob_ptr as usize);
    }
    let register_static: unsafe extern "win64" fn(usize, usize) -> usize =
        unsafe { core::mem::transmute(b + RVA_PAR_REGISTER_STATIC) };
    let par_struct = unsafe { register_static(static_data as usize, 0) };
    is_valid_ptr(par_struct).then_some(par_struct)
}

unsafe fn bind_and_register_node(
    b: usize,
    ui_mgr: usize,
    root_hash: u32,
    par_struct: usize,
    cpp_struct: usize,
    own_slot: *mut SharedPtr16,
) -> bool {
    let create_node: unsafe extern "win64" fn(*mut SharedPtr16, *const u32) =
        unsafe { core::mem::transmute(b + RVA_CREATE_PAR_DATAMODEL_NODE) };
    let mut sp = SharedPtr16::default();
    let hash_val = root_hash;
    unsafe { create_node(&mut sp, &hash_val) };
    if !is_valid_ptr(sp.ptr) || !is_valid_ptr(sp.ctrl) {
        return false;
    }

    let bind_node: unsafe extern "win64" fn(usize, usize, usize, u32) =
        unsafe { core::mem::transmute(b + RVA_PAR_DATAMODEL_BIND) };
    unsafe { bind_node(sp.ptr, cpp_struct, par_struct, 0) };
    unsafe { *own_slot = sp };

    let strong_ref = unsafe { &*((sp.ctrl + 8) as *const AtomicI32) };
    strong_ref.fetch_add(1, Ordering::AcqRel);
    let mut sp_iface = SharedPtr16 {
        ptr: sp.ptr + 8,
        ctrl: sp.ctrl,
    };
    let register_root: unsafe extern "win64" fn(usize, *mut SharedPtr16) =
        unsafe { core::mem::transmute(b + RVA_UI_DATAMODEL_REGISTER_ROOT) };
    unsafe { register_root(ui_mgr, &mut sp_iface) };
    true
}

pub fn ensure_registered_ui_thread() -> bool {
    if REGISTERED.load(Ordering::Acquire) {
        return true;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(ui_mgr) = get_ui_datamodel_mgr(b) else {
        return false;
    };
    let Some(par_mgr) = (unsafe { rd::<usize>(b + RVA_PAR_MANAGER_PTR) }) else {
        return false;
    };
    if !is_valid_ptr(par_mgr) {
        return false;
    }
    let rw_attr_ptr = b + RVA_PAR_ATTR_BINDING_RW;
    if unsafe { rd::<usize>(rw_attr_ptr) } != Some(b + RVA_PAR_ATTR_BINDING_RW_VTABLE) {
        if !LOGGED_REG_FAIL.swap(true, Ordering::Relaxed) {
            tracing::warn!("intimacy/pester: rw_attr vtable mismatch — aborting registration");
        }
        return false;
    }
    if REGISTERING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return REGISTERED.load(Ordering::Acquire);
    }

    let ok = unsafe {
        let Some(tile_ps) =
            register_par_structure(b, HOME_TILE_STATIC.get(), HOME_TILE_BLOB.get() as *mut u8, rw_attr_ptr)
        else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(dating_ps) = register_par_structure(
            b,
            DATING_APP_STATIC.get(),
            DATING_APP_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        let rb = ROOT_BLOB.get();
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*rb).m_home_tile.structure_ptr), tile_ps as u64);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*rb).m_dating.structure_ptr), dating_ps as u64);

        let Some(root_ps) = register_par_structure(b, ROOT_STATIC.get(), rb as *mut u8, rw_attr_ptr) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        bind_and_register_node(
            b,
            ui_mgr,
            HASH_ROOT_PESTER,
            root_ps,
            ROOT_DATA.get() as usize,
            OWN_ROOT_SP.get(),
        )
    };

    if ok {
        REGISTERED.store(true, Ordering::Release);
        tracing::info!("intimacy/pester: registered PesterRoot + UiDatingApp ({PROFILE_COUNT} Vice City profiles)");
    } else {
        tracing::warn!("intimacy/pester: failed to register PesterRoot DataModel");
    }
    REGISTERING.store(false, Ordering::Release);
    ok
}

fn notify_datamodel_property(path: &[u32]) {
    let b = base();
    if b == 0 || path.is_empty() {
        return;
    }
    let Some(ui_mgr) = get_ui_datamodel_mgr(b) else {
        return;
    };
    let mut pair = [0u32; 2];
    unsafe {
        let build_path: unsafe extern "win64" fn(*mut [u32; 2], *const u32, usize) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_BUILD_PATH);
        build_path(&mut pair, path.as_ptr(), path.len());
        let notify: unsafe extern "win64" fn(usize, *const [u32; 2]) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_NOTIFY_PROP);
        notify(ui_mgr, &pair);
    }
}

// =================================================================================================
// Native Hooks Called Cleanly From `phone.rs`
// =================================================================================================

/// Injects our native Pester `app_tile` onto Jason's smartphone home screen (alongside Fappages!).
pub unsafe fn inject_homescreen_tile(b: usize, creator: usize, container: usize) {
    TILE_FOCUSED.store(false, Ordering::Release);
    if !should_expose_pester() || !ensure_registered_ui_thread() {
        return;
    }
    use crate::vise_phone::{App, Place, place};
    if place(App::Pester) == Place::Native {
        unsafe { inject_tile(b, creator, container, HASH_FIELD_PESTER_TILE) };
    }
}

unsafe fn inject_tile(b: usize, creator: usize, container: usize, field: u32) {
    let count_before = unsafe { rd::<u32>(container + 0x16C).unwrap_or(0) };
    let mut ctx = PathDataContext {
        vtable: b + RVA_UI_PATH_DATA_CONTEXT_VTABLE,
        refcount: 1,
        _pad: 0,
        path: UiDataModelPathBuf::pair(HASH_ROOT_PESTER, field),
    };
    ctx.path.fix_span_ptr();
    let desc = UiItemDesc {
        _unused: [0; 3],
        data_context: (&ctx as *const PathDataContext) as usize,
        template_hash: 0, // DefaultType = phone/app_homescreen/controls/app_tile
        _pad: 0,
        is_selected: 0,
        _pad2: [0; 7],
    };
    let create_item: unsafe extern "win64" fn(usize, usize, *const UiItemDesc, u32) =
        unsafe { core::mem::transmute(b + RVA_UI_ITEM_CREATOR_CREATE_ITEM) };
    unsafe { create_item(creator, container, &desc, count_before) };
    let count_after = unsafe { rd::<u32>(container + 0x16C).unwrap_or(0) };
    tracing::info!("intimacy/pester: injected native home screen tile {field:#010x} (count {count_before} -> {count_after})");
}

#[inline]
fn is_pester_dating_prop(prop_hash: u32) -> bool {
    matches!(
        prop_hash,
        HASH_BACK_PROMPT_TEXT_LABEL
            | HASH_PROFILE_NAME_TEXT
            | HASH_OCCUPATION_TEXT
            | HASH_BIO_TEXT
            | HASH_MATCHED_TEXT
            | HASH_PROFILE_TILED_TEX_ID
            | HASH_FRONT_PROFILE_TILED_TEX_ID
            | HASH_REAR_PROFILE_TILED_TEX_ID
    )
}

/// Called from `phone.rs::hook_ui_datamodel_path_canonicalize`.
/// While Pester is open (`VIEW_STATE != Closed`), redirects `UiDatingApp.<prop>` to
/// `[PesterRoot, _dating, <prop>]` symmetrically for link & unlink.
pub unsafe fn maybe_redirect_dating_path(path_ptr: usize) -> bool {
    if !is_open() || !should_expose_pester() || !is_valid_ptr(path_ptr) {
        return false;
    }
    let Some(span_ptr) = (unsafe { rd::<usize>(path_ptr) }) else {
        return false;
    };
    let Some(span_len) = (unsafe { rd::<usize>(path_ptr + 0x08) }) else {
        return false;
    };
    if span_len != 2 || !is_valid_ptr(span_ptr) {
        return false;
    }
    let Some(h0) = (unsafe { rd::<u32>(span_ptr) }) else {
        return false;
    };
    if h0 != HASH_UI_DATING_APP {
        return false;
    }
    let Some(h1) = (unsafe { rd::<u32>(span_ptr + 4) }) else {
        return false;
    };
    if !is_pester_dating_prop(h1) || !ensure_registered_ui_thread() {
        return false;
    }

    unsafe {
        let hashes_ptr = (path_ptr + 0x10) as *mut u32;
        core::ptr::write(hashes_ptr.add(0), HASH_ROOT_PESTER);
        core::ptr::write(hashes_ptr.add(1), HASH_FIELD_DATING);
        core::ptr::write(hashes_ptr.add(2), h1);
        core::ptr::write(path_ptr as *mut usize, hashes_ptr as usize);
        core::ptr::write((path_ptr + 0x08) as *mut usize, 3usize);
        core::ptr::write((path_ptr + 0xD0) as *mut i32, 3i32);
    }

    if LOGGED_REDIRECTS.load(Ordering::Relaxed) < 32 {
        LOGGED_REDIRECTS.fetch_add(1, Ordering::Relaxed);
        tracing::info!("intimacy/pester: routed UiDatingApp.{h1:#010x} -> PesterRoot._dating.{h1:#010x}");
    }
    true
}

/// Fork: what `photos` knows the picture of `p` as.
fn photo_id(p: &PesterProfile) -> u64 {
    crate::men_photos::card_of(p.display_name, p.portrait_tex_id)
}

fn load_profile_into_card(idx: usize) {
    let list = active_profiles();
    let idx = idx % list.len();
    let p = &list[idx];
    let rear_tex = if is_lucia_mode() { TEX_CONTACT_LUCIA } else { TEX_CONTACT_JASON };
    ACTIVE_PROFILE_IDX.store(idx as i32, Ordering::Release);
    // Fork: the men may have a photo of their own.
    let photo = or_stock(crate::photos::show(photo_id(p), photo_id(&list[next_card(idx, &list)])), p.portrait_tex_id);
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.dating.back_prompt_text_label = TXT_PESTER_BACK;
        let row = p.label_row(idx);
        root.dating.profile_name_text = TXT_PESTER_CARD_NAME_BASE + row;
        root.dating.occupation_text = TXT_PESTER_OCC_BASE + row;
        root.dating.bio_text = TXT_PESTER_BIO_BASE + row;
        root.dating.matched_text = TXT_PESTER_MATCHED_BASE + row;
        root.dating.profile_tiled_tex_id = photo;
        root.dating.front_profile_tiled_tex_id = photo;
        root.dating.rear_profile_tiled_tex_id = rear_tex;
    }
    PENDING_CARD_NOTIFY.store(true, Ordering::Release);
}

/// Fork: the photo of the card on screen arrived after the card.
fn refresh_card_photo() {
    if !is_open() {
        return;
    }
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
    let photo = or_stock(crate::photos::picture(photo_id(&list[idx])), list[idx].portrait_tex_id);
    unsafe {
        let dating = &mut (*ROOT_DATA.get()).dating;
        if dating.profile_tiled_tex_id == photo {
            return;
        }
        dating.profile_tiled_tex_id = photo;
        dating.front_profile_tiled_tex_id = photo;
    }
    PENDING_CARD_NOTIFY.store(true, Ordering::Release);
    if VIEW_STATE.load(Ordering::Acquire) == PesterView::Matched as u8 {
        PENDING_MATCH_NOTIFY.store(true, Ordering::Release);
    }
}

#[inline]
fn is_exit_event_hash(h: u32) -> bool {
    matches!(h, EV_EXIT_CI | EV_EXIT_CS | EV_TEMP_EXIT_CI | EV_TEMP_EXIT_CS)
}

#[inline]
fn is_like_event_hash(h: u32) -> bool {
    matches!(h, EV_LIKE_CI | EV_LIKE_CS)
}

#[inline]
fn is_dislike_event_hash(h: u32) -> bool {
    matches!(h, EV_DISLIKE_CI | EV_DISLIKE_CS)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SwipeAction {
    Ignore,
    Like,
    Dislike,
    Exit,
}

#[inline]
pub fn is_own_app(app_id: u32) -> bool {
    app_id == PESTER_APP_ID
}

/// Fork: cards whose model the game marks as a child are passed over.
fn next_card(cur: usize, list: &[PesterProfile]) -> usize {
    let len = list.len();
    (1..=len).map(|n| (cur + n) % len).find(|&i| card_allowed(&list[i])).unwrap_or(cur)
}

fn card_allowed(p: &PesterProfile) -> bool {
    p.model_key == 0 || crate::adult::model_key_ok(p.model_key, "dating card")
}

/// Pure classifier for `app_dating_main` (`PesterView::Swiping`) events (unit-tested offline).
fn classify_swipe_event(event_hash: u32, hash_param: u32) -> SwipeAction {
    if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
        return SwipeAction::Exit;
    }
    if is_like_event_hash(hash_param) || is_like_event_hash(event_hash) {
        return SwipeAction::Like;
    }
    if is_dislike_event_hash(hash_param) || is_dislike_event_hash(event_hash) {
        return SwipeAction::Dislike;
    }
    SwipeAction::Ignore
}

fn open_deck() -> bool {
    TILE_FOCUSED.store(false, Ordering::Release);
    crate::fappages::set_custom_home_banner(None);
    let list = active_profiles();
    let cur = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
    let cur = if card_allowed(&list[cur]) { cur } else { next_card(cur, &list) };
    load_profile_into_card(cur);
    VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
    let ok = request_cellphone_transition(TRANS_TO_APP_DATING);
    tracing::info!(
        "intimacy/pester: launched Pester dating app on profile #{cur} '{}' via to_app_dating (ok={ok})",
        list[cur].display_name
    );
    ok
}

/// Fork: the player opened Pester from VISE's home screen page.
pub fn open_from_vise() {
    if !should_expose_pester() || is_open() || crate::fappages::is_open() || !REGISTERED.load(Ordering::Acquire) {
        tracing::warn!("intimacy/pester: VISE tile pressed, but Pester cannot open now");
        return;
    }
    // The press that opened the app must not also like the first card.
    SWIPE_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
    if !open_deck() {
        close_pester_state();
    }
}

/// Handles `CELLPHONE` channel `UIScriptEvent`s for Pester home tile, swipe deck, and match screen.
/// Returns `true` if the event was consumed by Pester (caller should NOT pass it to vanilla).
pub fn handle_cellphone_event(event_hash: u32, hash_param: u32) -> bool {
    if !should_expose_pester() {
        return false;
    }

    let view = VIEW_STATE.load(Ordering::Acquire);

    // 1. Home screen focus & launch for our Pester tile (`PESTER_APP_ID`)
    if view == PesterView::Closed as u8 {
        if event_hash == EV_TYPE_ITEM_FOCUSED {
            if is_own_app(hash_param) {
                crate::fappages::clear_tile_focus();
                TILE_FOCUSED.store(true, Ordering::Release);
                crate::fappages::set_custom_home_banner(Some(TXT_PESTER_APP_NAME));
                tracing::info!("intimacy/pester: home screen tile focused (Pester) -> refreshing native app name banner");
                return true;
            } else if TILE_FOCUSED.swap(false, Ordering::AcqRel) {
                // Only clear banner if focus did not jump directly to Fappages (Fappages will set its own banner).
                if hash_param != crate::fappages::FAPPAGES_APP_ID {
                    crate::fappages::set_custom_home_banner(None);
                }
            }
            return false;
        }
        let is_launch = hash_param == EV_LAUNCH_FOCUSED_CI
            || hash_param == EV_LAUNCH_FOCUSED_CS
            || event_hash == EV_LAUNCH_FOCUSED_CI
            || event_hash == EV_LAUNCH_FOCUSED_CS;
        let is_direct_click = event_hash == EV_TYPE_ITEM_SELECTED && is_own_app(hash_param);
        if (is_launch && TILE_FOCUSED.load(Ordering::Acquire)) || is_direct_click {
            if ensure_registered_ui_thread() {
                open_deck();
                return true;
            }
        }
        return false;
    }

    // 2. Inside Pester Swipe Deck (`app_dating_main`)
    if view == PesterView::Swiping as u8 {
        let list = active_profiles();
        let cur = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
        match classify_swipe_event(event_hash, hash_param) {
            SwipeAction::Dislike => {
                let next = next_card(cur, &list);
                load_profile_into_card(next);
                tracing::info!(
                    "intimacy/pester: DISLIKE '{}' -> showing profile #{next} '{}'",
                    list[cur].display_name,
                    list[next].display_name
                );
                return true;
            }
            SwipeAction::Like => {
                let now = crate::now_ms();
                if now.saturating_sub(SWIPE_RETURNED_AT_MS.load(Ordering::Acquire)) < 250 {
                    return true;
                }
                if list[cur].model_key == 0 || !card_allowed(&list[cur]) {
                    return true; // "nobody yet" card
                }
                load_profile_into_card(cur);
                PENDING_MATCH_NOTIFY.store(true, Ordering::Release);
                MATCH_OPENED_AT_MS.store(now, Ordering::Release);
                MSG_INPUT_ARMED.store(false, Ordering::Release);
                VIEW_STATE.store(PesterView::Matched as u8, Ordering::Release);
                let ok = request_cellphone_transition(TRANS_TO_DATING_APP_MATCH);
                tracing::info!(
                    "intimacy/pester: IT'S A MATCH with #{cur} '{}' -> to_dating_app_match (ok={ok})",
                    list[cur].display_name
                );
                return true;
            }
            SwipeAction::Exit => {
                close_pester_state();
                let ok = request_cellphone_transition(TRANS_EXIT_APP);
                tracing::info!("intimacy/pester: exited Pester swipe deck -> exit_app (ok={ok})");
                return true;
            }
            SwipeAction::Ignore => {
                if LOGGED_UNHANDLED.fetch_add(1, Ordering::Relaxed) < 24 {
                    tracing::info!(
                        "intimacy/pester: swiping unhandled event ev={event_hash:#010x} param={hash_param:#010x}"
                    );
                }
                return false;
            }
        }
    }

    // 3. Inside Pester Match Screen (`app_dating_match`)
    if view == PesterView::Matched as u8 {
        if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
            MSG_INPUT_ARMED.store(false, Ordering::Release);
            SWIPE_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
            let list = active_profiles();
            let cur = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
            let next = next_card(cur, &list);
            load_profile_into_card(next);
            VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
            // Verified in `d24831fcada6f813.zmt`: `app_dating_match`'s LinkMap maps `to_dating_app_match` -> `^` (`app_dating_main`).
            let ok = request_cellphone_transition(TRANS_TO_DATING_APP_MATCH);
            tracing::info!(
                "intimacy/pester: back from match screen -> returning to swipe deck on #{next} '{}' (ok={ok})",
                list[next].display_name
            );
            return true;
        }
        return false;
    }

    false
}

/// Called from `lib.rs::tick_frame` when the player activates `"Message <Name> on WhatUp!"`
/// on `SCRN_App_Dating_Match`. Closes Pester cleanly and opens their free WhatUp! chatroom!
pub fn on_match_message_triggered() {
    if VIEW_STATE.load(Ordering::Acquire) != PesterView::Matched as u8 {
        return;
    }
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
    if list[idx].model_key == 0 {
        return; // Fork: she was deleted while her match was on screen.
    }
    close_pester_state();
    crate::phone::open_pester_match_chat(idx);
    tracing::info!(
        "intimacy/pester: 'Message on WhatUp!' triggered for match #{idx} '{}' -> opening native WhatUp! chat",
        list[idx].display_name
    );
}

/// Per-frame main-thread tick (called right after `fappages::tick()`).
pub fn tick() {
    if !is_enabled() {
        UNLOCKED_CACHED.store(false, Ordering::Release);
        close_pester_state();
        return;
    }

    let player_ped = local_player_ped().filter(|&p| is_ped_live(p));
    let protag = player_ped.and_then(|_| active_protagonist());
    let unlocked = protag.is_some() && !is_on_mission();
    if let Some(p) = protag {
        let want_lucia = p == ActiveProtagonist::Lucia;
        if want_lucia != LUCIA_MODE.load(Ordering::Acquire) {
            close_pester_state();
            sync_roster_for_protagonist(want_lucia);
            tracing::info!(
                "intimacy/pester: switched active roster -> {} ({} profiles)",
                if want_lucia { "Lucia (Men)" } else { "Jason (Women)" },
                active_profiles().len(),
            );
        }
    }
    let prev = UNLOCKED_CACHED.swap(unlocked, Ordering::AcqRel);
    if unlocked != prev {
        tracing::info!("intimacy/pester: gate state -> unlocked={unlocked}");
    }
    if !unlocked {
        TILE_FOCUSED.store(false, Ordering::Release);
        close_pester_state();
        return;
    }

    if !is_cellphone_active() {
        if TILE_FOCUSED.swap(false, Ordering::AcqRel) {
            crate::fappages::set_custom_home_banner(None);
        }
        if is_open() {
            close_pester_state();
        }
    }

    if crate::photos::enabled() {
        refresh_card_photo();
    }
    if PENDING_CARD_NOTIFY.swap(false, Ordering::AcqRel) && is_open() {
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_PROFILE_TILED_TEX_ID]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_PROFILE_NAME_TEXT]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_OCCUPATION_TEXT]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_BIO_TEXT]);
    }
    if PENDING_MATCH_NOTIFY.swap(false, Ordering::AcqRel) && is_open() {
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_FRONT_PROFILE_TILED_TEX_ID]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_REAR_PROFILE_TILED_TEX_ID]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_MATCHED_TEXT]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joaat_cs(s: &str) -> u32 {
        let mut h = 0u32;
        for &b in s.as_bytes() {
            h = h.wrapping_add(b as u32);
            h = h.wrapping_add(h << 10);
            h ^= h >> 6;
        }
        h = h.wrapping_add(h << 3);
        h ^= h >> 11;
        h = h.wrapping_add(h << 15);
        h
    }

    fn joaat_ci(s: &str) -> u32 {
        joaat_cs(&s.to_ascii_lowercase())
    }

    #[test]
    fn pester_datamodel_and_transition_hashes_match_verified_game_strings() {
        assert_eq!(HASH_UI_DATING_APP, joaat_cs("UiDatingApp"));
        assert_eq!(HASH_BACK_PROMPT_TEXT_LABEL, joaat_cs("_backPromptTextLabel"));
        assert_eq!(HASH_PROFILE_NAME_TEXT, joaat_cs("_profileNameText"));
        assert_eq!(HASH_OCCUPATION_TEXT, joaat_cs("_occupationText"));
        assert_eq!(HASH_BIO_TEXT, joaat_cs("_bioText"));
        assert_eq!(HASH_MATCHED_TEXT, joaat_cs("_matchedText"));
        assert_eq!(HASH_PROFILE_TILED_TEX_ID, joaat_cs("_profileTiledTextureId"));
        assert_eq!(HASH_FRONT_PROFILE_TILED_TEX_ID, joaat_cs("_frontProfileTiledTextureId"));
        assert_eq!(HASH_REAR_PROFILE_TILED_TEX_ID, joaat_cs("_rearProfileTiledTextureId"));
        assert_eq!(HASH_ROOT_PESTER, joaat_cs("PesterRoot"));
        assert_eq!(HASH_STRUCT_PESTER_TILE, joaat_cs("PesterHomeTile"));
        assert_eq!(HASH_STRUCT_PESTER_DATING, joaat_cs("PesterDatingApp"));
        assert_eq!(HASH_FIELD_PESTER_TILE, joaat_cs("_pesterTile"));
        assert_eq!(HASH_FIELD_DATING, joaat_cs("_dating"));
        assert_eq!(PESTER_APP_ID, joaat_ci("PESTER"));
        assert_eq!(TRANS_TO_APP_DATING, joaat_ci("to_app_dating"));
        assert_eq!(TRANS_TO_DATING_APP_MATCH, joaat_ci("to_dating_app_match"));
        assert_eq!(TRANS_EXIT_APP, joaat_ci("exit_app"));
        assert_eq!(EV_LIKE_CI, joaat_ci("LIKE"));
        assert_eq!(EV_LIKE_CS, joaat_cs("LIKE"));
        assert_eq!(EV_DISLIKE_CI, joaat_ci("DISLIKE"));
        assert_eq!(EV_DISLIKE_CS, joaat_cs("DISLIKE"));
        assert_ne!(PESTER_APP_ID, crate::fappages::FAPPAGES_APP_ID);
    }

    #[test]
    fn swipe_classifier_handles_like_dislike_and_exit_cleanly() {
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, EV_LIKE_CI), SwipeAction::Like);
        assert_eq!(classify_swipe_event(EV_LIKE_CS, 0), SwipeAction::Like);
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, EV_DISLIKE_CI), SwipeAction::Dislike);
        assert_eq!(classify_swipe_event(EV_DISLIKE_CS, 0), SwipeAction::Dislike);
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, EV_EXIT_CI), SwipeAction::Exit);
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, 0x1234_5678), SwipeAction::Ignore);
    }

    #[test]
    fn all_50_pester_profiles_are_free_and_unique() {
        assert_eq!(PESTER_PROFILES.len(), PROFILE_COUNT);
        assert_eq!(PROFILE_COUNT, 50);
        let mut seen_photos = std::collections::HashSet::new();
        let mut seen_outfits = std::collections::HashSet::new();
        let mut seen_names = std::collections::HashSet::new();
        let mut seen_labels = std::collections::HashSet::new();
        // Ensure zero overlap with Fappages' 10 dancers
        for esc in &crate::fappages::FAPPAGES_ADS {
            if let Some(oid) = esc.outfit_id {
                seen_outfits.insert((esc.model_key, oid));
            }
            seen_names.insert(esc.display_name);
        }
        for (i, p) in PESTER_PROFILES.iter().enumerate() {
            assert_ne!(p.model_key, 0, "profile {i} missing model_key");
            assert!(p.outfit_id.is_some(), "profile {i} missing outfit_id");
            assert!(seen_photos.insert(p.portrait_tex_id), "duplicate portrait tex on profile {i}");
            assert!(
                seen_outfits.insert((p.model_key, p.outfit_id.unwrap())),
                "duplicate ped/outfit on profile {i} '{}'",
                p.display_name
            );
            assert!(seen_names.insert(p.display_name), "duplicate name on profile {i} '{}'", p.display_name);
            let idx = i as u32;
            for lbl in [
                TXT_PESTER_NAME_BASE + idx,
                TXT_PESTER_CARD_NAME_BASE + idx,
                TXT_PESTER_OCC_BASE + idx,
                TXT_PESTER_BIO_BASE + idx,
                TXT_PESTER_MATCHED_BASE + idx,
            ] {
                assert!(seen_labels.insert(lbl), "duplicate label hash {lbl:#x} on profile {i}");
            }
            let spec = p.to_companion_spec(i);
            assert_eq!(spec.rate_usd, 0, "Pester date {} must be free ($0)", p.display_name);
            assert!(!spec.is_mandy_bootycall);
            assert!(!spec.requires_pipework);
        }
        assert_eq!(PESTER_MALE_PROFILES.len(), MALE_PROFILE_COUNT);
        let mut seen_male_outfits = std::collections::HashSet::new();
        for (i, p) in PESTER_MALE_PROFILES.iter().enumerate() {
            assert_ne!(p.model_key, 0, "male profile {i} missing model_key");
            assert_ne!(p.portrait_tex_id, 0, "male profile {i} missing portrait");
            assert!(p.outfit_id.is_some(), "male profile {i} missing outfit_id");
            assert!(
                seen_male_outfits.insert((p.model_key, p.outfit_id.unwrap())),
                "duplicate male ped/outfit on profile {i}"
            );
            let prof = PESTER_MALE_NUDE_PROFILES[i];
            assert!(!prof.is_jason && prof.genitals != 0, "male profile {i} missing male genital profile");
        }
    }

    /// Fork: card, match and chat with the photos on, then with them off.
    #[test]
    fn photo_on_card_match_and_chat() {
        crate::photos::sim("pester::tests::photo_on_card_match_and_chat", || {
            use crate::photos;
            unsafe extern "C" fn take(_: *mut std::ffi::c_void, name: *const i8, _: u32, _: u32, _: *const u8, _: usize, key: *mut u64) -> i32 {
                unsafe { *key = 0xABCD_0000 + *name.add(std::ffi::CStr::from_ptr(name).count_bytes() - 1) as u64 };
                0
            }
            let card = || unsafe {
                let d = &(*ROOT_DATA.get()).dating;
                assert_eq!(d.profile_tiled_tex_id, d.front_profile_tiled_tex_id);
                d.profile_tiled_tex_id
            };
            let stock = PESTER_PROFILES[4].portrait_tex_id;
            photos::use_test_folder(&[]);
            crate::vise_phone::set_picture_api(Some(take));
            load_profile_into_card(4);
            assert_eq!(card(), stock, "off");
            photos::set_enabled(true);
            load_profile_into_card(4);
            VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
            assert_eq!(card(), stock, "the game's picture until ours is there");
            PENDING_CARD_NOTIFY.store(false, Ordering::Release);
            assert!(photos::wait_for(|| photos::picture(stock) != stock));
            refresh_card_photo();
            let photo = card();
            assert_eq!(photo >> 16, 0xABCD);
            assert!(PENDING_CARD_NOTIFY.swap(false, Ordering::AcqRel), "the phone is told");
            refresh_card_photo();
            assert!(!PENDING_CARD_NOTIFY.load(Ordering::Acquire), "once");
            // A like loads the same card again.
            load_profile_into_card(4);
            VIEW_STATE.store(PesterView::Matched as u8, Ordering::Release);
            assert_eq!(card(), photo);
            on_match_message_triggered();
            assert_eq!(crate::phone::chat_pictures(), (photo, photo));
            for i in 5..20 {
                load_profile_into_card(i);
                let tex = PESTER_PROFILES[i].portrait_tex_id;
                assert!(photos::wait_for(|| photos::picture(tex) != tex));
                assert_ne!(photos::picture(tex), photo, "card {i} took the chat's picture");
            }
        });
    }

    /// Fork: Lucia's cards, match and chat with the men's photos on, then with them off.
    #[test]
    fn the_men_on_card_match_and_chat() {
        crate::men_photos::sim("pester::tests::the_men_on_card_match_and_chat", || {
            use crate::{men_photos, photos};
            let card = || unsafe {
                let d = &(*ROOT_DATA.get()).dating;
                assert_eq!(d.profile_tiled_tex_id, d.front_profile_tiled_tex_id);
                (d.profile_tiled_tex_id, d.profile_name_text, d.bio_text)
            };
            men_photos::use_test_archive();
            photos::start();
            LUCIA_MODE.store(true, Ordering::Release);
            let stock = |i: usize| PESTER_MALE_PROFILES[i].portrait_tex_id;
            for i in 0..MALE_PROFILE_COUNT {
                load_profile_into_card(i);
                refresh_card_photo();
                assert_eq!(card().0, stock(i), "off");
            }
            men_photos::set_enabled(true);
            VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
            let mut seen = std::collections::HashSet::new();
            for i in 0..MALE_PROFILE_COUNT {
                load_profile_into_card(i);
                let texts = (card().1, card().2);
                assert!(card().0 == stock(i) || photos::drawn(card().0).is_some(), "never a number of ours");
                assert!(photos::wait_for(|| {
                    refresh_card_photo();
                    card().0 != stock(i)
                }));
                assert_eq!((card().1, card().2), texts);
                seen.insert(photos::drawn(card().0).expect("in VISE"));
            }
            assert_eq!(seen.len(), MALE_PROFILE_COUNT);
            // Devon: card, match, chat.
            load_profile_into_card(1);
            assert!(photos::wait_for(|| {
                refresh_card_photo();
                card().0 != stock(1)
            }));
            let devon = photos::drawn(card().0).unwrap();
            let id = men_photos::round_of("Devon", stock(1));
            assert!(photos::wait_for(|| photos::picture(id) != id));
            VIEW_STATE.store(PesterView::Matched as u8, Ordering::Release);
            on_match_message_triggered();
            let chat = crate::phone::chat_pictures();
            assert_eq!((chat.0, photos::drawn(chat.0).unwrap()[..3].to_vec()), (chat.1, devon[..3].to_vec()));
            // Off while the card is on screen.
            VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
            men_photos::set_enabled(false);
            refresh_card_photo();
            assert_eq!(card().0, stock(1));
            // Marcus has no small photo: the game's own in the chat.
            men_photos::set_enabled(true);
            let marcus = PESTER_MALE_PROFILES.iter().position(|p| p.display_name == "Marcus").unwrap();
            load_profile_into_card(marcus);
            VIEW_STATE.store(PesterView::Matched as u8, Ordering::Release);
            on_match_message_triggered();
            assert_eq!(crate::phone::chat_pictures(), (stock(marcus), stock(marcus)));
        });
    }
}
