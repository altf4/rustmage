const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            guard: ActivationGuard::StatAtLeast {
                value: StatValue::SourceEnteredThisTurn,
                minimum: 1,
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(6677),
                amount: 1,
                tapped: false,
            }],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
