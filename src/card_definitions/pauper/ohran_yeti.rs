pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(0, 1)],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Snow,
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FIRST_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};
