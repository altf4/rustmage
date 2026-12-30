// Opponent death qualification uses pre-departure characteristics, including simultaneous deaths.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::grow_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            -2,
            -2,
        )]),
        TriggeredAbility::on_departure(
            DepartureRule::OPPOSING_CREATURE_DIES,
            &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(2),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
