pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 4),
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5569), 1)],
    )],
    ..CardRules::EMPTY
};
