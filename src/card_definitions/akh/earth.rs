// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageBattlefieldScaled {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::FLYING,
                subtype: None,
                max_mana: u32::MAX,
            }],
            amount: AmountValue::ChosenX,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17674)),
        aftermath: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
