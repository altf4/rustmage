pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ShuffleHandAndGraveyardThenDraw {
            players: PlayerSet::Each,
            amount: 7,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17557)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
