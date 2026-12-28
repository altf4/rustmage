pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::RevealTargetHandMayDiscardNonland { skip_if_chosen: 2 },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanentsMatching(&[
                    CostMatch::Kinds(1),
                    CostMatch::Subtype("Vehicle"),
                ]),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(2),
            },
        ],
    ),
    ..CardRules::EMPTY
};
