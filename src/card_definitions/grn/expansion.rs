pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::spell(INSTANT_OR_SORCERY),
            amount: AmountValue::Fixed(4),
            maximum: None,
        }),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11524)),
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
