pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Each,
            filter: SacrificeFilter::CREATURE,
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
