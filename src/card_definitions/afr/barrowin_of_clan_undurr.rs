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
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::DungeonsCompleted(None)),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::ChooseGraveyardReturn {
                    maximum: 1,
                    total_mana_value: 3,
                },
            ],
        },
    ],

    ..CardRules::EMPTY
};
