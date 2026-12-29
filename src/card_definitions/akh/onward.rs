// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::TargetCreaturePower,
                minimum: 1,
                skip: 1,
            },
            Instruction::double_power(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17686)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
