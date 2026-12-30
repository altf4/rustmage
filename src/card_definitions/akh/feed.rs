// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                minimum: 3,
                other: false,
            }),
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17682)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
