pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
            TargetRelation::Any,
        )),
        program: &[Instruction::GainControlTargetsWhileSourceControlled],
    }],
    ..CardRules::EMPTY
};
