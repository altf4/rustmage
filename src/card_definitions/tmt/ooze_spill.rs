pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::Counter,
            Instruction::create_tokens(Card(5278), 1),
        ],
    ),
    ..CardRules::EMPTY
};
