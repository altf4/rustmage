pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::VIGILANCE.union(Keywords::LIFELINK),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControllerLifeAboveStarting { minimum: 7 }, 1),
        sorcery: true,
        ..ActivatedAbility::tap(&[Instruction::create_tokens(Card(9835), 1)])
    }],
    ..CardRules::EMPTY
};
