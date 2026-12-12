pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::WithoutSubtype("Frog"),
        }),
        &[Instruction::CreateCreatureFormCopyToken {
            subtype: "Frog",
            colors: 1 << ChoiceColor::Green as usize,
            base: (1, 1),
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 1, 0, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
