// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                TargetRule::in_your_graveyard(CREATURE_KIND),
                TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::Subtype("Food"),
                },
            ]),
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
