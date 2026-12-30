pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::optional_modes(&[
            SpellMode::no_modes("Choose no modes."),
            SpellMode {
                text: "Tap target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Tap(Subject::Targets)],
            },
            SpellMode {
                text: "Target creature does not untap during its controller’s next untap step.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::PreventNextControllerUntap(Subject::Targets)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
