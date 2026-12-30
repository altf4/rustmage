pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::RedirectPlayerAndControlledPermanentDamageToRememberedThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
