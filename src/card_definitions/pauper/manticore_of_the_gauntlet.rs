pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                object(64),
            ])),
        ]),
        program: &[
            Instruction::PutCountersOnTargetGroup {
                group: 0,
                kind: CounterKind::MinusOne,
                amount: 1,
            },
            Instruction::DamageByGroup { first: 0, other: 3 },
        ],
    }],
    ..CardRules::EMPTY
};
