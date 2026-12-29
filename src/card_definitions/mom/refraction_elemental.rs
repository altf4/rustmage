// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    deck_limit: None,
    triggers: &[
        TriggeredAbility::ward_life::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
