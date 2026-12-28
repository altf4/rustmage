pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
        ],
    ),
    ..CardRules::EMPTY
};
