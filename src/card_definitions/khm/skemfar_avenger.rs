pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Elf", "Berserker"],
            relation: CastRelation::You,
            subject: DepartureSubject::Other,
            nontoken: true,
            ..DepartureRule::DIES
        }),
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    ..CardRules::EMPTY
};
