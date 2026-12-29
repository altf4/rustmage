pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[
            Instruction::may(1),
            Instruction::ReturnTargets(ReturnSpec::OWNER),
        ],
    }],
    ..CardRules::EMPTY
};
