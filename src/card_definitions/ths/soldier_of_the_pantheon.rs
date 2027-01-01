pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::PROTECTION_MULTICOLORED,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Multicolored,
            ordinal: None,
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
