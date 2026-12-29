pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::CastOwnedHandGraveyardExileFree(
            CastFilter::Legendary,
        )],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
