pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(8985), 1),
            Instruction::Learn,
        ],
    ),
    ..CardRules::EMPTY
};
