const GRAVEYARD_CREATURES: StatValue =
    StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(GRAVEYARD_CREATURES),
                power: -1,
                toughness: -1,
            },
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
