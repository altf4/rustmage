// Direct typed behavior from the pinned BlackWizardToken implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
