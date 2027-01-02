pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    ),
    extras: &CardExtras {
        overload: Some(&OverloadSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
            program: &[
                Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0),
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::FIRST_STRIKE),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
