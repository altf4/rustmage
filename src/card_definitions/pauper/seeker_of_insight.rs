pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::NoncreatureSpellsCastThisTurn, 1),
        ..ActivatedAbility::tap(&[Instruction::draw(1), Instruction::discard(1)])
    }],
    ..CardRules::EMPTY
};
