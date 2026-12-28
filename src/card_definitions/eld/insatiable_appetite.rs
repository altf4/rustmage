pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeAsCost,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    subtype: Some("Food"),
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: Some(2),
            },
            Instruction::grow(Subject::Targets, 5, 5),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 3, 3),
        ],
    ),
    ..CardRules::EMPTY
};
