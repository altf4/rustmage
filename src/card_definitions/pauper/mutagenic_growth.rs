pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    ),
    extras: &CardExtras {
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::Green)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
