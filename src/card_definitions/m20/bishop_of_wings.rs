pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Angel"])),
            &[Instruction::gain_life(4)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Angel"],
                relation: CastRelation::You,
                ..DepartureRule::DIES
            }),
            &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
