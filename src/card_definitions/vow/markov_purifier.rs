pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::GainedLife,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
