pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(1 | 16 | 32)),
        &[
            Instruction::Exile,
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::HandPermanent {
                    maximum: u64::MAX,
                    tapped: false,
                },
                players: PlayerSet::TargetController,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};
