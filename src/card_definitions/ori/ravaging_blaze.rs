// Direct typed behavior from the pinned Oracle and XMage sources.
const SPELL_MASTERY: AmountValue = AmountValue::Stat(StatValue::Count(
    CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND),
));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage_amount(AmountValue::ChosenX),
            Instruction::IfAmountAtLeast {
                value: SPELL_MASTERY,
                minimum: 2,
                skip: 1,
            },
            Instruction::DamagePlayers(PlayerSet::TargetController, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
