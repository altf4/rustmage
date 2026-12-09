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
const CONTROLLED_ARTIFACT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 16,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                mana_component: true,
                ..TAP.cost
            },
            targets: one(TargetRule::ManaValueExactly {
                base: &TargetRule::Filtered {
                    base: &CONTROLLED_ARTIFACT,
                    predicate: &TargetPredicate::Nontoken,
                },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            program: &[
                Instruction::ActivationX,
                Instruction::CopyTargetForSourceIncarnation,
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
