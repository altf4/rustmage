pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            one(TargetRule::CREATURE),
            &[Instruction::prevent_blocking(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            one(TargetRule::your_permanent(LAND_KIND)),
            &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                    base: Some((4, 4)),
                    keywords: Keywords::HASTE,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
