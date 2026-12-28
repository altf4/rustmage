// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ModifyPlayerCreatures {
            players: PlayerSet::Each,
            power: -2,
            toughness: -2,
            keywords: Keywords::NONE,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17693)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
