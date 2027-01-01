const ELEMENTAL: AnimationSpec = AnimationSpec {
    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
    base: Some((4, 4)),
    keywords: Keywords::TRAMPLE,
    ..AnimationSpec::PERMANENT
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::your_permanent(LAND_KIND)),
            &[Instruction::animate(Subject::Targets, &ELEMENTAL)],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(
                4,
                TargetRule::Filtered {
                    base: &TargetRule::LAND,
                    predicate: &TargetPredicate::Subtype("Forest"),
                },
            ),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::search(SearchSpec {
                    destination: SearchDestination::BattlefieldAndRemember,
                    ..SearchSpec::to_battlefield(SearchFilter::BasicLand, u64::MAX, false)
                }),
                Instruction::AnimateRememberedPermanents(ELEMENTAL),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
