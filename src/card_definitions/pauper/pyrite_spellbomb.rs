pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
            one(TargetRule::Any),
            &[Instruction::damage(2)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
