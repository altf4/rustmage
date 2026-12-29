pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Destroy,
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CounterDistribution {
                    kind: CounterKind::Menace,
                    filter: BattlefieldFilter::YOUR_CREATURE,
                },
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
                filter: SacrificeFilter::ANY,
            },
        ],
    ),
    ..CardRules::EMPTY
};
