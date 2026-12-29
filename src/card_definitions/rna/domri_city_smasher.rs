const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::HASTE,
                },
            )],
        ),
        loyalty(-3, one(TargetRule::Any), &[Instruction::damage(3)]),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::affect_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    BattlefieldGroupEffect::AddCounters {
                        kind: CounterKind::PlusOne,
                        amount: AmountValue::Fixed(3),
                        remember: true,
                    },
                ),
                Instruction::GrantRememberedCreatures(Keywords::TRAMPLE),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
