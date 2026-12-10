const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

const fn artifact_taps(amount: u32) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::TapPermanents(amount),
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 16,
            nonland: false,
            other: false,
            tokens: Some(false),
            artifact_enchantment_or_token: false,
            subtype: None,
        },
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(artifact_taps(1)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 1, 0,
            ]))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(artifact_taps(2)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::ExileTopPlayScaled {
                amount: AmountValue::Fixed(1),
                next_turn: false,
            }],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
