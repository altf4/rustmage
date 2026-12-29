// Direct typed rules from the pinned Oracle and XMage sources.
const DINOSAUR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::your_permanent(0),
    predicate: &TargetPredicate::Subtype("Dinosaur"),
};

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
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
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
            TargetPlan::up_to(1, DINOSAUR),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        ),
        loyalty(
            -3,
            TargetPlan::Groups(&[
                TargetSpec::one(DINOSAUR),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            &[Instruction::power_damage(&[0], 1)],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::grow_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Dinosaur"),
                    ..BattlefieldFilter::YOURS
                }]),
                4,
                4,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
