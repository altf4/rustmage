use std::num::NonZeroU16;

const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::PutCounters {
        subject: Subject::Source,
        kind: CounterKind::Oil,
        amount: 1,
    }],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..TAP.cost
            },
            program: &[Instruction::DestroyManaValueExactly {
                kinds: u16::MAX,
                excluded: 2,
                amount: AmountValue::SourceCounterQuantity(CounterKind::Oil),
            }],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::RemovePermanentCounters {
                        amount: NonZeroU16::new(10).unwrap(),
                        kind: CounterKind::Oil,
                        bearer_kinds: 0,
                    },
                    filter: SacrificeFilter {
                        kinds: 0,
                        source_only: false,
                        other: false,
                        nonland: false,
                        tokens: None,
                        subtype: None,
                        keywords: Keywords::NONE,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..TAP.cost
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(10)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
