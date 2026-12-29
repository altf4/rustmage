pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            &[
                Instruction::MayPayMana {
                    cost: generic(1),
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::CreateRole {
                token: Card(5321),
                subject: Subject::Targets,
            }],
        },
    ],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
