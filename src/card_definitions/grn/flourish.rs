// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Controller,
            power: 2,
            toughness: 2,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11590)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
