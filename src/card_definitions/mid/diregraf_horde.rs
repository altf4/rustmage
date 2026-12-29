pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensReflexiveWithSubjects {
                token: Card(8111),
                amount: 2,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::ExileGraveTargets],
        },
    ],
    ..CardRules::EMPTY
};
