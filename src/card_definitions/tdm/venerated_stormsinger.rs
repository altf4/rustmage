// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::Mobilize {
            token: Card(5255),
            amount: AmountValue::Fixed(1),
        }]),
        TriggeredAbility::on_departure(
            DepartureRule::SELF_OR_YOUR_CREATURE_DIES,
            &[Instruction::lose_and_gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
