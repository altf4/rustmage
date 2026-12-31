pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealTargetHandExileManaValueAtLeast(3)],
    ),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
