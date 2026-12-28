pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 2,
            toughness: 2,
        }],
    ),
    extras: &CardExtras {
        phyrexian_spell_symbols: &[PhyrexianSymbol::Mono(ChoiceColor::Green)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
