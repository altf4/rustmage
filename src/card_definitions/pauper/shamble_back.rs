pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[
            Instruction::EXILE,
            Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
