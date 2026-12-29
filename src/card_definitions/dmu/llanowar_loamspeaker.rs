pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::your_permanent(LAND_KIND)),
                &[Instruction::animate(
                    Subject::Targets,
                    &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                        base: Some((3, 3)),
                        keywords: Keywords::HASTE,
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
