pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: ARTIFACT_KIND,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[
            Instruction::may_pay_generic::<1>(1),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
