pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutHandLands {
                maximum: AmountValue::Stat(StatValue::ControllerHandSize),
                tapped: false,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                minimum: 8,
                skip: 2,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
                filter: SacrificeFilter::ANY,
            },
            Instruction::ReturnResolvingSpellToHand,
        ],
    ),
    ..CardRules::EMPTY
};
