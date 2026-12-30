pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateSizedToken {
                token: Card(9840),
                size: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    INSTANT_OR_SORCERY,
                ))),
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
                    kinds: INSTANT_OR_SORCERY,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: INSTANT_OR_SORCERY,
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
