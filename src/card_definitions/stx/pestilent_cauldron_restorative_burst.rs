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
    effect: Effect::Permanent,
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
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8985),
                amount: 1,
                tapped: false,
            }],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::Mill(
                PlayerSet::Opponent,
                MillAmount::Amount(AmountValue::Stat(StatValue::LifeGainedThisTurn)),
            )],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                ..TAP.cost
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
                min: 4,
                max: 4,
            }),
            program: &[
                Instruction::Exile,
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
