pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::mill(PlayerSet::Targeted, 4)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::BLACK],
        has_conspire: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
