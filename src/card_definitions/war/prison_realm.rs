pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        },
        TriggeredAbility::enters(&[Instruction::scry(1)]),
    ],
    ..CardRules::EMPTY
};
