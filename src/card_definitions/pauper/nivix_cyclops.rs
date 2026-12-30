pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[
            Instruction::grow(Subject::Source, 3, 0),
            Instruction::AttackWithoutDefenderThisTurn,
        ],
    )],
    ..CardRules::EMPTY
};
