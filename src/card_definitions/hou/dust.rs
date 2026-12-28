// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::HasCounter(CounterKind::MinusOne),
            },
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::Exile],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17481)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
