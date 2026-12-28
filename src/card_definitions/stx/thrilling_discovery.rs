pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Discard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: 2,
                optional_skip: Some(1),
            },
            Instruction::Draw(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
