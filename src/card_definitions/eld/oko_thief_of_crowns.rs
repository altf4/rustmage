const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: one(TargetRule::ARTIFACT_OR_CREATURE),
            program: &[Instruction::RemoveAbilitiesAndBecomeCreature {
                color: ChoiceColor::Green,
                creature_types: &["Elk"],
                base: (3, 3),
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-5),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::OPPOSING_CREATURE,
                    predicate: &TargetPredicate::PowerAtMost(3),
                }),
            ]),
            program: &[Instruction::ExchangeControlTargets],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
