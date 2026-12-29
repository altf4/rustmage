// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealHandDiscard {
            excluded_kinds: LAND_KIND,
        }],
    ),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::BLACK),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
