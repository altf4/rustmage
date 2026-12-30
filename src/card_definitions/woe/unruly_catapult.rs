pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::Untap(Subject::Source)],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::damage_players(
        PlayerSet::Opponent,
        1,
    )])],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
