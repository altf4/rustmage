// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::MinusOne,
            amount: 1,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17481)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
