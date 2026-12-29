pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost {
            generic: 3,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 1)],
    }],
    ..CardRules::EMPTY
};
