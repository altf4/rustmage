// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::LoseLifeScaled(
            PlayerSet::Opponent,
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17611)),
        aftermath: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
