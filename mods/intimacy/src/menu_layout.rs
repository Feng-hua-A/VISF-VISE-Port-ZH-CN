//! Fork: where each row of the mod goes in Pause > VISF Settings. The names and help texts of the rows are where they
//! are registered (`register_switches`).

use bbc_mods::switches::{Layout, Tabs};

/// `true` puts everything in one page with the same titles, in case the tabs do not work in some version of the game.
const ONE_PAGE: bool = false;

pub const LAYOUT: Layout = Layout { group: "Intimacy", tabs: TABS, one_page: ONE_PAGE, hidden: of_the_other_device, help: help_now };

/// The keybinds of the device that "Show" is not on.
fn of_the_other_device(key: &str) -> bool {
    if crate::device_view_get() == 0 {
        key.starts_with("intimacy.pad_") || key == "intimacy.controller_swap"
    } else {
        key.starts_with("intimacy.key_")
    }
}

/// The help texts that name keys: with the ones set now, of the device used last.
fn help_now(key: &str) -> Option<String> {
    use crate::keybinds::{Action, PadAction};
    let kbm = crate::is_kbm_input_active();
    let binds = crate::keybinds::current();
    let name = |a: Action, p: PadAction| {
        let name = if kbm { binds.get(a).format_ini().replace(", ", " 或 ") } else { binds.get_pad(p).format_display() };
        if name == "None" { "未绑定".to_owned() } else { name }
    };
    Some(match key {
        "intimacy.enabled" => format!(
            "总开关：开启或关闭整个 VISF 模组。{}：立即与附近角色开始场景；{}：结束场景。可在「按键」分页修改。",
            name(Action::QuickStart, PadAction::QuickStart),
            name(Action::EndScene, PadAction::EndScene),
        ),
        "intimacy.escort_dance" => {
            // What the code really looks at: the first key, or the usual button if the file has one a row cannot have.
            let (twerk, focus) = if kbm {
                ("T", binds.get(Action::FocusUse).0.format_ini())
            } else {
                ("LB+方向键下", crate::keybinds::pad_btn_to_display_name(crate::keybinds::focus_pad_buttons()[0]).to_owned())
            };
            let focus = if focus == "None" { "未绑定".to_owned() } else { focus };
            format!("允许露西亚、曼迪与魏琪跳钢管舞，或步行时随时跳电臀舞：按 {twerk}，或空手按住瞄准键再按 {focus}。")
        }
        "intimacy.erect_pose" => format!(
            "场景进行中自动启用男性角色生理姿态。{}：向上微调角度；{}：向下微调角度。",
            name(Action::ErectUp, PadAction::ErectUp),
            name(Action::ErectDown, PadAction::ErectDown),
        ),
        crate::climax_fluid_probe::KEY => {
            let key = binds.get(Action::Fluid);
            let shortcut = if key.is_none() { "未绑定".to_owned() } else { key.format_ini().replace(", ", " 或 ") };
            format!("场景中按住快捷键触发男性体液特效。默认开启。键盘快捷键：{shortcut}，可在「按键」分页修改。")
        }
        "intimacy.scene_camera" => format!(
            "场景中可在自由环绕、第一人称与电影近景镜头间切换。快捷键：{}。",
            name(Action::CycleCamera, PadAction::CycleCamera),
        ),
        _ => return None,
    })
}

const TABS: Tabs = &[
    (
        "常规",
        &[
            (
                "模组开关",
                &[
                    "intimacy.enabled",
                    "intimacy.pause_menu",
                ],
            ),
            (
                "手柄反馈",
                &[
                    "intimacy.rumble_level",
                    "intimacy.ds_haptics",
                    "intimacy.ds_triggers",
                ],
            ),
        ],
    ),
    (
        "约会",
        &[
            (
                "搭讪调情",
                &[
                    "intimacy.flirt",
                    "intimacy.flirt_difficulty",
                    "intimacy.flirt_hold",
                    "intimacy.street_follow",
                    "intimacy.talk_text_size",
                ],
            ),
            (
                "瞄准互动",
                &[
                    "intimacy.focus_prompts",
                    "intimacy.focus_direct",
                ],
            ),
            (
                "安全屋与伴侣",
                &[
                    "intimacy.partner_prompts",
                    "intimacy.safehouse_interactions",
                ],
            ),
            (
                "同伴管理",
                &[
                    "intimacy.modal_names",
                    "intimacy.dismiss_all_followers",
                ],
            ),
        ],
    ),
    (
        "兼职",
        &[
            (
                "露西亚兼职",
                &[
                    "intimacy.escort_dance",
                    "intimacy.escort_solicit",
                    "intimacy.strip_club_job",
                    "intimacy.lucia_fappages_mode",
                ],
            ),
        ],
    ),
    (
        "手机",
        &[
            (
                "联系人",
                &[
                    "intimacy.strangers",
                ],
            ),
            (
                "消息通知",
                &[
                    "intimacy.phone_notices",
                    "intimacy.contact_texts",
                ],
            ),
            (
                "头像照片",
                &[
                    "intimacy.pester_photos",
                    "intimacy.pester_men_photos",
                ],
            ),
            (
                "清理数据",
                &[
                    "intimacy.strangers.delete_all",
                ],
            ),
        ],
    ),
    (
        "场景",
        &[
            (
                "动作与对齐",
                &[
                    "intimacy.pack",
                    "intimacy.auto_size_align",
                    "intimacy.free_scene_movement",
                    "intimacy.enable_trio",
                ],
            ),
            (
                "身体与物理",
                &[
                    "intimacy.auto_undress",
                    "intimacy.clothes_guard",
                    "intimacy.erect_pose",
                    "intimacy.breast_physics",
                    "intimacy.butt_physics",
                    crate::climax_fluid_probe::KEY,
                ],
            ),
            (
                "界面与镜头",
                &[
                    "intimacy.scene_camera",
                    "intimacy.scene_panel",
                    "intimacy.scene_panel.controls",
                    "intimacy.scene_prompts",
                    "intimacy.scene_toasts",
                ],
            ),
            (
                "场景结束后",
                &[
                    "intimacy.scene_refill",
                ],
            ),
        ],
    ),
    (
        "按键",
        &[
            (
                "显示设备",
                &[
                    "intimacy.device_view",
                ],
            ),
            (
                "键盘与鼠标",
                &[
                    "intimacy.key_preset",
                ],
            ),
            (
                "手柄",
                &[
                    "intimacy.controller_swap",
                ],
            ),
            (
                "瞄准人物时",
                &[
                    "intimacy.key_focus_use",
                    "intimacy.key_focus_second",
                    "intimacy.key_focus_send_home",
                    "intimacy.pad_focus_use",
                    "intimacy.pad_focus_second",
                    "intimacy.pad_focus_send_home",
                ],
            ),
            (
                "非场景状态",
                &[
                    "intimacy.key_quick_start",
                    "intimacy.key_spend_time",
                    "intimacy.key_send_home",
                    "intimacy.pad_quick_start",
                    "intimacy.pad_spend_time",
                    "intimacy.pad_send_home",
                ],
            ),
            (
                "场景进行中",
                &[
                    "intimacy.key_end_scene",
                    "intimacy.key_next_stage",
                    "intimacy.key_prev_stage",
                    "intimacy.key_next_pack",
                    "intimacy.key_prev_pack",
                    "intimacy.key_speed_up",
                    "intimacy.key_speed_down",
                    "intimacy.key_cycle_outfit",
                    "intimacy.key_erect_up",
                    "intimacy.key_erect_down",
                    "intimacy.key_fold_panel",
                    "intimacy.key_fluid",
                    "intimacy.pad_end_scene",
                    "intimacy.pad_next_stage",
                    "intimacy.pad_prev_stage",
                    "intimacy.pad_next_pack",
                    "intimacy.pad_prev_pack",
                    "intimacy.pad_speed_up",
                    "intimacy.pad_speed_down",
                    "intimacy.pad_cycle_outfit",
                ],
            ),
            (
                "镜头控制",
                &[
                    "intimacy.key_cycle_camera",
                    "intimacy.key_cam_pitch_up",
                    "intimacy.key_cam_pitch_down",
                    "intimacy.key_cam_yaw_left",
                    "intimacy.key_cam_yaw_right",
                    "intimacy.key_cam_zoom_in",
                    "intimacy.key_cam_zoom_out",
                    "intimacy.pad_cycle_camera",
                ],
            ),
            (
                "位置调整",
                &[
                    "intimacy.key_move_mod",
                    "intimacy.key_nudge_target",
                    "intimacy.key_nudge_left",
                    "intimacy.key_nudge_right",
                    "intimacy.key_nudge_forward",
                    "intimacy.key_nudge_back",
                    "intimacy.key_nudge_up",
                    "intimacy.key_nudge_down",
                    "intimacy.key_nudge_rot_left",
                    "intimacy.key_nudge_rot_right",
                    "intimacy.key_nudge_reset",
                    "intimacy.pad_move_mod",
                ],
            ),
        ],
    ),
];
