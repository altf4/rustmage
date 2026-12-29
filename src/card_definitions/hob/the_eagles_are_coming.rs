// Directly authored from complete Oracle, pinned Java and actual-return rules.
const OWN: TargetRule = TargetRule::Filtered {
    base: &TargetRule::CREATURE,
    predicate: &TargetPredicate::OwnedByController,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(OWN),
        &[Instruction::ReturnTargetsCreateNextUpkeep { token: Card(5418) }],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [2, 0, 0, 0, 0, 0],
            generic: 2,
        }),
        kicked_targets: Some(TargetPlan::up_to(usize::MAX, OWN)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
