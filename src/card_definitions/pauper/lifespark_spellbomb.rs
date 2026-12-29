pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::GREEN).with_self_sacrifice(),
            one(TargetRule::LAND),
            &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    base: Some((3, 3)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
