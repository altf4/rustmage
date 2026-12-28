// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageCreaturesWithKeyword {
            keyword: Keywords::FLYING,
            amount: AmountValue::ChosenX,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17674)),

        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
