pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::modal(&[
            SpellMode {
                text: "You may tap or untap target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::may(1), Instruction::TapOrUntap],
            },
            SpellMode::untargeted("Scry 1.", &[Instruction::scry(1)]),
        ])],
    )],
    ..CardRules::EMPTY
};
