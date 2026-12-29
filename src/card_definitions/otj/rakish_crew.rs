// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5612), 1)]),
        TriggeredAbility::on_departure(
            DepartureRule {
                subtypes: OUTLAW_SUBTYPES,
                ..DepartureRule::YOUR_PERMANENT_DIES
            },
            &[Instruction::lose_and_gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
