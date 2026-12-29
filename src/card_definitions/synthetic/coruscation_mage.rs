pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5281), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        ),
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5281)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
