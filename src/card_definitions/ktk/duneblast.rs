pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
            Instruction::DestroyCreaturesExceptRemembered,
        ],
    ),
    ..CardRules::EMPTY
};
