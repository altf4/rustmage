// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::IfBeheld {
                beheld: true,
                skip: 2,
            },
            Instruction::counter_unless_pay::<4>(CounterSubject::Targets),
            Instruction::Skip(1),
            Instruction::counter_unless_pay::<2>(CounterSubject::Targets),
        ],
    ),
    extras: &CardExtras {
        behold_cast: Some(BeholdCastSpec {
            subtype: "Dragon",
            decline_generic: 0,
            grants_flash: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
