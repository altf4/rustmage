// Recovery is optional, nontargeted, and includes land cards already in the graveyard.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::may_return_from_graveyard(LAND_KIND),
        ],
    }],
    ..CardRules::EMPTY
};
