pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::prevent_blocking(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            },
            one(TargetRule::your_permanent(LAND_KIND)),
            &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                    base: Some((4, 4)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
