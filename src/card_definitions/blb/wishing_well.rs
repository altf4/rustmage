pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutSourceCounterReflexive {
            kind: CounterKind::Coin,
            amount: 1,
            ability: 0,
        }],
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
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
