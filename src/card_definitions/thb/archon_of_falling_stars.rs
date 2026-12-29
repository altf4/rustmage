pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
        program: &[
            Instruction::may(1),
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
    }],
    ..CardRules::EMPTY
};
