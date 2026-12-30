const JECHT_BEAM: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::Chapter { number: 1 },
    &[
        Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::draw(1),
    ],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::MENACE,
    triggers: &[
        JECHT_BEAM,
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            ..JECHT_BEAM
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter::CREATURE,
                2,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
