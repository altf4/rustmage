pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(8115), 1)],
    )],
    ..CardRules::EMPTY
};
