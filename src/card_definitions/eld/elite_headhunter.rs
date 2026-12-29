pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 3, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 2, 2, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 3, 1, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 4, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 3, 0, 0],
            alternatives: &[
                ManaCost {
                    colored: [0, 0, 1, 2, 0, 0],
                    generic: 0,
                },
                ManaCost {
                    colored: [0, 0, 2, 1, 0, 0],
                    generic: 0,
                },
                ManaCost {
                    colored: [0, 0, 3, 0, 0, 0],
                    generic: 0,
                },
            ],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::OtherKinds(CREATURE_KIND),
                        CostMatch::Kinds(ARTIFACT_KIND),
                    ],
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
        program: &[Instruction::damage(2)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
