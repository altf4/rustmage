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
            &[Instruction::ModifyCreatures {
                creatures: CreatureSet::YOURS,
                power: 1,
                toughness: 1,
                keywords: Keywords::HASTE,
            }],
        ),
        loyalty(-3, one(TargetRule::Any), &[Instruction::Damage(3)]),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::PutCreatureCounters {
                    creatures: CreatureSet::YOURS,
                    kind: CounterKind::PlusOne,
                    amount: 3,
                    remember: true,
                },
                Instruction::GrantRememberedCreatures(Keywords::TRAMPLE),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
