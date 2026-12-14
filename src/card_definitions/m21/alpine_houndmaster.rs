pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::SearchTwoQualitiesToHand(&[
                    SearchFilter::Name("Alpine Watchdog"),
                    SearchFilter::Name("Igneous Cur"),
                ]),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowScaled {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::OtherAttackingCreatureCount),
                power: 1,
                toughness: 0,
            }],
        },
    ],
    ..CardRules::EMPTY
};
