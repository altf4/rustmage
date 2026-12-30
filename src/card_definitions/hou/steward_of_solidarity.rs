pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[
        Instruction::ExertCost,
        Instruction::create_tokens(Card::from_catalogue_id(16002), 1),
    ])],
    ..CardRules::EMPTY
};
