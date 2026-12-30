const CREATURE: BattlefieldFilter = BattlefieldFilter::YOUR_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::SelectGroup(1),
            Instruction::DistributeCountersAmongTargetPlayersPermanents {
                total: 4,
                kind: CounterKind::PlusOne,
                filters: &[
                    CREATURE,
                    BattlefieldFilter {
                        kinds: 0,
                        subtype: Some("Vehicle"),
                        ..CREATURE
                    },
                ],
            },
        ],
    ),
    ..CardRules::EMPTY
};
