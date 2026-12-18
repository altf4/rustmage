pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CounterOpponentsUnlessPayEach(4)],
    ),
    ..CardRules::EMPTY
};
