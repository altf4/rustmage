pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeAsCost,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    subtype: Some("Food"),
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(2),
                optional_skip: Some(2),
            },
            Instruction::create_tokens(Card::from_catalogue_id(10644), 1),
            Instruction::Skip(1),
            Instruction::create_tokens(Card::from_catalogue_id(5246), 3),
        ],
    ),
    ..CardRules::EMPTY
};
