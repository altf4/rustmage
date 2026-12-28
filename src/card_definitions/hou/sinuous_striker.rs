pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: -1,
            }],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                generic: 3,
                colored: [0, 2, 0, 0, 0, 0],
                mana_component: true,
                exile_self: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Discard,
                    filter: SacrificeFilter {
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                        keywords: Keywords::NONE,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateEternalizedSourceCopy],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
