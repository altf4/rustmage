pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Dinosaur"]),
                    base: Some((3, 3)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
