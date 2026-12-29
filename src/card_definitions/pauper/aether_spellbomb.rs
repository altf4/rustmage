pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
