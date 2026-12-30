pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    activated: &[ActivatedAbility::tap(&[Instruction::damage_players(
        PlayerSet::Opponent,
        1,
    )])],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Pirate"),
            ordinal: None,
        },
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
