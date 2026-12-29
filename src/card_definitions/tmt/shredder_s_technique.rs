// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
        &[
            Instruction::DestroyCounted {
                kinds: ENCHANTMENT_KIND,
            },
            Instruction::LoseLife(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 2,
                },
            ),
        ],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(0, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
