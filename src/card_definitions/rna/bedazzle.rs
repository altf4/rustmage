// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::LAND,
                predicate: &TargetPredicate::Nonbasic,
            }),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
        ]),
        &[
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::damage(2),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11243)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
