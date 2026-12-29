pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateSizedToken {
                token: Card(9840),
                size: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(4 | 8))),
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand { kinds: 4 | 8 },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 4 | 8,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
