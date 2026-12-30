// The target's live power and controller are checked at announcement and resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::LIFELINK.union(Keywords::CANT_BE_BLOCKED),
            }],
        ),
        ActivatedAbility::crew::<3>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
