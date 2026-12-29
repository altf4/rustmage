// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
