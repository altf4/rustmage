pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Opponent,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantExiledResultAnyColorCastTo(PlayerSet::Controller),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CastFromExile(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
