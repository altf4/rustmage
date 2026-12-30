pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5616), 2),
            Instruction::ExtraTurn {
                power_up_prohibited: false,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
