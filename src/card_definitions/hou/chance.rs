// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DiscardAnyDraw {
            players: PlayerSet::Controller,
            bonus: 0,
            required_all: false,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17486)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
