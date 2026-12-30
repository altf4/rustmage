pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::CreatureDied,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::modal(&[
            SpellMode::untargeted("You gain 2 life.", &[Instruction::gain_life(2)]),
            SpellMode::untargeted(
                "You draw a card and you lose 1 life.",
                &[Instruction::draw(1), Instruction::lose_life(1)],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
