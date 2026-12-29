pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Each, 4),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
                    kinds: INSTANT_OR_SORCERY,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: INSTANT_OR_SORCERY,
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
