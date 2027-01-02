pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::All,
                    base: Some((2, 2)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
