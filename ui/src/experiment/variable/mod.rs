pub mod bob;
pub mod length;
pub mod release_angle;

#[cfg(test)]
mod tests {
    use engine::experiment::{MeasureTool, PendulumBob, Protractor, Rule};

    #[test]
    fn picker_tools_bound_values() {
        assert_eq!(PendulumBob::presets().len(), 3);

        let rule = Rule::default();
        assert_eq!(rule.snap(0.5004), 0.5);
        assert_eq!(rule.snap(1.0), 0.7);

        let mut protractor = Protractor::default();
        protractor.set_release_angle(120.0);
        assert_eq!(protractor.read(), 90.0);
    }
}
