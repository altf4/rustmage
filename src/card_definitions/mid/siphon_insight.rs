pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::SelectTargetLibraryFaceDownPlay {
            look: 2,
            count: 1,
            spend_any_mana: true,
        }],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
