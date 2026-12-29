pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Golem"]),
                    base: Some((2, 2)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
