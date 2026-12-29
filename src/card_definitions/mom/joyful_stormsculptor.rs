pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(6071), 2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Convoke,
                ordinal: None,
            },
            &[Instruction::DamagePlayersAndProtectedBattles {
                players: PlayerSet::Opponent,
                amount: 1,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
