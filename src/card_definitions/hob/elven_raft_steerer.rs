pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::modal(&[
            SpellMode {
                text: "Tap target creature an opponent controls.",
                targets: one(TargetRule::OPPOSING_CREATURE),
                program: &[Instruction::Tap(Subject::Targets)],
            },
            SpellMode {
                text: "Untap target creature you control.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::Untap(Subject::Targets)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
