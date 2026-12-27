// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
const fn merfolk(amount: u32, other: bool) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::TapPermanents(amount),
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 0,
            nonland: false,
            other,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: Some("Merfolk"),
        },
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(merfolk(1, true)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CannotBeBlockedThisTurn(Subject::Source)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(merfolk(3, false)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(merfolk(5, false)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::PutControlledPermanentCounterBatch(&[(
                ControlledPermanentFilter {
                    subtype: Some("Merfolk"),
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                1,
            )])],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
