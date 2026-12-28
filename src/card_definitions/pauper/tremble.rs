pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Each,
            filter: SacrificeFilter::LAND,
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
