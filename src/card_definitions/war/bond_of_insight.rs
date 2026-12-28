pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(4)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand { kinds: 4 | 8 },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 4 | 8,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(2),
                optional_skip: Some(0),
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
