pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::ward_costs(&[ResolutionCost::life(
            AmountValue::Fixed(3),
        )])],
    )],
    ..CardRules::EMPTY
};
