// Direct typed rules from the pinned Oracle and XMage sources.
const DINOSAUR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::your_permanent(0),
    predicate: &TargetPredicate::Subtype("Dinosaur"),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, DINOSAUR),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::Groups(&[
                TargetSpec::one(DINOSAUR),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            &[Instruction::power_damage(&[0], 1)],
        ),
        ActivatedAbility::loyalty(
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
