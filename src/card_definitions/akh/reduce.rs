// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 3,
            },
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17696)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
