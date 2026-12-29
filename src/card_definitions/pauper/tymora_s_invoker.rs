pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(8)),
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
