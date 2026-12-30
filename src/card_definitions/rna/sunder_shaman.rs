pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MAX_ONE_BLOCKER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
