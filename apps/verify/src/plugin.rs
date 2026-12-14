macro_rules! plugin_files {
    ($($path:literal),+ $(,)?) => {
        pub const FILES: &[(&str, &[u8])] = &[
            $(($path, include_bytes!(concat!("../plugin/", $path)))),+
        ];
    };
}

plugin_files!(
    ".claude-plugin/plugin.json",
    "hooks/guard.sh",
    "hooks/hooks.json",
    "hooks/reminder.sh",
    "skills/folio-verify/SKILL.md",
);
