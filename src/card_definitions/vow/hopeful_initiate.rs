pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::TRAINING],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemovePermanentCounters {
                    amount: printed_nonzero!(2),
                    kind: CounterKind::PlusOne,
                    bearer_kinds: 1,
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: false,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16 | 32,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::Destroy],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
