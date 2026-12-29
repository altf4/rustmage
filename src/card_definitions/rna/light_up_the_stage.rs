// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::exile_and_play_through_next_turn(2)],
    ),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
