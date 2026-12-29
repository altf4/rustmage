pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::TAP.with_self_sacrifice(),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Shapeshifter"]),
                    base: Some((5, 5)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
    ],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
