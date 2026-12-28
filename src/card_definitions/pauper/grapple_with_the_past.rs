pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardToHand { kinds: 3 },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: 1,
                optional_skip: Some(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};
