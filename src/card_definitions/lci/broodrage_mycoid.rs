const FUNGUS: Card = Card::from_catalogue_id(5292);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::DescendedThisTurn, 1),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(FUNGUS, 1)],
    )],
    ..CardRules::EMPTY
};
