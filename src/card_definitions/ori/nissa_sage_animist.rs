pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::RevealTopLandToBattlefieldElseHand],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(18853),
                1,
            )],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::up_to(6, TargetRule::permanent(LAND_KIND, TargetRelation::Any)),
            &[
                Instruction::Untap(Subject::Targets),
                Instruction::animate(
                    Subject::Targets,
                    &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                        base: Some((6, 6)),
                        ..AnimationSpec::PERMANENT
                    },
                ),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
