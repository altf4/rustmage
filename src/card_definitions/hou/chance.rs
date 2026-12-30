// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DiscardThenDraw {
            players: PlayerSet::Controller,
            count: DiscardCount::Any,
            bonus: 0,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17486)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
