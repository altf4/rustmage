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
                    any: &[CostMatch::OtherKinds(1), CostMatch::Kinds(16)],
                },
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    subtype: None,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: one(object(1 | 64)),
        program: &[Instruction::Damage(2)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
