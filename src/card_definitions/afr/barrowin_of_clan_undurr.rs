pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::VentureIntoDungeon(&[
                Card::from_catalogue_id(8693),
                Card::from_catalogue_id(8694),
                Card::from_catalogue_id(8695),
            ])],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: 3,
                },
                min: 0,
                max: 1,
            }),
            program: &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::DungeonsCompleted(None)),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::ReturnToBattlefield,
            ],
        },
    ],

    ..CardRules::EMPTY
};
