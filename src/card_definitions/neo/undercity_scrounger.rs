pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CreaturesDiedThisTurn, 1),
        ..ActivatedAbility::tap(&[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)])
    }],
    ..CardRules::EMPTY
};
