pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::modal(&[
            SpellMode {
                text: "Target creature gets +2/+0 until end of turn.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::grow(Subject::Targets, 2, 0)],
            },
            SpellMode {
                text: "Target creature can't block this turn.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::prevent_blocking(Subject::Targets)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
