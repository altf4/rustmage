pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::ExileTopLibrary {
                players: PlayerSet::Opponent,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Grant(ExileGrant {
                    payment: ExilePayment::AnyColor,
                    ..ExileGrant::cast(ExileWindow::ThisTurn)
                }),
            }],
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
