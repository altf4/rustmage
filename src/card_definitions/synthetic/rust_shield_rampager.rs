pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfOffspring,
        &[Instruction::create_tokens(Card(5250), 1)],
    )],
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5250)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
