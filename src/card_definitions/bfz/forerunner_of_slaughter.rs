pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(0)),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HASTE,
        }],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
