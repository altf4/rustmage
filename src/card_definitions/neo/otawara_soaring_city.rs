pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: false,
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                colored: [0, 1, 0, 0, 0, 0],
                discard: true,
                ..ActivationCost::ZERO
            },
            targets: one(object(PERMANENT_KINDS & !(2 | BATTLE_KIND))),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            1,
            ActivationGenericReduction::Stat {
                value: StatValue::LegendaryCreaturesYouControl,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
