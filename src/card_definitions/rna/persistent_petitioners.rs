const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};

const PLAYER: TargetPlan = one(TargetRule::Player {
    opponent_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    deck_limit: None,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: PLAYER,
            program: &[Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(1))],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(4),
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: Some("Advisor"),
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: PLAYER,
            program: &[Instruction::Mill(
                PlayerSet::Targeted,
                MillAmount::Fixed(12),
            )],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
