pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature you control gets +1/+1 until end of turn. It fights target creature you don't control.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[
                Instruction::grow(Subject::Targets, 1, 1),
                Instruction::Fight {
                    source: 0,
                    recipient: 1,
                },
            ],
        },
        SpellMode {
            text: "Counter target spell unless its controller pays {3}.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::counter_unless_pay::<3>(
                CounterSubject::Targets,
            )],
        },
        SpellMode::untargeted(
            "Creatures with power 3 or less can't block this turn.",
            &[Instruction::ProhibitBlocksByPowerThisTurn {
                players: PlayerSet::Each,
                maximum: AmountValue::Fixed(3),
            }],
        ),
    ]),
    ..CardRules::EMPTY
};
