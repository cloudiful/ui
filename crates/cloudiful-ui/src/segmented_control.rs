use rune_kit::SegmentedControl;

pub fn segmented_control(
    key: impl Into<String>,
    label: impl Into<String>,
    options: &[impl AsRef<str>],
    selected: usize,
) -> SegmentedControl {
    let key = key.into();
    let mut control =
        SegmentedControl::new(options, (selected < options.len()).then_some(selected))
            .key(&key)
            .label(label)
            .fit();
    for i in 0..options.len() {
        control = control.segment_key(i, format!("{key}:{i}"));
    }
    control
}
