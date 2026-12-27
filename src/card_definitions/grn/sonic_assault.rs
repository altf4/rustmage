pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Tap, Instruction::DamageTargetController(2)],
    ),
    extras: &CardExtras {
        jump_start: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
