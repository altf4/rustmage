pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green; 5])),
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                    base: Some((5, 5)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                },
            ),
        ],
    )],
    ..CardRules::EMPTY
};
