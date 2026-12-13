const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Discard,
                    filter: SacrificeFilter {
                        kinds: 0,
                        keywords: Keywords::NONE,
                        source_only: false,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..TAP.cost
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                ..TAP.cost
            },
            program: &[
                Instruction::RevealLibraryUntilMayCastFree(LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Nonlegendary,
                    LibrarySelectionFilter::ExcludingKinds(2),
                    LibrarySelectionFilter::ManaValueAtMost(3),
                ])),
                Instruction::BottomLookedLibraryRandom,
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
