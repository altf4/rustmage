pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(12307),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
