// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealHandDiscard {
            excluded_kinds: LAND_KIND,
        }],
    ),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
