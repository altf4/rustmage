// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(17524),
            amount: 1,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17682)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
