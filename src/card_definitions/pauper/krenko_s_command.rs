pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[Instruction::create_tokens(Card(5324), 2)],
    ),
    ..CardRules::EMPTY
};
