pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::SpellsCastThisTurn, 2),
        ..ActivatedAbility::tap(&[Instruction::create_tokens(Card::from_catalogue_id(6073), 1)])
    }],
    ..CardRules::EMPTY
};
