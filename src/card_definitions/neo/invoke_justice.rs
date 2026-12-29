const CREATURE: BattlefieldFilter = BattlefieldFilter::YOUR_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Permanent,
            }),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[
            Instruction::ReturnTargets(ReturnSpec::OWNER),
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
