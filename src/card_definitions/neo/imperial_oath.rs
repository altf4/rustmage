pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(7493), 3),
            Instruction::scry(3),
        ],
    ),
    ..CardRules::EMPTY
};
