pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::ManaValueMaximum {
                filter: &CastFilter::Any,
                maximum: 3,
            },
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::CastingPlayer, 1)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Scalding Viper // Steam Clean"),
        adventure_spell: Some(Card(5186)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
