pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::HasCycling,
        }),
        program: &[Instruction::ExileTargetsPlay { next_turn: true }],
    }],
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
