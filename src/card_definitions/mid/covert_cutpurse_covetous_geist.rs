pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::Damaged,
        }),
        program: &[Instruction::DESTROY],
    }],
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
