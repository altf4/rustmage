pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | PLANESWALKER_KIND)),
        &[
            Instruction::Counter,
            Instruction::create_tokens(Card(5346), 1),
        ],
    ),
    ..CardRules::EMPTY
};
