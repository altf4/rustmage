pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::WHITE).with_self_sacrifice(),
            &[Instruction::gain_life(5)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
