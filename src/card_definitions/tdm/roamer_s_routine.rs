// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            1,
            true,
        ))],
    ),
    extras: &CardExtras {
        harmonize_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
