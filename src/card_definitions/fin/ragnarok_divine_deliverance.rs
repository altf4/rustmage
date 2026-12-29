// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::MENACE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PERMANENT),
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(PERMANENT_KINDS),
                predicate: &TargetPredicate::Nonlegendary,
            }),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
    }],
    extras: &CardExtras {
        meld_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
