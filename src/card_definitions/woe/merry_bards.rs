pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::CreateRole {
                token: Card(5275),
                subject: Subject::Targets,
            }],
        },
    ],
    ..CardRules::EMPTY
};
