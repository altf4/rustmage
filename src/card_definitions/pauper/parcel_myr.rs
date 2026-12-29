pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)).with_self_sacrifice(),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
