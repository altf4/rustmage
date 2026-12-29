pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Name("Groffskithur"),
        }),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
