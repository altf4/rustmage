pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDiesWithPowerAtLeast(3),
        &[Instruction::create_tokens(Card::from_catalogue_id(9298), 1)],
    )],
    ..CardRules::EMPTY
};
