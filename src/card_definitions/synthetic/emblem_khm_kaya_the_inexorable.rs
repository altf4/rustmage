pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::CastOwnedHandGraveyardExileFree(
            CastFilter::Legendary,
        )],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
