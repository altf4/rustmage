pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBargained,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::CreateRole {
            token: Card(5263),
            subject: Subject::Targets,
        }],
    }],
    extras: &CardExtras {
        bargain_reduction: Some(0),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
