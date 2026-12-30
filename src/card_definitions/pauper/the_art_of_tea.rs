pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::create_tokens(Card::from_catalogue_id(5246), 1),
        ],
    ),
    ..CardRules::EMPTY
};
