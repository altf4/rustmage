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
            ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 1, 0, 1, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 0, 2, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
