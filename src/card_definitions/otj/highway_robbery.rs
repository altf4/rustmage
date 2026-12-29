pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::LAND,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::draw(2),
        ],
    ),
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
