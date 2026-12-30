// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5303), 1)],
    ),
    extras: &CardExtras {
        harmonize_cost: Some(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Blue, ChoiceColor::Red, ChoiceColor::Green],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
