pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::OwnerLibrary,
            Instruction::create_tokens(Card(8111), 1),
        ],
    ),
    ..CardRules::EMPTY
};
