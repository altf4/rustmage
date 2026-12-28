// The frozen other-creature group gains temporary stats/keywords; all prevention is disabled.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ModifyCreatures {
                creatures: CreatureSet::OTHER_YOURS,
                power: 2,
                toughness: 2,
                keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
            },
            Instruction::DamageCannotBePreventedThisTurn,
        ],
    }],
    ..CardRules::EMPTY
};
