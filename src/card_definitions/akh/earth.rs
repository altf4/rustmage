// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                without: Keywords::FLYING,
                ..BattlefieldFilter::CREATURE
            }]),
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17674)),
        aftermath: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
