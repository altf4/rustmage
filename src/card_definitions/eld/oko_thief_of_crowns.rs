pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)],
        ),
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::ARTIFACT_OR_CREATURE),
            &[Instruction::RemoveAbilitiesAndBecomeCreature {
                color: ChoiceColor::Green,
                creature_types: &["Elk"],
                base: (3, 3),
            }],
        ),
        ActivatedAbility::loyalty(
            -5,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::OPPOSING_CREATURE,
                    predicate: &TargetPredicate::PowerAtMost(3),
                }),
            ]),
            &[Instruction::ExchangeControlTargets],
        ),
    ],
    ..CardRules::EMPTY
};
