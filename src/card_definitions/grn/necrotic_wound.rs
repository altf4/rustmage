const GRAVEYARD_CREATURES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    other: false,
    basic: false,
    cards_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GrowScaled {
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
