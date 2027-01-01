pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[Instruction::ExileGraveyardTargetGainToughness],
    }],
    ..CardRules::EMPTY
};
