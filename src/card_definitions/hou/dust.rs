// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::HasCounter(CounterKind::MinusOne),
            },
        ),
        &[Instruction::Exile],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17481)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
