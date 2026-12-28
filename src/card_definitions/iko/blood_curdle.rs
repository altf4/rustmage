pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Destroy,
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CounterDistribution {
                    kind: CounterKind::Menace,
                    filter: BattlefieldFilter {
                        kinds: 1,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    },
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
