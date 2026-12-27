// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 2,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5259),
                amount: 1,
                tapped: false,
            }],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapXPermanents,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        kinds: 0,
                        source_only: false,
                        other: true,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: Some("Knight"),
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::PowerAtMostX {
                base: &TargetRule::Creature,
                x: None,
            }),
            program: &[Instruction::Destroy],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
