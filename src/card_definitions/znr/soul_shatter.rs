pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeGreatestManaValue,
            players: PlayerSet::Opponent,
            filter: SacrificeFilter {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                ..SacrificeFilter::ANY
            },
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
