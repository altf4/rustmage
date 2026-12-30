pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[CastFilter::Noncreature, CastFilter::Subtype("Dragon")]),
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
