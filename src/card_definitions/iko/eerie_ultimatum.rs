pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnDifferentNamedPermanents,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: 0,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
