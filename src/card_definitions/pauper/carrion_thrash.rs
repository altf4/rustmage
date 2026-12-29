pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::other_in_your_graveyard(CREATURE_KIND)),
        program: &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 1),
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};
