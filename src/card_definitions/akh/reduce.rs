// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Targets,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17696)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
