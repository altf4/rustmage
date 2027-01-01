pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardTypesToHand(CREATURE_KIND | LAND_KIND),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(2),
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
