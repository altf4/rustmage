// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::OptionalWheel {
            amount: 7,
            shuffle: false,
        }],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(2, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
