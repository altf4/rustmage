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
                additional: Some(AdditionalCost::DISCARD),
                ..TAP.cost
            },
            program: &[Instruction::create_tokens(Card::from_catalogue_id(8985), 1)],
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
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::SameGraveyard,
                },
                min: 4,
                max: 4,
            }),
            program: &[Instruction::Exile, Instruction::draw(1)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
