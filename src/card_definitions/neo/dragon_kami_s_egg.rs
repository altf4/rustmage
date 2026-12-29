pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Dragon"],
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[Instruction::CastOwnedCounteredExileFree {
            counter: CounterKind::Hatching,
            spell_kinds: CREATURE_KIND,
        }],
    )],
    ..CardRules::EMPTY
};
