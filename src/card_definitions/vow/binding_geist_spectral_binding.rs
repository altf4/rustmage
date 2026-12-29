pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::grow(Subject::Targets, -2, 0)],
    }],
    ..CardRules::EMPTY
};
