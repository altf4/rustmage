pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,

    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::mill(PlayerSet::Opponent, 2)],
    )],
    ..CardRules::EMPTY
};
