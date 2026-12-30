const fn boost(number: u16) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::Chapter { number },
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::SourceCounterQuantity(CounterKind::Lore),
                power: 1,
                toughness: 0,
            },
        ],
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        boost(1),
        boost(2),
        boost(3),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
