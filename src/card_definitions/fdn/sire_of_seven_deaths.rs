pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::ward_costs(&[ResolutionCost::life(
            AmountValue::Fixed(7),
        )])],
    )],
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK)
        .union(Keywords::TRAMPLE)
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::MENACE),
    ..CardRules::EMPTY
};
