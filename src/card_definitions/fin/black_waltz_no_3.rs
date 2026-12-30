pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    )],
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
