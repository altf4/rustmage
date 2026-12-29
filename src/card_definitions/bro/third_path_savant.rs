pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(7)),
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
