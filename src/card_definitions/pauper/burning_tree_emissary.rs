pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 1, 1, 0,
        ]))],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 1, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 0, 0, 0, 2, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
