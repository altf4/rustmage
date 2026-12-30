pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::ControllerHandSize, 1),
                skip: 2,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::draw(2),
        ],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(4178)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
