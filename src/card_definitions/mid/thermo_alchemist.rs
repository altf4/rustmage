pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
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
    ..CardRules::EMPTY
};
