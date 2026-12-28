pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::May { skip: 1 }, Instruction::gain_life(3)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
