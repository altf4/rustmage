pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutSubtype("Frog"),
        }),
        &[Instruction::CreateCreatureFormCopyToken {
            subtype: "Frog",
            colors: colors::GREEN,
            base: (1, 1),
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Blue, ChoiceColor::Green],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
