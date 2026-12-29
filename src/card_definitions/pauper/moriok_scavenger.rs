pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(1),
            predicate: &TargetPredicate::Kinds(16),
        }),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
