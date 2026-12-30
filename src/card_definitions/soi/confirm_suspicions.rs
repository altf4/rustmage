pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::Counter,
            Instruction::investigate(Card::from_catalogue_id(5296), 3),
        ],
    ),
    ..CardRules::EMPTY
};
