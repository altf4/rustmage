pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            tap: false,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeAndDiscardCard,
                filter: SacrificeFilter {
                    subtype: Some("Vampire"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 2)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::OpponentLostLifeThisTurn,
            minimum: 1,
        },
    }],
    ..CardRules::EMPTY
};
