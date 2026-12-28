// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GrowScaled {
                subject: Subject::Targets,
                amount: AmountValue::ChosenX,
                power: -1,
                toughness: -1,
            },
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
