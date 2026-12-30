pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::tap(&[Instruction::PutSourceCounterReflexive {
            kind: CounterKind::Coin,
            amount: 1,
            ability: 0,
        }])
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::ManaValueExactly {
            base: &TargetRule::in_your_graveyard(INSTANT_OR_SORCERY),
            amount: AmountValue::SourceCounterQuantity(CounterKind::Coin),
            value: None,
        }),
        program: &[Instruction::CastTargetedGraveyardFree],
    }],
    ..CardRules::EMPTY
};
