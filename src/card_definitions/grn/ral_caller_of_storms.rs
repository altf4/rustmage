const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: true,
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
        loyalty(1, TargetPlan::NONE, &[Instruction::draw(1)]),
        loyalty(
            -2,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Any,
                min: 1,
                max: 3,
            }),
            &[Instruction::DamageDivided {
                total: AmountValue::Fixed(3),
                remember_creatures: false,
            }],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::draw(7),
                Instruction::damage_group(
                    &[BattlefieldFilter::OPPOSING_CREATURE],
                    AmountValue::Fixed(7),
                ),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
