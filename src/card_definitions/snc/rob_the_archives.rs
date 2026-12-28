// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::exile_and_play_this_turn(2)],
    ),
    extras: &CardExtras {
        casualty: Some(CasualtySpec::Fixed(1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
