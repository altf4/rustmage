pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::SacrificeGreatestPowerFor(PlayerSet::Targeted),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::SacrificedPower),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11332)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
